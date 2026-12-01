// SPDX-License-Identifier: GPL-2.0-or-later
// Ports the survival package 3.8-12's aeqSurv (R/aeqSurv.R:6-40) and Surv's
// status rule (R/Surv.R:58-66). survival is LGPL-2-or-later; section 3 of
// the LGPL was applied, so this port is under the GNU GPL (RFC-0021 W14).

//! RFC-0021: survival, the `surv.` words.
//!
//! M4 adds §S7's **`surv.km`** (`time status opts -- MAP`), Kaplan–Meier, in
//! `km.rs`; M5 §S8's **`stat.test.logrank`** (`time status groups opts --
//! MAP`), the log-rank and G^ρ tests, in `logrank.rs`; M6 §S9's
//! **`surv.cox`** (`design status opts -- fit`), Cox regression, in
//! `cox.rs`.
//!
//! **Survival data** (§S1, W2) is two LISTs of one length. `time` is read
//! as the family reads a series (`whole`): a non-finite time is E101 and a
//! cell that is no number E103, both naming `time`; a negative time is
//! accepted, as R accepts one. Each `status` is INTEGER 0 (censored) or 1
//! (an event), or a BOOLEAN, false censored and true an event, else E101
//! naming `status` [author]; R's 1/2 coding is not guessed. A length other
//! than `time`'s is E102. No subjects is E101 naming `time`.
//!
//! **Near ties** (§S1, W5): before a word reads its times they are mapped
//! as `aeqSurv` maps them, over the whole sample, before any group is read
//! (§S12 item 10): the distinct times, sorted, are cut wherever adjacent
//! ones differ by more than √ε both absolutely and relative to the mean of
//! their absolute values, by R's `real_mean`, and each time becomes the
//! first of its run. `timefix` false turns the mapping off.

use bund2_api::{Error, Registry, StackEffect};
use bund2_value::{BOOL, BundValue, INTEGER, LIST};

use super::operand::{WIDTH, domain, whole};
use super::refuse::Refusal;
use super::ts::real_mean;

/// √ε, `aeqSurv`'s default tolerance (`aeqSurv.R:6`).
const TOLERANCE: f64 = 1.490_116_119_384_765_6e-8;

/// The times, not empty: E101 naming `time` for none.
pub(crate) fn times(word: &str, v: &BundValue) -> Result<Vec<f64>, Error> {
    let t = whole(word, "time", v)?;
    if t.is_empty() {
        return Err(domain(word, "time", "no subjects".into()));
    }
    Ok(t)
}

/// The statuses, true for an event, one per time.
pub(crate) fn statuses(word: &str, v: &BundValue, n: usize) -> Result<Vec<bool>, Error> {
    let items = match v.as_list() {
        Some(xs) if v.dt() == LIST => xs,
        _ => return Err(domain(word, "status", v.summary(WIDTH))),
    };
    let mut out = Vec::with_capacity(items.len());
    for x in items.iter() {
        let s = match (x.dt(), x.unboxed()) {
            (INTEGER, BundValue::Int(0, _)) => false,
            (INTEGER, BundValue::Int(1, _)) => true,
            (BOOL, BundValue::Bool(b, _)) => *b,
            _ => return Err(domain(word, "status", x.summary(WIDTH))),
        };
        out.push(s);
    }
    if out.len() != n {
        return Err(Refusal::Disagree {
            what: "the statuses and the times".into(),
            n: out.len(),
            m: n,
        }
        .error(word));
    }
    Ok(out)
}

/// `aeqSurv` (`aeqSurv.R:16-27`): each time mapped to the first of its run
/// of near ties. Times are finite, so `is.finite` removes nothing.
pub(crate) fn aeq_surv(t: &[f64]) -> Vec<f64> {
    // sort(unique(...)): R's unique compares with ==, so 0 and −0 are one.
    let mut y: Vec<f64> = t.to_vec();
    y.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    y.dedup_by(|a, b| a == b);
    if y.len() < 2 {
        return t.to_vec();
    }
    let abs: Vec<f64> = y.iter().map(|v| v.abs()).collect();
    let mean = real_mean(&abs);
    // tied <- (dy <= tol) | (dy / mean(abs(y)) <= tol)
    let tied: Vec<bool> = y
        .windows(2)
        .map(|w| {
            let dy = w[1] - w[0];
            dy <= TOLERANCE || dy / mean <= TOLERANCE
        })
        .collect();
    if !tied.iter().any(|t| *t) {
        return t.to_vec();
    }
    // cuts <- y[c(TRUE, !tied)]
    let mut cuts = vec![y[0]];
    for (v, tie) in y[1..].iter().zip(&tied) {
        if !tie {
            cuts.push(*v);
        }
    }
    // findInterval(x, cuts): the last cut ≤ x, which exists, since every
    // time is at least the first cut.
    t.iter()
        .map(|x| {
            let k = cuts.partition_point(|c| c <= x);
            cuts[k.saturating_sub(1)]
        })
        .collect()
}

/// A BOOLEAN option.
pub(crate) fn boolean(word: &str, key: &str, x: &BundValue) -> Result<bool, Error> {
    match x.unboxed() {
        BundValue::Bool(b, _) if x.dt() == BOOL => Ok(*b),
        _ => Err(domain(word, key, x.summary(WIDTH))),
    }
}

/// Register the `surv.` words, each plain and `.` (RFC-0015 §S3).
pub fn register(r: &mut Registry) {
    r.register_native(
        "surv.km",
        km::surv_km,
        StackEffect::fixed(3, 1),
        bund2_api::WordKind::Sync,
    );
    crate::wb::bench!(r, "surv.km", km::surv_km, 3, 0);
    r.register_native(
        "stat.test.logrank",
        logrank::stat_test_logrank,
        StackEffect::fixed(4, 1),
        bund2_api::WordKind::Sync,
    );
    crate::wb::bench!(r, "stat.test.logrank", logrank::stat_test_logrank, 4, 0);
    r.register_native(
        "surv.cox",
        cox::surv_cox,
        StackEffect::fixed(3, 1),
        bund2_api::WordKind::Sync,
    );
    crate::wb::bench!(r, "surv.cox", cox::surv_cox, 3, 0);
}

/// The words M4 to M6 add; each also has its `.` form.
pub const WORDS: [&str; 3] = ["surv.km", "stat.test.logrank", "surv.cox"];

mod cox;
mod km;
mod logrank;

#[cfg(test)]
mod tests;
