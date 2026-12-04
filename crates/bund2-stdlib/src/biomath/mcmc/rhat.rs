// SPDX-License-Identifier: GPL-2.0-or-later
// Ports coda 0.19-4.1's gelman.diag (R/gelman.R:1-100) and the burn-in of
// its window.mcmc (R/mcmc.R:140-186), "GPL (>= 2)", and the branches of
// R 4.6.2's qf (src/nmath/qf.c:43-54, Copyright (C) 1998 Ross Ihaka,
// (C) 2000-2015 the R Core Team, GPL version 2 or later).

//! RFC-0022 §S9: `mcmc.rhat`, the potential scale reduction factor as
//! `coda`'s `gelman.diag` (X11), with Brooks and Gelman's correction and
//! the multivariate PSRF.
//!
//! **Burn-in.** With `autoburnin`, n ≥ 3 draws a chain keep the last
//! ⌊n/2⌋, as `window(x, start = end(x)/2 + 1)` keeps them; fewer keep all
//! (`gelman.R:18-19`, `mcmc.R:172-179`).
//!
//! **The statistic**, over m chains of n kept draws and k variables
//! (`gelman.R:33-94`): W the mean of the chains' covariance matrices, B n
//! times the covariance of the chain means; per variable w and b their
//! diagonals, and var.w, var.b, cov.wb, V, var.V, df.V, df.adj = (df.V +
//! 3)/(df.V + 1) and W.df = 2w²/var.w in `coda`'s order. The point
//! estimate is √(df.adj·((n − 1)/n + (1 + 1/m)·(b/w)/n)), the upper bound
//! the same with the F quantile at (1 + confidence)/2 on (m − 1, W.df) df
//! scaling the second term. With k ≥ 2 and `multivariate`, the
//! multivariate PSRF √((1 − 1/n) + (1 + 1/k)·λ/n), λ the largest
//! eigenvalue of L⁻¹BL⁻ᵀ, W = LLᵀ (`gelman.R:45-53`).
//!
//! **`qf`** (`qf.c:43-54`): qchisq(p, m − 1)/(m − 1) when m − 1 ≤ W.df
//! and W.df > 4·10⁵, W.df infinite included; W.df/qchisq(p, W.df, upper)
//! when m − 1 > 4·10⁵; RFC-0015's F quantile otherwise.
//!
//! **Refusals**, each E101 naming `chains`: fewer than two chains; fewer
//! than two draws a chain after burn-in (D289 3); W not positive definite,
//! a Cholesky pivot at or below 0 as LAPACK's `dpotrf` tests it (D289 3,
//! D290 1); a variable with no within-chain variance, w = 0 (D288 7);
//! chains of equal means and equal variances, var.V = 0, where `coda`
//! answers NaN; and any other intermediate that is not finite (D290 1).

use nalgebra::DMatrix;

use bund2_api::Error;

use crate::biomath::describe::mean;
use crate::biomath::dist::Family;
use crate::biomath::linalg::sym_eigen;
use crate::biomath::mvtest::cholesky;
use crate::biomath::operand::domain;

/// `mcmc.rhat`'s options (§S9).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Opts {
    pub(crate) confidence: f64,
    pub(crate) autoburnin: bool,
    pub(crate) multivariate: bool,
}

impl Default for Opts {
    fn default() -> Self {
        Self {
            confidence: 0.95,
            autoburnin: true,
            multivariate: true,
        }
    }
}

/// `gelman.diag`'s answer.
#[derive(Debug)]
pub(crate) struct Rhat {
    pub(crate) psrf: Vec<f64>,
    pub(crate) upper: Vec<f64>,
    pub(crate) mpsrf: Option<f64>,
}

/// The draws kept of n: the last ⌊n/2⌋ under `autoburnin` when n ≥ 3,
/// else all (`gelman.R:18-19`, `mcmc.R:172-179`).
pub(crate) fn kept(n: usize, autoburnin: bool) -> std::ops::Range<usize> {
    if autoburnin && n >= 3 {
        n - n / 2..n
    } else {
        0..n
    }
}

