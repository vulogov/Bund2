// SPDX-License-Identifier: GPL-2.0-or-later
// Ports MASS 7.3-66's glmmPQL (R/glmmPQL.R:17-120): its start from glm's
// fit (:70-74), the loop of linear mixed fits under varFixed(~invwt) by ML
// (:85, :88, :93-106), the stopping test (:99), the updates of the working
// response and weights (:100-104), the offset added to the fitted values
// (:111-113) and logLik.glmmPQL's df (:159-169). MASS is GPL-2 | GPL-3.

//! RFC-0023 §S2, §S3: `fit.glmm` (`frame response fixed random opts --
//! fit`), a generalised linear mixed model by penalised quasi-likelihood,
//! as MASS's `glmmPQL` fits one under `lmeControl(opt = "optim", msTol =
//! 1e-12)`.
//!
//! **Operands** are `fit.lme`'s (RFC-0022 §S2). **Options** (§S2):
//! `family` (`"binomial"`, the default, or `"poisson"`), `link` (a link
//! `fit.glm` takes for the family, its canonical one by default),
//! `weights` and `offset` (columns' names, as `model.matrix` reads them),
//! `niter` (an INTEGER ≥ 1, 10), and `fit.lme`'s `maxit`, `reltol`,
//! `niter.em`, `na` and `intercept`. `method` is E101: PQL fits by ML.
//!
//! **The fit** (§S3): the rows as `fit.lme`'s, the weights' and offset's
//! columns among those read; the start, `fit.glm`'s IRLS under
//! `family.c`'s `logit` (Y14 A); then at most `niter` linear mixed fits of
//! z under the fixed variance weights 1/√|1/W|, each from a fresh start,
//! stopping when Σ(η − η_old)² < 10⁻⁶·Ση², each sum left to right over
//! the rows in the frame's order, unfused. A finite W < 0 is fitted by
//! √|W|, as R fits it (D296). Reaching `niter` answers the last fit, with
//! `converged` false (Y6).
//!
//! **The answer** is the last linear mixed fit's, `fit.lme`'s keys, with
//! `loglik`, `aic` and `bic` NONE (Y5), `fitted` with the offset added,
//! and `mu`, `family`, `link`, `pql.iterations` and `converged` added.
//!
//! **Refusals**: E101 for an operand or option; `fit.glm`'s for the start;
//! `fit.lme`'s for each linear mixed fit; E111 where `niter`·`niter.em`
//! exceeds `CALL_CAP`, before any work, and where one count of every fit's
//! EM iterations and objective calls does; E114 for a μ, μ′(η), V(μ), z or
//! W that is not finite. Each names `fit.glmm`.

use std::collections::BTreeMap;

use bund2_api::{Error, Vm};
use bund2_value::{BundValue, INTEGER, STRING};

use super::super::frame::opts::Missing;
use super::super::model::glm::{self, Family, Link, PqlLink};
use super::super::mva::{opts_map, unknown};
use super::super::operand::{WIDTH, domain, operands};
use super::super::optim::minimise::CALL_CAP;
use super::super::optim::{count, positive};
use super::super::refuse::Refusal;
use super::lme::{self, Prior};

const W: &str = "fit.glmm";

/// `glmmPQL`'s `niter` (`glmmPQL.R:18`).
const NITER: u64 = 10;

/// `glmmPQL`'s stopping test's factor (`glmmPQL.R:99`).
const TOL: f64 = 1e-6;

/// The options.
struct Opts {
    family: Family,
    link: Link,
    weights: Option<String>,
    offset: Option<String>,
    niter: u64,
    lme: lme::Opts,
}

