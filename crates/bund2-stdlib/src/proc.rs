//! **`proc.*`: running programs without a shell** — RFC-0025 §S3, D301 Q5.
//!
//! `system.shell` hands a line to `/bin/sh -c` and is kept exactly. These
//! words never pass through a shell: the first element of the LIST is the
//! program, the rest its arguments, each passed as it is.
//!
//! **The VM's directory and environment.** A child starts in the VM's
//! directory once `fs.cd` has moved it, and with the VM's environment once
//! `env.set` or `env.unset` has made it owned (§S2); while neither has, it
//! inherits the process's, as `system.shell`'s child does.
//!
//! **The program is found before the child starts** (§S3, R6). A program
//! containing `/` resolves by §S2's rule; a bare name is searched for on the
//! VM's `PATH` as `proc.which` searches, and the absolute path is what the
//! system is handed, so `Command`'s own search ("an OS-defined way") and its
//! ambiguity about a relative program under `current_dir` never arise. The
//! child's `argv[0]` is still the operand as given (`CommandExt::arg0`).
//!
//! Each word is Bund2's own (D72), has no `.` form (R1), reports a failure
//! as `<NAME> returns: <reason>` (R2), checks a shallow stack before it
//! pulls (§S1), and is a stub under `--noio` and under `--noexec` (§S4).
//! Measured on macOS; CI runs the same tests on Linux (Q9).

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};

use bund2_api::os::Context;
use bund2_api::{Error, Registry, StackEffect, Vm, WordKind};
use bund2_value::BundValue;

use crate::host::HostOptions;
use crate::os::{fail, shallow, string};
use crate::pull::operand;

/// Whether `p`, resolved by §S2's rule, is a program this search answers: a
/// regular file, links followed, with at least one execute bit. A directory
/// is not. This is not `access(X_OK)`, which shells test (§S3): a file whose
/// only execute bit is another class's is found here and then fails to
/// start.
fn executable(ctx: &Context, p: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(ctx.resolve(p)) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

/// The VM's directory, absolute: the moved one, or `current_dir()` while
/// inherited. `None` when the process's directory cannot be read.
fn vm_directory(ctx: &Context) -> Option<PathBuf> {
    match ctx.moved() {
        Some(dir) => Some(dir.to_path_buf()),
        None => std::env::current_dir().ok(),
    }
}

/// Every executable named `name` on the VM's `PATH`, in `PATH` order, each
/// absolute (§S3's details):
///
/// - an absolute entry is used as given;
/// - a relative entry is joined to the VM's directory, and skipped when the
///   process's directory cannot be read while the VM has not moved;
/// - an empty entry is read as `.` and joined as a relative one is, so
///   `PATH=""` searches the VM's directory;
/// - an unset `PATH` searches nothing. No default path is applied.
fn search(ctx: &Context, name: &str) -> Vec<PathBuf> {
    let Some(path) = ctx.var_os(OsStr::new("PATH")) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for entry in std::env::split_paths(&path) {
        let entry = if entry.as_os_str().is_empty() {
            PathBuf::from(".")
        } else {
            entry
        };
        let dir = if entry.is_absolute() {
            entry
        } else {
            match vm_directory(ctx) {
                Some(here) => here.join(entry),
                None => continue,
            }
        };
        let candidate = dir.join(name);
        if executable(ctx, &candidate) {
            found.push(candidate);
        }
    }
    found
}

/// What `proc.run` and `proc.exec` were asked to run.
struct Invocation {
    /// The operand's elements, as given; `argv[0]` is the program.
    argv: Vec<String>,
    /// `proc.run`'s `stdin`, when the MAP gives one.
    stdin: Option<String>,
}

/// Read the operand: a LIST of STRINGs, or a MAP `{argv: LIST, stdin:
/// STRING}` (§S3). Every refusal of §S3 but the start itself is made here.
fn invocation(word: &str, v: &BundValue) -> Result<Invocation, Error> {
    let (list, stdin) = if let Some(map) = v.as_map() {
        if let Some(k) = map.keys().find(|k| *k != "argv" && *k != "stdin") {
            return Err(fail(
                word,
                format!("the MAP has the key {k}; it takes argv and stdin"),
            ));
        }
        let argv = map
            .get("argv")
            .ok_or_else(|| fail(word, "the MAP has no argv"))?;
        let list = argv.as_list().ok_or_else(|| {
            fail(
                word,
                format!("argv is {}, not a LIST", argv.type_name().to_uppercase()),
            )
        })?;
        let stdin = match map.get("stdin") {
            None => None,
            Some(s) => Some(s.as_str().ok_or_else(|| {
                fail(
                    word,
                    format!("stdin is {}, not a STRING", s.type_name().to_uppercase()),
                )
            })?),
        };
        (list.to_vec(), stdin)
    } else if let Some(list) = v.as_list() {
        (list.to_vec(), None)
    } else {
        return Err(fail(
            word,
            format!(
                "the operand is {}, not a LIST or a MAP",
                v.type_name().to_uppercase()
            ),
        ));
    };
    if list.is_empty() {
        return Err(fail(word, "argv is empty"));
    }
    let mut argv = Vec::with_capacity(list.len());
    for (n, e) in list.iter().enumerate() {
        let s = e.as_str().ok_or_else(|| {
            fail(
                word,
                format!(
                    "argv element {} is {}, not a STRING",
                    n + 1,
                    e.type_name().to_uppercase()
                ),
            )
        })?;
        argv.push(s);
    }
    if argv.first().is_some_and(String::is_empty) {
        return Err(fail(word, "the program name is empty"));
    }
    Ok(Invocation { argv, stdin })
}

/// The command for `argv`, its program found, in the VM's directory and
/// environment. The program as given is the child's `argv[0]`.
fn command(word: &str, ctx: &Context, argv: &[String]) -> Result<Command, Error> {
    let (given, rest) = argv
        .split_first()
        .ok_or_else(|| fail(word, "argv is empty"))?;
    let program: Cow<'_, Path> = if given.contains('/') {
        ctx.resolve(Path::new(given))
    } else {
        match search(ctx, given).into_iter().next() {
            Some(found) => Cow::Owned(found),
            None => return Err(fail(word, format!("{given}: not found on PATH"))),
        }
    };
    let mut cmd = Command::new(program.as_ref());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.arg0(given);
    }
    cmd.args(rest);
    if let Some(dir) = ctx.moved() {
        cmd.current_dir(dir);
    }
    if let Some(env) = ctx.owned_env() {
        cmd.env_clear().envs(env);
    }
    Ok(cmd)
}

