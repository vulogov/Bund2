// SPDX-License-Identifier: GPL-2.0-or-later
// Ports the survival package 3.8-12's coxph setup (R/coxph.R:476-523,
// :554-562, :657-666), coxph.fit (R/coxph.fit.R:1-125), coxfit6
// (src/coxfit6.c:68-459), cholesky2 (src/cholesky2.c:24-59), chsolve2
// (src/chsolve2.c:17-43), chinv2 (src/chinv2.c:16-55), coxph.wtest and
// coxph_wtest (R/coxph.wtest.R, src/coxph_wtest.c:7-34) and
// summary.coxph's tests (R/summary.coxph.R:1-57). survival is
// LGPL-2-or-later; section 3 of the LGPL was applied, so this port is
// under the GNU GPL (RFC-0021 W14).

//! RFC-0021 §S9: `surv.cox` (`design status opts -- fit`), `coxph` for
//! right-censored data.
//!
//! **Operands:** `design`, `model.matrix`'s MAP, read by `design::check`,
//! whose `y` is the time, with an intercept (`spec.intercept`) that is
//! dropped and no row dropped (`dropped` 0), each else E101 naming
//! `design`; `status`, as §S1 reads it, one per row.
//!
//! **Options:** `ties`, `"efron"` (default) or `"breslow"`; `strata`, a
//! LIST of labels; `init`, a LIST of k finite numbers; `eps` (10⁻⁹),
//! `toler.chol` (ε^0.75), each a number above 0; `iter.max`, an INTEGER
//! from 0 (default 20); `conf.level` in (0, 1) (0.95); `timefix` (true).
//! Each is checked whenever given; any other key is E101.
//!
//! **The answer:** `coef`, `names`, `se`, `z`, `p`, `hr`, `lower`, `upper`,
//! `vcov`, `loglik` [ℓ(init), ℓ(β̂)], `lr`, `wald` and `score` (each a MAP
//! of `statistic`, `df` and `p`, all relative to `init`), `iter`, `n`,
//! `nevent`, `means` and `ties`. A design of the intercept alone is the
//! null model: `loglik` [ℓ(0)], `n`, `nevent` and `ties` (D283 choice 9).
//!
//! **Refusals, in order** (§S9): the operands and options; the caps; an
//! offset whose `exp` is not finite (E101 `design`) and `init`'s overflow
//! check (E101 `init`); no events (E101 `status`); a log-likelihood at
//! `init` that is not finite (E114, D284 choice 4); then after the fit,
//! out of iterations at `iter.max` above 1 (E110), a zero diagonal of the
//! variance (E106 naming the column, D283 choice 14 and D285), and a
//! coefficient that "may be infinite" (E101 naming the column). Any other
//! value that is not finite is E114 (B12).
//!
//! **Arithmetic.** `coxfit6`'s own order, operation for operation, fused
//! where the owner's `survival.so` fuses (D286, Q70): `otool -tV` shows 4
//! scalar contractions in `_coxfit6` (`coxfit6.c:164`, `:171`, `:203`,
//! `:275`), 13 in `_coxfit6_iter` (`:380`, `:386`, `:388`, `:395`, `:398`,
//! `:399`, `:401`, and the subtractions at `:411`, `:416`, `:419`, `:434`,
//! `:438`, `:441`), 2 in each of `_cholesky2` (`:53`, `:54`), `_chsolve2`
//! (`:28`, `:39`) and `_chinv2` (`:31`, `:51`), and 1 in `_coxph_wtest`
//! (`:28`), each line read from the same files compiled with R's `CC` and
//! `CFLAGS` and `-g`. Each fused line is marked `D286`. `exp` and `log`
//! are the platform's.
//!
//! **Caps** (§S10), E111 before the work: k ≤ 1000; `iter.max` ≤ 1000;
//! (`iter.max` + 1)·n·k² ≤ 10¹⁰.

use std::collections::BTreeMap;

use bund2_api::{Error, Vm};
use bund2_value::{BundValue, INTEGER, LIST, STRING};

use super::super::dist::Family;
use super::super::frame::render;
use super::super::infer::chisq_p;
use super::super::model::design::{self, Design};
use super::super::mva::{groups, int, opts_map, unknown};
use super::super::operand::{WIDTH, domain, operands, real};
use super::super::refuse::Refusal;
use super::super::ts::real_mean;
use super::{aeq_surv, boolean, statuses};

/// The word.
const W: &str = "surv.cox";

/// §S10's caps.
const K_CAP: u64 = 1000;
const ITER_CAP: u64 = 1000;
const WORK_CAP: u64 = 10_000_000_000;

/// `ties`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Ties {
    Efron,
    Breslow,
}

