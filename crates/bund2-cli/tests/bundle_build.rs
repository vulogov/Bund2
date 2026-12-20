//! `bund2 build --emit=bundle`, end to end — RFC-0006 §B1, §B3 and §B3a.
//!
//! **Through the binary, not the module.** `bundle`'s unit tests cover the
//! container; what these cover is the part no unit test can reach: that the
//! artefact a build produces **executes**, and that D78's floor survives the
//! environment.
//!
//! Q40's measurements are why the second of those matters here. On macOS an
//! in-place edit invalidates the signature covering those bytes, and the
//! artefact is **killed with SIGKILL** rather than merely failing validation,
//! so `bund2 build` re-signs it. If that step regresses, every test below
//! fails at once with no output — which is the signature of the bug rather
//! than of a program that printed nothing.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;
use std::process::Command;

fn scratch(name: &str) -> PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!("bund2-bundle-{}-{name}", std::process::id()));
    p
}

/// Build `src` into an artefact and return its path.
fn build(src: &str, name: &str, extra: &[&str]) -> PathBuf {
    let s = scratch(&format!("{name}.bund"));
    std::fs::write(&s, src).expect("writing the source");
    let out = scratch(name);
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_bund2"));
    cmd.arg("build")
        .arg("--file")
        .arg(&s)
        .arg("--output")
        .arg(&out);
    for e in extra {
        cmd.arg(e);
    }
    let r = cmd.output().expect("bund2 build runs");
    assert!(
        r.status.success(),
        "build failed: {}",
        String::from_utf8_lossy(&r.stderr)
    );
    out
}

fn run(exe: &PathBuf, args: &[&str], env: &[(&str, &str)]) -> (Option<i32>, String) {
    let mut cmd = Command::new(exe);
    cmd.args(args);
    for (k, v) in env {
        cmd.env(k, v);
    }
    let r = cmd.output().expect("the artefact runs");
    let mut s = String::from_utf8_lossy(&r.stdout).into_owned();
    s.push_str(&String::from_utf8_lossy(&r.stderr));
    (r.status.code(), s)
}

/// **An artefact runs the program it was built from.**
#[test]
fn a_bundle_runs_its_program() {
    let exe = build("\"carried\" println\n1 2 + println\n", "runs", &[]);
    let (code, out) = run(&exe, &[], &[]);
    assert_eq!(code, Some(0), "output was: {out}");
    assert!(out.contains("carried"), "the program ran: {out}");
    assert!(out.contains('3'), "and produced its answer: {out}");
    let _ = std::fs::remove_file(&exe);
}

/// **All of argv reaches the program** — §B3. The runner consumes nothing, so
/// a program whose first argument is one of the CLI's own subcommands still
/// sees it.
#[test]
fn every_argument_reaches_the_program_including_words() {
    let exe = build("args println\n", "argv", &[]);
    let (code, out) = run(&exe, &["words", "--stats"], &[]);
    assert_eq!(code, Some(0), "output was: {out}");
    assert!(
        out.contains("words") && out.contains("--stats"),
        "argv belongs to the program, not to the runner: {out}"
    );
    let _ = std::fs::remove_file(&exe);
}

/// **D78: the trailer is a floor and the environment may only tighten it.**
///
/// Four rows, and the third is the one that would otherwise be silent — an
/// artefact that reported itself built `--noeval` while evaluating everything.
#[test]
fn a_restriction_cannot_be_cleared_by_the_environment() {
    let prog = "\"1 2 +\" bund.eval println\n";
    let open = build(prog, "open", &[]);
    let shut = build(prog, "shut", &["--noeval"]);

    let (_, a) = run(&open, &[], &[]);
    assert!(a.contains('3'), "unrestricted, it evaluates: {a}");

    let (_, b) = run(&shut, &[], &[]);
    assert!(
        b.contains("disabled with --noeval"),
        "built --noeval, it refuses: {b}"
    );

    for clearing in [("BUND2_NOEVAL", "0"), ("BUND2_NOEVAL", "")] {
        let (_, c) = run(&shut, &[], &[clearing]);
        assert!(
            c.contains("disabled with --noeval"),
            "{}={} must not clear the floor: {c}",
            clearing.0,
            clearing.1
        );
    }

    let (_, d) = run(&open, &[], &[("BUND2_NOEVAL", "1")]);
    assert!(
        d.contains("disabled with --noeval"),
        "and run time may still add one: {d}"
    );

    let _ = std::fs::remove_file(&open);
    let _ = std::fs::remove_file(&shut);
}

/// **The floor holds for `--noio` too, and for every word `--noeval` names.**
///
/// The test above tries `bund.eval` alone. The reference's group is six words
/// (`register_noeval_stubs`), and the two it left out are the ones that read a
/// *file* and run it; `--noio`'s floor was not tried at all. D120 adds a
/// seventh, `debug.run`, and D121 an eighth, `debug.feed`.
///
/// **And `--noio`'s floor is tried with the four words that fetch and run**
/// (D132): the sixteenth review measured a bundle built `--noio` evaluating
/// a remote library, and this criterion had tried the floor with `fs.cwd`
/// alone.
#[test]
fn both_floors_hold_for_every_word_they_name() {
    let clearing = [
        ("BUND2_NOEVAL", "0"),
        ("BUND2_NOEVAL", ""),
        ("BUND2_NOIO", "0"),
        ("BUND2_NOIO", ""),
    ];
    for (i, word) in [
        "bund.eval",
        "bund.eval.",
        "bund.eval-file",
        "bund.eval-file.",
        "use",
        "use.",
        // An alias of `bund.eval`, and a ninth name the flag stubs. The floor
        // holds for it because an alias is resolved by name when it is
        // called, and so reaches the stub; this is what holds that.
        "!!",
        // D120: Bund2's own evaluating word, which the reference's six cannot
        // include. Standard input is closed here, so a word that ran its
        // string would not stop at a console either — it would simply run.
        "debug.run",
        // D121: the word that hands `debug.shell` a line nobody typed.
        "debug.feed",
    ]
    .iter()
    .enumerate()
    {
        let exe = build(
            &format!("\"x\" {word}\n"),
            &format!("floor-eval-{i}"),
            &["--noeval"],
        );
        for env in clearing {
            let (_, out) = run(&exe, &[], &[env]);
            assert!(
                out.contains("disabled with --noeval"),
                "`{word}` with {}={:?} must stay refused: {out}",
                env.0,
                env.1
            );
        }
        let _ = std::fs::remove_file(&exe);
    }

    for (i, word) in ["use", "use.", "bund.eval-file", "bund.eval-file."]
        .iter()
        .enumerate()
    {
        let exe = build(
            &format!("\"file:///x\" {word}\n"),
            &format!("floor-fetch-{i}"),
            &["--noio"],
        );
        for env in clearing {
            let (_, out) = run(&exe, &[], &[env]);
            assert!(
                out.contains("disabled with --noio"),
                "`{word}` with {}={:?} must stay refused: {out}",
                env.0,
                env.1
            );
        }
        let _ = std::fs::remove_file(&exe);
    }

    // The same for an alias under the other flag: `cwd` is `fs.cwd`.
    let alias = build("cwd println\n", "floor-io-alias", &["--noio"]);
    for env in clearing {
        let (_, out) = run(&alias, &[], &[env]);
        assert!(
            out.contains("disabled with --noio"),
            "`cwd` with {}={:?} must stay refused: {out}",
            env.0,
            env.1
        );
    }
    let _ = std::fs::remove_file(&alias);

    let shut = build("fs.cwd println\n", "floor-io", &["--noio"]);
    for env in clearing {
        let (_, out) = run(&shut, &[], &[env]);
        assert!(
            out.contains("disabled with --noio"),
            "{}={:?} must not clear `--noio`: {out}",
            env.0,
            env.1
        );
    }
    let open = build("fs.cwd println\n", "floor-io-open", &[]);
    let (_, plain) = run(&open, &[], &[]);
    assert!(
        !plain.contains("disabled"),
        "unrestricted, it answers: {plain}"
    );
    let (_, added) = run(&open, &[], &[("BUND2_NOIO", "1")]);
    assert!(
        added.contains("disabled with --noio"),
        "and run time may still add the restriction: {added}"
    );
    let _ = std::fs::remove_file(&shut);
    let _ = std::fs::remove_file(&open);
}

