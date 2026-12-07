// SPDX-License-Identifier: GPL-2.0-or-later
// Ports coda 0.19-4.1's HPDinterval.mcmc and HPDinterval.mcmc.list
// (R/HPDinterval.R:3-22), "GPL (>= 2)".

//! RFC-0023 §S5: `mcmc.hpd`, `coda`'s `HPDinterval` of one chain.
//!
//! **Per variable** (`HPDinterval.R:5-17`): the draws sorted; gap =
//! max(1, min(n − 1, round(n·prob))), R's `round` with no digits ties to
//! even, as `nearbyint` (`src/nmath/fround.c`, `private_rint`); i the
//! first index with the least x₍ᵢ₊gap₎ − x₍ᵢ₎, as `which.min` takes the
//! first; the interval [x₍ᵢ₎, x₍ᵢ₊gap₎]; and the probability it holds,
//! gap/n (`:17`). Several chains are one answer each (`:21-22`, Y8), which
//! the caller maps.
//!
//! **The sort** is stable and takes −0 and 0 as equal, as R's radix sort
//! of doubles does, so a bound is the draw R's would be.
//!
//! **Refusals.** n < 2 is E101 naming `chains`, where R stops
//! (`HPDinterval.R:7`). `prob` outside (0, 1] is the option reader's
//! ([author 4]).

use bund2_api::Error;

use crate::biomath::operand::domain;

/// `HPDinterval.mcmc`'s answer for one chain, one entry per variable.
#[derive(Debug)]
pub(crate) struct Hpd {
    pub(crate) lower: Vec<f64>,
    pub(crate) upper: Vec<f64>,
    /// gap/n, R's `Probability` attribute.
    pub(crate) prob: f64,
}

/// max(1, min(n − 1, round(n·prob))), `round` ties to even
/// (`HPDinterval.R:10`). The caller has checked n ≥ 2.
pub(crate) fn gap(n: usize, prob: f64) -> usize {
    let r = (n as f64 * prob).round_ties_even();
    let g = r.min((n - 1) as f64).max(1.0);
    // g is a whole number in [1, n − 1].
    g as usize
}

/// The first i minimising sorted[i + gap] − sorted[i], as `which.min`.
fn first_least(sorted: &[f64], gap: usize) -> usize {
    let mut best = 0;
    let mut least = sorted[gap] - sorted[0];
    for i in 1..sorted.len() - gap {
        let w = sorted[i + gap] - sorted[i];
        // Strictly less: a later equal width, +∞ among them, does not
        // displace the first.
        if w < least {
            least = w;
            best = i;
        }
    }
    best
}

/// `HPDinterval.mcmc` of one chain, a LIST of columns of n draws each.
pub(crate) fn hpd(word: &str, chain: &[Vec<f64>], prob: f64) -> Result<Hpd, Error> {
    let n = chain.first().map_or(0, Vec::len);
    if n < 2 {
        return Err(domain(
            word,
            "chains",
            format!("a chain of {n} draw, where HPDinterval needs two"),
        ));
    }
    let g = gap(n, prob);
    let mut out = Hpd {
        lower: Vec::with_capacity(chain.len()),
        upper: Vec::with_capacity(chain.len()),
        prob: g as f64 / n as f64,
    };
    for col in chain {
        let mut sorted = col.clone();
        // Draws are finite (§S7), so the order is total; equal values,
        // −0 and 0 among them, keep their order.
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let i = first_least(&sorted, g);
        out.lower.push(sorted[i]);
        out.upper.push(sorted[i + g]);
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