impl Ties {
    fn name(self) -> &'static str {
        match self {
            Ties::Efron => "efron",
            Ties::Breslow => "breslow",
        }
    }
}

struct Opts {
    ties: Ties,
    strata: Option<BundValue>,
    init: Option<Vec<f64>>,
    eps: f64,
    toler_chol: f64,
    iter_max: u64,
    conf_level: f64,
    timefix: bool,
}

fn positive(k: &str, x: &BundValue) -> Result<f64, Error> {
    let v = real(W, k, x)?;
    if v > 0.0 {
        Ok(v)
    } else {
        Err(domain(W, k, x.summary(WIDTH)))
    }
}

fn read_opts(v: &BundValue) -> Result<Opts, Error> {
    let mut o = Opts {
        ties: Ties::Efron,
        strata: None,
        init: None,
        eps: 1e-9,
        toler_chol: f64::EPSILON.powf(0.75),
        iter_max: 20,
        conf_level: 0.95,
        timefix: true,
    };
    for (k, x) in opts_map(W, v)? {
        match k.as_str() {
            "ties" => {
                o.ties = match x.as_str() {
                    Some(s) if x.dt() == STRING && s == "efron" => Ties::Efron,
                    Some(s) if x.dt() == STRING && s == "breslow" => Ties::Breslow,
                    _ => return Err(domain(W, k, x.summary(WIDTH))),
                }
            }
            "strata" => o.strata = Some(x.clone()),
            "init" => {
                let items = match x.as_list() {
                    Some(xs) if x.dt() == LIST => xs,
                    _ => return Err(domain(W, k, x.summary(WIDTH))),
                };
                let mut init = Vec::with_capacity(items.len());
                for c in items.iter() {
                    init.push(real(W, k, c)?);
                }
                o.init = Some(init);
            }
            "eps" => o.eps = positive(k, x)?,
            "toler.chol" => o.toler_chol = positive(k, x)?,
            "iter.max" => {
                o.iter_max = match x.unboxed() {
                    BundValue::Int(i, _) if x.dt() == INTEGER && *i >= 0 => *i as u64,
                    _ => return Err(domain(W, k, x.summary(WIDTH))),
                }
            }
            "conf.level" => {
                let c = real(W, k, x)?;
                if !(c > 0.0 && c < 1.0) {
                    return Err(domain(W, k, x.summary(WIDTH)));
                }
                o.conf_level = c;
            }
            "timefix" => o.timefix = boolean(W, k, x)?,
            _ => return Err(unknown(W, k)),
        }
    }
    Ok(o)
}

// `cholesky2`, `chsolve2` and `chinv2`, on C's ragged arrays: `m[a][b]` is
// C's `matrix[a][b]`.

/// `cholesky2` (`cholesky2.c:24-59`): the rank, negated when a pivot is
/// below −8ε.
#[expect(clippy::needless_range_loop, reason = "cholesky2.c's index form")]
pub(super) fn cholesky2(m: &mut [Vec<f64>], n: usize, toler: f64) -> i64 {
    let mut nonneg = 1i64;
    let mut eps = 0.0f64;
    for i in 0..n {
        if m[i][i] > eps {
            eps = m[i][i];
        }
        for j in (i + 1)..n {
            m[j][i] = m[i][j];
        }
    }
    if eps == 0.0 {
        eps = toler;
    } else {
        eps *= toler;
    }
    let mut rank = 0i64;
    for i in 0..n {
        let pivot = m[i][i];
        if !pivot.is_finite() || pivot < eps {
            m[i][i] = 0.0;
            if pivot < -8.0 * eps {
                nonneg = -1;
            }
        } else {
            rank += 1;
            for j in (i + 1)..n {
                let temp = m[j][i] / pivot;
                m[j][i] = temp;
                // D286: matrix[j][j] -= temp*temp*pivot.
                m[j][j] = (-(temp * temp)).mul_add(pivot, m[j][j]);
                for k in (j + 1)..n {
                    // D286: matrix[k][j] -= temp*matrix[k][i].
                    m[k][j] = (-temp).mul_add(m[k][i], m[k][j]);
                }
            }
        }
    }
    rank * nonneg
}

/// `chsolve2` (`chsolve2.c:17-43`): `y` replaced by y·A⁻¹.
pub(super) fn chsolve2(m: &[Vec<f64>], n: usize, y: &mut [f64]) {
    for i in 0..n {
        let mut temp = y[i];
        for j in 0..i {
            // D286: temp -= y[j]*matrix[i][j].
            temp = (-y[j]).mul_add(m[i][j], temp);
        }
        y[i] = temp;
    }
    for i in (0..n).rev() {
        if m[i][i] == 0.0 {
            y[i] = 0.0;
        } else {
            let mut temp = y[i] / m[i][i];
            for j in (i + 1)..n {
                // D286: temp -= y[j]*matrix[j][i].
                temp = (-y[j]).mul_add(m[j][i], temp);
            }
            y[i] = temp;
        }
    }
}

