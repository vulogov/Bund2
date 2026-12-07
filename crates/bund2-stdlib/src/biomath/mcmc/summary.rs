// SPDX-License-Identifier: GPL-2.0-or-later
// Ports coda 0.19-4.1's summary.mcmc.list (R/mcmclist.R:134-170),
// summary.mcmc and safespec0 (R/output.R:477-523), "GPL (>= 2)", and R
// 4.6.2's real_mean (src/main/summary.c:479-516), cov_na_1's MEAN_ and
// variance loop (src/library/stats/src/cov.c:221-240, :332-333) and
// quantile's type 7 (src/library/stats/R/quantile.R:57-67), R being
// "GPL (>= 2)".

//! RFC-0023 §S4: `mcmc.summary`, `coda`'s `summary` of chains.
//!
//! **Per variable**, over m chains of n draws, by `summary.mcmc.list`'s
//! arithmetic for every m (one chain included, [author 6]): the draws
//! pooled chain by chain, as `rbind` stacks them; `mean` R's `mean`;
//! `sd` √ of R's `var`; `naive.se` √(var/(n·m)); `ts.se` √(S̄(0)/(n·m)),
//! S̄(0) R's `mean` of each chain's S(0) by [`super::ess::spectrum0`];
//! and the type-7 `quantiles` of the pooled draws.
//!
//! **`ts.se` is NONE** where `spectrum0` refuses for any chain of the
//! variable (Y9): R's `safespec0` answers NA where `spectrum0.ar` stops,
//! and Inf or NaN where it overflows, and the mean over chains, without
//! `na.rm`, carries it to the variable.
//!
//! **Arithmetic** (§S8, [author 11], [author 12]). R's `mean` is two
//! passes with its overflow branch; `var` is `cov_na_1`'s, its own
//! two-pass mean, `MEAN_`, without that branch, and its sum of products
//! fused, as the owner's `stats.so` computes it (`otool -tV`, `_corcov`:
//! every one of its 24 `fmadd`s accumulates a product, `cov_na_1`'s
//! (x − x̄)(y − ȳ) among them, and no `fmul` feeds an `fadd`), D286. Each
//! accumulation is in double, as `LDOUBLE` is on the owner's arm64 R.
//! The quantile is (1 − h)·x[lo] + h·x[hi], unfused, as R's interpreter
//! evaluates it.
//!
//! **Refusals.** n·m < 2 is E101 naming `chains`, where R's `var` is NA
//! (B12). A mean, variance or quantile that overflows from finite draws
//! is E114 naming the variable.

use bund2_api::Error;

use crate::biomath::operand::domain;
use crate::biomath::refuse::Refusal;

use super::ess::spectrum0;

/// `coda`'s default quantiles.
pub(crate) const PROBS: [f64; 5] = [0.025, 0.25, 0.5, 0.75, 0.975];

/// `summary.mcmc.list`'s answer, one entry per variable.
#[derive(Debug)]
pub(crate) struct Summary {
    pub(crate) mean: Vec<f64>,
    pub(crate) sd: Vec<f64>,
    pub(crate) naive_se: Vec<f64>,
    pub(crate) ts_se: Vec<Option<f64>>,
    pub(crate) quantiles: Vec<Vec<f64>>,
    pub(crate) draws: usize,
    pub(crate) chains: usize,
}

/// R's `mean` of doubles, `real_mean` (`summary.c:479-516`).
pub(crate) fn r_mean(xs: &[f64]) -> f64 {
    let n = xs.len() as f64;
    let mut s = 0.0f64;
    for x in xs {
        s += x;
    }
    let finite_s = s.is_finite();
    if finite_s {
        s /= n;
    } else {
        // Σx overflowed: the terms over n instead (`:487-499`).
        s = 0.0;
        for x in xs {
            s += x / n;
        }
    }
    if finite_s && s.is_finite() {
        let mut t = 0.0f64;
        for x in xs {
            t += x - s;
        }
        s += t / n;
    } else if s.is_finite() {
        let mut t = 0.0f64;
        for x in xs {
            t += (x - s) / n;
        }
        s += t;
    }
    s
}