/// A status as §S3 answers it: the exit code, or 128 + N for a child killed
/// by signal N, with N itself.
fn status_of(status: ExitStatus) -> (i64, Option<i64>) {
    if let Some(code) = status.code() {
        return (i64::from(code), None);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        if let Some(n) = status.signal() {
            return (128 + i64::from(n), Some(i64::from(n)));
        }
    }
    // Neither a code nor a signal: not a state a finished Unix child is in.
    (-1, None)
}

/// `proc.run` — `argv proc.run` runs the program to completion and answers
/// `{status: INTEGER, stdout: STRING, stderr: STRING}`, with `signal:
/// INTEGER` too when a signal killed it (status 128 + N).
///
/// The operand is a LIST of STRINGs, or a MAP `{argv: LIST, stdin:
/// STRING}`; standard input is that STRING, or empty. It is written from a
/// second thread, so a program that fills its output before it has read
/// its input cannot deadlock the call. Output is kept exactly, decoded as
/// UTF-8 with invalid bytes replaced, and is not bounded (§S3).
///
/// **A non-zero status is a value, not an error.** Starting is the only
/// failure: `PROC.RUN returns: <program>: <io error>`, the program as
/// given, or `<name>: not found on PATH`. Measured on macOS and Linux.
fn proc_run(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "PROC.RUN";
    shallow(vm, W, 1)?;
    let v = operand(vm, W, 1)?;
    let inv = invocation(W, &v)?;
    let given = inv.argv.first().cloned().unwrap_or_default();
    let mut cmd = command(W, vm.context(), &inv.argv)?;
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| fail(W, format!("{given}: {e}")))?;
    let input = inv.stdin.unwrap_or_default().into_bytes();
    let writer = child.stdin.take().map(|mut pipe| {
        std::thread::spawn(move || {
            // A child that exits without reading closes the pipe; what it
            // did not read is not an error of the call's (§S3).
            let _ = pipe.write_all(&input);
        })
    });
    let out = child
        .wait_with_output()
        .map_err(|e| fail(W, format!("{given}: {e}")))?;
    if let Some(w) = writer {
        let _ = w.join();
    }
    let (status, signal) = status_of(out.status);
    let mut map = BTreeMap::new();
    map.insert("status".to_owned(), BundValue::int(status));
    map.insert(
        "stdout".to_owned(),
        BundValue::str(String::from_utf8_lossy(&out.stdout).into_owned()),
    );
    map.insert(
        "stderr".to_owned(),
        BundValue::str(String::from_utf8_lossy(&out.stderr).into_owned()),
    );
    if let Some(n) = signal {
        map.insert("signal".to_owned(), BundValue::int(n));
    }
    vm.push(BundValue::map(map));
    Ok(())
}