/// `chinv2` (`chinv2.c:16-55`): the inverse from the Cholesky factors.
#[expect(clippy::needless_range_loop, reason = "chinv2.c's index form")]
pub(super) fn chinv2(m: &mut [Vec<f64>], n: usize) {
    for i in 0..n {
        if m[i][i] > 0.0 {
            m[i][i] = 1.0 / m[i][i];
            for j in (i + 1)..n {
                m[j][i] = -m[j][i];
                for k in 0..i {
                    // D286: matrix[j][k] += matrix[j][i]*matrix[i][k].
                    m[j][k] = m[j][i].mul_add(m[i][k], m[j][k]);
                }
            }
        }
    }
    for i in 0..n {
        if m[i][i] == 0.0 {
            for j in 0..i {
                m[j][i] = 0.0;
            }
            for j in i..n {
                m[i][j] = 0.0;
            }
        } else {
            for j in (i + 1)..n {
                let temp = m[j][i] * m[j][j];
                if j != i {
                    m[i][j] = temp;
                }
                for k in i..j {
                    // D286: matrix[i][k] += temp*matrix[j][k].
                    m[i][k] = temp.mul_add(m[j][k], m[i][k]);
                }
            }
        }
    }
}

/// `coxph.wtest` (`coxph.wtest.R`; `coxph_wtest.c:7-34`) for one test:
/// bᵀV⁻¹b, `var` by columns as R holds it.
pub(super) fn wtest(var: &[Vec<f64>], b: &[f64], toler: f64) -> f64 {
    let nvar = b.len();
    if nvar == 1 {
        // if (length(var) == 1) ... b * b/var
        return b[0] * b[0] / var[0][0];
    }
    // var2 <- dmatrix(var): var2[i] is column i.
    let mut v2: Vec<Vec<f64>> = (0..nvar)
        .map(|i| (0..nvar).map(|j| var[j][i]).collect())
        .collect();
    cholesky2(&mut v2, nvar, toler);
    let mut solve = b.to_vec();
    chsolve2(&v2, nvar, &mut solve);
    let mut sum = 0.0f64;
    for j in 0..nvar {
        // D286: sum += b[j]*solve[j].
        sum = b[j].mul_add(solve[j], sum);
    }
    sum
}

/// `coxfit6`'s data, sorted by stratum and time; `covar[i][p]` is column
/// i's value for subject p, as C's ragged array.
pub(super) struct Data {
    pub time: Vec<f64>,
    pub status: Vec<bool>,
    pub covar: Vec<Vec<f64>>,
    pub offset: Vec<f64>,
    pub weights: Vec<f64>,
    /// True at each stratum's last subject.
    pub strata: Vec<bool>,
}

/// `coxfit6`'s answer, on the original scale.
#[derive(Debug, Clone)]
pub(super) struct Fit {
    pub coef: Vec<f64>,
    pub means: Vec<f64>,
    pub u: Vec<f64>,
    /// C's `imat`: `imat[c][r]` is R's `var[r, c]`; symmetric.
    pub imat: Vec<Vec<f64>>,
    pub loglik: [f64; 2],
    pub sctest: f64,
    pub iter: u64,
    pub flag: i64,
}

/// `coxfit6_iter`'s scratch and outputs.
struct Work {
    nvar: usize,
    a: Vec<f64>,
    a2: Vec<f64>,
    u: Vec<f64>,
    cmat: Vec<Vec<f64>>,
    cmat2: Vec<Vec<f64>>,
    imat: Vec<Vec<f64>>,
}

impl Work {
    fn new(nvar: usize) -> Self {
        let sq = || vec![vec![0.0f64; nvar]; nvar];
        Work {
            nvar,
            a: vec![0.0; nvar],
            a2: vec![0.0; nvar],
            u: vec![0.0; nvar],
            cmat: sq(),
            cmat2: sq(),
            imat: sq(),
        }
    }

