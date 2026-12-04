// SPDX-License-Identifier: GPL-2.0-or-later
// Ports R 4.6.2's acf (src/library/stats/R/acf.R:19-60) with acf0
// (src/library/stats/src/filter.c:110-142), pacf.default (acf.R:64-101)
// with uni_pacf (src/library/stats/src/pacf.c:41-63), plot.acf's bands
// (acf.R:133, :163, :183-193), diff.default (src/library/base/R/diff.R:21-39)
// and Box.test (src/library/stats/R/ts-tests.R:19-49).

//! RFC-0021: time series as statistics, the `ts.` words.
//!
//! M1 adds §S2 to §S4:
//!
//! - **`ts.acf`** (`x opts -- MAP`) is R's `acf` for one series, `acf0`'s
//!   arithmetic: each lag's sum over the n − k products divided by n, and
//!   under correlations each divided by √c₀·√c₀ and clamped to [−1, 1].
//!   `opts` takes `lag.max` (INTEGER ≥ 0, default ⌊10·log₁₀ n⌋, clamped to
//!   n − 1), `type` (`"correlation"` or `"covariance"`), `demean` (BOOL,
//!   default true) and `ci` (a number in (0, 1), default 0.95). It answers
//!   `acf` (lags 0 to `lag.max`), `lag.max`, `n`, and under correlations
//!   `band`, z/√n, and `band.ma`, Bartlett's half-widths at lags 1 to
//!   `lag.max`, `plot.acf`'s arithmetic, which R draws and does not answer
//!   (§S2 [author]). A series of one value answers `acf` [1], `acf0`'s first
//!   test; a longer one whose c₀ is 0 under correlations is E101 naming `x`
//!   [author], where R answers NaN.
//! - **`ts.pacf`** (`x opts -- MAP`) is `pacf.default` for one series: the
//!   series centred by `scale`, then by `acf`'s own demeaning, both by
//!   `colMeans`, then `uni_pacf`'s Durbin–Levinson. `opts` takes `lag.max`
//!   (INTEGER ≥ 1, the same default and clamp) and `ci`, for `band`. It
//!   answers `pacf` (lags 1 to `lag.max`), `lag.max`, `n` and `band`. A
//!   series of fewer than two values, a constant series, and a denominator
//!   of 0 in the recursion are E101 naming `x` [author], where R stops,
//!   answers NaN, or answers ±∞ or NaN.
//! - **`ts.diff`** (`x opts -- LIST`) is `diff.default`: `lag` and
//!   `differences`, INTEGERs ≥ 1, default 1. A series no longer than
//!   lag·differences answers the empty LIST. With `{}` it answers what
//!   `vec.diff` answers; `vec.diff` is unchanged.
//! - **`stat.test.box`** (`x opts -- MAP`) is `Box.test`: `lag` (INTEGER
//!   from 1 to n − 1, default 1, E101 above n − 1 [author], D284 choice 3),
//!   `type` (`"box-pierce"` or `"ljung-box"`) and `fitdf` (INTEGER ≥ 0,
//!   default 0, `lag − fitdf` < 1 E101 [author]). It answers `statistic`,
//!   `df`, `p`, the upper tail by `chisq_p` where R computes `1 - pchisq`
//!   [author], and R's `method` string.
//!
//! M2 adds §S5's **`ts.arima`** (`x opts -- MAP`), R's `arima` for a series
//! with no regressor but the mean, in `arima.rs`; M3 adds §S6's
//! **`ts.arima.predict`** (`fit opts -- MAP`), R's `predict.Arima` over its
//! answer, in `arima/predict.rs`.
//!
//! No word takes a missing value (W11): a series is a LIST or a METRICS of
//! finite numbers, read by the family's `whole`. Each is fixed, plain and
//! `.`. n·(`lag.max` + 1) above 10⁹ is E111 before the work (§S10).
//!
//! Fused as R's compiled C is (D286 A1): `acf0`'s sum of lagged products
//! and `uni_pacf`'s three updates are `f64::mul_add`, marked `// D286`.

use std::collections::BTreeMap;

use bund2_api::{Error, Registry, StackEffect, Vm};
use bund2_value::{BundValue, STRING};

use super::dist::Family;
use super::infer::chisq_p;
use super::mva::{flag, int, integer, opts_map, unknown};
use super::operand::{WIDTH, domain, finite_list, list, operands, real, whole};
use super::refuse::Refusal;

/// §S10's cap on n·(`lag.max` + 1), the lagged products a word sums.
const WORK_CAP: u64 = 1_000_000_000;