/// **`bund2 build` refuses what it does not understand, and writes nothing.**
///
/// It once read the flags it knew and skipped the rest, so
/// `--emit=native --features jit` exited 0 having written a default-feature
/// bundle, and a second `--file` was dropped without a word.
#[test]
fn a_build_refuses_arguments_it_does_not_understand() {
    let src = scratch("strict.bund");
    std::fs::write(&src, "1 println\n").expect("writing the source");
    let src = src.to_str().expect("a UTF-8 path");
    let cases: [(&[&str], &str); 6] = [
        (&["--emit=native"], "withdrawn"),
        (&["--emit", "native"], "withdrawn"),
        (&["--emit=object"], "unknown mode"),
        (&["--features", "jit"], "copy of this binary"),
        (&["--file", src], "given twice"),
        (&["--nosuch"], "unknown argument `--nosuch`"),
    ];
    for (i, (extra, needle)) in cases.iter().enumerate() {
        let out = scratch(&format!("strict-{i}"));
        let r = Command::new(env!("CARGO_BIN_EXE_bund2"))
            .args(["build", "--file", src, "--output"])
            .arg(&out)
            .args(*extra)
            .output()
            .expect("bund2 build runs");
        let err = String::from_utf8_lossy(&r.stderr);
        assert_eq!(
            r.status.code(),
            Some(2),
            "{extra:?} is a usage error: {err}"
        );
        assert!(
            err.contains(needle),
            "{extra:?}: looked for {needle:?} in {err}"
        );
        assert!(!out.exists(), "{extra:?}: and nothing is written");
    }

    // The one mode there is may be named, in either spelling.
    for (i, extra) in [vec!["--emit=bundle"], vec!["--emit", "bundle"]]
        .iter()
        .enumerate()
    {
        let exe = build("\"named\" println\n", &format!("emit-{i}"), extra);
        let (code, out) = run(&exe, &[], &[]);
        assert_eq!(code, Some(0), "output was: {out}");
        assert!(out.contains("named"), "{out}");
        let _ = std::fs::remove_file(&exe);
    }
}

/// **A source path longer than the container records is said to be.**
///
/// The artefact keeps the path's last 256 bytes, so its diagnostics name a
/// shortened path where a `script` run names the whole one. The build says so
/// rather than leaving it to be found in a report.
#[test]
fn a_source_path_too_long_to_record_is_reported_at_build() {
    let mut dir = scratch("long");
    dir.push("d".repeat(150));
    dir.push("e".repeat(150));
    std::fs::create_dir_all(&dir).expect("making the directories");
    let src = dir.join("prog.bund");
    std::fs::write(&src, "1 nosuch\n").expect("writing the source");
    let out = scratch("long-out");
    let r = Command::new(env!("CARGO_BIN_EXE_bund2"))
        .args(["build", "--file"])
        .arg(&src)
        .arg("--output")
        .arg(&out)
        .output()
        .expect("bund2 build runs");
    let err = String::from_utf8_lossy(&r.stderr);
    assert!(r.status.success(), "it still builds: {err}");
    assert!(
        err.contains("a bundle records the last 256"),
        "and says the path was shortened: {err}"
    );
    // Asked of `--inspect`, because a report wraps a long path across lines.
    let seen = Command::new(env!("CARGO_BIN_EXE_bund2"))
        .args(["build", "--inspect"])
        .arg(&out)
        .output()
        .expect("inspect runs");
    let seen = String::from_utf8_lossy(&seen.stdout);
    assert!(
        seen.lines().any(|l| l.ends_with("/prog.bund")),
        "the tail is what is kept, so the file is still named: {seen}"
    );
    let _ = std::fs::remove_file(&out);
    let _ = std::fs::remove_dir_all(scratch("long"));
}

/// **RFC-0025 criterion 11: `--noexec` is a floor as the others are.**
/// `bund2 build --noexec` records the bit, `--inspect` names it on the
/// restrictions line and `BUND2_NOEXEC` in the floor sentence; no value of
/// `BUND2_NOEXEC` removes it, and `BUND2_NOEXEC=1` adds it to an
/// unrestricted bundle; under `BUND2_NOIO` too, `--noio`'s text is
/// reported (R7).
#[test]
fn noexec_is_recorded_inspected_and_a_floor() {
    let prog = "proc.pid println\n";
    let shut = build(prog, "noexec-shut", &["--noexec"]);
    let seen = Command::new(env!("CARGO_BIN_EXE_bund2"))
        .args(["build", "--inspect"])
        .arg(&shut)
        .output()
        .expect("inspect runs");
    let seen = String::from_utf8_lossy(&seen.stdout);
    let line = seen
        .lines()
        .find(|l| l.contains("restrictions"))
        .unwrap_or_default();
    assert!(line.contains("--noexec"), "the bit is named: {seen}");
    assert!(!line.contains("unknown"), "and is known: {seen}");
    assert!(seen.contains("BUND2_NOEXEC"), "the floor names it: {seen}");
    let want = "bund PROC functions disabled with --noexec";
    for env in [("BUND2_NOEXEC", "0"), ("BUND2_NOEXEC", "")] {
        let (_, out) = run(&shut, &[], &[env]);
        assert!(
            out.contains(want),
            "{}={:?} must not clear it: {out}",
            env.0,
            env.1
        );
    }
    let open = build(prog, "noexec-open", &[]);
    let (_, plain) = run(&open, &[], &[]);
    assert!(
        !plain.contains("disabled"),
        "unrestricted, it answers: {plain}"
    );
    let (_, added) = run(&open, &[], &[("BUND2_NOEXEC", "1")]);
    assert!(added.contains(want), "run time may add it: {added}");
    // Under both, `--noio`'s text (R7).
    let (_, both) = run(&shut, &[], &[("BUND2_NOIO", "1")]);
    assert!(
        both.contains("bund PROC functions disabled with --noio"),
        "{both}"
    );
    let _ = std::fs::remove_file(&shut);
    let _ = std::fs::remove_file(&open);
}

/// **An unknown restriction bit is never reported as "none".** `--inspect`
/// is how a runner sees the floor (D78); for a bit this bund2 does not define
/// it printed `restrictions none`.
#[test]
fn an_unknown_restriction_is_not_inspected_as_none() {
    let marker = "\"unique-marker-for-locating\" println\n";
    let exe = build(marker, "unknown-flag", &["--noeval"]);
    let mut image = std::fs::read(&exe).expect("reading the artefact");
    let at = payload_at(&image, marker);
    image[at - FLAGS_BEFORE_PAYLOAD] = 2 | 8;
    std::fs::write(&exe, &image).expect("writing it back");
    let seen = Command::new(env!("CARGO_BIN_EXE_bund2"))
        .args(["build", "--inspect"])
        .arg(&exe)
        .output()
        .expect("inspect runs");
    let seen = String::from_utf8_lossy(&seen.stdout);
    let line = seen
        .lines()
        .find(|l| l.contains("restrictions"))
        .unwrap_or_default();
    assert!(
        line.contains("--noeval"),
        "the known one is still named: {seen}"
    );
    assert!(
        line.contains("unknown (flag bits 0x08"),
        "and the unknown one: {seen}"
    );
    let _ = std::fs::remove_file(&exe);
}

