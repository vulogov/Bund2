//! RFC-0025 §S8 and criterion 16: `bund_examples/bundsh/`, stage A, drives a
//! scripted session and prints `expected.txt`.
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