/// `cov_na_1`'s `MEAN_` (`cov.c:221-240`): two passes, no overflow branch.
fn cov_mean(xs: &[f64]) -> f64 {
    let n = xs.len() as f64;
    let mut sum = 0.0f64;
    for x in xs {
        sum += x;
    }
    let mut tmp = sum / n;
    if tmp.is_finite() {
        sum = 0.0;
        for x in xs {
            sum += x - tmp;
        }
        tmp += sum / n;
    }
    tmp
}

/// R's `var` of a vector, `cov_na_1` (`cov.c:332-333`), its product
/// fused as `stats.so` fuses it (D286). The caller has checked n ≥ 2.
pub(crate) fn r_var(xs: &[f64]) -> f64 {
    let m = cov_mean(xs);
    let mut sum = 0.0f64;
    for x in xs {
        let d = x - m;
        sum = d.mul_add(d, sum);
    }
    sum / (xs.len() - 1) as f64
}

/// `quantile(x, p, type = 7)` of sorted draws (`quantile.R:57-67`).
pub(crate) fn r_quantile(sorted: &[f64], p: f64) -> f64 {
    let n = sorted.len();
    let index = 1.0 + (n.max(1) - 1) as f64 * p;
    let lo = index.floor();
    let hi = index.ceil();
    // 1-based, as R indexes; lo and hi are in 1..=n for p in [0, 1].
    let at = |i: f64| sorted[(i as usize).clamp(1, n) - 1];
    let qs = at(lo);
    let xh = at(hi);
    if index > lo && xh != qs {
        let h = index - lo;
        (1.0 - h) * qs + h * xh
    } else {
        qs
    }
}

fn overflow(word: &str, what: &str, j: usize) -> Error {
    Refusal::Overflow {
        expression: format!("the {what} of variable {}", j + 1),
    }
    .error(word)
}

/// `safespec0` of one chain's variable: S(0), or `None` where
/// `spectrum0` refuses (Y9). A broken invariant is not a refusal, and
/// is passed on.
fn safespec0(word: &str, x: &[f64]) -> Result<Option<f64>, Error> {
    match spectrum0(word, x) {
        Ok((s, _)) => Ok(Some(s)),
        Err(e) if e.is_internal() => Err(e),
        Err(_) => Ok(None),
    }
}

/// `summary.mcmc.list` over chains, each a LIST of columns of one shape.
pub(crate) fn summary(
    word: &str,
    chains: &[Vec<Vec<f64>>],
    probs: &[f64],
) -> Result<Summary, Error> {
    let m = chains.len();
    let k = chains.first().map_or(0, Vec::len);
    let n = chains.first().and_then(|c| c.first()).map_or(0, Vec::len);
    let nm = n * m;
    if nm < 2 {
        return Err(domain(
            word,
            "chains",
            format!("{nm} draw in all, where R's var needs two"),
        ));
    }
    let nmf = nm as f64;
    let mut out = Summary {
        mean: Vec::with_capacity(k),
        sd: Vec::with_capacity(k),
        naive_se: Vec::with_capacity(k),
        ts_se: Vec::with_capacity(k),
        quantiles: Vec::with_capacity(k),
        draws: n,
        chains: m,
    };
    for j in 0..k {
        // The draws pooled chain by chain (`do.call("rbind", x)`).
        let pooled: Vec<f64> = chains.iter().flat_map(|c| c[j].iter().copied()).collect();
        let mean = r_mean(&pooled);
        if !mean.is_finite() {
            return Err(overflow(word, "mean", j));
        }
        let var = r_var(&pooled);
        if !var.is_finite() {
            return Err(overflow(word, "variance", j));
        }
        let mut sorted = pooled;
        sorted.sort_by(f64::total_cmp);
        let mut qs = Vec::with_capacity(probs.len());
        for &p in probs {
            let q = r_quantile(&sorted, p);
            if !q.is_finite() {
                return Err(overflow(word, "quantile", j));
            }
            qs.push(q);
        }
        // S(0) per chain, then R's mean over the chains, without na.rm.
        let mut specs = Vec::with_capacity(m);
        for c in chains {
            specs.push(safespec0(word, &c[j])?);
        }
        let ts = specs
            .into_iter()
            .collect::<Option<Vec<f64>>>()
            .map(|s| (r_mean(&s) / nmf).sqrt())
            .filter(|v| v.is_finite());
        out.mean.push(mean);
        out.sd.push(var.sqrt());
        out.naive_se.push((var / nmf).sqrt());
        out.ts_se.push(ts);
        out.quantiles.push(qs);
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
