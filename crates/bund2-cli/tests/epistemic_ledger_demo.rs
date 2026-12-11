//! RFC-0024 criterion 12: `bund_examples/epistemic_ledger/` runs the
//! outside draft's §5 program in RFC-0024's words. It tags the ledger
//! under `certainty`, audits each ship by `kb.verdict`, names the heron's
//! missing rate and totals the day by `findall`, and prints `expected.txt`.
//!
//! Nothing is random, so the output is fixed. Standard input is closed,
//! as the Makefile runs it. It is not a golden: the oracle has none of
//! these words (D21).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::Path;
use std::process::{Command, Stdio};

#[test]
fn the_epistemic_ledger_demo_prints_its_expected_output() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../bund_examples/epistemic_ledger");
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