/// **A shortened source path begins on a character.** The cut was by byte;
/// here it falls inside a two-byte `é`, which came back as U+FFFD.
#[test]
fn a_shortened_source_path_is_cut_on_a_character() {
    let mut dir = scratch("long-utf8");
    dir.push("é".repeat(100));
    dir.push("é".repeat(100));
    std::fs::create_dir_all(&dir).expect("making the directories");
    // Both parities of the tail, so one of the two cuts is inside a character
    // whatever the scratch path's own length.
    for name in ["p.bund", "pp.bund"] {
        let src = dir.join(name);
        std::fs::write(&src, "1 println\n").expect("writing the source");
        let out = scratch("long-utf8-out");
        let r = Command::new(env!("CARGO_BIN_EXE_bund2"))
            .args(["build", "--file"])
            .arg(&src)
            .arg("--output")
            .arg(&out)
            .output()
            .expect("bund2 build runs");
        assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
        let seen = Command::new(env!("CARGO_BIN_EXE_bund2"))
            .args(["build", "--inspect"])
            .arg(&out)
            .output()
            .expect("inspect runs");
        let seen = String::from_utf8_lossy(&seen.stdout);
        assert!(
            !seen.contains('\u{FFFD}'),
            "{name}: no fragment of a character: {seen}"
        );
        assert!(seen.lines().any(|l| l.ends_with(name)), "{name}: {seen}");
        let _ = std::fs::remove_file(&out);
    }
    let _ = std::fs::remove_dir_all(scratch("long-utf8"));
}

/// **A program that does not parse is a build error** — §B3. It belongs to
/// whoever built the artefact, not to whoever ran it, and nothing is written.
#[test]
fn a_syntax_error_fails_the_build_and_writes_nothing() {
    let s = scratch("bad.bund");
    std::fs::write(&s, "{ 1 2 +\n").expect("writing the source");
    let out = scratch("bad");
    let _ = std::fs::remove_file(&out);
    let r = Command::new(env!("CARGO_BIN_EXE_bund2"))
        .args(["build", "--file"])
        .arg(&s)
        .arg("--output")
        .arg(&out)
        .output()
        .expect("bund2 build runs");
    assert!(!r.status.success(), "the build must fail");
    let err = String::from_utf8_lossy(&r.stderr);
    assert!(err.contains("nothing was written"), "and say so: {err}");
    assert!(!out.exists(), "no artefact is left behind");
}

/// **The artefact still validates where signing is enforced** — criterion 11,
/// and Q40's whole point.
#[cfg(target_os = "macos")]
#[test]
fn a_built_artefact_validates() {
    let exe = build("1 2 + println\n", "signed", &[]);
    let r = Command::new("/usr/bin/codesign")
        .arg("-v")
        .arg(&exe)
        .output()
        .expect("codesign runs");
    assert!(
        r.status.success(),
        "an in-place edit is SIGKILLed until re-signed, so the build re-signs: {}",
        String::from_utf8_lossy(&r.stderr)
    );
    let _ = std::fs::remove_file(&exe);
}

/// Re-sign after damaging, or macOS kills the artefact before the runtime gets
/// to report anything — Q40. The damage is the subject of the test; the
/// signature is not.
fn reseal(path: &PathBuf) {
    #[cfg(target_os = "macos")]
    {
        let r = Command::new("/usr/bin/codesign")
            .args(["-f", "-s", "-"])
            .arg(path)
            .output()
            .expect("codesign runs");
        assert!(r.status.success(), "re-signing the damaged artefact");
    }
    #[cfg(not(target_os = "macos"))]
    let _ = path;
}

/// How far the `state` byte sits before the payload, from the container's
/// layout: `at::PAYLOAD` minus `at::STATE` (36).
///
/// **These moved once already, and the guard below caught it.** Adding the
/// `features` and `pinned` fields took `at::PAYLOAD` from 332 to 652; the
/// assertion in `payload_at` failed immediately rather than letting the test
/// patch 320 bytes into the middle of the header. That is the whole reason it
/// is there — an integration test cannot import the container's own offsets,
/// so the next best thing is to fail loudly when its copy is stale.
const STATE_BEFORE_PAYLOAD: usize = 652 - 36;
/// The container version: `at::PAYLOAD` minus `at::FORMAT` (32).
const FORMAT_BEFORE_PAYLOAD: usize = 652 - 32;
const FLAGS_BEFORE_PAYLOAD: usize = 652 - 37;

/// And the length field: `at::PAYLOAD` minus `at::LEN` (40).
const LEN_BEFORE_PAYLOAD: usize = 652 - 40;

/// The region's sentinel, as the container unmasks it: the masked constant
/// in `bundle.rs` XOR its filler byte. A copy, as the offsets are copies.
const SENTINEL_MASKED: [u8; 32] = [
    0xE7, 0xC8, 0xC7, 0xC3, 0xC9, 0xF1, 0xD7, 0xC4, 0xC9, 0xD2, 0xF1, 0xD6, 0xC4, 0xC2, 0xC8, 0xC9,
    0xC7, 0xD7, 0xF1, 0xB4, 0xB1, 0xB0, 0xB6, 0xF4, 0x19, 0x2A, 0x3B, 0x4C, 0x5D, 0x6E, 0x7F, 0x80,
];
const FILLER: u8 = 0xA5;

/// Find the payload by the region's sentinel and a header that reads as
/// filled, so the test needs none of the builder's code. **By the sentinel
/// since D174**: the payload is deflated, so the program's text is no longer
/// in the image to search for. The marker is still checked, inflated, so the
/// test knows it found the program and not a constant in the code; the
/// guard on the `state` byte is what makes the offsets above safe.
fn payload_at(image: &[u8], marker: &str) -> usize {
    let sentinel: Vec<u8> = SENTINEL_MASKED.iter().map(|b| b ^ FILLER).collect();
    let header = |start: usize| {
        image.get(start + 36) == Some(&1)
            && image
                .get(start + 32..start + 36)
                .is_some_and(|f| u32::from_le_bytes([f[0], f[1], f[2], f[3]]) == 3)
    };
    let start = (0..image.len().saturating_sub(sentinel.len()))
        .find(|i| image[*i..*i + sentinel.len()] == sentinel[..] && header(*i))
        .expect("the filled region is in the artefact");
    let at = start + 652;
    assert_eq!(
        image[at - STATE_BEFORE_PAYLOAD],
        1,
        "the state byte must read FILLED at the offset this test assumes; \
         if the container's layout changed, these constants must follow"
    );
    let len = u32::from_le_bytes([
        image[at - LEN_BEFORE_PAYLOAD],
        image[at - LEN_BEFORE_PAYLOAD + 1],
        image[at - LEN_BEFORE_PAYLOAD + 2],
        image[at - LEN_BEFORE_PAYLOAD + 3],
    ]) as usize;
    let text = miniz_oxide::inflate::decompress_to_vec(&image[at + 4..at + len])
        .expect("the payload inflates");
    assert!(
        String::from_utf8_lossy(&text).contains(marker),
        "the region found carries the program"
    );
    at
}

/// **Criterion 12: a damaged artefact is refused, not aborted.** Six cases,
/// each an error with an explanation, none a panic — D37.
#[test]
fn a_damaged_artefact_is_refused_with_an_explanation() {
    let marker = "\"unique-marker-for-locating\" println\n";
    /// One case: a name, the damage to apply, and what the report must say.
    /// Named because the tuple is otherwise unreadable at the call site.
    type Case = (&'static str, Box<dyn Fn(&mut Vec<u8>, usize)>, &'static str);
    let cases: [Case; 6] = [
        (
            "format",
            // A container version this runtime does not read.
            Box::new(|img, at| {
                img[at - FORMAT_BEFORE_PAYLOAD..at - FORMAT_BEFORE_PAYLOAD + 4]
                    .copy_from_slice(&99u32.to_le_bytes());
            }),
            "container version 99",
        ),
        (
            "state",
            Box::new(|img, at| img[at - STATE_BEFORE_PAYLOAD] = 7),
            "neither empty",
        ),
        (
            "length",
            // 1 MiB + 1, little-endian, past the region's capacity.
            Box::new(|img, at| {
                img[at - LEN_BEFORE_PAYLOAD..at - LEN_BEFORE_PAYLOAD + 4]
                    .copy_from_slice(&(1024u32 * 1024 + 1).to_le_bytes());
            }),
            "at most",
        ),
        (
            "not-text",
            // A payload whose file table (D176) holds a text that is not
            // UTF-8: one file, a one-byte name, and a lone continuation byte
            // for its text, written as the region writes it.
            Box::new(|img, at| {
                let mut table = 1u32.to_le_bytes().to_vec();
                table.extend(1u32.to_le_bytes());
                table.push(b'p');
                table.extend(1u32.to_le_bytes());
                table.push(0x80);
                let mut payload = (table.len() as u32).to_le_bytes().to_vec();
                payload.extend(miniz_oxide::deflate::compress_to_vec(&table, 6));
                img[at..at + payload.len()].copy_from_slice(&payload);
                img[at - LEN_BEFORE_PAYLOAD..at - LEN_BEFORE_PAYLOAD + 4]
                    .copy_from_slice(&(payload.len() as u32).to_le_bytes());
            }),
            "UTF-8",
        ),
        (
            "payload",
            // A deflate stream torn in the middle (D174).
            Box::new(|img, at| {
                for b in &mut img[at + 4..at + 12] {
                    *b = 0xff;
                }
            }),
            "does not unpack",
        ),
        (
            "restriction",
            // A restriction bit this bund2 does not define. Ignored, it read
            // as no restriction at all.
            Box::new(|img, at| img[at - FLAGS_BEFORE_PAYLOAD] = 8),
            "a restriction this runtime does not know",
        ),
    ];

    for (name, damage, needle) in cases {
        let exe = build(marker, &format!("dmg-{name}"), &[]);
        let mut image = std::fs::read(&exe).expect("reading the artefact");
        let at = payload_at(&image, marker);
        damage(&mut image, at);
        std::fs::write(&exe, &image).expect("writing it back");
        reseal(&exe);

        let (code, out) = run(&exe, &[], &[]);
        assert_eq!(
            code,
            Some(1),
            "{name}: a damaged artefact fails, and does not abort. Output: {out}"
        );
        assert!(
            out.contains(needle),
            "{name}: the report must say what was wrong — looked for {needle:?} in {out}"
        );
        assert!(
            !out.contains("panicked"),
            "{name}: and must not panic: {out}"
        );
        let _ = std::fs::remove_file(&exe);
    }
}

