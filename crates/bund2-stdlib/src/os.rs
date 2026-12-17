//! **`fs.cd` and `env.*`: the VM's directory and environment** — RFC-0025
//! §S2, D301 Q7 B.
//!
//! These words read and move the VM's [`bund2_api::os::Context`], never the
//! process's: Bund2 calls neither `set_current_dir` nor `set_var`, because
//! `vm.spawn` puts VMs on threads in one process. Every word that opens a
//! relative path resolves it against the context, and every child process
//! starts in it.
//!
//! **What `env.set` does not reach.** The environment reads that existed
//! before these words stay on the process (R27): `url`, `use` and `file`'s
//! proxy variables, `BUND_LOG_LEVEL`, `COLUMNS`, `BUND2_JIT_THRESHOLD`, the
//! history file's `XDG_CONFIG_HOME`, `HOME` and `APPDATA`, SMYSL's
//! `api_key_env` and `api_key_cmd`, the reporter's `NO_COLOR`,
//! `BUND2_NOCOLOR`, `TERM`, `CLICOLOR` and `CLICOLOR_FORCE`, the locale
//! (`system.locale` and a conditional's localised keys), `rustyline`'s `TERM`
//! for `input`, and `crossterm`'s `NO_COLOR`, `COLORTERM` and `TERM` for
//! `display`. So `"NO_COLOR" "1" env.set` leaves the program's own
//! diagnostics coloured, and `"LANG" … env.set` reaches a child and not
//! `system.locale`.
//!
//! Each word is Bund2's own (D72), has no `.` form (R1), reports a failure
//! as `<NAME> returns: <reason>` (R2), checks a shallow stack before it
//! pulls (§S1), and is a stub under `--noio` (Q6). Measured on macOS; CI
//! runs the same tests on Linux (Q9).

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::path::Path;

use bund2_api::{Error, Registry, StackEffect, Vm, WordKind};
use bund2_value::BundValue;

use crate::host::HostOptions;
use crate::pull::operand;

fn eff(consumes: u8, produces: u8) -> StackEffect {
    StackEffect::fixed(consumes, produces)
}

/// The shallow-stack check every new word makes before it pulls (§S1, F18).
pub(crate) fn shallow(vm: &dyn Vm, word: &str, need: usize) -> Result<(), Error> {
    if vm.depth() < need {
        return Err(Error(format!("Stack is too shallow for inline {word}")));
    }
    Ok(())
}

pub(crate) fn fail(word: &str, reason: impl std::fmt::Display) -> Error {
    Error(format!("{word} returns: {reason}"))
}

/// Operand `n`, which must be a STRING; `what` names it in the refusal.
pub(crate) fn string(vm: &mut dyn Vm, word: &str, n: usize, what: &str) -> Result<String, Error> {
    let v = operand(vm, word, n)?;
    v.as_str().ok_or_else(|| {
        fail(
            word,
            format!(
                "the {what} is {}, not a STRING",
                v.type_name().to_uppercase()
            ),
        )
    })
}

/// A variable's value as a STRING: `NAME is not set` or `NAME is not UTF-8`
/// otherwise (R5).
pub(crate) fn value_of(vm: &dyn Vm, word: &str, name: &str) -> Result<String, Error> {
    match vm.context().var_os(OsStr::new(name)) {
        None => Err(fail(word, format!("{name} is not set"))),
        Some(v) => v
            .into_string()
            .map_err(|_| fail(word, format!("{name} is not UTF-8"))),
    }
}