// Options (RFC-0016 §S1).

/// A STRING option among `choices`, or E101 naming the key.
fn choice<'a>(word: &str, key: &str, x: &BundValue, choices: &[&'a str]) -> Result<&'a str, Error> {
    if x.dt() == STRING
        && let Some(s) = x.as_str()
        && let Some(c) = choices.iter().find(|c| **c == s.as_str())
    {
        return Ok(c);
    }
    Err(domain(word, key, x.summary(WIDTH)))
}

/// `ci`: a number strictly between 0 and 1.
fn level(word: &str, key: &str, x: &BundValue) -> Result<f64, Error> {
    let c = real(word, key, x)?;
    if c > 0.0 && c < 1.0 {
        Ok(c)
    } else {
        Err(domain(word, key, x.summary(WIDTH)))
    }
}

/// The series operand, not empty.
fn series(word: &str, v: &BundValue) -> Result<Vec<f64>, Error> {
    let x = whole(word, "x", v)?;
    if x.is_empty() {
        return Err(domain(word, "x", "an empty series".into()));
    }
    Ok(x)
}

/// `acf`'s and `pacf.default`'s default `lag.max`, ⌊10·log₁₀ n⌋ for one
/// series (`acf.R:43`, `:73`).
fn default_lag(n: usize) -> i64 {
    (10.0 * (n as f64).log10()).floor() as i64
}

/// §S10's cap, checked before the sums.
fn work_cap(word: &str, n: usize, lag_max: usize) -> Result<(), Error> {
    let work = (n as u64).saturating_mul(lag_max as u64 + 1);
    if work > WORK_CAP {
        return Err(Refusal::Cap {
            what: format!("n·(lag.max + 1) = {work}"),
            cap: WORK_CAP,
        }
        .error(word));
    }
    Ok(())
}

// The arithmetic.

/// `colMeans` for one column (`src/main/array.c:1956`, `:2007`): one pass,
/// a sum over the count, in `LDOUBLE`, a double on the owner's R.
fn col_mean(x: &[f64]) -> f64 {
    let mut s = 0.0;
    for v in x {
        s += v;
    }
    s / x.len() as f64
}

/// `sweep(x, 2, colMeans(x))`, as `acf.R:48` and `scale(x, TRUE, FALSE)`
/// (`:87`) centre.
pub(crate) fn centred(x: &[f64]) -> Vec<f64> {
    let m = col_mean(x);
    x.iter().map(|v| v - m).collect()
}

/// `acf0` for one series with no missing value (`filter.c:110-142`), lags 0
/// to `nl`. Under correlations a c₀ of 0 in a series of more than one value
/// is E101 naming `x`, where R divides by 0.
pub(crate) fn acf0(word: &str, x: &[f64], nl: usize, correlation: bool) -> Result<Vec<f64>, Error> {
    let n = x.len();
    let mut acf = Vec::with_capacity(nl + 1);
    for lag in 0..=nl {
        let mut sum = 0.0;
        for i in 0..n - lag {
            sum = x[i + lag].mul_add(x[i], sum); // D286
        }
        // nu = n − lag with nothing missing, so nu + lag = n (`:124`).
        acf.push(sum / n as f64);
    }
    if acf.iter().any(|c| !c.is_finite()) {
        return Err(Refusal::Overflow {
            expression: "a sum of lagged products".into(),
        }
        .error(word));
    }
    if correlation {
        if n == 1 {
            acf[0] = 1.0;
        } else {
            let se = acf[0].sqrt();
            if acf[0] == 0.0 {
                return Err(domain(
                    word,
                    "x",
                    "a series whose lag-0 covariance is 0".into(),
                ));
            }
            for a in acf.iter_mut() {
                let r = *a / (se * se);
                *a = r.clamp(-1.0, 1.0);
            }
        }
    }
    Ok(acf)
}