    /// `coxfit6_iter` (`coxfit6.c:339-459`): the log-likelihood at `beta`,
    /// with the score in `u` and the information in `imat`.
    #[expect(clippy::needless_range_loop, reason = "coxfit6.c's index form")]
    fn iter(&mut self, d: &Data, efron: bool, beta: &[f64]) -> f64 {
        let nvar = self.nvar;
        let nused = d.time.len();
        let mut loglik = 0.0f64;
        let mut denom = 0.0f64;
        for i in 0..nvar {
            self.u[i] = 0.0;
            self.a2[i] = 0.0;
            for j in 0..nvar {
                self.imat[i][j] = 0.0;
                self.cmat2[i][j] = 0.0;
            }
        }
        let mut person = nused;
        while person > 0 {
            if d.strata[person - 1] {
                denom = 0.0;
                for i in 0..nvar {
                    self.a[i] = 0.0;
                    for j in 0..nvar {
                        self.cmat[i][j] = 0.0;
                    }
                }
            }
            let dtime = d.time[person - 1];
            let mut ndead = 0usize;
            let mut deadwt = 0.0f64;
            let mut denom2 = 0.0f64;
            while person > 0 && d.time[person - 1] == dtime {
                let p = person - 1;
                let mut zbeta = d.offset[p];
                for i in 0..nvar {
                    // D286: zbeta += beta[i]*covar[i][person].
                    zbeta = beta[i].mul_add(d.covar[i][p], zbeta);
                }
                let risk = zbeta.exp() * d.weights[p];
                if !d.status[p] {
                    denom += risk;
                    for i in 0..nvar {
                        // D286: a[i] += risk*covar[i][person].
                        self.a[i] = risk.mul_add(d.covar[i][p], self.a[i]);
                        let rc = risk * d.covar[i][p];
                        for j in 0..=i {
                            // D286: cmat[i][j] += risk*covar[i]*covar[j].
                            self.cmat[i][j] = rc.mul_add(d.covar[j][p], self.cmat[i][j]);
                        }
                    }
                } else {
                    ndead += 1;
                    deadwt += d.weights[p];
                    denom2 += risk;
                    // D286: loglik += weights[person]*zbeta.
                    loglik = d.weights[p].mul_add(zbeta, loglik);
                    for i in 0..nvar {
                        // D286: u[i] += weights[person]*covar[i][person].
                        self.u[i] = d.weights[p].mul_add(d.covar[i][p], self.u[i]);
                        // D286: a2[i] += risk*covar[i][person].
                        self.a2[i] = risk.mul_add(d.covar[i][p], self.a2[i]);
                        let rc = risk * d.covar[i][p];
                        for j in 0..=i {
                            // D286: cmat2[i][j] += risk*covar[i]*covar[j].
                            self.cmat2[i][j] = rc.mul_add(d.covar[j][p], self.cmat2[i][j]);
                        }
                    }
                }
                person -= 1;
                // Ties don't cross strata.
                if person > 0 && d.strata[person - 1] {
                    break;
                }
            }
            if ndead > 0 {
                if !efron || ndead == 1 {
                    // Breslow (`:409-422`).
                    denom += denom2;
                    // D286: loglik -= deadwt*log(denom).
                    loglik = (-deadwt).mul_add(denom.ln(), loglik);
                    for i in 0..nvar {
                        self.a[i] += self.a2[i];
                        let temp2 = self.a[i] / denom;
                        // D286: u[i] -= deadwt*temp2.
                        self.u[i] = (-deadwt).mul_add(temp2, self.u[i]);
                        for j in 0..=i {
                            self.cmat[i][j] += self.cmat2[i][j];
                            // D286: cmat[i][j] - temp2*a[j].
                            let inner = (-temp2).mul_add(self.a[j], self.cmat[i][j]);
                            self.imat[j][i] += deadwt * inner / denom;
                        }
                    }
                } else {
                    // Efron (`:423-445`).
                    let nd = ndead as f64;
                    let wtave = deadwt / nd;
                    for _ in 0..ndead {
                        denom += denom2 / nd;
                        // D286: loglik -= wtave*log(denom).
                        loglik = (-wtave).mul_add(denom.ln(), loglik);
                        for i in 0..nvar {
                            self.a[i] += self.a2[i] / nd;
                            let temp2 = self.a[i] / denom;
                            // D286: u[i] -= wtave*temp2.
                            self.u[i] = (-wtave).mul_add(temp2, self.u[i]);
                            for j in 0..=i {
                                self.cmat[i][j] += self.cmat2[i][j] / nd;
                                // D286: cmat[i][j] - temp2*a[j].
                                let inner = (-temp2).mul_add(self.a[j], self.cmat[i][j]);
                                self.imat[j][i] += wtave * inner / denom;
                            }
                        }
                    }
                }
                for i in 0..nvar {
                    self.a2[i] = 0.0;
                    for j in 0..nvar {
                        self.cmat2[i][j] = 0.0;
                    }
                }
            }
        }
        loglik
    }
}