/// `fs.cd` — `"dir" fs.cd` moves the VM's directory (§S2, R4).
///
/// A relative path resolves against the VM's directory: the moved one, or
/// the process's while the VM has not moved. The target must be an existing
/// directory, and is stored canonical: physical, links resolved. `PWD`
/// becomes the new directory and `OLDPWD` the old one, in the VM's
/// environment, which this makes owned. The old one is the moved directory,
/// or `current_dir()` while not moved, never the process's `PWD`; if
/// `current_dir()` fails, because the program removed its own directory, the
/// move still happens and `OLDPWD` is unset.
///
/// A missing directory is `FS.CD returns: <path>: <io error>`, the path as
/// given. `""` is passed through unjoined, so it is refused with the
/// system's error rather than taken as a no-op. No `~` expansion.
fn fs_cd(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "FS.CD";
    shallow(vm, W, 1)?;
    let given = string(vm, W, 1, "path")?;
    let ctx = vm.context();
    let target = ctx.resolve(Path::new(&given));
    let canon = std::fs::canonicalize(&target).map_err(|e| fail(W, format!("{given}: {e}")))?;
    if !canon.is_dir() {
        return Err(fail(W, format!("{given}: not a directory")));
    }
    let old = match ctx.moved() {
        Some(dir) => Some(dir.to_path_buf()),
        None => std::env::current_dir().ok(),
    };
    let ctx = vm.context_mut();
    ctx.set_var("PWD".into(), canon.clone().into_os_string());
    match old {
        Some(old) => ctx.set_var("OLDPWD".into(), old.into_os_string()),
        None => ctx.remove_var(OsStr::new("OLDPWD")),
    }
    ctx.cwd = bund2_api::os::Cwd::Moved(canon);
    Ok(())
}

/// `env.get` — `"NAME" env.get` answers the value in the VM's environment.
/// An unset name is `ENV.GET returns: NAME is not set`, and a value that is
/// not UTF-8 `ENV.GET returns: NAME is not UTF-8` (R5).
fn env_get(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "ENV.GET";
    shallow(vm, W, 1)?;
    let name = string(vm, W, 1, "name")?;
    let value = value_of(vm, W, &name)?;
    vm.push(BundValue::str(value));
    Ok(())
}

/// `env.has` — `"NAME" env.has` answers whether the VM's environment holds
/// it, whatever its value's encoding.
fn env_has(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "ENV.HAS";
    shallow(vm, W, 1)?;
    let name = string(vm, W, 1, "name")?;
    let has = vm.context().var_os(OsStr::new(&name)).is_some();
    vm.push(BundValue::boolean(has));
    Ok(())
}

/// `env.set` — `"NAME" "value" env.set`: the name beneath, the value on top,
/// as `set` reads. The first `env.set` or `env.unset` copies the process's
/// environment into the VM once; only the copy changes.
///
/// Refuses a name that is empty or holds `=` or NUL, and a value that holds
/// NUL, none of which an environment can carry.
///
/// It reaches the new words and every child process, and **not** the reads
/// the module comment lists, which stay on the process's environment (R27):
/// `"NO_COLOR" "1" env.set` leaves Bund2's own diagnostics coloured.
fn env_set(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "ENV.SET";
    shallow(vm, W, 2)?;
    let value = string(vm, W, 1, "value")?;
    let name = string(vm, W, 2, "name")?;
    if name.is_empty() {
        return Err(fail(W, "the name is empty"));
    }
    if name.contains('=') {
        return Err(fail(W, format!("the name {name} contains =")));
    }
    if name.contains('\0') {
        return Err(fail(W, "the name contains NUL"));
    }
    if value.contains('\0') {
        return Err(fail(W, format!("the value of {name} contains NUL")));
    }
    vm.context_mut()
        .set_var(OsString::from(name), OsString::from(value));
    Ok(())
}

/// `env.unset` — `"NAME" env.unset` removes it from the VM's environment.
/// Unsetting an absent name is not an error.
fn env_unset(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "ENV.UNSET";
    shallow(vm, W, 1)?;
    let name = string(vm, W, 1, "name")?;
    vm.context_mut().remove_var(OsStr::new(&name));
    Ok(())
}

/// `env.all` — a MAP of every pair in the VM's environment that is UTF-8.
/// A pair that is not is left out of the MAP and stays in the environment,
/// so a child still receives it unchanged (R5). A MAP is ordered by bytes.
fn env_all(vm: &mut dyn Vm) -> Result<(), Error> {
    let mut map = BTreeMap::new();
    for (k, v) in vm.context().vars_os() {
        if let (Ok(k), Ok(v)) = (k.into_string(), v.into_string()) {
            map.insert(k, BundValue::str(v));
        }
    }
    vm.push(BundValue::map(map));
    Ok(())
}

/// `env.home` — `HOME` from the VM's environment, or
/// `ENV.HOME returns: HOME is not set`.
fn env_home(vm: &mut dyn Vm) -> Result<(), Error> {
    let home = value_of(vm, "ENV.HOME", "HOME")?;
    vm.push(BundValue::str(home));
    Ok(())
}