/// `proc.exec` — `argv proc.exec` runs the program with Bund2's standard
/// output and error, so `vi` and `less` can draw, and answers its status as
/// an INTEGER (128 + N for signal N).
///
/// The operand is as `proc.run`'s, but a MAP's `stdin` is refused: standard
/// input is inherited **only when it is a terminal**, and empty otherwise
/// (R22), so a program reading the rest of Bund2's piped input cannot take
/// it. Bund2's standard output is flushed before the child starts, so a
/// `print` made before the call comes first. Measured on macOS and Linux.
fn proc_exec(vm: &mut dyn Vm) -> Result<(), Error> {
    use std::io::IsTerminal;
    const W: &str = "PROC.EXEC";
    shallow(vm, W, 1)?;
    let v = operand(vm, W, 1)?;
    let inv = invocation(W, &v)?;
    if inv.stdin.is_some() {
        return Err(fail(
            W,
            "stdin is not taken: the child reads the terminal, or nothing",
        ));
    }
    let given = inv.argv.first().cloned().unwrap_or_default();
    let mut cmd = command(W, vm.context(), &inv.argv)?;
    let stdin = if std::io::stdin().is_terminal() {
        Stdio::inherit()
    } else {
        Stdio::null()
    };
    cmd.stdin(stdin)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());
    // The handle `out::stdout` locks; a failure to flush is the stream's,
    // and is reported as `print`'s would be.
    std::io::stdout()
        .flush()
        .map_err(|e| fail(W, format!("flushing standard output: {e}")))?;
    let status = cmd.status().map_err(|e| fail(W, format!("{given}: {e}")))?;
    vm.push(BundValue::int(status_of(status).0));
    Ok(())
}

/// `proc.which` — `"name" proc.which` answers a LIST of the absolute paths
/// of the executables of that name on the VM's `PATH`, in `PATH` order;
/// `[ ]` when there are none, so absence is never an error.
///
/// A name containing `/` is resolved by §S2's rule and answers `[ name ]`,
/// the operand as given (R23), when it is executable, else `[ ]`. `""`
/// answers `[ ]`. Measured on macOS and Linux.
fn proc_which(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "PROC.WHICH";
    shallow(vm, W, 1)?;
    let name = string(vm, W, 1, "name")?;
    let ctx = vm.context();
    let found: Vec<BundValue> = if name.is_empty() {
        Vec::new()
    } else if name.contains('/') {
        if executable(ctx, Path::new(&name)) {
            vec![BundValue::str(name)]
        } else {
            Vec::new()
        }
    } else {
        search(ctx, &name)
            .into_iter()
            .map(|p| BundValue::str(p.to_string_lossy().into_owned()))
            .collect()
    };
    vm.push(BundValue::list(found));
    Ok(())
}

/// `proc.pid` — the process's id. Every VM in the process answers the same.
/// Measured on macOS and Linux.
fn proc_pid(vm: &mut dyn Vm) -> Result<(), Error> {
    vm.push(BundValue::int(i64::from(std::process::id())));
    Ok(())
}

/// The words, with their effects (§S3's table), as `register` binds them.
pub(crate) const WORDS: &[(&str, u8, u8)] = &[
    ("proc.run", 1, 1),
    ("proc.exec", 1, 1),
    ("proc.which", 1, 1),
    ("proc.pid", 0, 1),
];

fn function(name: &str) -> Option<bund2_api::NativeFn> {
    Some(match name {
        "proc.run" => proc_run,
        "proc.exec" => proc_exec,
        "proc.which" => proc_which,
        "proc.pid" => proc_pid,
        _ => return None,
    })
}