/// `uni_pacf` (`pacf.c:41-63`), line for line: the partial correlations at
/// lags 1 to `nlag` from `cor`, the correlations from lag 0. A denominator
/// of 0 is E101 naming `x`, where R answers ±∞ or NaN.
fn uni_pacf(word: &str, cor: &[f64], nlag: usize) -> Result<Vec<f64>, Error> {
    let mut p = vec![0.0; nlag];
    let mut v = vec![0.0; nlag];
    let mut w = vec![0.0; nlag];
    w[0] = cor[1];
    p[0] = cor[1];
    for ll in 1..nlag {
        let mut a = cor[ll + 1];
        let mut b = 1.0;
        for i in 0..ll {
            a = (-w[i]).mul_add(cor[ll - i], a); // D286
            b = (-w[i]).mul_add(cor[i + 1], b); // D286
        }
        if b == 0.0 {
            return Err(domain(
                word,
                "x",
                format!("a series whose partial autocorrelation at lag {ll} is ±1"),
            ));
        }
        let c = a / b;
        p[ll] = c;
        if ll + 1 == nlag {
            break;
        }
        w[ll] = c;
        for i in 0..ll {
            v[ll - i - 1] = w[i];
        }
        for i in 0..ll {
            w[i] = (-c).mul_add(v[i], w[i]); // D286
        }
    }
    Ok(p)
}

/// `plot.acf`'s white-noise half-width, qnorm((1 + ci)/2)/√n (`acf.R:133`).
fn band(word: &str, ci: f64, n: usize) -> Result<f64, Error> {
    let z = Family::Normal { mean: 0.0, sd: 1.0 }.quantile(word, (1.0 + ci) / 2.0)?;
    Ok(z / (n as f64).sqrt())
}

/// Bartlett's half-widths at lags 1 to `lag.max`: band·√cumsum(1, 2r²),
/// its last dropped (`acf.R:163`, `:191`).
fn band_ma(clim0: f64, r: &[f64]) -> Vec<f64> {
    let mut acc = 1.0f64;
    let mut out = Vec::with_capacity(r.len().saturating_sub(1));
    for rk in &r[1..] {
        out.push(clim0 * acc.sqrt());
        acc += 2.0 * (rk * rk);
    }
    out
}

/// What `acf` reads: the clamped `lag.max` (`acf.R:42-44`).
fn clamp_lag(given: Option<i64>, n: usize) -> usize {
    let l = given.unwrap_or_else(|| default_lag(n));
    l.min(n as i64 - 1).max(0) as usize
}

// The words.

fn ts_acf(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "ts.acf";
    let v = operands(vm, W, 2)?;
    let x = series(W, &v[0])?;
    let mut lag_max = None;
    let mut correlation = true;
    let mut demean = true;
    let mut ci = 0.95;
    for (k, o) in opts_map(W, &v[1])? {
        match k.as_str() {
            "lag.max" => lag_max = Some(integer(W, k, o, 0, i64::MAX)? as i64),
            "type" => {
                correlation = choice(W, k, o, &["correlation", "covariance"])? == "correlation"
            }
            "demean" => demean = flag(W, k, o)?,
            "ci" => ci = level(W, k, o)?,
            _ => return Err(unknown(W, k)),
        }
    }
    let n = x.len();
    let nl = clamp_lag(lag_max, n);
    work_cap(W, n, nl)?;
    let y = if demean { centred(&x) } else { x };
    let acf = acf0(W, &y, nl, correlation)?;
    let mut m = BTreeMap::new();
    if correlation {
        let clim0 = band(W, ci, n)?;
        m.insert("band".to_string(), BundValue::float(clim0));
        m.insert(
            "band.ma".to_string(),
            finite_list(W, "a band", band_ma(clim0, &acf))?,
        );
    }
    m.insert("acf".to_string(), list(acf));
    m.insert("lag.max".to_string(), int(nl));
    m.insert("n".to_string(), int(n));
    vm.push(BundValue::map(m));
    Ok(())
}

fn ts_pacf(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "ts.pacf";
    let v = operands(vm, W, 2)?;
    let x = series(W, &v[0])?;
    let mut lag_max = None;
    let mut ci = 0.95;
    for (k, o) in opts_map(W, &v[1])? {
        match k.as_str() {
            "lag.max" => lag_max = Some(integer(W, k, o, 1, i64::MAX)? as i64),
            "ci" => ci = level(W, k, o)?,
            _ => return Err(unknown(W, k)),
        }
    }
    let n = x.len();
    if n < 2 {
        return Err(domain(W, "x", "a series of 1 value".into()));
    }
    let nl = clamp_lag(lag_max, n);
    work_cap(W, n, nl)?;
    // `scale(x, TRUE, FALSE)` (`acf.R:87`), then `acf`'s own demeaning.
    let y = centred(&centred(&x));
    let cor = acf0(W, &y, nl, true)?;
    let p = uni_pacf(W, &cor, nl)?;
    let mut m = BTreeMap::new();
    m.insert(
        "pacf".to_string(),
        finite_list(W, "a partial autocorrelation", p)?,
    );
    m.insert("band".to_string(), BundValue::float(band(W, ci, n)?));
    m.insert("lag.max".to_string(), int(nl));
    m.insert("n".to_string(), int(n));
    vm.push(BundValue::map(m));
    Ok(())
}