fn refuse(word: &str, what: String) -> Error {
    domain(word, "chains", what)
}

/// E101 naming `chains`, for an intermediate that is not finite (D290 1).
fn not_finite(word: &str, what: &str) -> Result<f64, Error> {
    Err(refuse(word, format!("chains whose {what} is not finite")))
}

fn finite(word: &str, what: &str, v: f64) -> Result<f64, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        not_finite(word, what)
    }
}

/// R's `var(a, b)`: the sample covariance, n − 1, about each mean.
fn cov(a: &[f64], b: &[f64]) -> f64 {
    let (ma, mb) = (mean(a), mean(b));
    a.iter()
        .zip(b)
        .map(|(x, y)| (x - ma) * (y - mb))
        .sum::<f64>()
        / (a.len() - 1) as f64
}

/// The k × k covariance of k series.
fn cov_matrix(cols: &[&[f64]]) -> Vec<Vec<f64>> {
    cols.iter()
        .map(|a| cols.iter().map(|b| cov(a, b)).collect())
        .collect()
}

/// L⁻¹b by forward substitution.
fn forward(l: &[Vec<f64>], b: &[f64]) -> Vec<f64> {
    let mut y = vec![0.0; b.len()];
    for i in 0..b.len() {
        let mut s = b[i];
        for (lik, yk) in l[i].iter().zip(&y).take(i) {
            s -= lik * yk;
        }
        y[i] = s / l[i][i];
    }
    y
}

/// `qf((1 + confidence)/2, df1, df2)` by `qf.c:43-54`'s branches.
pub(crate) fn qf(word: &str, confidence: f64, df1: f64, df2: f64) -> Result<f64, Error> {
    let p = (1.0 + confidence) / 2.0;
    if df1 <= df2 && df2 > 4e5 {
        Ok(Family::ChiSq { df: df1 }.quantile(word, p)? / df1)
    } else if df1 > 4e5 {
        // qchisq(p, df2, lower.tail = FALSE), the lower quantile at 1 − p.
        Ok(df2 / Family::ChiSq { df: df2 }.quantile(word, (1.0 - confidence) / 2.0)?)
    } else {
        Family::F { df1, df2 }.quantile(word, p)
    }
}

/// The multivariate PSRF: λ the largest eigenvalue of L⁻¹BL⁻ᵀ, W = LLᵀ.
fn mpsrf(word: &str, w: &[Vec<f64>], b: &[Vec<f64>], n: f64) -> Result<f64, Error> {
    let k = w.len();
    let l = cholesky(w, 0.0).map_err(|(j, _)| {
        refuse(
            word,
            format!(
                "chains whose within-chain covariance W is not positive definite, at pivot {j}"
            ),
        )
    })?;
    // backsolve(CW, B, transpose = TRUE): L⁻¹B, by columns.
    let y: Vec<Vec<f64>> = (0..k)
        .map(|j| forward(&l, &(0..k).map(|i| b[i][j]).collect::<Vec<_>>()))
        .collect();
    // y[j] is column j of L⁻¹B, so row j of its transpose; L⁻¹ of each
    // column of that transpose is column j of L⁻¹BL⁻ᵀ.
    let cols: Vec<Vec<f64>> = (0..k)
        .map(|j| forward(&l, &(0..k).map(|i| y[i][j]).collect::<Vec<_>>()))
        .collect();
    // R's eigen(symmetric = TRUE) reads the lower triangle.
    let a = DMatrix::from_fn(k, k, |r, c| {
        let (r, c) = if r >= c { (r, c) } else { (c, r) };
        cols[c][r]
    });
    let (values, _) = sym_eigen(word, a)?;
    let emax = values.last().copied().unwrap_or(f64::NAN);
    let kf = k as f64;
    finite(
        word,
        "multivariate PSRF",
        ((1.0 - 1.0 / n) + (1.0 + 1.0 / kf) * emax / n).sqrt(),
    )
}

