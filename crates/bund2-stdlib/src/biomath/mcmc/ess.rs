// SPDX-License-Identifier: GPL-2.0-or-later
// Ports R 4.6.2's eureka (src/library/stats/src/eureka.f, Copyright (C)
// 1977 B.D. Ripley, (C) 1999 the R Core Team, GPL version 2 or later),
// the univariate branch of ar.yw.default (src/library/stats/R/ar.R:42-160)
// and coda 0.19-4.1's spectrum0.ar and effectiveSize (R/heidel.R:71-109,
// "GPL (>= 2)").

//! RFC-0022 §S7 and §S8: `mcmc.ess`, the effective sample size as `coda`'s
//! `effectiveSize` (X10).
//!
//! **Per variable of one chain**, n·var(x)/S(0), S(0) =
//! var.pred/(1 − Σ ar)² from `ar`'s Yule–Walker fit (`spectrum0.ar`), and
//! 0 when S(0) is 0. Over several chains, the sum of each chain's.
//!
//! **The constant test** is `all.equal(sd(residuals(lm(x ~ 1:n))), 0)`, as
//! `all.equal` computes it (D288 choice 6): the residual sd at or below
//! √ε, 1.4901161193847656·10⁻⁸, makes S(0) 0.
//!
//! **The fit** is `ar.yw.default`'s univariate branch: the series centred
//! by `sweep(x, 2, colMeans(x))` (`ar.R:56-58`) and again by `acf`'s
//! `demean` (`:66-67`); `order.max` = min(n − 1, ⌊10·log₁₀ n⌋); the
//! autocovariances by RFC-0021's `acf0`; Levinson's recursion by
//! [`eureka`]; AIC = n·log var.pred + 2k + 2, its minimum the order, an
//! exact tie E101 (D290 2) where R stops (`ar.R:147`); var.pred scaled by
//! n/(n − (order + 1)), in floating point.
//!
//! **Refusals.** n < 2 is E101 naming `chains`, where `ar` stops on
//! `order.max` < 1. Any intermediate that is not finite on finite chains —
//! the residual sd, a sum of lagged products, an AIC, the scaled
//! var.pred, S(0) or the answer — is E101 naming `chains` (D291).
//!
//! **Arithmetic.** `eureka`'s products are fused where the owner's
//! `stats.so` fuses them (`otool -tV`, `_eureka_`: two `fmsub`s, the
//! 1 − f² of `var`, and six `fmadd`s, `a(j)`, `a(k)`, `v`, `f(l,j)`, `d`
//! and `q`), as D286 rules. R's own arithmetic in `ar.R` and `heidel.R` is
//! the interpreter's, unfused.

use bund2_api::Error;

use crate::biomath::describe::variance;
use crate::biomath::operand::domain;
use crate::biomath::ts::{acf0, centred};

/// `eureka(lr, r, r, f, var, a)`: Levinson's solution of toep(r)·f = r(1+.)
/// for orders 1 to `lr`; answers f, row l the order-l coefficients, and
/// the innovations variances. `r` holds lags 0 to `lr`.
pub(crate) fn eureka(lr: usize, r: &[f64]) -> (Vec<Vec<f64>>, Vec<f64>) {
    // 1-based, as the Fortran indexes them; g is r.
    let rr = |i: usize| r[i - 1];
    let mut f = vec![vec![0.0f64; lr + 1]; lr + 1];
    let mut var = vec![0.0f64; lr + 1];
    let mut a = vec![0.0f64; lr + 1];
    let mut v = rr(1);
    let mut d = rr(2);
    a[1] = 1.0;
    f[1][1] = rr(2) / v;
    let mut q = f[1][1] * rr(2);
    // D286: `fmsub`, then the product.
    var[1] = (-f[1][1]).mul_add(f[1][1], 1.0) * rr(1);
    if lr > 1 {
        for l in 2..=lr {
            a[l] = -d / v;
            if l > 2 {
                let l1 = (l - 2) / 2;
                let l2 = l1 + 1;
                for j in 2..=l2 {
                    let hold = a[j];
                    let k = l - j + 1;
                    a[j] = a[l].mul_add(a[k], a[j]);
                    a[k] = a[l].mul_add(hold, a[k]);
                }
                if 2 * l1 != l - 2 {
                    a[l2 + 1] *= 1.0 + a[l];
                }
            }
            v = a[l].mul_add(d, v);
            f[l][l] = (rr(l + 1) - q) / v;
            for j in 1..l {
                f[l][j] = f[l][l].mul_add(a[l - j + 1], f[l - 1][j]);
            }
            var[l] = var[l - 1] * (-f[l][l]).mul_add(f[l][l], 1.0);
            if l == lr {
                break;
            }
            d = 0.0;
            q = 0.0;
            for i in 1..=l {
                let k = l - i + 2;
                d = a[i].mul_add(rr(k), d);
                q = f[l][i].mul_add(rr(k), q);
            }
        }
    }
    let f = f
        .into_iter()
        .skip(1)
        .map(|row| row.into_iter().skip(1).collect())
        .collect();
    (f, var.into_iter().skip(1).collect())
}

