// SPDX-License-Identifier: GPL-2.0-or-later
// Ports R 4.6.2's predict.Arima (src/library/stats/R/arima.R:403-447) and
// KalmanFore (src/library/stats/src/arima.c:366-436).

//! RFC-0021 §S6: `ts.arima.predict` (`fit opts -- MAP`), R's
//! `predict.Arima` over `ts.arima`'s answer.
//!
//! `opts` takes `n.ahead`, an INTEGER ≥ 1, default 1 (`arima.R:404`). The
//! answer is `pred`, `KalmanFore`'s forecasts plus the model's `mean`
//! (`:438`), `se`, √(Pₗ·σ²) (`:441`), and `invertible`, false where R
//! warns that an MA or seasonal MA part is not invertible (`:427-436`)
//! and answers anyway **[author]**. R's test is `Mod(polyroot(c(1, ma)))
//! < 1`; the roots here come from `spectrum` over the companion matrix
//! (W9), trailing zeros trimmed first, as `polyroot` trims them.
//!
//! **The fit is checked before use**, as `design::check` checks a design:
//! each key the forecast reads must be there with its type, `coef`,
//! `order`, `seasonal`, `sigma2` (finite, ≥ 0) and `model`, whose `Z`,
//! `a`, `P`, `T`, `V`, `h` and `mean` it reads; `a` has p ≥ 1 items, `Z`
//! p, and `P`, `T` and `V` p rows of p; and `coef` holds at least the
//! p + q + P + Q coefficients `order` and `seasonal` name. Each failure is
//! E101 naming `fit`. Keys the forecast does not read are not asked for.
//!
//! **Caps** (§S10), E111 before the work: `n.ahead` ≤ 10⁶ and
//! `n.ahead`·p³ ≤ 10⁹. A forecast or standard error that is not finite is
//! E114.
//!
//! **Fused** (D286 A): `KalmanFore`'s five contractions, marked `// D286`.

use std::collections::BTreeMap;

use bund2_api::{Error, Vm};
use bund2_value::{BundValue, FLOAT, INTEGER, LIST, MAP};

use super::super::super::frame::render;
use super::super::super::mva::{opts_map, unknown};
use super::super::super::operand::{WIDTH, domain, finite_list, operands};
use super::super::super::optim::count;
use super::super::super::refuse::Refusal;
use super::reciprocal_roots;

/// The word.
const W: &str = "ts.arima.predict";

/// §S10's caps.
const AHEAD_CAP: u64 = 1_000_000;
const WORK_CAP: u64 = 1_000_000_000;

/// What the forecast reads from a fit, matrices column-major as
/// `KalmanFore` holds them.
pub(super) struct State {
    pub z: Vec<f64>,
    pub a: Vec<f64>,
    pub p: Vec<f64>,
    pub t: Vec<f64>,
    pub v: Vec<f64>,
    pub h: f64,
    pub mean: f64,
    pub sigma2: f64,
    /// The MA and seasonal MA coefficients.
    pub ma: [Vec<f64>; 2],
}

fn no(text: String) -> Error {
    domain(W, "fit", text)
}

fn get<'a>(
    m: &'a BTreeMap<String, BundValue>,
    within: &str,
    k: &str,
) -> Result<&'a BundValue, Error> {
    m.get(k)
        .ok_or_else(|| no(format!("a missing key {}{}", within, render::text(k))))
}

/// A finite FLOAT or an INTEGER.
fn number(what: &str, x: &BundValue) -> Result<f64, Error> {
    match x.unboxed() {
        BundValue::Float(f, _) if x.dt() == FLOAT && f.is_finite() => Ok(*f),
        BundValue::Int(n, _) if x.dt() == INTEGER => Ok(*n as f64),
        _ => Err(no(format!("{what} is {}", x.summary(WIDTH)))),
    }
}

/// A LIST of finite numbers.
fn numbers(what: &str, v: &BundValue) -> Result<Vec<f64>, Error> {
    let items = match v.as_list() {
        Some(xs) if v.dt() == LIST => xs,
        _ => return Err(no(format!("{what} is {}", v.summary(WIDTH)))),
    };
    items
        .iter()
        .enumerate()
        .map(|(i, x)| number(&format!("{what} item {}", i + 1), x))
        .collect()
}