/// Back to the original scale (`coxfit6.c:214-222`, `:258-266`,
/// `:297-305`).
fn rescale(beta: &mut [f64], u: &mut [f64], imat: &mut [Vec<f64>], scale: &[f64]) {
    let nvar = beta.len();
    for i in 0..nvar {
        beta[i] *= scale[i];
        u[i] /= scale[i];
        imat[i][i] *= scale[i] * scale[i];
        for j in 0..i {
            imat[j][i] *= scale[i] * scale[j];
            imat[i][j] = imat[j][i];
        }
    }
}

/// `coxfit6` (`coxfit6.c:68-337`). `doscale[i]` false is a `nocenter`
/// column. A log-likelihood at `init` that is not finite is E114 (D284
/// choice 4), where `coxfit6` answers at `init`.
#[expect(
    clippy::needless_range_loop,
    clippy::manual_memcpy,
    reason = "coxfit6.c's index form"
)]
pub(super) fn coxfit6(
    maxiter: u64,
    d: &mut Data,
    efron: bool,
    eps: f64,
    toler: f64,
    init: &[f64],
    doscale: &[bool],
) -> Result<Fit, Error> {
    let nvar = init.len();
    let nused = d.time.len();
    let mut means = vec![0.0f64; nvar];
    let mut scale = vec![1.0f64; nvar];
    // Subtract the mean from each covariate (`:155-180`).
    let mut temp2 = 0.0f64;
    for w in &d.weights {
        temp2 += w;
    }
    for i in 0..nvar {
        if !doscale[i] {
            scale[i] = 1.0;
            means[i] = 0.0;
        } else {
            let mut temp = 0.0f64;
            for p in 0..nused {
                // D286: temp += weights[person]*covar[i][person].
                temp = d.weights[p].mul_add(d.covar[i][p], temp);
            }
            temp /= temp2;
            means[i] = temp;
            for p in 0..nused {
                d.covar[i][p] -= temp;
            }
            let mut temp = 0.0f64;
            for p in 0..nused {
                // D286: temp += weights[person]*fabs(covar[i][person]).
                temp = d.weights[p].mul_add(d.covar[i][p].abs(), temp);
            }
            temp = if temp > 0.0 { temp2 / temp } else { 1.0 };
            scale[i] = temp;
            for p in 0..nused {
                d.covar[i][p] *= temp;
            }
        }
    }
    let mut beta: Vec<f64> = init.iter().zip(&scale).map(|(b, s)| b / s).collect();

    // The initial step (`:187-204`).
    if let Some(last) = d.strata.last_mut() {
        *last = true;
    }
    let mut w = Work::new(nvar);
    let mut loglik = [0.0f64; 2];
    loglik[0] = w.iter(d, efron, &beta);
    loglik[1] = loglik[0];
    if !loglik[0].is_finite() {
        return Err(Refusal::Overflow {
            expression: "the log-likelihood at init".into(),
        }
        .error(W));
    }
    let mut a = w.u.clone();
    let mut flag = cholesky2(&mut w.imat, nvar, toler);
    chsolve2(&w.imat, nvar, &mut a);
    let mut temp = 0.0f64;
    for i in 0..nvar {
        // D286: temp += u[i]*a[i].
        temp = w.u[i].mul_add(a[i], temp);
    }
    let sctest = temp;

    let done = |mut beta: Vec<f64>,
                mut u: Vec<f64>,
                mut imat: Vec<Vec<f64>>,
                loglik: [f64; 2],
                iter: u64,
                flag: i64| {
        rescale(&mut beta, &mut u, &mut imat, &scale);
        Fit {
            coef: beta,
            means: means.clone(),
            u,
            imat,
            loglik,
            sctest,
            iter,
            flag,
        }
    };

    // Never complain about convergence on the first step (`:206-224`).
    if maxiter == 0 {
        chinv2(&mut w.imat, nvar);
        return Ok(done(beta, w.u, w.imat, loglik, 0, flag));
    }

    // The main loop (`:229-287`).
    let mut newbeta: Vec<f64> = (0..nvar).map(|i| beta[i] + a[i]).collect();
    let mut halving = 0.0f64;
    let mut iter = 1u64;
    while iter <= maxiter {
        let newlk = w.iter(d, efron, &newbeta);
        flag = cholesky2(&mut w.imat, nvar, toler);
        let mut notfinite = 0;
        for i in 0..nvar {
            if !w.u[i].is_finite() {
                notfinite = 2;
            }
            for j in 0..nvar {
                if !w.imat[i][j].is_finite() {
                    notfinite = 3;
                }
            }
        }
        if !newlk.is_finite() {
            notfinite = 4;
        }
        if notfinite == 0 && (1.0 - (loglik[1] / newlk)).abs() <= eps {
            loglik[1] = newlk;
            chinv2(&mut w.imat, nvar);
            if halving != 0.0 {
                flag = -2;
            }
            return Ok(done(newbeta, w.u, w.imat, loglik, iter, flag));
        }
        if notfinite > 0 || newlk < loglik[1] {
            halving += 1.0;
            for i in 0..nvar {
                // D286: (newbeta[i] + halving*beta[i])/(halving + 1.0).
                newbeta[i] = halving.mul_add(beta[i], newbeta[i]) / (halving + 1.0);
            }
        } else {
            halving = 0.0;
            loglik[1] = newlk;
            chsolve2(&w.imat, nvar, &mut w.u);
            for i in 0..nvar {
                beta[i] = newbeta[i];
                newbeta[i] += w.u[i];
            }
        }
        iter += 1;
    }
    // Out of iterations (`:289-306`).
    if maxiter > 1 {
        loglik[1] = w.iter(d, efron, &beta);
    }
    chinv2(&mut w.imat, nvar);
    Ok(done(beta, w.u, w.imat, loglik, iter, 1000))
}

