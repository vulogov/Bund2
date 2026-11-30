// SPDX-License-Identifier: GPL-2.0-or-later
// Ports the survival package 3.8-12's survfitKM (R/survfitKM.R:3-391), the
// counting and estimate loops of survfitkm (src/survfitkm.c:162-206,
// :215-257) and survfit_confint (R/survfit.R:338-383). survival is
// LGPL-2-or-later; section 3 of the LGPL was applied, so this port is
// under the GNU GPL (RFC-0021 W14).

//! RFC-0021 §S7: `surv.km` (`time status opts -- MAP`), `survfitKM` for
//! right-censored, unweighted data.
//!
//! **Options:** `groups`, a LIST of labels read by `mva`'s `groups`, one
//! curve per group in the groups' order; `conf.int`, a number in (0, 1),
//! default 0.95; `conf.type`, `"log"` (default), `"log-log"`, `"plain"`,
//! `"logit"`, `"arcsin"` or `"none"`; `timefix`, a BOOLEAN, default true.
//! Each is checked whenever given; any other key is E101.
//!
//! **The answer:** `levels`, the groups' labels (the empty LIST without
//! `groups`), and `curves`, one MAP per group over its distinct times,
//! censoring times included: `time`, `n.risk`, `n.event`, `n.censor`,
//! `surv`, `se.log` (√v, Greenwood), `se` (S·√v, `summary.survfit`'s),
//! `lower` and `upper` (absent under `"none"`), `cumhaz` and `se.cumhaz`
//! (Nelson–Aalen), and `n`. Where R answers NA, NaN or Inf (W6) the cell is
//! NONE: `se.log` and `se` once n = d at a time, both bounds once S = 0,
//! and both bounds of a row with se 0 under `"arcsin"`, where R's
//! arithmetic gives NaN.
//!
//! **Arithmetic.** R's own order, operation for operation. The loop this
//! ports holds no `a·b + c`, so nothing is fused (Q70, D286): the
//! contractions clang makes in `survfitkm` are in its robust-variance and
//! Fleming–Harrington paths, which §S7 does not take. `survfit_confint` is R
//! code. Its `scale` is 1 (§S7): `std.low` is `std.err` under `"usual"`.
//!
//! **Cap** (§S10): n ≤ 10⁷, E111 before the work.

use std::collections::BTreeMap;

use bund2_api::{Error, Vm};
use bund2_value::{BundValue, STRING};

use super::super::dist::Family;
use super::super::mva::{groups, int, opts_map, unknown};
use super::super::operand::{WIDTH, domain, operands, real};
use super::super::refuse::Refusal;
use super::{aeq_surv, boolean, statuses, times};

/// The word.
const W: &str = "surv.km";

/// §S10's cap on n.
const N_CAP: u64 = 10_000_000;

/// `conf.type`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ConfType {
    Log,
    LogLog,
    Plain,
    Logit,
    Arcsin,
    None,
}

pub(super) struct Opts {
    pub groups: Option<BundValue>,
    pub conf_int: f64,
    pub conf_type: ConfType,
    pub timefix: bool,
}

fn read_opts(v: &BundValue) -> Result<Opts, Error> {
    let mut o = Opts {
        groups: None,
        conf_int: 0.95,
        conf_type: ConfType::Log,
        timefix: true,
    };
    for (k, x) in opts_map(W, v)? {
        match k.as_str() {
            "groups" => o.groups = Some(x.clone()),
            "conf.int" => {
                let c = real(W, k, x)?;
                if !(c > 0.0 && c < 1.0) {
                    return Err(domain(W, k, x.summary(WIDTH)));
                }
                o.conf_int = c;
            }
            "conf.type" => {
                let s = match x.as_str() {
                    Some(s) if x.dt() == STRING => s,
                    _ => return Err(domain(W, k, x.summary(WIDTH))),
                };
                o.conf_type = match s.as_str() {
                    "log" => ConfType::Log,
                    "log-log" => ConfType::LogLog,
                    "plain" => ConfType::Plain,
                    "logit" => ConfType::Logit,
                    "arcsin" => ConfType::Arcsin,
                    "none" => ConfType::None,
                    _ => return Err(domain(W, k, x.summary(WIDTH))),
                };
            }
            "timefix" => o.timefix = boolean(W, k, x)?,
            _ => return Err(unknown(W, k)),
        }
    }
    Ok(o)
}