/// E101 naming `chains`, for an intermediate that is not finite (D291).
fn not_finite(word: &str, what: &str) -> Error {
    domain(
        word,
        "chains",
        format!("a chain whose {what} is not finite"),
    )
}

/// AIC's order: the index of the minimum, an exact tie E101 (D290 2).
pub(crate) fn select(word: &str, aic: &[f64]) -> Result<usize, Error> {
    if let Some(k) = aic.iter().position(|v| !v.is_finite()) {
        return Err(not_finite(word, &format!("AIC at order {k}")));
    }
    let min = aic.iter().copied().fold(f64::INFINITY, f64::min);
    let at: Vec<usize> = (0..aic.len()).filter(|&k| aic[k] == min).collect();
    match at.as_slice() {
        [k] => Ok(*k),
        _ => Err(domain(
            word,
            "chains",
            format!(
                "a chain whose AIC is tied at orders {}",
                at.iter()
                    .map(usize::to_string)
                    .collect::<Vec<_>>()
                    .join(" and ")
            ),
        )),
    }
}

/// var.pred·n/(n − (order + 1)), `ar.R:150`, the divisor in floating
/// point: order n − 1 divides by 0, and that is E101 (D291).
pub(crate) fn scaled(word: &str, vp: f64, n: usize, order: usize) -> Result<f64, Error> {
    let nf = n as f64;
    let v = vp * nf / (nf - (order + 1) as f64);
    if v.is_finite() {
        Ok(v)
    } else {
        Err(not_finite(word, "var.pred"))
    }
}

/// √ε, `all.equal`'s tolerance.
const SQRT_EPS: f64 = 1.490_116_119_384_765_6e-8;

/// `sd(residuals(lm(x ~ 1:n)))`.
fn trend_residual_sd(x: &[f64]) -> f64 {
    let n = x.len() as f64;
    let zbar = (n + 1.0) / 2.0;
    let xbar = x.iter().sum::<f64>() / n;
    let (mut sxz, mut szz) = (0.0, 0.0);
    for (i, v) in x.iter().enumerate() {
        let dz = (i + 1) as f64 - zbar;
        sxz += dz * (v - xbar);
        szz += dz * dz;
    }
    let b = sxz / szz;
    let r: Vec<f64> = x
        .iter()
        .enumerate()
        .map(|(i, v)| v - xbar - b * ((i + 1) as f64 - zbar))
        .collect();
    variance(&r).sqrt()
}

/// `spectrum0.ar` for one series: S(0) and the order, or (0, 0) for a
/// series the constant test takes as constant.
pub(crate) fn spectrum0(word: &str, x: &[f64]) -> Result<(f64, usize), Error> {
    let n = x.len();
    if n < 2 {
        return Err(domain(
            word,
            "chains",
            format!("a chain of {n} draw, where ar's order.max is below 1"),
        ));
    }
    let sd = trend_residual_sd(x);
    if !sd.is_finite() {
        return Err(not_finite(word, "residual sd"));
    }
    if sd <= SQRT_EPS {
        return Ok((0.0, 0));
    }
    let nf = n as f64;
    let order_max = (n - 1).min((10.0 * nf.log10()).floor() as usize);
    let xc = centred(&centred(x));
    let r = acf0(word, &xc, order_max, false)
        .map_err(|_| not_finite(word, "sum of lagged products"))?;
    if r[0] == 0.0 {
        return Err(domain(word, "chains", "a zero-variance chain".into()));
    }
    let (f, vars) = eureka(order_max, &r);
    let var_pred: Vec<f64> = std::iter::once(r[0]).chain(vars).collect();
    let aic: Vec<f64> = var_pred
        .iter()
        .enumerate()
        .map(|(k, vp)| nf * vp.ln() + (2 * k) as f64 + 2.0)
        .collect();
    let order = select(word, &aic)?;
    let mut sum = 0.0;
    if order > 0 {
        for c in &f[order - 1][..order] {
            sum += c;
        }
    }
    let vp = scaled(word, var_pred[order], n, order)?;
    let s = 1.0 - sum;
    let spec = vp / (s * s);
    if !spec.is_finite() {
        return Err(not_finite(word, "spectral density at 0"));
    }
    Ok((spec, order))
}

/// `effectiveSize` of one variable of one chain.
pub(crate) fn ess1(word: &str, x: &[f64]) -> Result<f64, Error> {
    let (spec, _) = spectrum0(word, x)?;
    if spec == 0.0 {
        return Ok(0.0);
    }
    let e = x.len() as f64 * variance(x) / spec;
    if !e.is_finite() {
        return Err(not_finite(word, "effective sample size"));
    }
    Ok(e)
}

/// `effectiveSize` over chains, each a LIST of columns: per variable, the
/// sum of each chain's.
pub(crate) fn ess(word: &str, chains: &[Vec<Vec<f64>>]) -> Result<Vec<f64>, Error> {
    let k = chains.first().map_or(0, Vec::len);
    let mut out = vec![0.0f64; k];
    for chain in chains {
        for (o, col) in out.iter_mut().zip(chain) {
            *o += ess1(word, col)?;
        }
    }
    if out.iter().any(|v| !v.is_finite()) {
        return Err(not_finite(word, "effective sample size"));
    }
    Ok(out)
}