/// Three INTEGERs ≥ 0.
fn triple(what: &str, v: &BundValue) -> Result<[usize; 3], Error> {
    let bad = || no(format!("{what} is {}", v.summary(WIDTH)));
    let items = match v.as_list() {
        Some(xs) if v.dt() == LIST && xs.len() == 3 => xs,
        _ => return Err(bad()),
    };
    let mut out = [0; 3];
    for (o, x) in out.iter_mut().zip(items) {
        match x.unboxed() {
            BundValue::Int(n, _) if x.dt() == INTEGER && *n >= 0 => {
                *o = usize::try_from(*n).map_err(|_| bad())?;
            }
            _ => return Err(bad()),
        }
    }
    Ok(out)
}

/// A LIST of p rows of p numbers, column-major.
fn square(what: &str, v: &BundValue, p: usize) -> Result<Vec<f64>, Error> {
    let rows = match v.as_list() {
        Some(xs) if v.dt() == LIST => xs,
        _ => return Err(no(format!("{what} is {}", v.summary(WIDTH)))),
    };
    if rows.len() != p {
        return Err(no(format!(
            "{what} has {} rows, where a has {p} items",
            rows.len()
        )));
    }
    let mut out = vec![0.0; p * p];
    for (i, r) in rows.iter().enumerate() {
        let row = numbers(&format!("{what} row {}", i + 1), r)?;
        if row.len() != p {
            return Err(no(format!(
                "{what} row {} has {} items, where a has {p}",
                i + 1,
                row.len()
            )));
        }
        for (j, x) in row.into_iter().enumerate() {
            out[i + p * j] = x;
        }
    }
    Ok(out)
}

/// Check the fit operand.
pub(super) fn check(v: &BundValue) -> Result<State, Error> {
    let m = match v.as_map() {
        Some(m) if v.dt() == MAP => m,
        _ => return Err(no(v.summary(WIDTH))),
    };
    for k in ["coef", "order", "seasonal", "sigma2", "model"] {
        get(m, "", k)?;
    }
    let coef = numbers("coef", get(m, "", "coef")?)?;
    let [p, _, q] = triple("order", get(m, "", "order")?)?;
    let [sp, _, sq] = triple("seasonal", get(m, "", "seasonal")?)?;
    let sigma2 = number("sigma2", get(m, "", "sigma2")?)?;
    if sigma2 < 0.0 {
        return Err(no(format!("sigma2 is {sigma2}, below 0")));
    }
    let narma = p.saturating_add(q).saturating_add(sp).saturating_add(sq);
    if coef.len() < narma {
        return Err(no(format!(
            "coef has {} items, where order and seasonal name {narma}",
            coef.len()
        )));
    }
    let mv = get(m, "", "model")?;
    let md = match mv.as_map() {
        Some(md) if mv.dt() == MAP => md,
        _ => return Err(no(format!("model is {}", mv.summary(WIDTH)))),
    };
    let w = "model's ";
    for k in ["Z", "a", "P", "T", "V", "h", "mean"] {
        get(md, w, k)?;
    }
    let a = numbers("model's a", get(md, w, "a")?)?;
    let n = a.len();
    if n == 0 {
        return Err(no("model's a is empty".into()));
    }
    let z = numbers("model's Z", get(md, w, "Z")?)?;
    if z.len() != n {
        return Err(no(format!(
            "model's Z has {} items, where a has {n}",
            z.len()
        )));
    }
    let pm = square("model's P", get(md, w, "P")?, n)?;
    let t = square("model's T", get(md, w, "T")?, n)?;
    let vm = square("model's V", get(md, w, "V")?, n)?;
    let h = number("model's h", get(md, w, "h")?)?;
    let mean = number("model's mean", get(md, w, "mean")?)?;
    let ma = coef[p..p + q].to_vec();
    let sma = coef[p + q + sp..narma].to_vec();
    Ok(State {
        z,
        a,
        p: pm,
        t,
        v: vm,
        h,
        mean,
        sigma2,
        ma: [ma, sma],
    })
}

/// `opts`: `n.ahead`.
fn read_opts(v: &BundValue) -> Result<u64, Error> {
    let mut n_ahead = 1;
    for (k, x) in opts_map(W, v)? {
        match k.as_str() {
            "n.ahead" => n_ahead = count(W, "n.ahead", x)?,
            _ => return Err(unknown(W, k)),
        }
    }
    Ok(n_ahead)
}