/// **Criterion 5: a program nesting to `MAX_NESTING` bundles and runs.** 1024,
/// the parser's limit — not `MAX_WIRE_DEPTH`'s 256, which does not apply
/// because nothing is wire-encoded (§B2).
#[test]
fn a_program_nested_to_the_parsers_limit_bundles_and_runs() {
    let n = 1024;
    let src = format!(
        "{}1 {}\ndrop\n\"deep\" println\n",
        "{ ".repeat(n),
        "} ".repeat(n)
    );
    let exe = build(&src, "deep", &[]);
    let (code, out) = run(&exe, &[], &[]);
    assert_eq!(code, Some(0), "output was: {out}");
    assert!(out.contains("deep"), "it ran: {out}");
    let _ = std::fs::remove_file(&exe);

    // And one level further is a *build* error, not a run-time surprise.
    let s = scratch("deeper.bund");
    let deeper = format!("{}1 {}\n", "{ ".repeat(n + 1), "} ".repeat(n + 1));
    std::fs::write(&s, &deeper).expect("writing the source");
    let out2 = scratch("deeper");
    let _ = std::fs::remove_file(&out2);
    let r = Command::new(env!("CARGO_BIN_EXE_bund2"))
        .args(["build", "--file"])
        .arg(&s)
        .arg("--output")
        .arg(&out2)
        .output()
        .expect("bund2 build runs");
    assert!(!r.status.success(), "1025 levels must fail the build");
    assert!(!out2.exists(), "and write nothing");
}

/// **Criterion 3: the default artefact carries no code generator.**
///
/// Over the artefact `bund2 build` actually wrote, not over a crate graph —
/// `cargo tree` on a stub passed before any bundle existed, which is why the
/// criterion was rewritten.
#[cfg(not(feature = "jit"))]
#[test]
fn a_default_artefact_contains_no_code_generator() {
    let exe = build("1 2 + println\n", "nojit", &[]);
    let image = std::fs::read(&exe).expect("reading the artefact");
    // **Needles a code generator cannot be built without, and long enough
    // that code cannot fake them.** `ISLE` was the second needle until
    // 2026-10-16, when a debug test binary matched it inside a table of
    // offsets — four bytes is short enough to occur by chance in machine
    // data, and the release artefact had no match at all. A `jit` build
    // carries `cranelift` about 1,800 times and `regalloc2`, its register
    // allocator, in every panic path; the default build carries neither.
    for needle in [b"cranelift".as_slice(), b"regalloc2".as_slice()] {
        assert!(
            !image.windows(needle.len()).any(|w| w == needle),
            "a default bundle must not carry {}",
            String::from_utf8_lossy(needle)
        );
    }
    let _ = std::fs::remove_file(&exe);
}

/// **Criterion 3's companion: the needle is there to be found.**
///
/// An absence check proves nothing unless the same search finds the thing
/// where it is present. A bundle built from a `jit` runtime carries the code
/// generator, and the bytes the check above looks for are in it.
#[cfg(feature = "jit")]
#[test]
fn a_jit_artefact_contains_the_code_generator() {
    let exe = build("1 2 + println\n", "withjit", &[]);
    let image = std::fs::read(&exe).expect("reading the artefact");
    // Both needles the absence check looks for, not one of them.
    for needle in [b"cranelift".as_slice(), b"ISLE".as_slice()] {
        assert!(
            image.windows(needle.len()).any(|w| w == needle),
            "a bundle built from a `jit` runtime carries {}, and the search \
             criterion 3 relies on must be able to see it",
            String::from_utf8_lossy(needle)
        );
    }
    let _ = std::fs::remove_file(&exe);
}

/// **Criterion 6: a JIT bundle declares its Tier 1 share, so compiled code
/// actually runs.**
///
/// The figure a broken front end leaves at zero while every other figure
/// reports success — RFC-0005's `compiled_entries`, and the reason it exists.
#[cfg(feature = "jit")]
#[test]
fn a_jit_bundle_enters_compiled_code() {
    // One body, entered past the threshold the environment sets. Written out
    // rather than looped: a loop word's operand order is one more thing that
    // could fail here, and what this test is about is the share.
    let src = format!(":w {{ 1 2 + drop }} register\n{}\n", "w ".repeat(40));
    let src = src.as_str();
    let exe = build(src, "jit", &[]);
    let (code, out) = run(
        &exe,
        &[],
        &[("BUND2_JIT_THRESHOLD", "2"), ("BUND2_STATS", "1")],
    );
    assert_eq!(code, Some(0), "output was: {out}");
    assert!(
        out.contains("tier compiled"),
        "BUND2_STATS must reach a bundle: {out}"
    );
    let entered = out
        .split("entered")
        .next()
        .and_then(|s| s.rsplit('(').next().map(str::to_string))
        .unwrap_or_default();
    let n: usize = entered.trim().parse().unwrap_or(0);
    assert!(
        n > 0,
        "compiled code must have run in a bundle, not merely been compiled. \
         A front end that spawns no thread or leaves the share undeclared puts \
         the Tier 1 floor above the thread's top and every body declines, while \
         every other figure reports success. Stats line: {out}"
    );
    let _ = std::fs::remove_file(&exe);
}

/// **`--output` may not be the binary doing the building.**
///
/// It used to succeed: the interpreter was replaced by the artefact, the
/// success message said nothing, and afterwards `bund2 --file x.bund` ran the
/// embedded program and ignored the argument — because a bundle gives all of
/// argv to its program. Destructive, silent, and one keystroke from `-o` on
/// the wrong path.
#[test]
fn a_build_refuses_to_overwrite_the_binary_doing_it() {
    let copy = scratch("self-target");
    std::fs::copy(env!("CARGO_BIN_EXE_bund2"), &copy).expect("copying the binary");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut p = std::fs::metadata(&copy).expect("mode").permissions();
        p.set_mode(p.mode() | 0o111);
        std::fs::set_permissions(&copy, p).expect("setting the mode");
    }
    let src = scratch("self-target.bund");
    std::fs::write(&src, "1 println\n").expect("writing the source");

    let r = Command::new(&copy)
        .arg("build")
        .arg("--file")
        .arg(&src)
        .arg("--output")
        .arg(&copy)
        .output()
        .expect("it runs");
    assert!(!r.status.success(), "the build must refuse");
    let err = String::from_utf8_lossy(&r.stderr);
    assert!(
        err.contains("nothing was written") || err.contains("Nothing was written"),
        "and say so: {err}"
    );

    // And the binary is still an interpreter, not an artefact.
    let after = Command::new(&copy)
        .arg("--file")
        .arg(&src)
        .output()
        .expect("it still runs");
    assert!(
        String::from_utf8_lossy(&after.stdout).contains('1'),
        "it must still interpret a file given on the command line"
    );
    let _ = std::fs::remove_file(&copy);
}