/// `env.user` — `USER`, else `LOGNAME`, from the VM's environment, or
/// `ENV.USER returns: neither USER nor LOGNAME is set`.
fn env_user(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "ENV.USER";
    let ctx = vm.context();
    let name = if ctx.var_os(OsStr::new("USER")).is_some() {
        "USER"
    } else if ctx.var_os(OsStr::new("LOGNAME")).is_some() {
        "LOGNAME"
    } else {
        return Err(fail(W, "neither USER nor LOGNAME is set"));
    };
    let user = value_of(vm, W, name)?;
    vm.push(BundValue::str(user));
    Ok(())
}

/// The words, with their effects (§S2's table), as `register` binds them.
pub(crate) const WORDS: &[(&str, &str, u8, u8)] = &[
    ("fs.cd", "FS", 1, 0),
    ("env.get", "ENV", 1, 1),
    ("env.has", "ENV", 1, 1),
    ("env.set", "ENV", 2, 0),
    ("env.unset", "ENV", 1, 0),
    ("env.all", "ENV", 0, 1),
    ("env.home", "ENV", 0, 1),
    ("env.user", "ENV", 0, 1),
];

fn function(name: &str) -> Option<bund2_api::NativeFn> {
    Some(match name {
        "fs.cd" => fs_cd,
        "env.get" => env_get,
        "env.has" => env_has,
        "env.set" => env_set,
        "env.unset" => env_unset,
        "env.all" => env_all,
        "env.home" => env_home,
        "env.user" => env_user,
        _ => return None,
    })
}

