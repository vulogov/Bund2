// SPDX-License-Identifier: GPL-2.0-or-later
// Ports the survival package 3.8-12's survdiff k-sample test
// (R/survdiff.R:63-100), survdiff.fit (R/survdiff.fit.R:6-41) and survdiff2
// (src/survdiff2.c:5-92). survival is LGPL-2-or-later; section 3 of the
// LGPL was applied, so this port is under the GNU GPL (RFC-0021 W14).

//! RFC-0021 §S8: `stat.test.logrank` (`time status groups opts -- MAP`),
//! `survdiff`'s k-sample test, the log-rank test at ρ = 0 and Fleming and
//! Harrington's G^ρ test otherwise.
//!
//! **Operands:** `time` and `status` as §S1 reads them; `groups`, a LIST of
//! labels read by `mva`'s `groups`, one per subject. Fewer than two groups
//! is E101 naming `groups` (`survdiff.fit.R:11`).
//!
//! **Options:** `rho`, a finite number, default 0; `strata`, a LIST of
//! labels, each stratum its own risk sets (`survdiff2.c:27-91`), read as
//! `groups` is and named `strata`; `timefix`, a BOOLEAN, default true. Each
//! is checked whenever given; any other key is E101.
//!
//! **The answer:** `statistic`, `df` and `p` (the upper tail); `method`,
//! "Log-rank test" at ρ = 0, else "Fleming-Harrington G^rho test"; `levels`,
//! the groups' labels; `n`, the subjects per group; `observed` and
//! `expected` per group, weighted under ρ ≠ 0 and summed over the strata in
//! their order (`survdiff.R:80-87`); `var`, the covariance MATRIX.
//!
//! **The statistic** (`survdiff.R:88-98`): over the groups with expected
//! deaths above 0, all but the first, (O − E)ᵀV⁻¹(O − E) by R's `solve`,
//! whose E106 is R's stop. Fewer than two such groups answers `statistic`
//! 0, `df` 0 and `p` 1: R's own answer for one (D283 choice 8), and for none
//! where R answers `df` −1 and p NaN (D284 choice 1).
//!
//! **Arithmetic.** `survdiff2`'s own order, operation for operation. The
//! owner's `survival.so` contracts one `a·b + c` in it, the observed
//! deaths' `obs += status·wt` (`survdiff2.c:67`, an `fmadd` in
//! `_survdiff2`), and it is fused here as D286 rules (Q70). `pow` is the
//! platform's. A statistic, count or variance that is not finite, which
//! only a large negative ρ reaches (S(t−)^ρ overflowing), is E114, the
//! family's rule for an answer that is not a finite FLOAT (B12).
//!
//! **Caps** (§S10), E111 before the work: n ≤ 10⁷; deaths·g² ≤ 10⁹, the
//! deaths counted as the events, which bound the distinct death times at
//! which the covariance is updated (`survdiff2.c:79-86`); g·strata ≤ 10⁷,
//! the `observed` and `expected` cells (`survdiff.fit.R:31-32`).

use std::collections::BTreeMap;

use bund2_api::{Error, Vm};
use bund2_value::BundValue;
use nalgebra::DMatrix;

use super::super::infer::chisq_p;
use super::super::mva::{groups, int, opts_map, unknown};
use super::super::operand::{domain, finite, operands, real};
use super::super::optim::minimise::matrix;
use super::super::refuse::Refusal;
use super::super::ts::solve;
use super::{aeq_surv, boolean, statuses, times};

/// The word.
const W: &str = "stat.test.logrank";

/// §S10's caps.
const N_CAP: u64 = 10_000_000;
const DEATH_CAP: u64 = 1_000_000_000;
const CELL_CAP: u64 = 10_000_000;

struct Opts {
    rho: f64,
    strata: Option<BundValue>,
    timefix: bool,
}

fn read_opts(v: &BundValue) -> Result<Opts, Error> {
    let mut o = Opts {
        rho: 0.0,
        strata: None,
        timefix: true,
    };
    for (k, x) in opts_map(W, v)? {
        match k.as_str() {
            "rho" => o.rho = real(W, k, x)?,
            "strata" => o.strata = Some(x.clone()),
            "timefix" => o.timefix = boolean(W, k, x)?,
            _ => return Err(unknown(W, k)),
        }
    }
    Ok(o)
}

/// `survdiff2`'s outputs: `obs` and `exp` by group within stratum,
/// `ngroup·nstrat`, and `var`, `ngroup²` by columns.
#[derive(Debug)]
pub(super) struct Diff {
    pub obs: Vec<f64>,
    pub exp: Vec<f64>,
    pub var: Vec<f64>,
}