/// **A build does not replace the program it was given.** `--file p.bund
/// --output p.bund` exited 0 and left `p.bund` an executable. Tried by its
/// own name and through a symlink, since the comparison is of where each
/// path leads.
#[cfg(unix)]
#[test]
fn a_build_refuses_to_overwrite_its_own_source() {
    let own = scratch("same-dir");
    std::fs::create_dir_all(&own).expect("a directory");
    let src = own.join("same.bund");
    let text = "\"hi\" println\n";
    std::fs::write(&src, text).expect("writing the source");
    let link = own.join("link");
    std::os::unix::fs::symlink(&src, &link).expect("a link to the source");
    for out in [&src, &link] {
        let r = Command::new(env!("CARGO_BIN_EXE_bund2"))
            .arg("build")
            .arg("--file")
            .arg(&src)
            .arg("--output")
            .arg(out)
            .output()
            .expect("it runs");
        let err = String::from_utf8_lossy(&r.stderr);
        assert_eq!(r.status.code(), Some(1), "{err}");
        assert!(err.contains("the program being built"), "{err}");
        assert!(err.contains("Nothing was written"), "{err}");
        assert_eq!(std::fs::read_to_string(&src).expect("the source"), text);
    }
    let _ = std::fs::remove_dir_all(&own);
}

/// **A symlink at `--output` is followed whether or not its target exists.**
/// A link to nothing was replaced by the artefact, where the in-place write
/// F181 removed would have created the target.
#[cfg(unix)]
#[test]
fn a_dangling_link_at_output_is_followed() {
    let own = scratch("dangling-dir");
    std::fs::create_dir_all(&own).expect("a directory");
    let src = own.join("p.bund");
    std::fs::write(&src, "\"hi\" println\n").expect("writing the source");
    let target = own.join("target");
    let link = own.join("link");
    std::os::unix::fs::symlink("target", &link).expect("a link to nothing");
    let r = Command::new(env!("CARGO_BIN_EXE_bund2"))
        .arg("build")
        .arg("--file")
        .arg(&src)
        .arg("--output")
        .arg(&link)
        .output()
        .expect("it runs");
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    assert!(
        std::fs::symlink_metadata(&link)
            .expect("the link")
            .file_type()
            .is_symlink(),
        "the link is still a link"
    );
    let (code, out) = run(&target, &[], &[]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("hi"), "and its target is the artefact: {out}");
    let _ = std::fs::remove_dir_all(&own);
}

/// **A build needs its destination's directory writable, and says so** —
/// F181's cost. The artefact is assembled beside where it will go.
#[cfg(unix)]
#[test]
fn a_build_into_a_read_only_directory_says_what_it_needed() {
    use std::os::unix::fs::PermissionsExt;
    let own = scratch("ro-dir");
    std::fs::create_dir_all(&own).expect("a directory");
    let src = scratch("ro.bund");
    std::fs::write(&src, "1 println\n").expect("writing the source");
    let out = own.join("out");
    std::fs::write(&out, "kept").expect("an existing file");
    std::fs::set_permissions(&own, std::fs::Permissions::from_mode(0o555)).expect("read-only");
    let r = Command::new(env!("CARGO_BIN_EXE_bund2"))
        .arg("build")
        .arg("--file")
        .arg(&src)
        .arg("--output")
        .arg(&out)
        .output()
        .expect("it runs");
    std::fs::set_permissions(&own, std::fs::Permissions::from_mode(0o755)).expect("restored");
    let err = String::from_utf8_lossy(&r.stderr);
    assert_eq!(r.status.code(), Some(1), "{err}");
    assert!(err.contains("has to be writable"), "{err}");
    assert!(err.contains("Nothing was written"), "{err}");
    assert_eq!(std::fs::read_to_string(&out).expect("the file"), "kept");
    let _ = std::fs::remove_dir_all(&own);
}

/// **A hard link to the builder at `--output` does not destroy the builder —
/// F181.** The guard above compares canonical paths, and two names for one
/// file have two. The write was in place, so it went through the link into
/// the builder's own bytes and reported success; on macOS the builder was
/// then killed on its next run. The artefact is now moved into place, which
/// replaces the name and leaves the file every other name points at.
#[cfg(unix)]
#[test]
fn a_hard_link_to_the_builder_is_replaced_and_the_builder_survives() {
    use std::os::unix::fs::PermissionsExt;
    // A directory of its own: other tests build beside each other, and the
    // last assertion is about what this build left.
    let own = scratch("linked-dir");
    std::fs::create_dir_all(&own).expect("a directory");
    let copy = own.join("builder");
    std::fs::copy(env!("CARGO_BIN_EXE_bund2"), &copy).expect("copying the binary");
    let mut p = std::fs::metadata(&copy).expect("mode").permissions();
    p.set_mode(p.mode() | 0o111);
    std::fs::set_permissions(&copy, p).expect("setting the mode");
    let alias = own.join("alias");
    std::fs::hard_link(&copy, &alias).expect("a second name for the builder");
    let before = std::fs::read(&copy).expect("the builder's bytes");
    let src = scratch("linked.bund");
    std::fs::write(&src, "\"hi\" println\n").expect("writing the source");

    let r = Command::new(&copy)
        .arg("build")
        .arg("--file")
        .arg(&src)
        .arg("--output")
        .arg(&alias)
        .output()
        .expect("it runs");
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));

    assert!(
        std::fs::read(&copy).expect("the builder's bytes") == before,
        "the builder's bytes are untouched"
    );
    let (code, out) = run(&alias, &[], &[]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("hi"), "the alias is the artefact: {out}");
    let after = Command::new(&copy)
        .arg("script")
        .arg("--file")
        .arg(&src)
        .output()
        .expect("the builder still runs");
    assert_eq!(after.status.code(), Some(0), "and is still an interpreter");
    assert!(String::from_utf8_lossy(&after.stdout).contains("hi"));
    // Nothing of the staging is left beside the artefact.
    let dir = alias.parent().expect("a directory");
    for e in std::fs::read_dir(dir).expect("listing").flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        assert!(!name.starts_with(".bund2-build-"), "left behind: {name}");
    }
    let _ = std::fs::remove_dir_all(&own);
}

/// **A bundle cannot be used as a builder**, because `carried()` is consulted
/// before the `build` arm — all of argv belongs to the program (§B3).
///
/// True by construction and pinned here, because it is the kind of property
/// that would change quietly if the arms were reordered.
#[test]
fn a_bundle_cannot_build_another_bundle() {
    let exe = build("1 println\n", "notabuilder", &[]);
    let out = scratch("second");
    let _ = std::fs::remove_file(&out);
    let src = scratch("notabuilder.bund");
    let (code, printed) = run(
        &exe,
        &[
            "build",
            "--file",
            src.to_str().unwrap_or(""),
            "--output",
            out.to_str().unwrap_or(""),
        ],
        &[],
    );
    assert_eq!(code, Some(0), "it runs its own program: {printed}");
    assert!(printed.contains('1'), "which prints 1: {printed}");
    assert!(!out.exists(), "and builds nothing");
    let _ = std::fs::remove_file(&exe);
}

/// **An empty program is still a program.** `state` is filled with a length of
/// zero, so the artefact must run nothing and **must not** fall back to the
/// CLI — which would parse the program's own arguments as flags.
#[test]
fn an_empty_program_does_not_become_the_interpreter() {
    let exe = build("", "emptyprog", &[]);
    let (code, out) = run(&exe, &["words", "--stats"], &[]);
    assert_eq!(code, Some(0), "output was: {out}");
    assert!(
        out.trim().is_empty(),
        "an empty program prints nothing, and in particular not the word table \
         that `words` would have printed had argv reached the runner: {out}"
    );
    let _ = std::fs::remove_file(&exe);
}

