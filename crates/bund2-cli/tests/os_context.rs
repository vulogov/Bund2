//! **RFC-0025 at process level: the VM's directory and environment (M2),
//! `proc.*` and `--noexec` (M3), the filesystem words (M4).**
//!
//! Each test here needs the process's own directory, or a console, or a
//! `--profile` run, so it spawns the binary (RFC-0025 A9): no test moves or
//! removes the test runner's directory.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Ran {
    out: String,
    err: String,
    code: Option<i32>,
}

/// A fresh scratch directory and its canonical path, which is what `fs.cd`
/// stores (on macOS `/var/folders` is `/private/var/folders`).
fn scratch(stem: &str) -> (PathBuf, String) {
    static N: AtomicUsize = AtomicUsize::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("bund2-os-{stem}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let canon = std::fs::canonicalize(&dir).unwrap();
    (dir, canon.to_str().unwrap().to_string())
}

/// Run `src` with `bund2 <flags> script <script_flags> --file`, in `cwd`,
/// with `stdin` as its standard input (closed when `None`).
fn run_in(cwd: &Path, src: &str, flags: &[&str], stdin: Option<&str>) -> Ran {
    run_with(cwd, src, flags, &[], stdin)
}

fn run_with(
    cwd: &Path,
    src: &str,
    flags: &[&str],
    script_flags: &[&str],
    stdin: Option<&str>,
) -> Ran {
    let (dir, _) = scratch("prog");
    let file = dir.join("p.bund");
    std::fs::write(&file, src).unwrap();
    let mut c = Command::new(env!("CARGO_BIN_EXE_bund2"));
    c.env(
        "XDG_CONFIG_HOME",
        std::env::temp_dir().join(format!("bund2-test-config-{}", std::process::id())),
    );
    // Wide enough that a report's table never wraps a path a test looks for.
    c.env("COLUMNS", "1000");
    c.current_dir(cwd)
        .args(flags)
        .arg("script")
        .args(script_flags)
        .arg("--file")
        .arg(&file)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        });
    let mut ch = c.spawn().expect("bund2 runs");
    if let Some(text) = stdin {
        let mut pipe = ch.stdin.take().unwrap();
        let _ = pipe.write_all(text.as_bytes());
    }
    let out = ch.wait_with_output().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    Ran {
        out: String::from_utf8_lossy(&out.stdout).into_owned(),
        err: String::from_utf8_lossy(&out.stderr).into_owned(),
        code: out.status.code(),
    }
}

/// Criterion 4: with no `fs.cd`, `"sub" fs.ls` answers paths rooted at the
/// operand as given, in the process's directory, exactly as before.
#[test]
fn an_inherited_vm_lists_in_the_process_directory() {
    let (d, _) = scratch("ls");
    std::fs::create_dir_all(d.join("sub")).unwrap();
    std::fs::write(d.join("sub/a.txt"), "x").unwrap();
    let r = run_in(
        &d,
        "\"sub\" fs.ls len println 1 swap at println\n",
        &[],
        None,
    );
    assert_eq!(r.out, "1\nsub/a.txt\n", "{}", r.err);
    assert_eq!(r.code, Some(0));
    let _ = std::fs::remove_dir_all(&d);
}

/// Criterion 4, D308: with no `fs.cd`, `PRAGMA database_list` answers the
/// name as given, through both routes.
#[test]
fn an_inherited_vm_hands_sqlite_the_name_as_given() {
    let (d, _) = scratch("sqlite");
    let db = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/probes/data/scores.db");
    std::fs::copy(&db, d.join("s.db")).unwrap();
    let src = "\"s.db\" sqlite :sql \"PRAGMA database_list\" set :lambda { 1 drop } set ! :file get println\n\
               \"s.db\" sqlite :sql \"select file from pragma_database_list\" set :lambda { 1 drop } set ! :file get println\n";
    let r = run_in(&d, src, &[], None);
    assert_eq!(r.out, "s.db\ns.db\n", "{}", r.err);
    let _ = std::fs::remove_dir_all(&d);
}

