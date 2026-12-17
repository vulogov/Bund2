//! **RFC-0025 criterion 15 at process level: decoration on a pipe (M6).**
//!
//! libtest leaves a test's own standard streams on the terminal, so every
//! test whose subject is a stream's kind spawns the binary with its streams
//! piped (A15). Each program first unsets `CLICOLOR_FORCE`, `NO_COLOR` and
//! `BUND2_NOCOLOR` in the VM, so no variable of the runner's reaches
//! `os::colour` (R14).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Ran {
    out: String,
    err: String,
}

const PRE: &str =
    "\"CLICOLOR_FORCE\" env.unset \"NO_COLOR\" env.unset \"BUND2_NOCOLOR\" env.unset\n";
const FORCE: &str = "\"CLICOLOR_FORCE\" \"1\" env.set\n";

/// Run `src` with every stream a pipe, `env` added to the process's
/// environment and `unset` removed from it.
fn run(src: &str, env: &[(&str, &str)], unset: &[&str]) -> Ran {
    static N: AtomicUsize = AtomicUsize::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let file =
        std::env::temp_dir().join(format!("bund2-decoration-{}-{n}.bund", std::process::id()));
    std::fs::write(&file, src).unwrap();
    let mut c = Command::new(env!("CARGO_BIN_EXE_bund2"));
    c.env(
        "XDG_CONFIG_HOME",
        std::env::temp_dir().join(format!("bund2-test-config-{}", std::process::id())),
    );
    c.env("COLUMNS", "1000");
    for (k, v) in env {
        c.env(k, v);
    }
    for k in unset {
        c.env_remove(k);
    }
    let out = c
        .arg("script")
        .arg("--file")
        .arg(&file)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("bund2 runs");
    let _ = std::fs::remove_file(&file);
    Ran {
        out: String::from_utf8_lossy(&out.stdout).into_owned(),
        err: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

/// A LIST of one MAP, `{ k: "v", "long\nkey": 1 }`, built at run time; its
/// header spans two lines and `k` is blank on the second.
const TABLE: &str = "| dict \"long\nkey\" 1 set \"k\" \"v\" set fold console.table print\n";

const PLAIN_TABLE: &str = "╭───┬──────╮\n\
                           │ k ┆ long │\n\
                           │   ┆ key  │\n\
                           ╞═══╪══════╡\n\
                           │ v ┆ 1    │\n\
                           ╰───┴──────╯";

/// Written by hand: SGR 1 and 22 around each header cell's text on each
/// header line, and nowhere else.
const BOLD_TABLE: &str = "╭───┬──────╮\n\
                          │ \x1b[1mk\x1b[22m ┆ \x1b[1mlong\x1b[22m │\n\
                          │   ┆ \x1b[1mkey\x1b[22m  │\n\
                          ╞═══╪══════╡\n\
                          │ v ┆ 1    │\n\
                          ╰───┴──────╯";

/// Criterion 15: no escapes on a pipe; `CLICOLOR_FORCE=1` set by `env.set`
/// brings them; `NO_COLOR=1` set by `env.set` after it removes them.
#[test]
fn colour_on_a_pipe_follows_the_vms_environment() {
    let style = "\"hi\" \"bold red\" string.style print nl\n";
    let r = run(&format!("{PRE}{style}{TABLE}"), &[], &[]);
    assert_eq!(r.out, format!("hi\n{PLAIN_TABLE}"), "{}", r.err);

    let r = run(&format!("{PRE}{FORCE}{style}{TABLE}"), &[], &[]);
    assert_eq!(
        r.out,
        format!("\x1b[1m\x1b[31mhi\x1b[39m\x1b[22m\n{BOLD_TABLE}"),
        "{}",
        r.err
    );

    let r = run(
        &format!("{PRE}{FORCE}\"NO_COLOR\" \"1\" env.set\n{style}{TABLE}"),
        &[],
        &[],
    );
    assert_eq!(r.out, format!("hi\n{PLAIN_TABLE}"), "{}", r.err);
}

/// Criterion 15: a LIST of LISTs has no header and so no escapes, even when
/// colour is forced.
#[test]
fn a_list_of_lists_has_no_escapes() {
    let r = run(
        &format!("{PRE}{FORCE}| | 2 1 fold fold console.table print\n"),
        &[],
        &[],
    );
    assert_eq!(r.out, "╭───┬───╮\n│ 1 ┆ 2 │\n╰───┴───╯", "{}", r.err);
}

/// Criterion 15, D311 row 8: the process's `NO_COLOR` does not reach a
/// word that the VM's environment forces, so the bytes equal the run
/// without it.
#[test]
fn the_process_no_color_does_not_reach_the_vm() {
    let src = format!("{PRE}{FORCE}\"hi\" \"bold red\" string.style print\n");
    let with = run(&src, &[("NO_COLOR", "1")], &[]);
    let without = run(&src, &[], &["NO_COLOR"]);
    assert_eq!(with.out, without.out);
    assert_eq!(
        with.out, "\x1b[1m\x1b[31mhi\x1b[39m\x1b[22m",
        "{}",
        with.err
    );
}

/// Criterion 15: `term.size` refuses when standard output is a pipe, and
/// `term.is_tty` answers false there.
#[test]
fn term_words_on_a_pipe() {
    let r = run("term.is_tty print\n", &[], &[]);
    assert_eq!(r.out, "false", "{}", r.err);
    let r = run("term.size\n", &[], &[]);
    let all = format!("{}{}", r.out, r.err);
    assert!(
        all.contains("TERM.SIZE returns: standard output is not a terminal"),
        "{all}"
    );
}

/// Criterion 15: `eprintln`'s text reaches standard error and not standard
/// output; `eprint` writes no newline.
#[test]
fn eprintln_writes_to_standard_error() {
    let r = run(
        "\"to err\" eprintln \"x\" eprint \"to out\" print\n",
        &[],
        &[],
    );
    assert_eq!(r.out, "to out");
    assert_eq!(r.err, "to err\nx");
}

/// Criterion 15: `console.text.green`'s bytes on a pipe are unchanged by
/// M6: 24-bit colour, closed by SGR 0, whatever the colour rule says.
#[test]
fn console_text_is_unchanged_on_a_pipe() {
    let r = run(&format!("{PRE}\"green\" console.text.green\n"), &[], &[]);
    assert_eq!(r.out, "\x1b[38;2;0;255;0mgreen\x1b[0m\n", "{}", r.err);
}