/// **An exit code travels** — D52 through a bundle, matching a source run.
#[test]
fn an_exit_code_matches_a_source_run() {
    let src = scratch("exitcode.bund");
    std::fs::write(&src, "7 bund.exit\n").expect("writing the source");
    let source = Command::new(env!("CARGO_BIN_EXE_bund2"))
        .arg("--file")
        .arg(&src)
        .output()
        .expect("the source run");
    let exe = build("7 bund.exit\n", "exitcode", &[]);
    let (code, _) = run(&exe, &[], &[]);
    assert_eq!(
        code,
        source.status.code(),
        "a bundle's exit code must equal its source run's"
    );
    assert_eq!(code, Some(7), "and be the code the program asked for");
    let _ = std::fs::remove_file(&exe);
}

/// **Criterion 4: a bundle is produced with no compiler on the path.**
///
/// D10's load-bearing half — "nothing below `bund2 build` may require `cc`" —
/// and the criterion originally said to check it by building in an environment
/// without `cc`. This is stronger and needs no such environment: the build runs
/// with the environment **cleared and `PATH` empty**, so neither `cc` nor
/// `rustc` nor anything else is reachable by name. It still has to succeed.
///
/// D81 permits exactly one platform tool, and this is also the test that pins
/// the permission's shape: `/usr/bin/codesign` is invoked by **absolute path**,
/// so an empty `PATH` cannot reach it and cannot hide a dependency on it
/// either. If the re-sign step were ever changed to `Command::new("codesign")`,
/// this test fails on macOS.
#[test]
fn a_bundle_is_built_with_no_compiler_reachable() {
    let src = scratch("nopath.bund");
    std::fs::write(&src, "\"built without a toolchain\" println\n").expect("writing the source");
    let out = scratch("nopath");
    let _ = std::fs::remove_file(&out);

    let r = Command::new(env!("CARGO_BIN_EXE_bund2"))
        .env_clear()
        .env("PATH", "")
        .arg("build")
        .arg("--file")
        .arg(&src)
        .arg("--output")
        .arg(&out)
        .output()
        .expect("bund2 build runs");
    assert!(
        r.status.success(),
        "the build must not need anything on PATH: {}",
        String::from_utf8_lossy(&r.stderr)
    );

    // And what it produced runs, also with nothing on the path.
    let ran = Command::new(&out)
        .env_clear()
        .env("PATH", "")
        .output()
        .expect("the artefact runs");
    assert_eq!(ran.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&ran.stdout).contains("built without a toolchain"),
        "and prints its program's output"
    );
    let _ = std::fs::remove_file(&out);
}

/// **Criterion 9: a literal's stamp is a run-time value, not the build's.**
///
/// This is the criterion that pins §B2's reason for existing. An encoded
/// payload would have materialised every literal's stamp at build time (D20),
/// so every run of the artefact would report the same one — the failure D77
/// turns on. Source text cannot do that, and this is what says so.
///
/// Observed through `debug.display_stack`, since `.timestamp` is not among the
/// words Bund2 implements yet. The stamp is sampled when a value is first
/// observed, which is D2's ruling, so the dump is the observation.
#[test]
fn a_literals_stamp_is_taken_at_run_time_not_at_build_time() {
    let now_ms = || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0)
    };
    let stamp_of = |out: &str| -> u128 {
        let at = out.find("stamp: ").expect("the dump carries a stamp");
        let rest = &out[at + "stamp: ".len()..];
        let end = rest
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len());
        rest[..end].parse().unwrap_or(0)
    };

    let built_at = now_ms();
    let exe = build("1 debug.display_stack\n", "stamp", &[]);

    let mut seen = Vec::new();
    for _ in 0..2 {
        // Enough that two millisecond-resolution stamps cannot collide.
        std::thread::sleep(std::time::Duration::from_millis(30));
        let before = now_ms();
        let (code, out) = run(&exe, &[], &[("BUND2_RAW_VALUES", "1")]);
        let after = now_ms();
        assert_eq!(code, Some(0), "output was: {out}");
        let s = stamp_of(&out);
        assert!(
            s >= before && s <= after,
            "the stamp {s} must fall inside this run's window [{before}, {after}] — \
             that is what makes it a run-time value"
        );
        assert!(
            s > built_at,
            "and it must be later than the build at {built_at}, which an encoded \
             payload would have frozen it to"
        );
        seen.push(s);
    }
    assert_ne!(
        seen[0], seen[1],
        "two runs of one artefact must report different stamps for the same \
         literal; equal stamps are the encoded-stream failure D77 rejected"
    );
    let _ = std::fs::remove_file(&exe);
}

/// **D78's readable trailer** — `bund2 build --inspect`.
///
/// "A restriction the runner cannot observe is one they cannot rely on", and
/// criterion 10 recorded this half as unbuilt until now. Three properties are
/// asserted together because each is useless alone: the restriction is shown,
/// the feature set is shown (§B4: it decides which words exist), and the
/// oracle the meaning was fixed against is shown (§B1).
#[test]
fn an_artefact_describes_itself() {
    let exe = build("1 println\n", "inspectme", &["--noeval"]);
    let r = Command::new(env!("CARGO_BIN_EXE_bund2"))
        .args(["build", "--inspect"])
        .arg(&exe)
        .output()
        .expect("inspect runs");
    assert!(r.status.success());
    let out = String::from_utf8_lossy(&r.stdout);

    assert!(
        out.contains("--noeval"),
        "the restriction is visible: {out}"
    );
    assert!(
        out.contains("of 1048576 bytes"),
        "the capacity is visible, so a size refusal is predictable: {out}"
    );
    assert!(
        out.contains("inspectme.bund"),
        "the source it was built from is visible: {out}"
    );
    // **The oracle, by submodule name and short SHA.** Not merely non-empty:
    // the first version of the summary parsed `PINNED.txt`'s trailing human
    // line as a submodule and emitted `0.22.0,:bund`, so this checks a real
    // entry is there and that stray one is not.
    assert!(
        out.contains("Bund:") && out.contains("rust_dynamic:"),
        "the pinned oracle is named: {out}"
    );
    assert!(
        !out.contains("0.22.0,:"),
        "and PINNED.txt's version line is not parsed as a submodule: {out}"
    );
    assert!(
        out.contains("a floor"),
        "and the floor's direction is stated, or the line above reads as the \
         whole truth: {out}"
    );
    let _ = std::fs::remove_file(&exe);
}

/// **An unrestricted artefact says "none" rather than omitting the line.**
///
/// A missing line and "restrictions none" say different things to someone
/// deciding whether to trust an artefact.
#[test]
fn an_unrestricted_artefact_says_so() {
    let exe = build("1 println\n", "unrestricted", &[]);
    let r = Command::new(env!("CARGO_BIN_EXE_bund2"))
        .args(["build", "--inspect"])
        .arg(&exe)
        .output()
        .expect("inspect runs");
    let out = String::from_utf8_lossy(&r.stdout);
    assert!(
        out.contains("restrictions   none"),
        "an unrestricted artefact must say so: {out}"
    );
    let _ = std::fs::remove_file(&exe);
}

/// **Inspecting something that is not an artefact fails with a reason**, not a
/// panic and not a misleading empty report.
#[test]
fn inspecting_a_non_artefact_explains_itself() {
    let f = scratch("notanartefact");
    std::fs::write(&f, b"this is not a mach-o").expect("writing the file");
    let r = Command::new(env!("CARGO_BIN_EXE_bund2"))
        .args(["build", "--inspect"])
        .arg(&f)
        .output()
        .expect("inspect runs");
    assert!(!r.status.success());
    let err = String::from_utf8_lossy(&r.stderr);
    assert!(
        err.contains("not a bund2 artefact"),
        "and say what it looked for: {err}"
    );
    assert!(!err.contains("panicked"), "without panicking: {err}");
}

