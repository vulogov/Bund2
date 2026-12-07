// SPDX-License-Identifier: GPL-2.0-or-later
// Ports coda 0.19-4.1's geweke.diag (R/geweke.R:1-28) and the windows
// window.mcmc cuts for it (R/mcmc.R:140-185), "GPL (>= 2)", over R
// 4.6.2's real_mean (src/main/summary.c:479-516), R being "GPL (>= 2)".

//! RFC-0023 §S6: `mcmc.geweke`, `coda`'s `geweke.diag` of one chain.
//!
//! **The windows** (`geweke.R:16-17`), draws numbered 1 to n: the first
//! 1 to ⌈1 + frac1·(n − 1)⌉, the second ⌊n − frac2·(n − 1)⌋ to n, in
//! floating point as R computes them ([author 5]). `window.mcmc` takes
//! whole-numbered bounds as they are, so each window is those draws.
//!
//! **Per variable** (`:19-24`): z = (m₁ − m₂)/√(S₁(0)/n₁ + S₂(0)/n₂),
//! each mean R's `mean` ([`super::summary::r_mean`], [author 11]) and
//! each S(0) [`super::ess::spectrum0`]'s of its window. As R's loop does,
//! the first window's means and S(0)s are taken before the second's, so a
//! refusal names the first window it meets. Several chains are one
//! answer each (`:12-14`, Y8), which the caller maps.
//!
//! **Refusals.** `spectrum0`'s, as in `mcmc.ess`: a window of fewer than
//! two draws (where `ar` stops), and D291's, where R's S(0) is +∞ and its
//! z silently 0. m₁ − m₂ not finite is E114 naming the variable, where R
//! answers ±∞ (B12); then S₁(0)/n₁ + S₂(0)/n₂ = 0, both windows constant,
//! is E101 naming `chains`, where R answers ±∞ or NaN (B12, as D290 1);
//! then z not finite is E114. The fractions are the option reader's
//! (`:3-11`).

use bund2_api::Error;

use crate::biomath::operand::domain;
use crate::biomath::refuse::Refusal;

use super::ess::spectrum0;
use super::summary::r_mean;

/// `geweke.diag`'s defaults.
pub(crate) const FRAC1: f64 = 0.1;
pub(crate) const FRAC2: f64 = 0.5;

/// The windows' bounds, 1-based and inclusive: the first window's last
/// draw and the second's first (`geweke.R:16-17`).
pub(crate) fn windows(n: usize, frac1: f64, frac2: f64) -> (usize, usize) {
    // start(x) 1 and end(x) n, as doubles.
    let (start, end) = (1.0f64, n as f64);
    let first_end = (start + frac1 * (end - start)).ceil();
    let second_start = (end - frac2 * (end - start)).floor();
    // Each is a whole number in [1, n] for fractions in [0, 1].
    (first_end as usize, second_start as usize)
}

fn overflow(word: &str, what: &str, j: usize) -> Error {
    Refusal::Overflow {
        expression: format!("{what} of variable {}", j + 1),
    }
    .error(word)
}

/// z from the windows' means and S(0)/n, for variable j (`geweke.R:24`).
pub(crate) fn zscore(word: &str, j: usize, m: [f64; 2], v: [f64; 2]) -> Result<f64, Error> {
    let diff = m[0] - m[1];
    if !diff.is_finite() {
        return Err(overflow(word, "m1 - m2", j));
    }
    let var = v[0] + v[1];
    if var == 0.0 {
        return Err(domain(
            word,
            "chains",
            format!(
                "a chain whose windows are each constant in variable {}",
                j + 1
            ),
        ));
    }
    let z = diff / var.sqrt();
    if !z.is_finite() {
        return Err(overflow(word, "z", j));
    }
    Ok(z)
}

/// `geweke.diag` of one chain, a LIST of columns of n draws each: z per
/// variable.
pub(crate) fn geweke(
    word: &str,
    chain: &[Vec<f64>],
    frac1: f64,
    frac2: f64,
) -> Result<Vec<f64>, Error> {
    let n = chain.first().map_or(0, Vec::len);
    let (first_end, second_start) = windows(n, frac1, frac2);
    let bounds = [0..first_end, second_start.saturating_sub(1)..n];
    let mut means = vec![[0.0f64; 2]; chain.len()];
    let mut vars = vec![[0.0f64; 2]; chain.len()];
    for (w, range) in bounds.iter().enumerate() {
        for (j, col) in chain.iter().enumerate() {
            let y = &col[range.clone()];
            means[j][w] = r_mean(y);
            let (s, _) = spectrum0(word, y)?;
            vars[j][w] = s / y.len() as f64;
        }
    }
    (0..chain.len())
        .map(|j| zscore(word, j, means[j], vars[j]))
        .collect()
}

#[cfg(test)]
mod tests;