/// R's `Mod(polyroot(c(1, ma))) < 1` for no root: invertible.
pub(super) fn invertible(ma: &[f64]) -> Result<bool, Error> {
    let q0 = ma.iter().rposition(|v| *v != 0.0).map_or(0, |i| i + 1);
    if q0 == 0 {
        return Ok(true);
    }
    // |root| < 1 is |λ| > 1.
    Ok(reciprocal_roots(W, &ma[..q0])?
        .iter()
        .all(|l| l.norm() <= 1.0))
}

/// `KalmanFore` (`arima.c:366-436`), line for line: the forecasts and
/// their variances, P's, n steps on from the state.
pub(super) fn kalman_fore(n: usize, s: &State) -> (Vec<f64>, Vec<f64>) {
    let p = s.a.len();
    let (z, t, v) = (&s.z, &s.t, &s.v);
    let mut a = s.a.clone();
    let mut pp = s.p.clone();
    let mut anew = vec![0.0; p];
    let mut pnew = vec![0.0; p * p];
    let mut mm = vec![0.0; p * p];
    let mut forecasts = Vec::with_capacity(n);
    let mut var = Vec::with_capacity(n);
    for _ in 0..n {
        let mut fc = 0.0;
        for i in 0..p {
            let mut tmp = 0.0;
            for k in 0..p {
                tmp = t[i + p * k].mul_add(a[k], tmp); // D286
            }
            anew[i] = tmp;
            fc = tmp.mul_add(z[i], fc); // D286
        }
        a.copy_from_slice(&anew);
        forecasts.push(fc);
        for i in 0..p {
            for j in 0..p {
                let mut tmp = 0.0;
                for k in 0..p {
                    tmp = t[i + p * k].mul_add(pp[k + p * j], tmp); // D286
                }
                mm[i + p * j] = tmp;
            }
        }
        for i in 0..p {
            for j in 0..p {
                let mut tmp = v[i + p * j];
                for k in 0..p {
                    tmp = mm[i + p * k].mul_add(t[j + p * k], tmp); // D286
                }
                pnew[i + p * j] = tmp;
            }
        }
        let mut tmp = s.h;
        for i in 0..p {
            for j in 0..p {
                pp[i + j * p] = pnew[i + j * p];
                tmp = (z[i] * z[j]).mul_add(pp[i + j * p], tmp); // D286
            }
        }
        var.push(tmp);
    }
    (forecasts, var)
}

/// `ts.arima.predict` (`fit opts -- MAP`).
pub(in crate::biomath::ts) fn ts_arima_predict(vm: &mut dyn Vm) -> Result<(), Error> {
    let v = operands(vm, W, 2)?;
    let s = check(&v[0])?;
    let n_ahead = read_opts(&v[1])?;
    // §S10's caps, before any work.
    if n_ahead > AHEAD_CAP {
        return Err(Refusal::Cap {
            what: format!("n.ahead = {n_ahead}"),
            cap: AHEAD_CAP,
        }
        .error(W));
    }
    let p = s.a.len() as u64;
    let work = n_ahead
        .saturating_mul(p)
        .saturating_mul(p)
        .saturating_mul(p);
    if work > WORK_CAP {
        return Err(Refusal::Cap {
            what: format!("n.ahead·p³ = {work}"),
            cap: WORK_CAP,
        }
        .error(W));
    }
    let inv = invertible(&s.ma[0])? && invertible(&s.ma[1])?;
    let n = usize::try_from(n_ahead).map_err(|_| {
        Error::internal(format!("{W}: n.ahead {n_ahead} was capped at {AHEAD_CAP}"))
    })?;
    let (fc, var) = kalman_fore(n, &s);
    let pred: Vec<f64> = fc.iter().map(|f| f + s.mean).collect();
    let se: Vec<f64> = var.iter().map(|v| (v * s.sigma2).sqrt()).collect();
    let mut m = BTreeMap::new();
    m.insert("pred".to_string(), finite_list(W, "a forecast", pred)?);
    m.insert("se".to_string(), finite_list(W, "a standard error", se)?);
    m.insert("invertible".to_string(), BundValue::boolean(inv));
    vm.push(BundValue::map(m));
    Ok(())
}