fn ts_diff(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "ts.diff";
    let v = operands(vm, W, 2)?;
    let mut r = whole(W, "x", &v[0])?;
    let mut lag = 1;
    let mut differences = 1;
    for (k, o) in opts_map(W, &v[1])? {
        match k.as_str() {
            "lag" => lag = integer(W, k, o, 1, i64::MAX)?,
            "differences" => differences = integer(W, k, o, 1, i64::MAX)?,
            _ => return Err(unknown(W, k)),
        }
    }
    // Each pass is r[i1] − `length<-`(r, max(length(r) − lag, 0))
    // (`diff.R:36`); once r is empty, every later pass leaves it so.
    for _ in 0..differences {
        if r.is_empty() {
            break;
        }
        let keep = r.len().saturating_sub(lag);
        r = (0..keep).map(|i| r[i + lag] - r[i]).collect();
    }
    vm.push(finite_list(W, "the difference", r)?);
    Ok(())
}

fn stat_test_box(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "stat.test.box";
    let v = operands(vm, W, 2)?;
    let x = series(W, &v[0])?;
    let n = x.len();
    let mut lag = 1;
    let mut ljung = false;
    let mut fitdf = 0;
    for (k, o) in opts_map(W, &v[1])? {
        match k.as_str() {
            "lag" => lag = integer(W, k, o, 1, i64::MAX)?,
            "type" => ljung = choice(W, k, o, &["box-pierce", "ljung-box"])? == "ljung-box",
            "fitdf" => fitdf = integer(W, k, o, 0, i64::MAX)?,
            _ => return Err(unknown(W, k)),
        }
    }
    if lag > n - 1 {
        return Err(domain(W, "lag", format!("{lag}, above n − 1 = {}", n - 1)));
    }
    if lag <= fitdf {
        return Err(domain(
            W,
            "fitdf",
            format!(
                "{fitdf}, which leaves lag − fitdf = {} df",
                lag as i64 - fitdf as i64
            ),
        ));
    }
    work_cap(W, n, lag)?;
    let cor = acf0(W, &centred(&x), lag, true)?;
    let obs = &cor[1..=lag];
    let nf = n as f64;
    let (statistic, method) = if ljung {
        // n*(n+2)*sum(1/seq.int(n-1, n-lag)*obs^2) (`ts-tests.R:39`).
        let mut s = 0.0;
        for (k, r) in obs.iter().enumerate() {
            s += (1.0 / (n - 1 - k) as f64) * (r * r);
        }
        (nf * (nf + 2.0) * s, "Box-Ljung test")
    } else {
        let mut s = 0.0;
        for r in obs {
            s += r * r;
        }
        (nf * s, "Box-Pierce test")
    };
    let df = (lag - fitdf) as f64;
    let mut m = BTreeMap::new();
    m.insert("statistic".to_string(), BundValue::float(statistic));
    m.insert("df".to_string(), BundValue::float(df));
    m.insert(
        "p".to_string(),
        BundValue::float(chisq_p(W, statistic, df)?),
    );
    m.insert("method".to_string(), BundValue::str(method));
    vm.push(BundValue::map(m));
    Ok(())
}

/// Register the `ts.` words and `stat.test.box`, each plain and `.`
/// (RFC-0015 §S3).
pub fn register(r: &mut Registry) {
    macro_rules! word {
        ($name:literal, $f:expr) => {
            r.register_native(
                $name,
                $f,
                StackEffect::fixed(2, 1),
                bund2_api::WordKind::Sync,
            );
            crate::wb::bench!(r, $name, $f, 2, 0);
        };
    }
    word!("ts.acf", ts_acf);
    word!("ts.pacf", ts_pacf);
    word!("ts.diff", ts_diff);
    word!("stat.test.box", stat_test_box);
    word!("ts.arima", arima::ts_arima);
    word!("ts.arima.predict", arima::predict::ts_arima_predict);
}

/// The words M1 to M3 add; each also has its `.` form.
pub const WORDS: [&str; 6] = [
    "ts.acf",
    "ts.pacf",
    "ts.diff",
    "stat.test.box",
    "ts.arima",
    "ts.arima.predict",
];

mod arima;

/// R's two-pass mean, which `surv`'s `aeqSurv` shares (RFC-0021 §S1).
pub(crate) use arima::{real_mean, solve};

#[cfg(test)]
mod tests;