fn read_opts(v: &BundValue) -> Result<Opts, Error> {
    let mut family = Family::Binomial;
    let mut link: Option<(String, BundValue)> = None;
    let mut weights = None;
    let mut offset = None;
    let mut niter = NITER;
    let mut o = lme::Opts::defaults();
    // PQL fits by ML (glmmPQL.R:85).
    o.reml = false;
    for (k, x) in opts_map(W, v)? {
        let bad = || domain(W, k, x.summary(WIDTH));
        let text = || x.as_str().filter(|_| x.dt() == STRING);
        match k.as_str() {
            "family" => {
                family = match text().as_deref() {
                    Some("binomial") => Family::Binomial,
                    Some("poisson") => Family::Poisson,
                    _ => return Err(bad()),
                }
            }
            "link" => match text() {
                Some(l) => link = Some((l, x.clone())),
                None => return Err(bad()),
            },
            "weights" | "offset" => {
                let name = text().filter(|s| !s.is_empty()).ok_or_else(bad)?;
                if k == "weights" {
                    weights = Some(name);
                } else {
                    offset = Some(name);
                }
            }
            "niter" => niter = count(W, k, x)?,
            "method" => {
                return Err(domain(
                    W,
                    k,
                    format!("{}: PQL fits by ML", x.summary(WIDTH)),
                ));
            }
            "na" => {
                o.missing = match text().as_deref() {
                    Some("refuse") => Missing::Refuse,
                    Some("omit") => Missing::Omit,
                    _ => return Err(bad()),
                }
            }
            "intercept" => o.intercept = lme::boolean(W, k, x)?,
            "maxit" => o.maxit = count(W, k, x)?,
            "reltol" => o.reltol = positive(W, k, x)?,
            "niter.em" => {
                o.niter_em = match x.unboxed() {
                    BundValue::Int(i, _) if x.dt() == INTEGER && *i >= 0 => i.unsigned_abs(),
                    _ => return Err(bad()),
                }
            }
            _ => return Err(unknown(W, k)),
        }
    }
    // The link, read against the family whichever key came first.
    let link = match link {
        None => family.canonical(),
        Some((l, x)) => Link::parse(&l)
            .filter(|l| family.links().contains(l))
            .ok_or_else(|| {
                domain(
                    W,
                    "link",
                    format!("{}: not a {} link", x.summary(WIDTH), family.name()),
                )
            })?,
    };
    Ok(Opts {
        family,
        link,
        weights,
        offset,
        niter,
        lme: o,
    })
}

/// `fit.glmm` (`frame response fixed random opts -- fit`).
pub(crate) fn fit_glmm(vm: &mut dyn Vm) -> Result<(), Error> {
    let v = operands(vm, W, 5)?;
    let [frame_v, response_v, fixed_v, random_v, opts_v] = v.as_slice() else {
        return Err(Error::internal(format!(
            "{W}: five operands were pulled and {} are held",
            v.len()
        )));
    };
    let o = read_opts(opts_v)?;
    let mut calls: u64 = 0;
    let answer = fit([frame_v, response_v, fixed_v, random_v], &o, &mut calls)?;
    vm.push(answer);
    Ok(())
}

/// §S3 steps 1 and 2: the rows and the coding, then the start.
fn begin(ops: [&BundValue; 4], o: &Opts) -> Result<(lme::Model, glm::Start), Error> {
    let prior = Prior {
        weights: o.weights.as_deref(),
        offset: o.offset.as_deref(),
    };
    let m = lme::prepare(W, ops, &o.lme, prior)?;
    let start = glm::pql_start(
        W,
        m.fixed(),
        &m.xnames,
        &m.y,
        &m.weights,
        &m.offset,
        o.family,
        o.link,
    )?;
    Ok((m, start))
}

/// A plain left-to-right sum of squares, as R's `rsum` adds `x^2`
/// (`summary.c:152-170`), unfused.
fn sum_squares(xs: impl Iterator<Item = f64>) -> f64 {
    let mut s = 0.0f64;
    for x in xs {
        s += x * x;
    }
    s
}