/// `survdiff2` (`survdiff2.c:5-92`) on subjects sorted by stratum, time and
/// descending status: `status` 0 or 1, `group` 0-based, `last` true at
/// each stratum's last subject.
pub(super) fn survdiff2(
    ngroup: usize,
    nstrat: usize,
    rho: f64,
    time: &[f64],
    status: &[f64],
    group: &[usize],
    last: &[bool],
) -> Diff {
    let ntot = time.len();
    let mut var = vec![0.0f64; ngroup * ngroup];
    let mut obs = vec![0.0f64; nstrat * ngroup];
    let mut exp = vec![0.0f64; nstrat * ngroup];
    let mut risk = vec![0.0f64; ngroup];
    let mut kaplan = vec![0.0f64; ntot];
    let (mut istart, mut koff) = (0usize, 0usize);
    while istart < ntot {
        risk.iter_mut().for_each(|r| *r = 0.0);
        // The last subject of this stratum.
        let mut i = istart;
        while i < ntot && !last[i] {
            i += 1;
        }
        let n = (i + 1).min(ntot);
        // The Kaplan–Meier, left-continuous, only under ρ ≠ 0 (`:40-53`).
        if rho != 0.0 {
            let mut km = 1.0f64;
            let mut i = istart;
            while i < n {
                kaplan[i] = km;
                let nrisk = (n - i) as f64;
                let mut deaths = status[i];
                let mut j = i + 1;
                while j < n && time[j] == time[i] {
                    kaplan[j] = km;
                    deaths += status[j];
                    j += 1;
                }
                km = km * (nrisk - deaths) / nrisk;
                i = j;
            }
        }
        // The test, backwards (`:58-88`).
        let mut i = n;
        while i > istart {
            let top = i - 1;
            let mut wt = if rho == 0.0 {
                1.0
            } else {
                kaplan[top].powf(rho)
            };
            let mut deaths = 0.0f64;
            let mut j = i;
            while j > istart && time[j - 1] == time[top] {
                let s = j - 1;
                let k = group[s];
                deaths += status[s];
                risk[k] += 1.0;
                // D286: clang contracts obs[k + koff] += status[j]*wt.
                obs[k + koff] = status[s].mul_add(wt, obs[k + koff]);
                j -= 1;
            }
            // i = j + 1, and the for's i-- leaves the next time's top at j.
            let nrisk = (n - j) as f64;
            i = j;
            if deaths > 0.0 {
                for k in 0..ngroup {
                    exp[k + koff] += wt * deaths * risk[k] / nrisk;
                }
                // Only one subject, so no variance (`:76`).
                if nrisk == 1.0 {
                    continue;
                }
                let mut kk = 0usize;
                wt *= wt;
                for j in 0..ngroup {
                    let tmp = wt * deaths * risk[j] * (nrisk - deaths) / (nrisk * (nrisk - 1.0));
                    var[kk + j] += tmp;
                    for r in &risk {
                        var[kk] -= tmp * r / nrisk;
                        kk += 1;
                    }
                }
            }
        }
        istart = n;
        koff += ngroup;
    }
    Diff { obs, exp, var }
}

/// `survdiff.fit` (`survdiff.fit.R:15-34`): the stable order by stratum,
/// time and descending status, each stratum's last subject marked, then
/// `survdiff2`.
pub(super) fn survdiff_fit(
    time: &[f64],
    event: &[bool],
    group: &[usize],
    ngroup: usize,
    strat: &[usize],
    nstrat: usize,
    rho: f64,
) -> Diff {
    let n = time.len();
    // ord <- order(strat, y[,1], -y[,2]): stable.
    let mut ord: Vec<usize> = (0..n).collect();
    ord.sort_by(|a, b| {
        strat[*a]
            .cmp(&strat[*b])
            .then(
                time[*a]
                    .partial_cmp(&time[*b])
                    .unwrap_or(std::cmp::Ordering::Equal),
            )
            .then(event[*b].cmp(&event[*a]))
    });
    // strat2 <- c(1*(diff(strat[ord])!=0), 1)
    let last: Vec<bool> = (0..n)
        .map(|i| i + 1 == n || strat[ord[i + 1]] != strat[ord[i]])
        .collect();
    let t: Vec<f64> = ord.iter().map(|i| time[*i]).collect();
    let s: Vec<f64> = ord.iter().map(|i| f64::from(u8::from(event[*i]))).collect();
    let g: Vec<usize> = ord.iter().map(|i| group[*i]).collect();
    survdiff2(ngroup, nstrat, rho, &t, &s, &g, &last)
}