/// `--noio`'s text under both flags (R7); `--noexec`'s under it alone. The
/// whole namespace is gated, `proc.which` and `proc.pid` too, so that one
/// namespace has one gate (§S4).
pub fn register(r: &mut Registry, opts: &HostOptions) {
    for &(name, consumes, produces) in WORDS {
        let e = StackEffect::fixed(consumes, produces);
        let f: bund2_api::NativeFn = if opts.noio {
            |_vm| Err(Error("bund PROC functions disabled with --noio".into()))
        } else if opts.noexec {
            |_vm| Err(Error("bund PROC functions disabled with --noexec".into()))
        } else if let Some(f) = function(name) {
            f
        } else {
            continue;
        };
        r.register_native(name, f, e, WordKind::Sync);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bund2_interp::Interp;

    fn interp(opts: HostOptions) -> Interp {
        let mut i = Interp::new();
        crate::register_all_with(&mut i.registry, &opts);
        i
    }

    fn plain() -> Interp {
        interp(HostOptions::default())
    }

    fn run(i: &mut Interp, src: &str) -> Result<(), String> {
        let stream = bund2_syntax::compile(src).map_err(|e| e.render(src))?;
        i.eval(&stream).map_err(|e| e.0)
    }

    fn argv(items: &[&str]) -> BundValue {
        BundValue::list(items.iter().map(|s| BundValue::str(*s)).collect())
    }

    /// Push `v` and run `word` over it.
    fn over(i: &mut Interp, v: BundValue, word: &str) -> Result<BundValue, String> {
        Vm::push(i, v);
        run(i, word)?;
        Vm::pull(i).ok_or_else(|| "nothing answered".to_owned())
    }

    /// `proc.run`'s MAP, as (status, stdout, stderr, signal).
    fn ran(v: &BundValue) -> (i64, String, String, Option<i64>) {
        let m = v.as_map().cloned().unwrap_or_default();
        let s = |k: &str| m.get(k).and_then(BundValue::as_str).unwrap_or_default();
        let n = |k: &str| m.get(k).and_then(BundValue::as_int);
        (
            n("status").unwrap_or(-999),
            s("stdout"),
            s("stderr"),
            n("signal"),
        )
    }

    fn strs(v: &BundValue) -> Vec<String> {
        v.as_list()
            .unwrap_or_default()
            .iter()
            .map(|x| x.as_str().unwrap_or_default())
            .collect()
    }

    /// A scratch directory and its canonical path, which `fs.cd` stores.
    fn scratch(name: &str) -> (PathBuf, String) {
        let d = std::env::temp_dir().join(format!("bund2-proc-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let canon = std::fs::canonicalize(&d).unwrap();
        (d, canon.to_str().unwrap().to_string())
    }

    /// An executable `#!/bin/sh` script at `p`.
    fn script(p: &Path, body: &str) {
        use std::os::unix::fs::PermissionsExt;
        std::fs::write(p, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn cd(i: &mut Interp, dir: &str) {
        run(i, &format!("{dir:?} fs.cd")).unwrap();
    }

    fn set_path(i: &mut Interp, path: &str) {
        run(i, &format!("\"PATH\" {path:?} env.set")).unwrap();
    }

    /// Criterion 2: each word's declared effect is §S3's table's, and one
    /// value short it says the shallow-stack text and leaves the stack.
    #[test]
    fn each_word_has_its_effect_and_refuses_a_shallow_stack() {
        let i = plain();
        for &(name, consumes, produces) in WORDS {
            let e = i.registry.effect_of(name).unwrap();
            assert_eq!(e, StackEffect::fixed(consumes, produces), "{name}");
            if consumes == 0 {
                continue;
            }
            let mut i = plain();
            let err = run(&mut i, name).unwrap_err();
            let want = format!("Stack is too shallow for inline {}", name.to_uppercase());
            assert!(err.ends_with(&want), "{name}: {err}");
            assert_eq!(Vm::depth(&i), 0, "{name}");
        }
    }

    /// Criteria 2, 11 and 12: under each flag alone every `proc.*` word is a
    /// stub with its text on an empty stack, as `system.shell` is under
    /// `--noexec`; under both the `--noio` text is reported (R7).
    #[test]
    fn under_each_flag_the_words_are_stubs_with_its_text() {
        let noio = HostOptions {
            noio: true,
            ..HostOptions::default()
        };
        let noexec = HostOptions {
            noexec: true,
            ..HostOptions::default()
        };
        let both = HostOptions {
            noio: true,
            noexec: true,
            ..HostOptions::default()
        };
        for (opts, flag) in [(noio, "--noio"), (noexec, "--noexec"), (both, "--noio")] {
            let mut i = interp(opts);
            for &(name, _, _) in WORDS {
                let err = run(&mut i, name).unwrap_err();
                assert!(
                    err.ends_with(&format!("bund PROC functions disabled with {flag}")),
                    "{name} under {flag}: {err}"
                );
            }
            for name in ["system.shell", "system.shell."] {
                let err = run(&mut i, name).unwrap_err();
                assert!(
                    err.ends_with(&format!("bund SYSTEM.SHELL functions disabled with {flag}")),
                    "{name} under {flag}: {err}"
                );
            }
            assert_eq!(Vm::depth(&i), 0);
        }
        // `--noexec` leaves files open and moves nothing else (§S4).
        let mut i = interp(noexec);
        run(&mut i, "fs.cwd \"HOME\" env.has").unwrap();
    }

    /// Criterion 6: status, standard output and error come back exactly,
    /// untrimmed, and a non-zero status is a value.
    #[test]
    fn run_answers_status_and_both_outputs_exactly() {
        let mut i = plain();
        let v = over(
            &mut i,
            argv(&["sh", "-c", "printf ' a\\n b\\n\\n'; printf err >&2; exit 3"]),
            "proc.run",
        )
        .unwrap();
        assert_eq!(ran(&v), (3, " a\n b\n\n".into(), "err".into(), None));
        let v = over(&mut i, argv(&["true"]), "proc.run").unwrap();
        assert_eq!(ran(&v), (0, String::new(), String::new(), None));
    }

    /// Criterion 6: a child killed by signal N answers 128 + N and `signal`.
    #[test]
    fn a_signal_gives_128_plus_n_and_a_signal_key() {
        let mut i = plain();
        let v = over(&mut i, argv(&["sh", "-c", "kill -TERM $$"]), "proc.run").unwrap();
        assert_eq!(ran(&v), (143, String::new(), String::new(), Some(15)));
    }

    /// Criterion 6: `stdin` is fed, and a 1 MiB round trip through `cat`
    /// does not deadlock, because the input is written from a second thread.
    #[test]
    fn stdin_is_fed_and_a_mebibyte_round_trip_does_not_deadlock() {
        let mut i = plain();
        let map = |text: String| {
            let mut m = BTreeMap::new();
            m.insert("argv".to_owned(), argv(&["cat"]));
            m.insert("stdin".to_owned(), BundValue::str(text));
            BundValue::map(m)
        };
        let v = over(&mut i, map("fed\n".into()), "proc.run").unwrap();
        assert_eq!(ran(&v).1, "fed\n");
        let big: String = "0123456789abcdef".repeat(65_536);
        let v = over(&mut i, map(big.clone()), "proc.run").unwrap();
        assert_eq!(ran(&v).1.len(), 1_048_576);
        assert_eq!(ran(&v).1, big);
        // Without `stdin` the child reads an empty input.
        let v = over(&mut i, argv(&["cat"]), "proc.run").unwrap();
        assert_eq!(ran(&v), (0, String::new(), String::new(), None));
    }

    /// Criterion 6: a program is found on a `PATH` set by `env.set`, and
    /// through a relative entry resolved in the VM's directory.
    #[test]
    fn a_program_is_found_on_the_vms_path() {
        let (d, _) = scratch("path");
        std::fs::create_dir_all(d.join("bin")).unwrap();
        script(&d.join("bin/bund2-tool"), "echo found");
        let mut i = plain();
        set_path(&mut i, d.join("bin").to_str().unwrap());
        let v = over(&mut i, argv(&["bund2-tool"]), "proc.run").unwrap();
        assert_eq!(ran(&v).1, "found\n");
        // A relative entry, after `fs.cd`.
        let mut i = plain();
        cd(&mut i, d.to_str().unwrap());
        set_path(&mut i, "/nowhere:bin");
        let v = over(&mut i, argv(&["bund2-tool"]), "proc.run").unwrap();
        assert_eq!(ran(&v).1, "found\n");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Criterion 6: after `fs.cd`, `[ "./x.sh" ]` runs the script there, and
    /// its `$0` is the resolved path, `<scratch>/./x.sh` (§S3; on Linux
    /// this answers Q73). The child's directory is the VM's.
    #[test]
    fn a_relative_program_runs_in_the_vms_directory() {
        let (d, canon) = scratch("rel");
        script(&d.join("x.sh"), "echo \"$0\"; pwd -P");
        let mut i = plain();
        cd(&mut i, d.to_str().unwrap());
        let v = over(&mut i, argv(&["./x.sh"]), "proc.run").unwrap();
        assert_eq!(ran(&v).1, format!("{canon}/./x.sh\n{canon}\n"));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Criterion 6: a binary's `argv[0]` is the operand as given (`arg0`).
    #[test]
    fn argv0_is_the_operand_as_given() {
        let mut i = plain();
        let v = over(&mut i, argv(&["sh", "-c", "echo $0"]), "proc.run").unwrap();
        assert_eq!(ran(&v).1, "sh\n");
    }

    /// The child receives the VM's environment once it is owned.
    #[test]
    fn the_child_receives_the_vms_environment() {
        let mut i = plain();
        run(&mut i, "\"BUND2_PROC_T\" \"seen\" env.set").unwrap();
        let v = over(
            &mut i,
            argv(&["sh", "-c", "printf %s \"$BUND2_PROC_T\""]),
            "proc.run",
        )
        .unwrap();
        assert_eq!(ran(&v).1, "seen");
    }

    /// Criterion 6: each refusal of §S3, and the MAP's own.
    #[test]
    fn run_refuses_as_section_s3_says() {
        let (d, _) = scratch("refuse");
        std::fs::write(d.join("plain"), "not a program").unwrap();
        let map = |pairs: &[(&str, BundValue)]| {
            BundValue::map(
                pairs
                    .iter()
                    .map(|(k, v)| ((*k).to_owned(), v.clone()))
                    .collect(),
            )
        };
        let cases: Vec<(BundValue, String)> = vec![
            (
                BundValue::int(5),
                "the operand is INTEGER, not a LIST or a MAP".into(),
            ),
            (argv(&[]), "argv is empty".into()),
            (argv(&["", "x"]), "the program name is empty".into()),
            (
                BundValue::list(vec![BundValue::str("echo"), BundValue::int(1)]),
                "argv element 2 is INTEGER, not a STRING".into(),
            ),
            (
                argv(&["bund2-no-such-program"]),
                "bund2-no-such-program: not found on PATH".into(),
            ),
            (
                argv(&["./bund2-no-such-program"]),
                "./bund2-no-such-program: No such file or directory (os error 2)".into(),
            ),
            (
                argv(&[&format!("{}/plain", d.display())]),
                format!("{}/plain: Permission denied (os error 13)", d.display()),
            ),
            (map(&[]), "the MAP has no argv".into()),
            (
                map(&[("argv", BundValue::str("echo"))]),
                "argv is STRING, not a LIST".into(),
            ),
            (
                map(&[("argv", argv(&["cat"])), ("stdin", BundValue::int(1))]),
                "stdin is INTEGER, not a STRING".into(),
            ),
            (
                map(&[("argv", argv(&["cat"])), ("stdn", BundValue::str(""))]),
                "the MAP has the key stdn; it takes argv and stdin".into(),
            ),
        ];
        for (v, want) in cases {
            let mut i = plain();
            let e = over(&mut i, v.clone(), "proc.run").unwrap_err();
            assert!(
                e.ends_with(&format!("PROC.RUN returns: {want}")),
                "{}: {e}",
                v.summary(80)
            );
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    /// §S3, A3: after `fs.cd` into a directory the program then removes,
    /// starting fails, naming the program as given.
    #[test]
    fn run_fails_to_start_in_a_removed_directory() {
        let (d, _) = scratch("gone");
        let mut i = plain();
        cd(&mut i, d.to_str().unwrap());
        std::fs::remove_dir_all(&d).unwrap();
        let e = over(&mut i, argv(&["/bin/sh", "-c", "true"]), "proc.run").unwrap_err();
        assert!(
            e.ends_with("PROC.RUN returns: /bin/sh: No such file or directory (os error 2)"),
            "{e}"
        );
    }

    /// Criterion 7, the unit half: `proc.exec` answers the status, and
    /// refuses a MAP's `stdin`.
    #[test]
    fn exec_answers_the_status() {
        let mut i = plain();
        let v = over(&mut i, argv(&["sh", "-c", "exit 7"]), "proc.exec").unwrap();
        assert_eq!(v.as_int(), Some(7));
        let mut m = BTreeMap::new();
        m.insert("argv".to_owned(), argv(&["true"]));
        m.insert("stdin".to_owned(), BundValue::str("x"));
        let e = over(&mut i, BundValue::map(m), "proc.exec").unwrap_err();
        assert!(
            e.ends_with(
                "PROC.EXEC returns: stdin is not taken: the child reads the terminal, or nothing"
            ),
            "{e}"
        );
        let e = over(&mut i, argv(&["bund2-no-such-program"]), "proc.exec").unwrap_err();
        assert!(
            e.ends_with("PROC.EXEC returns: bund2-no-such-program: not found on PATH"),
            "{e}"
        );
    }

    /// Criterion 8: `PATH` order, an absent name, a name with `/`, and each
    /// `PATH` case of §S3 run in a VM moved into a scratch directory; every
    /// answer absolute.
    #[test]
    fn which_reads_path_as_section_s3_says() {
        let (d, canon) = scratch("which");
        for sub in ["one", "two", "bin", "dirs/bund2-tool"] {
            std::fs::create_dir_all(d.join(sub)).unwrap();
        }
        script(&d.join("one/bund2-tool"), "true");
        script(&d.join("two/bund2-tool"), "true");
        script(&d.join("bin/bund2-tool"), "true");
        script(&d.join("bund2-tool"), "true");
        let which = |path: Option<&str>, name: &str| {
            let mut i = plain();
            cd(&mut i, d.to_str().unwrap());
            match path {
                Some(p) => set_path(&mut i, p),
                None => run(&mut i, "\"PATH\" env.unset").unwrap(),
            }
            strs(&over(&mut i, BundValue::str(name), "proc.which").unwrap())
        };
        let one = format!("{canon}/one/bund2-tool");
        let two = format!("{canon}/two/bund2-tool");
        let here = format!("{canon}/./bund2-tool");
        let path = format!("{canon}/one:{canon}/two");
        assert_eq!(which(Some(&path), "bund2-tool"), [one.clone(), two.clone()]);
        let path = format!("{canon}/two:{canon}/one");
        assert_eq!(which(Some(&path), "bund2-tool"), [two.clone(), one.clone()]);
        assert!(which(Some(&path), "bund2-absent").is_empty());
        assert!(which(Some(&path), "").is_empty());
        // An empty entry, a leading `:` and `PATH=""` are the VM's directory.
        // A trailing `::` would be two empty entries, so the middle is used.
        let path = format!("{canon}/one::{canon}/two");
        assert_eq!(
            which(Some(&path), "bund2-tool"),
            [one.clone(), here.clone(), two.clone()]
        );
        let path = format!(":{canon}/one");
        assert_eq!(
            which(Some(&path), "bund2-tool"),
            [here.clone(), one.clone()]
        );
        assert_eq!(which(Some(""), "bund2-tool"), std::slice::from_ref(&here));
        // A relative entry, after `fs.cd`.
        assert_eq!(
            which(Some("bin"), "bund2-tool"),
            [format!("{canon}/bin/bund2-tool")]
        );
        // A directory of the program's name is skipped.
        let path = format!("{canon}/dirs:{canon}/one");
        assert_eq!(which(Some(&path), "bund2-tool"), std::slice::from_ref(&one));
        // An unset `PATH` searches nothing, and a bare name is not found.
        assert!(which(None, "bund2-tool").is_empty());
        let mut i = plain();
        run(&mut i, "\"PATH\" env.unset").unwrap();
        let e = over(&mut i, argv(&["sh"]), "proc.run").unwrap_err();
        assert!(
            e.ends_with("PROC.RUN returns: sh: not found on PATH"),
            "{e}"
        );
        // A name with `/` answers itself, as given, when it is executable.
        assert_eq!(which(None, "./bund2-tool"), ["./bund2-tool"]);
        assert_eq!(which(None, "one/bund2-tool"), ["one/bund2-tool"]);
        assert!(which(None, "./bund2-absent").is_empty());
        assert!(which(None, "dirs/bund2-tool").is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Criterion 8: `proc.pid` is the process's id.
    #[test]
    fn pid_is_the_processs_id() {
        let mut i = plain();
        run(&mut i, "proc.pid").unwrap();
        assert_eq!(
            Vm::peek(&i).and_then(|v| v.as_int()),
            Some(i64::from(std::process::id()))
        );
    }
}