/// **Inspecting a damaged artefact does not say it has no region.**
///
/// `--inspect` finds the region by a header it can read, so one whose
/// container version it does not know is not found. It once reported that as
/// "the region is absent", of an artefact that names its own version when it
/// is run. It still cannot read such a header; it no longer says something
/// false about it.
#[test]
fn inspecting_a_damaged_artefact_does_not_call_it_regionless() {
    let marker = "\"marker-for-a-damaged-inspect\" println\n";
    let exe = build(marker, "dmg-inspect", &[]);
    let mut image = std::fs::read(&exe).expect("reading the artefact");
    let at = payload_at(&image, marker);
    image[at - FORMAT_BEFORE_PAYLOAD..at - FORMAT_BEFORE_PAYLOAD + 4]
        .copy_from_slice(&99u32.to_le_bytes());
    std::fs::write(&exe, &image).expect("writing it back");
    let r = Command::new(env!("CARGO_BIN_EXE_bund2"))
        .args(["build", "--inspect"])
        .arg(&exe)
        .output()
        .expect("inspect runs");
    assert!(!r.status.success());
    let err = String::from_utf8_lossy(&r.stderr);
    assert!(err.contains("built by a different bund2"), "{err}");
    assert!(err.contains("Running it reports which"), "{err}");
    assert!(!err.contains("The region is absent"), "{err}");
    let _ = std::fs::remove_file(&exe);
}

/// **Criterion 11's capacity half, through the binary.** The unit test beside
/// `write_into` shows the function refuses; this shows `bund2 build` does, and
/// that it leaves no file behind.
#[test]
fn a_program_over_capacity_fails_the_build_and_writes_nothing() {
    let src = scratch("over.bund");
    // A program that parses and that deflate cannot bring under 1 MiB: a
    // string literal of pseudo-random letters, half again the region's size.
    // Repeated text packs to a few hundred bytes however long it is (D174).
    const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut text = String::from("\"");
    for _ in 0..(1024 * 1024 + 512 * 1024) {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        text.push(ALPHABET[(x % ALPHABET.len() as u64) as usize] as char);
    }
    text.push_str("\" drop\n");
    std::fs::write(&src, &text).expect("writing the source");
    let out = scratch("over");
    let _ = std::fs::remove_file(&out);
    let r = Command::new(env!("CARGO_BIN_EXE_bund2"))
        .args(["build", "--file"])
        .arg(&src)
        .arg("--output")
        .arg(&out)
        .output()
        .expect("bund2 build runs");
    let err = String::from_utf8_lossy(&r.stderr);
    assert_eq!(r.status.code(), Some(1), "{err}");
    let size = text.len().to_string();
    assert!(err.contains(&size), "the size is named: {err}");
    assert!(err.contains("1048576"), "and the capacity: {err}");
    assert!(!out.exists(), "and nothing is written");
    let _ = std::fs::remove_file(&src);
}

/// **A runtime nobody built from has no record of what built it.**
///
/// The version and feature fields are written by `bund2 build`. Read from the
/// plain interpreter they are empty, and an empty feature field once printed
/// as "default features" — for a `jit` build of `bund2` as for any other.
#[test]
fn an_unbuilt_runtime_claims_no_feature_set() {
    let r = Command::new(env!("CARGO_BIN_EXE_bund2"))
        .args(["build", "--inspect", env!("CARGO_BIN_EXE_bund2")])
        .output()
        .expect("inspect runs");
    let out = String::from_utf8_lossy(&r.stdout);
    assert!(r.status.success(), "{out}");
    assert!(out.contains("this is the plain interpreter"), "{out}");
    assert!(out.contains("unrecorded"), "{out}");
    assert!(!out.contains("default features"), "{out}");
}

/// **A bundle's debugger words do nothing — D115.**
///
/// In a `script` run the first arming or moving word attaches a console and
/// the program stops at it (D113.5). A bundle is a shipped program: one that
/// stopped at a prompt would wait there for as long as its input stayed open.
/// So the same words in a bundle neither stop nor refuse.
///
/// **Standard input is held open with a line in it.** A console that did
/// attach would run that line and print `typed`; with input closed it would
/// detach and the test could not tell the two apart.
#[test]
fn a_bundles_debugger_words_do_nothing() {
    use std::io::Write;
    use std::process::Stdio;

    let exe = build(
        "\"a\" println debug.step \"b\" println \
         \"println\" debug.break \"c\" println \
         \"1 2 + println\" debug.run debug.next debug.finish debug.continue \
         \"d\" println",
        "inert-debugger",
        &[],
    );
    let mut child = Command::new(&exe)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the artefact runs");
    let mut stdin = child.stdin.take().expect("stdin");
    stdin
        .write_all(b"\"typed\" println\n")
        .expect("a line to run");
    stdin.flush().expect("flush");
    // Held, not dropped: the program has to end with its input still open.
    let r = child.wait_with_output_keeping(stdin);
    assert_eq!(r.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&r.stdout), "a\nb\nc\n3\nd\n");
    assert_eq!(String::from_utf8_lossy(&r.stderr), "");
}

/// **A bundle's breakpoint condition is never evaluated — D115, and D78's
/// floor rests on it.** A condition is a string of Bund run in a child VM.
/// D115 was ruled so a shipped program does not wait at a prompt; it is also
/// why `debug.break.if` in a bundle evaluates nothing, and this holds that
/// property by name, so relaxing D115 for one word cannot open the route
/// unnoticed.
#[test]
fn a_bundles_breakpoint_condition_is_never_evaluated() {
    let exe = build(
        ":w { 1 drop } register\n\"w\" \"4242 println true\" debug.break.if\n\
         w \"after\" println\n",
        "inert-condition",
        &["--noio", "--noeval"],
    );
    let r = Command::new(&exe)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("the artefact runs");
    assert_eq!(String::from_utf8_lossy(&r.stdout), "after\n");
    assert_eq!(String::from_utf8_lossy(&r.stderr), "");
    let _ = std::fs::remove_file(&exe);
}

/// `wait_with_output`, with the child's standard input kept open until the
/// child has ended.
trait KeepInput {
    fn wait_with_output_keeping(self, stdin: std::process::ChildStdin) -> std::process::Output;
}

impl KeepInput for std::process::Child {
    fn wait_with_output_keeping(mut self, stdin: std::process::ChildStdin) -> std::process::Output {
        use std::io::Read;
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        let status = loop {
            if let Some(s) = self.try_wait().expect("wait") {
                break s;
            }
            if std::time::Instant::now() > deadline {
                let _ = self.kill();
                panic!("the artefact was still running: it is waiting at a prompt");
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        };
        drop(stdin);
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        self.stdout
            .take()
            .expect("stdout")
            .read_to_end(&mut stdout)
            .expect("stdout");
        self.stderr
            .take()
            .expect("stderr")
            .read_to_end(&mut stderr)
            .expect("stderr");
        std::process::Output {
            status,
            stdout,
            stderr,
        }
    }
}

/// **D176: `--include` carries a prelude, run before the program, in
/// order.** The first include registers a word, the second uses it to
/// register another, and the program calls the second: the order is the
/// order given, and what a file registers is there for the next.
#[test]
fn included_files_run_before_the_program_in_the_order_given() {
    let lib = scratch("inc-lib.bund");
    std::fs::write(&lib, ":twice { 2 * } register\n").expect("writing the first include");
    let more = scratch("inc-more.bund");
    std::fs::write(&more, ":quad { twice twice } register\n").expect("writing the second");
    let exe = build(
        "10 quad println\n",
        "inc-order",
        &[
            "--include",
            lib.to_str().expect("utf-8"),
            "--include",
            more.to_str().expect("utf-8"),
        ],
    );
    let (code, out) = run(&exe, &[], &[]);
    assert_eq!(code, Some(0), "output was: {out}");
    assert!(out.contains("40"), "the program used both includes: {out}");

    // `--inspect` lists the includes, in order, before the program.
    let r = Command::new(env!("CARGO_BIN_EXE_bund2"))
        .arg("build")
        .arg("--inspect")
        .arg(&exe)
        .output()
        .expect("inspect runs");
    let text = String::from_utf8_lossy(&r.stdout).into_owned();
    assert!(r.status.success(), "{text}");
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with("includes"))
        .unwrap_or_else(|| panic!("an includes line: {text}"));
    let a = line.find("inc-lib.bund").expect("names the first");
    let b = line.find("inc-more.bund").expect("names the second");
    assert!(a < b, "in order: {line}");
    assert!(text.contains("container      version 3"), "{text}");
    for p in [&exe, &lib, &more] {
        let _ = std::fs::remove_file(p);
    }
}