pub fn register(r: &mut Registry, opts: &HostOptions) {
    for &(name, group, consumes, produces) in WORDS {
        let e = eff(consumes, produces);
        if opts.noio {
            // §S4, R24: the stub's GROUP is its namespace in capitals, and it
            // answers at any depth, ignoring the stack.
            let f: bund2_api::NativeFn = match group {
                "FS" => |_vm| Err(Error("bund FS functions disabled with --noio".into())),
                _ => |_vm| Err(Error("bund ENV functions disabled with --noio".into())),
            };
            r.register_native(name, f, e, WordKind::Sync);
        } else if let Some(f) = function(name) {
            r.register_native(name, f, e, WordKind::Sync);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bund2_interp::Interp;
    use std::path::PathBuf;

    fn interp(opts: HostOptions) -> Interp {
        let mut i = Interp::new();
        crate::register_all_with(&mut i.registry, &opts);
        i
    }

    fn run(i: &mut Interp, src: &str) -> Result<(), String> {
        let stream = bund2_syntax::compile(src).map_err(|e| e.render(src))?;
        i.eval(&stream).map_err(|e| e.0)
    }

    fn top_str(i: &Interp) -> String {
        Vm::peek(i).and_then(|v| v.as_str()).unwrap_or_default()
    }

    fn top_bool(i: &Interp) -> Option<bool> {
        match Vm::peek(i) {
            Some(BundValue::Bool(b, _)) => Some(b),
            _ => None,
        }
    }

    /// A scratch directory, and its canonical path, which is what `fs.cd`
    /// stores: on macOS `/var/folders` is `/private/var/folders`.
    fn scratch(name: &str) -> (PathBuf, String) {
        let d = std::env::temp_dir().join(format!("bund2-os-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let canon = std::fs::canonicalize(&d).unwrap();
        (d, canon.to_str().unwrap().to_string())
    }

    /// The STRINGs of a LIST, so a comparison ignores a value's tags.
    fn strs(v: BundValue) -> Vec<String> {
        v.as_list()
            .unwrap_or_default()
            .iter()
            .map(|x| x.as_str().unwrap_or_default())
            .collect()
    }

    fn cd(i: &mut Interp, dir: &str) {
        run(i, &format!("{dir:?} fs.cd")).unwrap();
    }

    /// Criterion 2: each word's declared effect is §S2's table's, and one
    /// value short it says the existing words' shallow-stack text and leaves
    /// the stack as it was.
    #[test]
    fn each_word_has_its_effect_and_refuses_a_shallow_stack() {
        let i = interp(HostOptions::default());
        for &(name, _, consumes, produces) in WORDS {
            let e = i.registry.effect_of(name).unwrap();
            assert_eq!(e, StackEffect::fixed(consumes, produces), "{name}");
            if consumes == 0 {
                continue;
            }
            let mut i = interp(HostOptions::default());
            let pre: String = (1..consumes).map(|_| "\"x\" ").collect();
            let err = run(&mut i, &format!("{pre}{name}")).unwrap_err();
            let want = format!("Stack is too shallow for inline {}", name.to_uppercase());
            assert!(err.ends_with(&want), "{name}: {err}");
            assert_eq!(Vm::depth(&i), usize::from(consumes - 1), "{name}");
        }
    }

    /// Criterion 12, this milestone's words: under `--noio` each is a stub
    /// with its namespace's text, at any depth.
    #[test]
    fn under_noio_each_word_is_a_stub_with_its_group() {
        let mut i = interp(HostOptions {
            noio: true,
            ..HostOptions::default()
        });
        for &(name, group, _, _) in WORDS {
            let err = run(&mut i, name).unwrap_err();
            assert!(
                err.ends_with(&format!("bund {group} functions disabled with --noio")),
                "{name}: {err}"
            );
        }
    }

    /// Criterion 3: a fresh VM's context copies nothing.
    #[test]
    fn a_fresh_vm_is_inherited() {
        let i = interp(HostOptions::default());
        assert_eq!(*Vm::context(&i), bund2_api::os::Context::inherited());
    }

    /// Criterion 9: `fs.cd` stores the canonical path and sets `PWD` and
    /// `OLDPWD`; `fs.cwd` answers it.
    #[test]
    fn fs_cd_stores_a_canonical_path_and_sets_pwd_and_oldpwd() {
        let (d, canon) = scratch("cd");
        std::fs::create_dir_all(d.join("sub")).unwrap();
        let mut i = interp(HostOptions::default());
        let start = std::env::current_dir().unwrap();
        cd(&mut i, d.to_str().unwrap());
        run(&mut i, "fs.cwd").unwrap();
        assert_eq!(top_str(&i), canon);
        run(&mut i, "\"PWD\" env.get").unwrap();
        assert_eq!(top_str(&i), canon);
        run(&mut i, "\"OLDPWD\" env.get").unwrap();
        assert_eq!(top_str(&i), start.to_str().unwrap());
        // A relative target resolves in the moved directory.
        cd(&mut i, "sub");
        run(&mut i, "fs.cwd").unwrap();
        assert_eq!(top_str(&i), format!("{canon}/sub"));
        run(&mut i, "\"OLDPWD\" env.get").unwrap();
        assert_eq!(top_str(&i), canon);
        // The process never moved.
        assert_eq!(std::env::current_dir().unwrap(), start);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Criterion 9: `fs.cd` refuses a missing directory, a file, `""` and a
    /// non-STRING, and the refusal names the operand as given.
    #[test]
    fn fs_cd_refuses_what_is_not_a_directory() {
        let (d, _) = scratch("cdno");
        std::fs::write(d.join("f"), "x").unwrap();
        let mut i = interp(HostOptions::default());
        cd(&mut i, d.to_str().unwrap());
        let e = run(&mut i, "\"nope\" fs.cd").unwrap_err();
        assert!(
            e.ends_with("FS.CD returns: nope: No such file or directory (os error 2)"),
            "{e}"
        );
        let e = run(&mut i, "\"f\" fs.cd").unwrap_err();
        assert!(e.ends_with("FS.CD returns: f: not a directory"), "{e}");
        let e = run(&mut i, "\"\" fs.cd").unwrap_err();
        assert!(
            e.ends_with("FS.CD returns: : No such file or directory (os error 2)"),
            "{e}"
        );
        let e = run(&mut i, "5 fs.cd").unwrap_err();
        assert!(
            e.ends_with("FS.CD returns: the path is INTEGER, not a STRING"),
            "{e}"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Criterion 9: `env.*`'s answers and every refusal of §S2's table.
    #[test]
    fn env_words_answer_and_refuse() {
        let mut i = interp(HostOptions::default());
        run(
            &mut i,
            "\"BUND2_OS_T\" \"v 1\" env.set \"BUND2_OS_T\" env.get",
        )
        .unwrap();
        assert_eq!(top_str(&i), "v 1");
        run(&mut i, "\"BUND2_OS_T\" env.has").unwrap();
        assert_eq!(top_bool(&i), Some(true));
        run(&mut i, "env.all").unwrap();
        let all = Vm::peek(&i).unwrap();
        assert_eq!(
            all.get("BUND2_OS_T").and_then(|v| v.as_str()).as_deref(),
            Some("v 1")
        );
        run(&mut i, "\"BUND2_OS_T\" env.unset \"BUND2_OS_T\" env.has").unwrap();
        assert_eq!(top_bool(&i), Some(false));
        // Unsetting an absent name is not an error.
        run(&mut i, "\"BUND2_OS_T\" env.unset").unwrap();
        // The process's environment is untouched.
        assert_eq!(std::env::var_os("BUND2_OS_T"), None);

        for (src, want) in [
            (
                "\"BUND2_OS_T\" env.get",
                "ENV.GET returns: BUND2_OS_T is not set",
            ),
            ("\"\" \"v\" env.set", "ENV.SET returns: the name is empty"),
            (
                "\"A=B\" \"v\" env.set",
                "ENV.SET returns: the name A=B contains =",
            ),
            (
                "\"A\" 5 env.set",
                "ENV.SET returns: the value is INTEGER, not a STRING",
            ),
            (
                "5 \"v\" env.set",
                "ENV.SET returns: the name is INTEGER, not a STRING",
            ),
            (
                "5 env.get",
                "ENV.GET returns: the name is INTEGER, not a STRING",
            ),
            (
                "\"HOME\" env.unset env.home",
                "ENV.HOME returns: HOME is not set",
            ),
            (
                "\"USER\" env.unset \"LOGNAME\" env.unset env.user",
                "ENV.USER returns: neither USER nor LOGNAME is set",
            ),
        ] {
            let mut i = interp(HostOptions::default());
            let e = run(&mut i, src).unwrap_err();
            assert!(e.ends_with(want), "{src}:\n  got {e}\n want ...{want}");
        }

        // A NUL cannot be typed in a Bund string, so it is pushed.
        for (name, value, want) in [
            ("A\0B", "v", "ENV.SET returns: the name contains NUL"),
            ("A", "v\0w", "ENV.SET returns: the value of A contains NUL"),
        ] {
            let mut i = interp(HostOptions::default());
            Vm::push(&mut i, BundValue::str(name));
            Vm::push(&mut i, BundValue::str(value));
            let e = run(&mut i, "env.set").unwrap_err();
            assert!(e.ends_with(want), "{e}");
        }

        // `env.user` falls back to `LOGNAME`; `env.home` reads the VM's `HOME`.
        let mut i = interp(HostOptions::default());
        run(
            &mut i,
            "\"USER\" env.unset \"LOGNAME\" \"lg\" env.set env.user",
        )
        .unwrap();
        assert_eq!(top_str(&i), "lg");
        run(&mut i, "\"USER\" \"us\" env.set env.user").unwrap();
        assert_eq!(top_str(&i), "us");
        run(&mut i, "\"HOME\" \"/h\" env.set env.home").unwrap();
        assert_eq!(top_str(&i), "/h");
    }

    /// Criterion 9, R5: `env.all` leaves out a pair that is not UTF-8, which
    /// a child still receives.
    #[test]
    fn env_all_omits_a_non_utf8_pair_a_child_still_receives() {
        use std::os::unix::ffi::OsStringExt;
        let mut i = interp(HostOptions::default());
        Vm::context_mut(&mut i).set_var(
            OsString::from("BUND2_OS_RAW"),
            OsString::from_vec(vec![b'a', 0xff, b'b']),
        );
        run(&mut i, "env.all").unwrap();
        let all = Vm::pull(&mut i).unwrap();
        assert!(all.get("BUND2_OS_RAW").is_none());
        let e = run(&mut i, "\"BUND2_OS_RAW\" env.get").unwrap_err();
        assert!(
            e.ends_with("ENV.GET returns: BUND2_OS_RAW is not UTF-8"),
            "{e}"
        );
        run(&mut i, "\"BUND2_OS_RAW\" env.has").unwrap();
        assert_eq!(top_bool(&i), Some(true));
        run(
            &mut i,
            "\"printf %s $BUND2_OS_RAW | od -An -tx1\" system.shell",
        )
        .unwrap();
        let bytes: String = top_str(&i).split_whitespace().collect();
        assert_eq!(bytes, "61ff62");
    }

    /// Criterion 5: after `fs.cd` and `env.set`, `system.shell`'s child runs
    /// in the VM's directory with the VM's environment.
    #[test]
    fn system_shell_runs_in_the_vms_directory_and_environment() {
        let (d, canon) = scratch("sh");
        let mut i = interp(HostOptions::default());
        cd(&mut i, d.to_str().unwrap());
        run(
            &mut i,
            "\"BUND2_OS_SH\" \"here\" env.set \"pwd -P; echo $BUND2_OS_SH\" system.shell",
        )
        .unwrap();
        assert_eq!(top_str(&i), format!("{canon}\nhere"));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Criterion 5: after `fs.cd` into a directory since removed, the child
    /// cannot start and the word reports duct's error, recorded here per
    /// system.
    #[test]
    fn system_shell_fails_after_fs_cd_into_a_removed_directory() {
        let (d, _) = scratch("shgone");
        let mut i = interp(HostOptions::default());
        cd(&mut i, d.to_str().unwrap());
        std::fs::remove_dir_all(&d).unwrap();
        let e = run(&mut i, "\"echo hi\" system.shell").unwrap_err();
        assert!(
            e.ends_with("SYSTEM.SHELL returns: No such file or directory (os error 2)"),
            "{e}"
        );
        // And `fs.cwd` reports the system's error, in the reference's text.
        let e = run(&mut i, "fs.cwd").unwrap_err();
        assert!(
            e.ends_with("FS.CWD returned: No such file or directory (os error 2)"),
            "{e}"
        );
    }

    /// Criterion 4: each path word, after `fs.cd`, resolves there, and what
    /// it composes echoes the operand as given.
    #[test]
    fn the_path_words_resolve_in_the_vms_directory() {
        let (d, canon) = scratch("paths");
        std::fs::create_dir_all(d.join("sub")).unwrap();
        std::fs::create_dir_all(d.join("d")).unwrap();
        std::fs::write(d.join("sub/a.txt"), "one\ntwo").unwrap();
        std::fs::write(d.join("a.txt"), "x").unwrap();
        std::fs::write(d.join("t.csv"), "n,v\na,1\n").unwrap();
        let mut i = interp(HostOptions::default());
        cd(&mut i, d.to_str().unwrap());

        // `fs.ls` and its forms, re-rooted at the operand (D309).
        run(&mut i, "\"sub\" fs.ls").unwrap();
        assert_eq!(strs(Vm::pull(&mut i).unwrap()), ["sub/a.txt"] as [&str; 1]);
        run(&mut i, "\"./sub\" fs.ls").unwrap();
        assert_eq!(
            strs(Vm::pull(&mut i).unwrap()),
            ["./sub/a.txt"] as [&str; 1]
        );
        run(&mut i, "\"sub\" fs.ls.files").unwrap();
        assert_eq!(strs(Vm::pull(&mut i).unwrap()), ["sub/a.txt"] as [&str; 1]);
        run(&mut i, "\".\" fs.ls.dir").unwrap();
        let dirs = Vm::pull(&mut i).unwrap();
        let dirs = strs(dirs);
        assert!(dirs.iter().any(|d| d == "./sub"), "{dirs:?}");
        // `""` is passed through, as today: an empty list.
        run(&mut i, "\"\" fs.ls").unwrap();
        assert_eq!(strs(Vm::pull(&mut i).unwrap()), [] as [&str; 0]);

        // `fs.is_file`, `io.textfile`, `filename` and its workbench form.
        run(&mut i, "\"a.txt\" fs.is_file").unwrap();
        assert_eq!(top_bool(&i), Some(true));
        run(&mut i, "\"sub/a.txt\" io.textfile").unwrap();
        assert_eq!(strs(Vm::pull(&mut i).unwrap()), ["one", "two"] as [&str; 2]);
        assert!(run(&mut i, "\"\" io.textfile").is_err());
        run(&mut i, "\"sub/../a.txt\" filename").unwrap();
        assert_eq!(top_str(&i), format!("{canon}/a.txt"));
        run(&mut i, "\"\" filename").unwrap();
        assert_eq!(top_str(&i), canon);

        // `file.write`, and `fs_extra`'s text naming the joined path (D307).
        run(&mut i, "\"data\" \"w.txt\" file.write").unwrap();
        assert_eq!(std::fs::read_to_string(d.join("w.txt")).unwrap(), "data");
        let e = run(&mut i, "\"data\" \"sub\" file.write").unwrap_err();
        assert!(
            e.ends_with(&format!("Path \"{canon}/sub\" is not a file!")),
            "{e}"
        );

        // `fs.cp`, `fs.mv`, `fs.rm`.
        run(&mut i, "\"d\" \"a.txt\" fs.cp").unwrap();
        assert!(d.join("d/a.txt").is_file());
        let e = run(&mut i, "\"d\" \"a.txt\" fs.cp").unwrap_err();
        assert!(
            e.ends_with(&format!("Path \"{canon}/d/a.txt\" exists")),
            "{e}"
        );
        let e = run(&mut i, "\"d\" \"a.txt\" fs.mv").unwrap_err();
        assert!(e.contains(&format!("{canon}/d/a.txt")), "{e}");
        run(&mut i, "\"d/a.txt\" fs.rm").unwrap();
        assert!(!d.join("d/a.txt").exists());
        run(&mut i, "\"d\" \"w.txt\" fs.mv").unwrap();
        assert!(d.join("d/w.txt").is_file() && !d.join("w.txt").exists());

        // `csv`: checked and opened in the VM's directory, stored as given.
        run(&mut i, "\"t.csv\" csv").unwrap();
        let c = Vm::peek(&i).unwrap();
        assert_eq!(
            c.get("name").and_then(|v| v.as_str()).as_deref(),
            Some("t.csv")
        );
        run(&mut i, ":lambda { 1 drop } set !").unwrap();
        let e = run(&mut i, "\"nope.csv\" csv").unwrap_err();
        assert!(e.ends_with("CSV: csv file not found: nope.csv"), "{e}");

        // The world words land in the VM's directory.
        run(&mut i, "\"m\" 42 \"wld\" save.model").unwrap();
        assert!(d.join("wld.world").is_file());
        run(&mut i, "\"m\" \"wld\" load.model").unwrap();
        assert_eq!(Vm::peek(&i).and_then(|v| v.as_int()), Some(42));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Criterion 4, D308: `PRAGMA database_list`'s `file` names the path
    /// `graphitesql` was handed, the joined one after `fs.cd`, through both
    /// routes.
    #[test]
    fn sqlite_resolves_and_its_database_list_names_the_joined_path() {
        let (d, canon) = scratch("sqlite");
        let db = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/probes/data/scores.db");
        std::fs::copy(&db, d.join("s.db")).unwrap();
        let mut i = interp(HostOptions::default());
        cd(&mut i, d.to_str().unwrap());
        for sql in [
            "PRAGMA database_list",
            "select file from pragma_database_list",
        ] {
            run(
                &mut i,
                &format!("\"s.db\" sqlite :sql {sql:?} set :lambda {{ 1 drop }} set !"),
            )
            .unwrap();
            let row = Vm::pull(&mut i).unwrap();
            assert_eq!(
                row.get("file").and_then(|v| v.as_str()),
                Some(format!("{canon}/s.db")),
                "{sql}"
            );
        }
        let e = run(&mut i, "\"nope.db\" sqlite").unwrap_err();
        assert!(e.ends_with("SQLITE: sqlite file not found: nope.db"), "{e}");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Criterion 3: two VMs hold different directories at once, and neither
    /// moves the process.
    #[test]
    fn two_vms_hold_different_directories_at_once() {
        let (a, ca) = scratch("vm-a");
        let (b, cb) = scratch("vm-b");
        let mut x = interp(HostOptions::default());
        let mut y = interp(HostOptions::default());
        cd(&mut x, a.to_str().unwrap());
        cd(&mut y, b.to_str().unwrap());
        run(&mut x, "fs.cwd").unwrap();
        run(&mut y, "fs.cwd").unwrap();
        assert_eq!((top_str(&x), top_str(&y)), (ca, cb));
        let _ = std::fs::remove_dir_all(&a);
        let _ = std::fs::remove_dir_all(&b);
    }
}