/// Criterion 5: an inherited VM's `system.shell` still answers after the
/// program removed its own directory, as it does today.
#[test]
fn an_inherited_shell_runs_after_its_directory_is_removed() {
    let (d, _) = scratch("gone");
    let inner = d.join("inner");
    std::fs::create_dir_all(&inner).unwrap();
    let src = format!(
        "\"rmdir '{}'\" system.shell drop \"echo hi\" system.shell println\n",
        inner.display()
    );
    let r = run_in(&inner, &src, &[], None);
    assert_eq!(r.out, "hi\n", "{}", r.err);
    assert_eq!(r.code, Some(0));
    let _ = std::fs::remove_dir_all(&d);
}

/// Criterion 9: in a program that removed its own directory, `fs.cd` still
/// moves to an absolute target, and `OLDPWD` is unset.
#[test]
fn fs_cd_moves_after_the_process_directory_is_removed() {
    let (d, _) = scratch("cdgone");
    let inner = d.join("inner");
    let (target, canon) = scratch("cdtarget");
    std::fs::create_dir_all(&inner).unwrap();
    let src = format!(
        "\"rmdir '{}'\" system.shell drop \"{}\" fs.cd fs.cwd println \"OLDPWD\" env.has println \
         \"PWD\" env.get println\n",
        inner.display(),
        target.display()
    );
    let r = run_in(&inner, &src, &[], None);
    assert_eq!(r.out, format!("{canon}\nfalse\n{canon}\n"), "{}", r.err);
    let _ = std::fs::remove_dir_all(&d);
    let _ = std::fs::remove_dir_all(&target);
}