/// **A failure inside an include names that file and its line, and the
/// program does not run.** Reported through the same reporter as the
/// program's own failures, so the table carries the include's path.
#[test]
fn a_failing_include_is_named_and_stops_the_run() {
    let lib = scratch("inc-bad.bund");
    std::fs::write(&lib, "\"prelude\" println\ninc.undefined.word\n").expect("writing the include");
    let exe = build(
        "\"never\" println\n",
        "inc-fails",
        &["--include", lib.to_str().expect("utf-8")],
    );
    let (code, out) = run(&exe, &[], &[("BUND2_REPORT", "box")]);
    assert_eq!(code, Some(0), "a failure is not an error exit: {out}");
    assert!(
        out.contains("prelude"),
        "the include ran up to its failure: {out}"
    );
    assert!(
        out.contains("inc-bad.bund"),
        "the report names the include: {out}"
    );
    assert!(!out.contains("never"), "and the program did not run: {out}");
    let _ = std::fs::remove_file(&exe);
    let _ = std::fs::remove_file(&lib);
}

/// **An include that does not parse refuses the build**, naming the file,
/// and writes nothing — the same gate the program itself passes.
#[test]
fn an_include_that_does_not_parse_refuses_the_build() {
    let lib = scratch("inc-parse.bund");
    std::fs::write(&lib, "{ 1 2\n").expect("writing the include");
    let s = scratch("inc-parse-main.bund");
    std::fs::write(&s, "1 println\n").expect("writing the source");
    let out = scratch("inc-parse-out");
    let r = Command::new(env!("CARGO_BIN_EXE_bund2"))
        .arg("build")
        .arg("--file")
        .arg(&s)
        .arg("--output")
        .arg(&out)
        .arg("--include")
        .arg(&lib)
        .output()
        .expect("bund2 build runs");
    let err = String::from_utf8_lossy(&r.stderr).into_owned();
    assert!(!r.status.success(), "refused: {err}");
    assert!(err.contains("inc-parse.bund"), "names the include: {err}");
    assert!(err.contains("nothing was written"), "{err}");
    assert!(!out.exists(), "and wrote nothing");
    for p in [&lib, &s] {
        let _ = std::fs::remove_file(p);
    }
}

/// **D177: `--check` is a dry run.** Every file is parsed and analysed, the
/// report is printed, and nothing is written — whether or not `--output`
/// was given.
#[test]
fn check_parses_and_analyses_every_file_and_writes_nothing() {
    let lib = scratch("chk-lib.bund");
    std::fs::write(&lib, ":twice { 2 * } register\n").expect("writing the include");
    let s = scratch("chk-main.bund");
    std::fs::write(&s, "21 twice println\n").expect("writing the source");
    let out = scratch("chk-out");
    let r = Command::new(env!("CARGO_BIN_EXE_bund2"))
        .args(["build", "--check", "--file"])
        .arg(&s)
        .arg("--output")
        .arg(&out)
        .arg("--include")
        .arg(&lib)
        .output()
        .expect("bund2 build runs");
    let text = String::from_utf8_lossy(&r.stdout).into_owned();
    let err = String::from_utf8_lossy(&r.stderr).into_owned();
    assert!(r.status.success(), "{err}");
    assert!(text.contains("checked 2 files: 0 finding(s)"), "{text}");
    assert!(!out.exists(), "a dry run writes nothing");
    // The include's `twice` was known to the analysis: nothing abandoned.
    assert!(text.contains("0 abandoned"), "{text}");

    // A syntax error in an include is the same refusal a build gives.
    std::fs::write(&lib, "{ 1 2\n").expect("rewriting the include");
    let r = Command::new(env!("CARGO_BIN_EXE_bund2"))
        .args(["build", "--check", "--file"])
        .arg(&s)
        .arg("--include")
        .arg(&lib)
        .output()
        .expect("bund2 build runs");
    let err = String::from_utf8_lossy(&r.stderr).into_owned();
    assert!(!r.status.success(), "{err}");
    assert!(err.contains("chk-lib.bund"), "names the include: {err}");
    for p in [&lib, &s] {
        let _ = std::fs::remove_file(p);
    }
}

/// **D177: an underflow is a warning naming its file, and `--strict` makes
/// it a refusal.** The finding is in the include, found over the combined
/// stream, and the program it precedes is still built without `--strict`.
#[test]
fn an_underflow_warns_with_its_file_and_strict_refuses() {
    let lib = scratch("uf-lib.bund");
    std::fs::write(&lib, "\"prelude\" println\n+\n").expect("writing the include");
    let s = scratch("uf-main.bund");
    std::fs::write(&s, "1 2 + println\n").expect("writing the source");
    let out = scratch("uf-out");
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_bund2"));
    cmd.args(["build", "--file"])
        .arg(&s)
        .arg("--output")
        .arg(&out)
        .arg("--include")
        .arg(&lib);
    let r = cmd.output().expect("bund2 build runs");
    let err = String::from_utf8_lossy(&r.stderr).into_owned();
    assert!(r.status.success(), "a warning does not refuse: {err}");
    assert!(
        err.contains("uf-lib.bund:2:1") && err.contains("`+` needs 2"),
        "the warning names the include and the line: {err}"
    );
    assert!(out.exists(), "and the bundle was written");
    let _ = std::fs::remove_file(&out);

    let r = cmd.arg("--strict").output().expect("bund2 build runs");
    let err = String::from_utf8_lossy(&r.stderr).into_owned();
    assert!(!r.status.success(), "--strict refuses: {err}");
    assert!(err.contains("--strict"), "{err}");
    assert!(!out.exists(), "and wrote nothing");
    for p in [&lib, &s] {
        let _ = std::fs::remove_file(p);
    }
}

/// **D191: a bundle is traced through `BUND2_TRACE`**, as it is profiled
/// through `BUND2_PROFILE` (RFC-0011 §S6): it owns its argv, so the file
/// arrives by the environment. Unset or empty, nothing is written; the
/// program's own arguments still reach it either way.
#[test]
fn a_bundle_is_traced_through_the_environment() {
    let exe = build(
        ":w { 1 + } register\nargs.parse :n ?key { drop 1 } { :n get car convert.to_int } ?true* w println\n",
        "traced",
        &[],
    );
    let trace = scratch("traced.trace");
    let _ = std::fs::remove_file(&trace);
    let trace_s = trace.to_str().expect("a UTF-8 path");
    let (code, out) = run(&exe, &["--n", "41"], &[("BUND2_TRACE", trace_s)]);
    assert_eq!(code, Some(0), "{out}");
    assert_eq!(
        out, "42\n",
        "the program's own argv reached it, and nothing else was said"
    );
    let text = std::fs::read_to_string(&trace).expect("the trace was written");
    assert!(text.starts_with("# bund2 trace of "), "{text}");
    assert!(
        text.contains("\nw\n  +\n"),
        "the call and the native inside it:\n{text}"
    );

    let _ = std::fs::remove_file(&trace);
    let (code, out) = run(&exe, &["--n", "41"], &[("BUND2_TRACE", "")]);
    assert_eq!((code, out.as_str()), (Some(0), "42\n"));
    assert!(!trace.exists(), "an empty BUND2_TRACE traces nothing");
    let _ = std::fs::remove_file(&exe);
}

/// **RFC-0026 criterion 7**: a bundle runs on the real clock. Its
/// `HostOptions` literal names `clock: None` and nothing can set it at run
/// time, so its `time.now` is within a second of `SystemTime::now`.
#[test]
fn a_bundle_runs_on_the_real_clock() {
    let exe = build("time.now time.secs println\n", "clock", &[]);
    let (code, out) = run(&exe, &[], &[]);
    assert_eq!(code, Some(0), "output was: {out}");
    let real = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let said: i64 = out.trim().parse().unwrap_or_else(|_| panic!("{out}"));
    assert!((real - said).abs() <= 1, "{said} against {real}");
    let _ = std::fs::remove_file(&exe);
}
