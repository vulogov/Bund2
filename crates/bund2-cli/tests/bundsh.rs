//! RFC-0025 §S8 and criterion 16: `bund_examples/bundsh/`, stages A and B,
//! each drive a scripted session and print `expected.txt` and
//! `expected_b.txt`.
//!
//! The session runs in a scratch directory holding known files, so `ls` and
//! `!ls` answer the same names everywhere. Its lines read nothing from
//! standard input but their own: `system.shell`'s child inherits standard
//! input, so a command that read it would eat the script's later lines.
//!
//! `NO_COLOR=1` and `COLUMNS=80` are set for the run. `display` renders
//! through `termimad`, which writes its own escapes whatever `NO_COLOR` says
//! and takes its width from the controlling terminal when there is one, so
//! `expected.txt` holds those escapes and every line `display` draws is
//! short enough not to wrap at any width a terminal is likely to have.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The scripted session, one command per line.
const SESSION: &str = "help
1 2 +
:sq { dup * } register
7 sq
stack
foo
clear
ls
!echo hello from sh
!ls | string.upper
!false
stack
exit
";

fn scratch() -> PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!("bund2-bundsh-{}", std::process::id()));
    p
}

#[test]
fn bundsh_stage_a_prints_its_expected_session() {
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../bund_examples/bundsh");
    let dir = scratch();
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("the scratch directory");
    for name in ["notes.txt", "plan.md", "run.sh"] {
        std::fs::write(dir.join(name), "").expect("a scratch file");
    }

    let mut child = Command::new(env!("CARGO_BIN_EXE_bund2"))
        .arg("script")
        .arg("--file")
        .arg(example.join("bundsh.bund"))
        .current_dir(&dir)
        .env("NO_COLOR", "1")
        .env("COLUMNS", "80")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("bund2 starts");
    child
        .stdin
        .take()
        .expect("a piped stdin")
        .write_all(SESSION.as_bytes())
        .expect("the session is written");
    let out = child.wait_with_output().expect("bund2 runs");
    let _ = std::fs::remove_dir_all(&dir);

    let expected = std::fs::read_to_string(example.join("expected.txt")).expect("expected.txt");
    assert!(
        out.status.success(),
        "the session failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout), expected);
    assert!(
        out.stderr.is_empty(),
        "the session wrote to stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// Stage B's session: every command, and a failure of each kind. Its lines
/// read nothing from standard input, and none is `!!` (§S8).
const SESSION_B: &str = "help
1 2 +
ls
ls -l docs
cd src
pwd
cd -
!echo hello from sh
!exit 3
status
!ls | string.upper
export GREETING=hi there
env GREETING
!echo \"$GREETING\"
unset GREETING
env GREETING
status
which sh
which no-such-thing
| 3 1 2 fold
pipe sort | { 10 * } map
cal 2026 12
cd /no/such
stack
";

/// What stage B writes to standard error for `SESSION_B`.
const STDERR_B: &str = "error: ENV.GET returns: GREETING is not set
no-such-thing: not found
error: FS.CD returns: /no/such: No such file or directory (os error 2)
";

/// Runs stage B on `session` in a fresh scratch directory: `notes.txt`,
/// `plan.md`, `run.sh`, an empty `src/` and a `docs/` holding two files of
/// known size and mode. Answers the exit code, standard output with the
/// scratch directory's real path written `<dir>`, and standard error.
fn run_b(tag: &str, session: &str) -> (Option<i32>, String, String) {
    use std::os::unix::fs::PermissionsExt;
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../bund_examples/bundsh");
    let mut dir = scratch();
    dir.set_extension(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("the scratch directory");
    std::fs::create_dir_all(dir.join("docs")).expect("docs");
    for name in ["notes.txt", "plan.md", "run.sh"] {
        std::fs::write(dir.join(name), "").expect("a scratch file");
    }
    for (name, body, mode) in [
        ("guide.md", "# guide\n", 0o644),
        ("tool.sh", "true\n", 0o755),
    ] {
        let p = dir.join("docs").join(name);
        std::fs::write(&p, body).expect("a docs file");
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(mode)).expect("its mode");
    }
    let real = std::fs::canonicalize(&dir).expect("the scratch directory's real path");

    let mut child = Command::new(env!("CARGO_BIN_EXE_bund2"))
        .arg("script")
        .arg("--file")
        .arg(example.join("bundsh_b.bund"))
        .current_dir(&dir)
        .env("NO_COLOR", "1")
        .env("COLUMNS", "80")
        .env("PATH", "/bin")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("bund2 starts");
    child
        .stdin
        .take()
        .expect("a piped stdin")
        .write_all(session.as_bytes())
        .expect("the session is written");
    let out = child.wait_with_output().expect("bund2 runs");
    let _ = std::fs::remove_dir_all(&dir);
    let stdout = String::from_utf8_lossy(&out.stdout).replace(&*real.to_string_lossy(), "<dir>");
    (
        out.status.code(),
        stdout,
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn bundsh_stage_b_prints_its_expected_session() {
    let (code, stdout, stderr) = run_b("b", SESSION_B);
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../bund_examples/bundsh");
    let expected = std::fs::read_to_string(example.join("expected_b.txt")).expect("expected_b.txt");
    assert_eq!(code, Some(0), "the session failed: {stderr}");
    assert_eq!(stdout, expected);
    assert_eq!(stderr, STDERR_B);
}

/// `!!` runs through `proc.exec` and keeps the child's status; `exit n`
/// leaves with `n`. The child reads nothing: off a terminal `proc.exec`
/// gives it no standard input (R22), so the session's later lines stay
/// bundsh's.
#[test]
fn bundsh_stage_b_keeps_the_status_of_bang_bang_and_exits_with_n() {
    let (code, stdout, stderr) = run_b("bb", "!!exit 7\nstatus\n!!cat\nstatus\nexit 5\nstatus\n");
    assert_eq!(code, Some(5), "stderr: {stderr}");
    assert!(stdout.ends_with("7\n0\nbye\n"), "{stdout:?}");
    assert_eq!(stderr, "");
}