/// The test's statistic and df (`survdiff.R:80-98`), summing `obs` and
/// `exp` over the strata: (statistic, df, observed, expected).
pub(super) fn statistic(
    d: &Diff,
    ngroup: usize,
    nstrat: usize,
) -> Result<(f64, usize, Vec<f64>, Vec<f64>), Error> {
    // apply(fit$observed, 1, sum): each group's cells in the strata's order.
    let sum = |x: &[f64]| -> Vec<f64> {
        (0..ngroup)
            .map(|g| {
                if nstrat == 1 {
                    x[g]
                } else {
                    (0..nstrat).fold(0.0, |acc, s| acc + x[g + s * ngroup])
                }
            })
            .collect()
    };
    let (otmp, etmp) = (sum(&d.obs), sum(&d.exp));
    // df <- (etmp > 0): the groups with expected deaths.
    let keep: Vec<usize> = (0..ngroup).filter(|g| etmp[*g] > 0.0).collect();
    if keep.len() < 2 {
        // "No test, actually", answered as D283 choice 8 and D284 choice 1.
        return Ok((0.0, 0, otmp, etmp));
    }
    let rest = &keep[1..];
    let m = rest.len();
    let temp2 = DMatrix::from_fn(m, 1, |a, _| otmp[rest[a]] - etmp[rest[a]]);
    let vv = DMatrix::from_fn(m, m, |a, b| d.var[rest[a] + rest[b] * ngroup]);
    let x = solve(W, &vv, &temp2)?;
    // chi <- sum(solve(vv, temp2) * temp2)
    let chi = (0..m).fold(0.0, |acc, a| acc + x[(a, 0)] * temp2[(a, 0)]);
    Ok((chi, keep.len() - 1, otmp, etmp))
}

/// A LIST of FLOATs, each finite or E114 naming `what`.
fn floats(what: &str, xs: &[f64]) -> Result<BundValue, Error> {
    let mut out = Vec::with_capacity(xs.len());
    for x in xs {
        out.push(BundValue::float(finite(W, *x, || what.into())?));
    }
    Ok(BundValue::list(out))
}

/// `stat.test.logrank` (`time status groups opts -- MAP`).
pub(super) fn stat_test_logrank(vm: &mut dyn Vm) -> Result<(), Error> {
    let v = operands(vm, W, 4)?;
    let t = times(W, &v[0])?;
    let n = t.len();
    let status = statuses(W, &v[1], n)?;
    let (group, levels) = groups(W, "groups", "the times", &v[2], n)?;
    let o = read_opts(&v[3])?;
    let (strat, nstrat) = match &o.strata {
        Some(s) => {
            let (idx, labels) = groups(W, "strata", "the times", s, n)?;
            (idx, labels.len())
        }
        None => (vec![0; n], 1),
    };
    let ngroup = levels.len();
    if ngroup < 2 {
        return Err(domain(
            W,
            "groups",
            "one group, where the test needs two or more".into(),
        ));
    }
    let cap = |what: String, cap: u64| Err(Refusal::Cap { what, cap }.error(W));
    if n as u64 > N_CAP {
        return cap(format!("n = {n}"), N_CAP);
    }
    let deaths = status.iter().filter(|s| **s).count() as u64;
    let g = ngroup as u64;
    if deaths.saturating_mul(g).saturating_mul(g) > DEATH_CAP {
        return cap(format!("deaths·g² = {deaths}·{g}²"), DEATH_CAP);
    }
    if g.saturating_mul(nstrat as u64) > CELL_CAP {
        return cap(format!("g·strata = {g}·{nstrat}"), CELL_CAP);
    }
    // aeqSurv over the whole sample, before groups or strata are used
    // (§S12 item 10).
    let t = if o.timefix { aeq_surv(&t) } else { t };
    let d = survdiff_fit(&t, &status, &group, ngroup, &strat, nstrat, o.rho);
    let (chi, df, observed, expected) = statistic(&d, ngroup, nstrat)?;
    let p = if df == 0 {
        1.0
    } else {
        chisq_p(W, finite(W, chi, || "the statistic".into())?, df as f64)?
    };
    let var: Vec<Vec<f64>> = (0..ngroup)
        .map(|r| (0..ngroup).map(|c| d.var[r + c * ngroup]).collect())
        .collect();
    for x in var.iter().flatten() {
        finite(W, *x, || "the variance".into())?;
    }
    let mut counts = vec![0usize; ngroup];
    for g in &group {
        counts[*g] += 1;
    }
    let mut m = BTreeMap::new();
    m.insert(
        "statistic".to_string(),
        BundValue::float(finite(W, chi, || "the statistic".into())?),
    );
    m.insert("df".to_string(), BundValue::float(df as f64));
    m.insert("p".to_string(), BundValue::float(p));
    let method = if o.rho == 0.0 {
        "Log-rank test"
    } else {
        "Fleming-Harrington G^rho test"
    };
    m.insert("method".to_string(), BundValue::str(method));
    m.insert("levels".to_string(), BundValue::list(levels));
    m.insert(
        "n".to_string(),
        BundValue::list(counts.into_iter().map(int).collect()),
    );
    m.insert("observed".to_string(), floats("the observed", &observed)?);
    m.insert("expected".to_string(), floats("the expected", &expected)?);
    m.insert("var".to_string(), matrix(var));
    vm.push(BundValue::map(m));
    Ok(())
}