/// `coxph.fit`'s sort (`coxph.fit.R:14-32`): `order(strata, time)`, stable,
/// each stratum's last subject marked.
pub(super) fn sorted(
    time: &[f64],
    status: &[bool],
    x: &[Vec<f64>],
    offset: &[f64],
    weights: &[f64],
    strat: Option<&[usize]>,
) -> Data {
    let n = time.len();
    let mut ord: Vec<usize> = (0..n).collect();
    let key = |i: usize| strat.map_or(0, |s| s[i]);
    ord.sort_by(|a, b| {
        key(*a).cmp(&key(*b)).then(
            time[*a]
                .partial_cmp(&time[*b])
                .unwrap_or(std::cmp::Ordering::Equal),
        )
    });
    // newstrat: 1 where the next stratum starts, else 0; none without
    // strata, coxfit6 marking the last.
    let strata: Vec<bool> = (0..n)
        .map(|i| strat.is_some() && (i + 1 == n || key(ord[i + 1]) != key(ord[i])))
        .collect();
    let k = x.first().map_or(0, Vec::len);
    Data {
        time: ord.iter().map(|i| time[*i]).collect(),
        status: ord.iter().map(|i| status[*i]).collect(),
        covar: (0..k)
            .map(|j| ord.iter().map(|i| x[*i][j]).collect())
            .collect(),
        offset: ord.iter().map(|i| offset[*i]).collect(),
        weights: ord.iter().map(|i| weights[*i]).collect(),
        strata,
    }
}

fn floats(what: &str, xs: &[f64]) -> Result<BundValue, Error> {
    let mut out = Vec::with_capacity(xs.len());
    for x in xs {
        out.push(BundValue::float(fin(*x, what)?));
    }
    Ok(BundValue::list(out))
}

fn fin(x: f64, what: &str) -> Result<f64, Error> {
    if x.is_finite() {
        Ok(x)
    } else {
        Err(Refusal::Overflow {
            expression: what.into(),
        }
        .error(W))
    }
}

/// A test's MAP: `statistic`, `df`, `p`.
fn test(statistic: f64, df: usize, what: &str) -> Result<BundValue, Error> {
    let s = fin(statistic, what)?;
    let mut m = BTreeMap::new();
    m.insert("statistic".to_string(), BundValue::float(s));
    m.insert("df".to_string(), BundValue::float(df as f64));
    m.insert("p".to_string(), BundValue::float(chisq_p(W, s, df as f64)?));
    Ok(BundValue::map(m))
}

/// The design's checks of §S9 beyond `design::check`.
fn design_of(v: &BundValue) -> Result<Design, Error> {
    let d = design::check(W, "design", v)?;
    if !d.spec.intercept {
        return Err(domain(
            W,
            "design",
            "a design without an intercept, where Cox terms are coded with one".into(),
        ));
    }
    if d.dropped > 0 {
        return Err(domain(
            W,
            "design",
            format!(
                "a design that dropped {} rows, which status cannot be aligned with",
                d.dropped
            ),
        ));
    }
    Ok(d)
}

/// R's `var` from `imat` (`coxph.fit.R:102`), `var[r][c]` being
/// `imat[c][r]`; a cell that is not finite is E114 (B12), where R answers
/// it, as after a first step rejected at a point whose information is not
/// finite (`coxfit6.c:271-277`, `:296`).
pub(super) fn variance(f: &Fit) -> Result<Vec<Vec<f64>>, Error> {
    let k = f.coef.len();
    let mut var = vec![vec![0.0f64; k]; k];
    for (r, row) in var.iter_mut().enumerate() {
        for (c, cell) in row.iter_mut().enumerate() {
            *cell = fin(f.imat[c][r], "the variance")?;
        }
    }
    Ok(var)
}