/// Criterion 4, D307: `debug.profile` after `fs.cd` writes its two files in
/// the VM's directory, and `place_text`'s errors name the joined path.
#[test]
fn debug_profile_writes_in_the_vms_directory() {
    let (d, canon) = scratch("profile");
    let (end, _) = scratch("profile-end");
    let end_base = end.join("endrun");
    let profile = ["--profile", end_base.to_str().unwrap()];
    let src = format!(
        ":w {{ 1 drop }} register \"{}\" fs.cd w \"mid\" debug.profile w 5 println\n",
        d.display()
    );
    let r = run_with(&end, &src, &[], &profile, None);
    assert_eq!(r.out, "5\n", "{}", r.err);
    assert!(d.join("mid.profile.md").is_file(), "{}", r.err);
    assert!(d.join("mid.profile.dot").is_file());
    assert!(!end.join("mid.profile.md").exists());

    // A directory at the destination: the rename onto it fails.
    std::fs::create_dir_all(d.join("busy.profile.md")).unwrap();
    std::fs::create_dir_all(d.join("busy.profile.dot")).unwrap();
    let src = format!("\"{}\" fs.cd \"busy\" debug.profile\n", d.display());
    let r = run_with(&end, &src, &[], &profile, None);
    // The fatal report judges standard output, so the text may be on either.
    let both = format!("{}{}", r.out, r.err);
    assert!(
        both.contains(&format!("moving the file to {canon}/busy.profile.")),
        "{both}"
    );

    // An unwritable directory: staging the file fails.
    let locked = d.join("locked");
    std::fs::create_dir_all(&locked).unwrap();
    let mut mode = std::fs::metadata(&locked).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut mode, 0o555);
    std::fs::set_permissions(&locked, mode).unwrap();
    let src = format!("\"{}\" fs.cd \"snap\" debug.profile\n", locked.display());
    let r = run_with(&end, &src, &[], &profile, None);
    let both = format!("{}{}", r.out, r.err);
    let mut back = std::fs::metadata(&locked).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut back, 0o755);
    std::fs::set_permissions(&locked, back).unwrap();
    if std::fs::write(locked.join("probe"), "").is_ok() {
        eprintln!("skipped: running as a user who can write a 0555 directory");
    } else {
        assert!(
            both.contains(&format!("writing {canon}/locked/snap.profile.")),
            "{both}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
    let _ = std::fs::remove_dir_all(&end);
}

/// Criterion 9, R3: `debug.break.if`'s condition and a watch condition see
/// the directory `fs.cd` set, under each of the CLI's two consoles: the one a
/// word attaches (`OverInput`, no `--debugger`) and `--debugger`'s
/// (`Stdio`). A Bund string cannot hold a `"`, so the condition asks for a
/// marker file by a relative name, which exists only in the VM's directory.
#[test]
fn a_condition_sees_the_directory_fs_cd_set() {
    let (d, _) = scratch("cond");
    let (other, _) = scratch("cond-other");
    std::fs::write(d.join("marker"), "").unwrap();
    std::fs::write(other.join("elsewhere"), "").unwrap();
    let cd = format!("\"{}\" fs.cd\n", d.display());

    // `OverInput`: a word arms the breakpoint and the watch.
    let src = format!(
        "{cd}:w {{ 1 drop }} register\n\"w\" \"{{ :marker fs.is_file }}\" debug.break.if\nw\n\
         \"@other\" \"{{ :marker fs.is_file }}\" debug.watch.if\n@other 3 @main\n\"end\" println\n"
    );
    let r = run_in(&other, &src, &[], Some("c\nc\n"));
    assert_eq!(r.err.matches("breakpoint: w").count(), 1, "{}", r.err);
    assert_eq!(r.err.matches("watchpoint: @other").count(), 1, "{}", r.err);
    assert!(r.out.ends_with("end\n"), "{}", r.out);

    // `Stdio`: the console arms them at the first stop, before the program
    // moves; each condition runs when it is met, after `fs.cd`.
    let src = format!("{cd}:w {{ 1 drop }} register\nw\n@other 3 @main\n\"end\" println\n");
    let script =
        "break w if { :marker fs.is_file }\nwatch @other if { :marker fs.is_file }\nc\nc\nc\n";
    let r = run_in(&other, &src, &["--debugger"], Some(script));
    assert_eq!(r.err.matches("breakpoint: w").count(), 1, "{}", r.err);
    assert_eq!(r.err.matches("watchpoint: @other").count(), 1, "{}", r.err);
    assert!(r.out.ends_with("end\n"), "{}", r.out);

    // A condition about the process's directory does not hold there.
    let src = format!(
        "{cd}:w {{ 1 drop }} register\n\"w\" \"{{ :elsewhere fs.is_file }}\" debug.break.if\nw\n\"end\" println\n"
    );
    let r = run_in(&other, &src, &[], Some("c\n"));
    assert_eq!(r.err.matches("breakpoint: w").count(), 0, "{}", r.err);
    assert_eq!(r.out, "end\n", "{}", r.err);
    let _ = std::fs::remove_dir_all(&d);
    let _ = std::fs::remove_dir_all(&other);
}

/// An executable `#!/bin/sh` script at `p`.
fn script(p: &Path, body: &str) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::write(p, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// Criterion 8: a relative `PATH` entry while the VM's directory is
/// inherited is joined to the process's directory, so the answer is
/// absolute (§S3).
#[test]
fn which_joins_a_relative_entry_to_the_process_directory() {
    let (d, canon) = scratch("which-rel");
    std::fs::create_dir_all(d.join("bin")).unwrap();
    script(&d.join("bin/bund2-tool"), "echo ran");
    let r = run_in(
        &d,
        "\"PATH\" \"bin\" env.set \"bund2-tool\" proc.which 1 swap at println \
         | \"bund2-tool\" fold proc.run \"stdout\" get print\n",
        &[],
        None,
    );
    assert_eq!(
        r.out,
        format!("{canon}/bin/bund2-tool\nran\n"),
        "stderr: {}",
        r.err
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// Criterion 7: with standard input a pipe, `proc.exec`'s child reads
/// nothing (R22), and its standard output and error are the process's,
/// after a `print` made before the call (the flush).
#[test]
fn exec_inherits_output_and_reads_nothing_from_a_pipe() {
    let (d, _) = scratch("exec");
    let r = run_in(
        &d,
        "\"before \" print \
         | 'cat; echo child; echo to-err >&2; exit 4' \"-c\" \"sh\" fold proc.exec println\n",
        &[],
        Some("secret\n"),
    );
    assert_eq!(r.out, "before child\n4\n", "stderr: {}", r.err);
    assert_eq!(r.err, "to-err\n");
    assert_eq!(r.code, Some(0));
    let _ = std::fs::remove_dir_all(&d);
}

/// Criteria 11 and 2: `bund2 script --noexec` stubs `proc.*` and
/// `system.shell`, leaves the file and environment words on, and under
/// `--noio` too reports `--noio`'s text (R7).
#[test]
fn script_noexec_stubs_the_process_words() {
    let (d, _) = scratch("noexec");
    for (src, want) in [
        ("proc.pid", "bund PROC functions disabled with --noexec"),
        (
            "| \"true\" fold proc.run",
            "bund PROC functions disabled with --noexec",
        ),
        (
            "\"true\" system.shell",
            "bund SYSTEM.SHELL functions disabled with --noexec",
        ),
    ] {
        let r = run_with(&d, &format!("{src}\n"), &[], &["--noexec"], None);
        let all = format!("{}{}", r.out, r.err);
        assert!(all.contains(want), "{src}: {all}");
        let r = run_with(&d, &format!("{src}\n"), &[], &["--noexec", "--noio"], None);
        let all = format!("{}{}", r.out, r.err);
        assert!(
            all.contains("disabled with --noio"),
            "{src} under both: {all}"
        );
    }
    let r = run_with(
        &d,
        "\"x\" \"a.txt\" file.write \"a.txt\" fs.is_file println \"HOME\" env.has println\n",
        &[],
        &["--noexec"],
        None,
    );
    assert_eq!(r.out, "true\ntrue\n", "stderr: {}", r.err);
    let _ = std::fs::remove_dir_all(&d);
}

/// Criterion 14's tree, with `d/up` a link to `..`.
fn glob_tree(root: &Path) {
    for f in [
        "a.txt",
        ".hidden.txt",
        "sub/a.txt",
        "sub/deep/b.txt",
        "a/b/x",
        "br[1]/in.txt",
        "br1/decoy.txt",
    ] {
        let p = root.join(f);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, f).unwrap();
    }
    std::fs::create_dir_all(root.join("d")).unwrap();
    std::os::unix::fs::symlink("..", root.join("d/up")).unwrap();
}

/// Criterion 14, the "before" half (A9): `fs.glob` run in the tree with no
/// `fs.cd` answers what it answers after `fs.cd` into the tree from
/// elsewhere.
#[test]
fn glob_answers_the_same_before_and_after_fs_cd() {
    let (tree, canon) = scratch("globtree");
    glob_tree(&tree);
    let (elsewhere, _) = scratch("globelse");
    let patterns = [
        "*.txt",
        ".*.txt",
        "./sub/*.txt",
        "sub*/a.txt",
        "sub/../*.txt",
        "br[[]1[]]/*.txt",
        "**/a.txt",
        "d/**",
        "d/up/*.txt",
        "sub/**",
        "a/**/**/x",
        "sub//",
        ".",
        "*/",
    ];
    let body: String = patterns
        .iter()
        .map(|p| format!("\"{p}\" fs.glob println\n"))
        .collect();
    let before = run_in(&tree, &body, &[], None);
    let after = run_in(&elsewhere, &format!("\"{canon}\" fs.cd\n{body}"), &[], None);
    assert_eq!(before.code, Some(0), "{}", before.err);
    assert_eq!(before.out.lines().count(), patterns.len(), "{}", before.out);
    assert_eq!(before.out, after.out, "{}", after.err);
    assert!(before.out.contains("br[1]/in.txt"), "{}", before.out);
    let _ = std::fs::remove_dir_all(&tree);
    let _ = std::fs::remove_dir_all(&elsewhere);
}

/// Criterion 14 (A9, Q74): in a process whose directory the program removed,
/// `"*"` answers `[ ]`, `"./"` and `"."` `[ . ]`, and `".."` `[ .. ]`, on
/// every platform; a refusal on Linux fails here and answers Q74.
#[test]
fn glob_in_a_directory_the_program_removed() {
    let (d, _) = scratch("globgone");
    let inner = d.join("inner");
    std::fs::create_dir_all(&inner).unwrap();
    let src = format!(
        "\"{}\" fs.rmdir\n\"*\" fs.glob len println\n\
         \"./\" fs.glob len println \"./\" fs.glob 1 swap at println\n\
         \".\" fs.glob len println \".\" fs.glob 1 swap at println\n\
         \"..\" fs.glob len println \"..\" fs.glob 1 swap at println\n",
        inner.display()
    );
    let r = run_in(&inner, &src, &[], None);
    assert_eq!(r.out, "0\n1\n.\n1\n.\n1\n..\n", "{}", r.err);
    assert_eq!(r.code, Some(0));
    let _ = std::fs::remove_dir_all(&d);
}