/// `gelman.diag` over chains, each a LIST of columns of one shape.
pub(crate) fn rhat(word: &str, chains: &[Vec<Vec<f64>>], o: Opts) -> Result<Rhat, Error> {
    let m = chains.len();
    if m < 2 {
        return Err(refuse(
            word,
            format!("{m} chain, where gelman.diag needs at least two"),
        ));
    }
    let k = chains[0].len();
    let range = kept(chains[0].first().map_or(0, Vec::len), o.autoburnin);
    let n = range.len();
    if n < 2 {
        return Err(refuse(
            word,
            format!("chains of {n} draw after burn-in, where the variance needs two"),
        ));
    }
    let x: Vec<Vec<&[f64]>> = chains
        .iter()
        .map(|c| c.iter().map(|col| &col[range.clone()]).collect())
        .collect();
    let nf = n as f64;
    let mf = m as f64;
    // S2, W and the chain means (`gelman.R:33-37`).
    let s2: Vec<Vec<Vec<f64>>> = x.iter().map(|c| cov_matrix(c)).collect();
    let w: Vec<Vec<f64>> = (0..k)
        .map(|i| {
            (0..k)
                .map(|j| mean(&s2.iter().map(|s| s[i][j]).collect::<Vec<_>>()))
                .collect()
        })
        .collect();
    let xbar: Vec<Vec<f64>> = (0..k)
        .map(|i| x.iter().map(|c| mean(c[i])).collect())
        .collect();
    // B = Niter·var(t(xbar)) (`:38`).
    let xbar_cols: Vec<&[f64]> = xbar.iter().map(Vec::as_slice).collect();
    let b: Vec<Vec<f64>> = cov_matrix(&xbar_cols)
        .into_iter()
        .map(|row| row.into_iter().map(|v| nf * v).collect())
        .collect();
    let mpsrf = if k > 1 && o.multivariate {
        Some(mpsrf(word, &w, &b, nf)?)
    } else {
        None
    };
    let mut psrf = Vec::with_capacity(k);
    let mut upper = Vec::with_capacity(k);
    let c1 = 1.0 + 1.0 / mf;
    for i in 0..k {
        let wi = w[i][i];
        let bi = b[i][i];
        if wi == 0.0 {
            return Err(refuse(
                word,
                format!(
                    "chains whose variable {} has no within-chain variance",
                    i + 1
                ),
            ));
        }
        // `:62-75`.
        let s2i: Vec<f64> = s2.iter().map(|s| s[i][i]).collect();
        let xb = &xbar[i];
        let xb2: Vec<f64> = xb.iter().map(|v| v * v).collect();
        let muhat = mean(xb);
        let var_w = cov(&s2i, &s2i) / mf;
        let var_b = (2.0 * (bi * bi)) / (mf - 1.0);
        let cov_wb = (nf / mf) * (cov(&s2i, &xb2) - 2.0 * muhat * cov(&s2i, xb));
        let v = (nf - 1.0) * wi / nf + c1 * bi / nf;
        let var_v =
            ((nf - 1.0) * (nf - 1.0) * var_w + c1 * c1 * var_b + 2.0 * (nf - 1.0) * c1 * cov_wb)
                / (nf * nf);
        if var_v == 0.0 {
            return Err(refuse(
                word,
                format!(
                    "chains of equal means and equal variances in variable {}, where var.V is 0",
                    i + 1
                ),
            ));
        }
        let df_v = (2.0 * (v * v)) / var_v;
        // `:87-94`.
        let df_adj = finite(word, "df.adj", (df_v + 3.0) / (df_v + 1.0))?;
        let w_df = (2.0 * (wi * wi)) / var_w;
        if w_df.is_nan() {
            not_finite(word, "W.df")?;
        }
        let fixed = (nf - 1.0) / nf;
        let random = c1 * (1.0 / nf) * (bi / wi);
        let q = finite(word, "F quantile", qf(word, o.confidence, mf - 1.0, w_df)?)?;
        psrf.push(finite(word, "PSRF", (df_adj * (fixed + random)).sqrt())?);
        upper.push(finite(
            word,
            "PSRF's upper bound",
            (df_adj * (fixed + q * random)).sqrt(),
        )?);
    }
    Ok(Rhat { psrf, upper, mpsrf })
}