/// The fit's refusals, in `coxph.fit`'s order (`coxph.fit.R:103-121`):
/// out of iterations above `iter.max` 1 (E110, D284 choice 2); the singular
/// test, at `iter.max` 2 or more where R tests (flag below k), at 0 and 1
/// on every fit (D285 choice 1), E106 naming the first column whose
/// variance diagonal is 0; "may be infinite" above `iter.max` 1, E101
/// naming the column. `var` is R's, by rows.
#[expect(clippy::needless_range_loop, reason = "coxfit6.c's index form")]
pub(super) fn verdict(
    f: &Fit,
    var: &[Vec<f64>],
    names: &[String],
    maxiter: u64,
    eps: f64,
) -> Result<(), Error> {
    let k = names.len();
    if maxiter > 1 && f.flag == 1000 {
        return Err(Refusal::NoConvergence {
            method: "Newton-Raphson".into(),
            cap: maxiter,
        }
        .error(W));
    }
    if (maxiter <= 1 || f.flag < k as i64)
        && let Some(j) = (0..k).find(|j| var[*j][*j] == 0.0)
    {
        return Err(Refusal::SingularColumn {
            column: render::text(&names[j]),
        }
        .error(W));
    }
    if maxiter > 1 {
        // infs <- abs(coxfit$u %*% var); toler.inf is sqrt(eps).
        let toler_inf = eps.sqrt();
        for j in 0..k {
            let mut s = 0.0f64;
            for i in 0..k {
                s += f.u[i] * var[i][j];
            }
            let infs = s.abs();
            if !f.u[j].is_finite() || (infs > eps && infs > toler_inf * f.coef[j].abs()) {
                return Err(domain(
                    W,
                    &names[j],
                    "a coefficient that may be infinite, the loglik converged before it".into(),
                ));
            }
        }
    }
    Ok(())
}

