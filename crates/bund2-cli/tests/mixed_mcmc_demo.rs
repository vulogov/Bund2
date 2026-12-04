//! RFC-0022 criterion 10: `bund_examples/mixed_mcmc/` fits `Orthodont`'s
//! growth curves by `fit.lme`, samples a small Bayesian model's posterior
//! by both samplers, four seeded chains each, reports `mcmc.ess` and
//! `mcmc.rhat`, and prints `expected.txt`.
//!
//! Every chain is seeded, so the output is fixed. Standard input is
//! closed, as the Makefile runs it. It is not a golden: the oracle has
//! none of these words (D21).
//!
//! The data set is the nlme package's `Orthodont`, which `lme.R` writes
//! into the committed fixture `lme_r.txt` (RFC-0022, "R is not a
//! dependency"). The second test holds the demo's data to that fixture,
//! so the example's input is the one R wrote and no test runs R.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn demo_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../bund_examples/mixed_mcmc")
}

#[test]
fn the_mixed_mcmc_demo_prints_its_expected_output() {
    let dir = demo_dir();
    let out = Command::new(env!("CARGO_BIN_EXE_bund2"))
        .arg("demo.bund")
        .current_dir(&dir)
        .stdin(Stdio::null())
        .output()
        .expect("bund2 runs");
    let expected = std::fs::read_to_string(dir.join("expected.txt")).expect("expected.txt");
    assert!(
        out.status.success(),
        "the demo failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout), expected);
    assert!(
        out.stderr.is_empty(),
        "the demo wrote to stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// `lme_r.txt`, written by R 4.6.2 with nlme 3.1-171.
fn fixture_text() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../bund2-stdlib/src/biomath/fixtures/lme_r.txt");
    let text = std::fs::read_to_string(path).expect("lme_r.txt");
    assert!(text.starts_with("# R 4.6.2 nlme 3.1-171"), "the R version");
    text
}

/// The bracketed list under `label`.
fn fixture(text: &str, label: &str) -> Vec<f64> {
    let line = text
        .lines()
        .find(|l| l.split_once(' ').map(|(k, _)| k) == Some(label))
        .unwrap_or_else(|| panic!("no {label}"));
    let (_, body) = line.split_once(' ').unwrap();
    body.trim_matches(|c| c == '[' || c == ']')
        .split_whitespace()
        .map(|v| v.parse::<f64>().unwrap())
        .collect()
}

/// A factor's levels, as the fixture's comment records them.
fn levels<'a>(text: &'a str, factor: &str) -> Vec<&'a str> {
    let head = format!("# {factor} levels: ");
    let line = text
        .lines()
        .find(|l| l.starts_with(&head))
        .unwrap_or_else(|| panic!("no levels of {factor}"));
    line[head.len()..].trim_end().split(" | ").collect()
}

#[test]
fn the_demo_reads_the_data_r_wrote() {
    let demo = std::fs::read_to_string(demo_dir().join("demo.bund")).expect("demo.bund");
    let header = "\"distance,age,Subject,Sex";
    let start = demo.find(header).expect("the CSV header") + header.len();
    let body = &demo[start..];
    let end = body.find('"').expect("the closing quote");
    let rows: Vec<Vec<&str>> = body[..end]
        .lines()
        .skip(1)
        .map(|l| l.split(',').collect())
        .collect();
    assert_eq!(rows.len(), 108);
    assert!(rows.iter().all(|r| r.len() == 4));

    let r = fixture_text();
    // distance: FLOAT cells, each with its decimal point, equal as FLOATs.
    let distance: Vec<f64> = rows
        .iter()
        .map(|c| {
            assert!(c[0].contains('.'), "{:?} is not a FLOAT cell", c[0]);
            c[0].parse().unwrap()
        })
        .collect();
    assert_eq!(distance, fixture(&r, "orth.distance"));
    // age: INTEGER cells.
    let age: Vec<f64> = rows
        .iter()
        .map(|c| {
            assert!(!c[1].contains('.'), "{:?} is not an INTEGER cell", c[1]);
            c[1].parse().unwrap()
        })
        .collect();
    assert_eq!(age, fixture(&r, "orth.age"));
    // Subject and Sex: labels, R's codes 1-based into the recorded levels.
    for (j, factor) in [(2, "orth.Subject"), (3, "orth.Sex")] {
        let names = levels(&r, factor);
        let codes: Vec<f64> = rows
            .iter()
            .map(|c| {
                let k = names
                    .iter()
                    .position(|n| *n == c[j])
                    .unwrap_or_else(|| panic!("{factor} {:?}", c[j]));
                (k + 1) as f64
            })
            .collect();
        assert_eq!(codes, fixture(&r, factor), "{factor}");
    }
}
