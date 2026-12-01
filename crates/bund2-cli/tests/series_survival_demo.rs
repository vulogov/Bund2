//! RFC-0021 criterion 11: `bund_examples/series_survival/` fits [ 2 0 0 ]
//! to Lake Huron and tests its residuals by Ljung–Box, estimates `aml`'s
//! survival curves and compares them by the log-rank test, and fits
//! `lung`'s Cox model on age and sex, and prints `expected.txt`.
//!
//! Nothing in it is random, so the output is fixed. Standard input is
//! closed, as the Makefile runs it. It is not a golden: the oracle has
//! none of these words (D21).
//!
//! The data sets are R 4.6.2's `LakeHuron` and the survival package's
//! `aml` and `lung`, which `arima.R`, `logrank.R` and `cox.R` write into
//! the committed fixtures (RFC-0021, "R is not a dependency"). The second
//! test holds the demo's data to those fixtures, so the example's input
//! is the one R wrote and no test runs R.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn demo_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../bund_examples/series_survival")
}

#[test]
fn the_series_survival_demo_prints_its_expected_output() {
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

/// A committed fixture of `biomath/fixtures`, written by R 4.6.2.
fn fixture_text(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../bund2-stdlib/src/biomath/fixtures")
        .join(name);
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{name}: {e}"));
    assert!(text.starts_with("# R 4.6.2 "), "{name}'s R version");
    text
}

/// The bracketed list under `label` in a fixture.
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

/// The rows of the CSV text that starts with `header` in the demo, up to
/// the closing quote.
fn csv_rows<'a>(demo: &'a str, header: &str) -> Vec<Vec<&'a str>> {
    let start = demo.find(header).expect("the CSV header") + header.len();
    let body = &demo[start..];
    let end = body.find('"').expect("the closing quote");
    body[..end]
        .lines()
        .skip(1)
        .map(|l| l.split(',').collect())
        .collect()
}

/// The cells of `rows`' column `j` as numbers. An INTEGER cell must have
/// no decimal point, so that `frame.csv.parse` reads it as R wrote it.
fn column(rows: &[Vec<&str>], j: usize) -> Vec<f64> {
    rows.iter()
        .map(|r| {
            assert!(!r[j].contains('.'), "{:?} is not an integer cell", r[j]);
            r[j].parse::<f64>().unwrap()
        })
        .collect()
}

#[test]
fn the_demo_reads_the_data_r_wrote() {
    let demo = std::fs::read_to_string(demo_dir().join("demo.bund")).expect("demo.bund");

    // Lake Huron: the LIST literal after `:huron [`.
    let start = demo.find(":huron [").expect("the levels") + ":huron [".len();
    let end = start + demo[start..].find(']').expect("the LIST's end");
    let huron: Vec<f64> = demo[start..end]
        .split_whitespace()
        .map(|v| v.parse::<f64>().unwrap())
        .collect();
    // Equal as FLOATs: R's 17 digits and the demo's two parse alike.
    assert_eq!(huron, fixture(&fixture_text("arima_r.txt"), "lakehuron"));

    // aml: `x` is R's factor, 0 for Maintained and 1 for Nonmaintained.
    let logrank = fixture_text("logrank_r.txt");
    let aml = csv_rows(&demo, "\"time,status,x");
    assert_eq!(aml.len(), 23);
    assert!(aml.iter().all(|r| r.len() == 3));
    assert_eq!(column(&aml, 0), fixture(&logrank, "aml.time"));
    assert_eq!(column(&aml, 1), fixture(&logrank, "aml.status"));
    let x: Vec<f64> = aml
        .iter()
        .map(|r| match r[2] {
            "Maintained" => 0.0,
            "Nonmaintained" => 1.0,
            other => panic!("x {other}"),
        })
        .collect();
    assert_eq!(x, fixture(&logrank, "aml.x"));

    // lung: status already 0/1, as `cox.R` recodes it.
    let cox = fixture_text("cox_r.txt");
    let lung = csv_rows(&demo, "\"time,status,age,sex");
    assert_eq!(lung.len(), 228);
    assert!(lung.iter().all(|r| r.len() == 4));
    for (j, key) in ["time", "status", "age", "sex"].iter().enumerate() {
        assert_eq!(
            column(&lung, j),
            fixture(&cox, &format!("lung.{key}")),
            "{key}"
        );
    }
}