/// `surv.cox` (`design status opts -- fit`).
pub(super) fn surv_cox(vm: &mut dyn Vm) -> Result<(), Error> {
    let v = operands(vm, W, 3)?;
    let d = design_of(&v[0])?;
    let n = d.y.len();
    let status = statuses(W, &v[1], n)?;
    let o = read_opts(&v[2])?;
    // The design without its intercept (`coxph.R:476-482`).
    let x: Vec<Vec<f64>> = d.x.iter().map(|r| r[1..].to_vec()).collect();
    let names: Vec<String> = d.names[1..].to_vec();
    let k = names.len();
    let strat = match &o.strata {
        Some(s) => Some(groups(W, "strata", "the times", s, n)?.0),
        None => None,
    };
    let init = match &o.init {
        Some(i) if i.len() != k => {
            return Err(domain(
                W,
                "init",
                format!("{} values, where the design has {k} coefficients", i.len()),
            ));
        }
        Some(i) => i.clone(),
        None => vec![0.0; k],
    };
    // The caps.
    let cap = |what: String, cap: u64| Err(Refusal::Cap { what, cap }.error(W));
    if k as u64 > K_CAP {
        return cap(format!("k = {k}"), K_CAP);
    }
    if o.iter_max > ITER_CAP {
        return cap(format!("iter.max = {}", o.iter_max), ITER_CAP);
    }
    let kk = (k as u64).saturating_mul(k as u64);
    if (o.iter_max + 1).saturating_mul(n as u64).saturating_mul(kk) > WORK_CAP {
        return cap(
            format!("(iter.max + 1)·n·k² = {}·{n}·{k}²", o.iter_max + 1),
            WORK_CAP,
        );
    }
    // The offset (`coxph.R:486-495`).
    let offset: Vec<f64> = if d.offset.iter().all(|v| *v == 0.0) {
        vec![0.0; n]
    } else if d
        .offset
        .iter()
        .any(|v| !v.is_finite() || !v.exp().is_finite())
    {
        return Err(domain(
            W,
            "design",
            "an offset whose exp is not finite, where the risk score must be".into(),
        ));
    } else {
        let mean = real_mean(&d.offset);
        d.offset.iter().map(|v| v - mean).collect()
    };
    // init's check, when it is given (`coxph.R:554-562`): colMeans' one
    // pass, a sum over the count.
    if o.init.is_some() {
        let nf = n as f64;
        let mut cm = 0.0f64;
        for j in 0..k {
            let mut s = 0.0f64;
            for row in &x {
                s += row[j];
            }
            cm += (s / nf) * init[j];
        }
        let mut all_zero = true;
        for (row, off) in x.iter().zip(&offset) {
            let mut xb = 0.0f64;
            for j in 0..k {
                xb += row[j] * init[j];
            }
            let e = (xb - cm + off).exp();
            if e > f64::MAX || e.is_nan() {
                return Err(domain(
                    W,
                    "init",
                    "initial values whose exp(Xβ) overflows".into(),
                ));
            }
            if e != 0.0 {
                all_zero = false;
            }
        }
        if all_zero {
            return Err(domain(
                W,
                "init",
                "initial values whose exp(Xβ) underflows to 0 in every row".into(),
            ));
        }
    }
    // No events (D283 choice 9).
    let nevent = status.iter().filter(|s| **s).count();
    if nevent == 0 {
        return Err(domain(W, "status", "no events".into()));
    }
    // aeqSurv over the whole sample (`coxph.R:184`).
    let time = if o.timefix {
        aeq_surv(&d.y)
    } else {
        d.y.clone()
    };
    let mut data = sorted(&time, &status, &x, &offset, &d.weights, strat.as_deref());
    let efron = o.ties == Ties::Efron;
    let mut m = BTreeMap::new();
    m.insert("n".to_string(), int(n));
    m.insert("nevent".to_string(), int(nevent));
    m.insert("ties".to_string(), BundValue::str(o.ties.name()));

    if k == 0 {
        // The null model: ℓ(0) at the offset (`coxph.fit.R:34-43`, `:88`).
        let f = coxfit6(0, &mut data, efron, o.eps, o.toler_chol, &[], &[])?;
        m.insert(
            "loglik".to_string(),
            floats("the log-likelihood", &f.loglik[..1])?,
        );
        vm.push(BundValue::map(m));
        return Ok(());
    }

    // nocenter c(-1, 0, 1) (`coxph.fit.R:55-56`).
    let doscale: Vec<bool> = (0..k)
        .map(|j| !x.iter().all(|r| r[j] == -1.0 || r[j] == 0.0 || r[j] == 1.0))
        .collect();
    let f = coxfit6(
        o.iter_max,
        &mut data,
        efron,
        o.eps,
        o.toler_chol,
        &init,
        &doscale,
    )?;
    let var = variance(&f)?;
    verdict(&f, &var, &names, o.iter_max, o.eps)?;

    // summary.coxph (`summary.coxph.R:7-57`).
    let beta = &f.coef;
    let se: Vec<f64> = (0..k).map(|i| var[i][i].sqrt()).collect();
    let z: Vec<f64> = (0..k).map(|i| beta[i] / se[i]).collect();
    let mut p = Vec::with_capacity(k);
    for zi in &z {
        p.push(chisq_p(W, fin(zi * zi, "a z statistic")?, 1.0)?);
    }
    let q = Family::Normal { mean: 0.0, sd: 1.0 }.quantile(W, (1.0 + o.conf_level) / 2.0)?;
    let hr: Vec<f64> = beta.iter().map(|b| b.exp()).collect();
    let lower: Vec<f64> = (0..k).map(|i| (beta[i] - q * se[i]).exp()).collect();
    let upper: Vec<f64> = (0..k).map(|i| (beta[i] + q * se[i]).exp()).collect();
    let logtest = -2.0 * (f.loglik[0] - f.loglik[1]);
    let diff: Vec<f64> = (0..k).map(|i| beta[i] - init[i]).collect();
    let wald = wtest(&var, &diff, o.toler_chol);

    m.insert("coef".to_string(), floats("a coefficient", beta)?);
    m.insert(
        "names".to_string(),
        BundValue::list(names.iter().map(|s| BundValue::str(s.clone())).collect()),
    );
    m.insert("se".to_string(), floats("a standard error", &se)?);
    m.insert("z".to_string(), floats("a z statistic", &z)?);
    m.insert("p".to_string(), floats("a p-value", &p)?);
    m.insert("hr".to_string(), floats("a hazard ratio", &hr)?);
    m.insert("lower".to_string(), floats("a lower bound", &lower)?);
    m.insert("upper".to_string(), floats("an upper bound", &upper)?);
    let mut vcov = Vec::with_capacity(k);
    for row in &var {
        vcov.push(floats("the variance", row)?);
    }
    m.insert("vcov".to_string(), BundValue::list(vcov));
    m.insert(
        "loglik".to_string(),
        floats("the log-likelihood", &f.loglik)?,
    );
    m.insert("lr".to_string(), test(logtest, k, "the LR statistic")?);
    m.insert("wald".to_string(), test(wald, k, "the Wald statistic")?);
    m.insert(
        "score".to_string(),
        test(f.sctest, k, "the score statistic")?,
    );
    m.insert("iter".to_string(), BundValue::int(f.iter as i64));
    m.insert("means".to_string(), floats("a mean", &f.means)?);
    vm.push(BundValue::map(m));
    Ok(())
}

#[cfg(test)]
mod tests;