/// One curve, R's columns.
#[derive(Debug, Default, Clone)]
pub(super) struct Curve {
    pub time: Vec<f64>,
    pub n_risk: Vec<f64>,
    pub n_event: Vec<f64>,
    pub n_censor: Vec<f64>,
    pub surv: Vec<f64>,
    /// √v, R's `std.err`: +∞ once n = d.
    pub std_err: Vec<f64>,
    pub cumhaz: Vec<f64>,
    pub std_chaz: Vec<f64>,
    pub n: usize,
}

/// `survfitkm` for one group, type 1 (KM with Nelson–Aalen), no weights,
/// ids, entry or reverse: `time` and `event` are the group's subjects.
pub(super) fn survfitkm(time: &[f64], event: &[bool]) -> Curve {
    let nused = time.len();
    // sort2 <- order(y[,1]): stable, ascending.
    let mut sort2: Vec<usize> = (0..nused).collect();
    sort2.sort_by(|a, b| {
        time[*a]
            .partial_cmp(&time[*b])
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    // utime: the sorted unique times.
    let mut dtime: Vec<f64> = sort2.iter().map(|i| time[*i]).collect();
    dtime.dedup_by(|a, b| a == b);
    let ntime = dtime.len();
    let (mut n0, mut n1v, mut n2v) = (vec![0.0; ntime], vec![0.0; ntime], vec![0.0; ntime]);
    // The counts, backwards (`survfitkm.c:162-206`). Every weight is 1, so
    // the weighted counts are the counts; every subject stands alone, so
    // every non-event is a censoring.
    let mut person2 = nused;
    let mut n1 = 0.0f64;
    for k in (0..ntime).rev() {
        let (mut n2, mut n3) = (0.0f64, 0.0f64);
        while person2 > 0 {
            let i2 = sort2[person2 - 1];
            if time[i2] < dtime[k] {
                break;
            }
            n1 += 1.0;
            if event[i2] {
                n2 += 1.0;
            } else {
                n3 += 1.0;
            }
            person2 -= 1;
        }
        n0[k] = n1;
        n1v[k] = n2;
        n2v[k] = n3;
    }
    // The estimates, forwards (`:215-257`), type 1.
    let mut nelson = 0.0f64;
    let mut km = 1.0f64;
    let (mut v1, mut v2) = (0.0f64, 0.0f64);
    let mut c = Curve {
        n: nused,
        ..Curve::default()
    };
    for i in 0..ntime {
        let d0 = n1v[i];
        let d1 = n1v[i];
        let nrisk = n0[i];
        if d0 > 0.0 && d1 > 0.0 {
            nelson += d1 / nrisk;
            v2 += d1 / (nrisk * nrisk);
        }
        c.cumhaz.push(nelson);
        c.std_chaz.push(v2.sqrt());
        if d0 > 0.0 && d1 > 0.0 {
            km *= (nrisk - d1) / nrisk;
            v1 += d1 / (nrisk * (nrisk - d1));
        }
        c.surv.push(km);
        c.std_err.push(v1.sqrt());
    }
    c.time = dtime;
    c.n_risk = n0;
    c.n_event = n1v;
    c.n_censor = n2v;
    c
}

/// R's `pmax`/`pmin` of two: NA or NaN in either is NaN.
fn pmax(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}

fn pmin(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}

/// R's NA for `ifelse(test, NA, p)`.
fn na_if(test: bool, p: f64) -> f64 {
    if test { f64::NAN } else { p }
}

/// `survfit_confint` (`survfit.R:338-383`), `logse` TRUE, `scale` 1,
/// `ulimit` TRUE, for one row: (lower, upper), NaN where R answers NA or
/// NaN.
pub(super) fn confint(p: f64, se: f64, zval: f64, t: ConfType) -> (f64, f64) {
    match t {
        ConfType::Plain => {
            let se2 = se * p * zval;
            (pmax(p - se2, 0.0), pmin(p + se2, 1.0))
        }
        ConfType::Log => {
            let xx = na_if(p == 0.0, p);
            let se2 = zval * se;
            let lower = if se == 0.0 { p } else { (xx.ln() - se2).exp() };
            let upper = if se == 0.0 { p } else { (xx.ln() + se2).exp() };
            (lower, pmin(upper, 1.0))
        }
        ConfType::LogLog => {
            let xx = na_if(p == 0.0 || p == 1.0, p);
            let se2 = zval * se / xx.ln();
            let lower = if se == 0.0 {
                p
            } else {
                (-((-xx.ln()).ln() - se2).exp()).exp()
            };
            let upper = if se == 0.0 {
                p
            } else {
                (-((-xx.ln()).ln() + se2).exp()).exp()
            };
            (lower, upper)
        }
        ConfType::Logit => {
            let xx = na_if(p == 0.0, p);
            let se2 = zval * se * (1.0 + xx / (1.0 - xx));
            let lower = if se == 0.0 {
                p
            } else {
                1.0 - 1.0 / (1.0 + ((p / (1.0 - p)).ln() - se2).exp())
            };
            let upper = if se == 0.0 {
                p
            } else {
                1.0 - 1.0 / (1.0 + ((p / (1.0 - p)).ln() + se2).exp())
            };
            (lower, upper)
        }
        ConfType::Arcsin => {
            let xx = na_if(p == 0.0, p);
            let se2 = 0.5 * zval * se * (xx / (1.0 - xx)).sqrt();
            let a = xx.sqrt().asin();
            let lo = pmax(0.0, a - se2).sin();
            let hi = pmin(std::f64::consts::FRAC_PI_2, a + se2).sin();
            (lo * lo, hi * hi)
        }
        ConfType::None => (f64::NAN, f64::NAN),
    }
}

/// A LIST whose non-finite cells are NONE (W6).
fn cells(xs: &[f64]) -> BundValue {
    BundValue::list(
        xs.iter()
            .map(|x| {
                if x.is_finite() {
                    BundValue::float(*x)
                } else {
                    BundValue::none()
                }
            })
            .collect(),
    )
}

fn counts(xs: &[f64]) -> BundValue {
    BundValue::list(xs.iter().map(|x| int(*x as usize)).collect())
}

/// One curve's MAP.
fn answer(c: &Curve, o: &Opts, zval: f64) -> BundValue {
    let mut m = BTreeMap::new();
    m.insert("time".to_string(), cells(&c.time));
    m.insert("n.risk".to_string(), counts(&c.n_risk));
    m.insert("n.event".to_string(), counts(&c.n_event));
    m.insert("n.censor".to_string(), counts(&c.n_censor));
    m.insert("surv".to_string(), cells(&c.surv));
    m.insert("se.log".to_string(), cells(&c.std_err));
    // summary.survfit's std.err: surv * std.err.
    let se: Vec<f64> = c.surv.iter().zip(&c.std_err).map(|(s, e)| s * e).collect();
    m.insert("se".to_string(), cells(&se));
    if o.conf_type != ConfType::None {
        let (lower, upper): (Vec<f64>, Vec<f64>) = c
            .surv
            .iter()
            .zip(&c.std_err)
            .map(|(p, e)| confint(*p, *e, zval, o.conf_type))
            .unzip();
        m.insert("lower".to_string(), cells(&lower));
        m.insert("upper".to_string(), cells(&upper));
    }
    m.insert("cumhaz".to_string(), cells(&c.cumhaz));
    m.insert("se.cumhaz".to_string(), cells(&c.std_chaz));
    m.insert("n".to_string(), int(c.n));
    BundValue::map(m)
}

/// `surv.km` (`time status opts -- MAP`).
pub(super) fn surv_km(vm: &mut dyn Vm) -> Result<(), Error> {
    let v = operands(vm, W, 3)?;
    let t = times(W, &v[0])?;
    let n = t.len();
    let status = statuses(W, &v[1], n)?;
    let o = read_opts(&v[2])?;
    let (group, levels) = match &o.groups {
        Some(g) => groups(W, "groups", "the times", g, n)?,
        None => (vec![0; n], Vec::new()),
    };
    if n as u64 > N_CAP {
        return Err(Refusal::Cap {
            what: format!("n = {n}"),
            cap: N_CAP,
        }
        .error(W));
    }
    // aeqSurv over the whole sample, before the groups (§S12 item 10).
    let t = if o.timefix { aeq_surv(&t) } else { t };
    // zval <- qnorm(1 - (1 - conf.int)/2, 0, 1)
    let zval = Family::Normal { mean: 0.0, sd: 1.0 }.quantile(W, 1.0 - (1.0 - o.conf_int) / 2.0)?;
    let ng = levels.len().max(1);
    let mut curves = Vec::with_capacity(ng);
    for g in 0..ng {
        let (gt, ge): (Vec<f64>, Vec<bool>) = (0..n)
            .filter(|i| group[*i] == g)
            .map(|i| (t[i], status[i]))
            .unzip();
        curves.push(answer(&survfitkm(&gt, &ge), &o, zval));
    }
    let mut m = BTreeMap::new();
    m.insert("levels".to_string(), BundValue::list(levels));
    m.insert("curves".to_string(), BundValue::list(curves));
    vm.push(BundValue::map(m));
    Ok(())
}