/// The fit, every refusal naming `fit.glmm`; `calls` is the one count of
/// every fit's EM iterations and objective calls against `CALL_CAP`.
fn fit(ops: [&BundValue; 4], o: &Opts, calls: &mut u64) -> Result<BundValue, Error> {
    // niter·niter.em above the cap, before any work (§S3, [author 10]).
    if u128::from(o.niter) * u128::from(o.lme.niter_em) > u128::from(CALL_CAP) {
        return Err(Refusal::Cap {
            what: format!(
                "{} PQL iterations of {} EM iterations",
                o.niter, o.lme.niter_em
            ),
            cap: CALL_CAP,
        }
        .error(W));
    }
    let (m, start) = begin(ops, o)?;
    let link = PqlLink(o.link);
    let mut eta_old = start.eta;
    let mut z = start.z;
    let mut wz = start.w;
    let mut done = None;
    let mut converged = false;
    let mut fits: u64 = 0;
    // Steps 3 to 5.
    for _ in 0..o.niter {
        let invwt: Vec<f64> = wz.iter().map(|w| 1.0 / w).collect();
        let a = m.run(W, &o.lme, &z, Some(&invwt), calls)?;
        fits += 1;
        let eta: Vec<f64> = a
            .fitted
            .iter()
            .zip(&m.offset)
            .map(|(f, off)| f.last().copied().unwrap_or(0.0) + off)
            .collect();
        let moved = sum_squares(eta.iter().zip(&eta_old).map(|(e, d)| e - d));
        let size = sum_squares(eta.iter().copied());
        if moved < TOL * size {
            converged = true;
            done = Some((a, eta));
            break;
        }
        // The update (glmmPQL.R:100-104).
        for (i, e) in eta.iter().enumerate() {
            let row = m.frame_row(i);
            let mu = link.inverse(*e);
            let d = link.mu_eta(*e);
            let var = o.family.variance(mu);
            let zi = (e + (m.y[i] - mu) / d) - m.offset[i];
            let wi = m.weights[i] * (d * d) / var;
            for (what, x) in [
                ("μ", mu),
                ("dμ/dη", d),
                ("V(μ)", var),
                ("the working response", zi),
                ("the working weight", wi),
            ] {
                if !x.is_finite() {
                    return Err(Refusal::Overflow {
                        expression: format!("{what} at row {row}"),
                    }
                    .error(W));
                }
            }
            z[i] = zi;
            wz[i] = wi;
        }
        eta_old = eta.clone();
        done = Some((a, eta));
    }
    let Some((a, eta)) = done else {
        return Err(Error::internal(format!(
            "{W}: niter is at least 1 and no linear mixed fit was made"
        )));
    };
    answer(&m, o, a, &eta, fits, converged)
}

/// The last linear mixed fit's answer, as `glmmPQL` returns it (§S3).
fn answer(
    m: &lme::Model,
    o: &Opts,
    a: lme::Answer,
    eta: &[f64],
    fits: u64,
    converged: bool,
) -> Result<BundValue, Error> {
    let mut map: BTreeMap<String, BundValue> = a.map;
    // logLik.glmmPQL's NA (glmmPQL.R:110, :159-169); df.loglik is kept.
    for k in ["loglik", "aic", "bic"] {
        map.insert(k.to_string(), BundValue::none());
    }
    // The offset added to every level's fitted values (:113).
    let fitted: Vec<Vec<f64>> = a
        .fitted
        .iter()
        .zip(&m.offset)
        .map(|(row, off)| row.iter().map(|f| f + off).collect())
        .collect();
    for row in &fitted {
        lme::finite(W, "the fitted values", row)?;
    }
    let mu: Vec<f64> = eta.iter().map(|e| PqlLink(o.link).inverse(*e)).collect();
    lme::finite(W, "μ", &mu)?;
    map.insert(
        "fitted".to_string(),
        BundValue::matrix(
            fitted
                .iter()
                .map(|r| r.iter().map(|x| BundValue::float(*x)).collect())
                .collect(),
        ),
    );
    map.insert(
        "mu".to_string(),
        BundValue::list(mu.iter().map(|x| BundValue::float(*x)).collect()),
    );
    map.insert("family".to_string(), BundValue::str(o.family.name()));
    map.insert("link".to_string(), BundValue::str(o.link.name()));
    map.insert(
        "pql.iterations".to_string(),
        BundValue::int(i64::try_from(fits).unwrap_or(i64::MAX)),
    );
    map.insert("converged".to_string(), BundValue::boolean(converged));
    Ok(BundValue::map(map))
}

#[cfg(test)]
mod tests;
