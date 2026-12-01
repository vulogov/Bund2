// SPDX-License-Identifier: GPL-2.0-or-later
// Ports R 4.6.2's arima and makeARIMA (src/library/stats/R/arima.R:19-370,
// :450-488) and its numerics (src/library/stats/src/arima.c: partrans,
// ARIMA_undoPars, ARIMA_transPars, invpartrans, ARIMA_Invtrans,
// ARIMA_Gradtrans, ARIMA_Like, ARIMA_CSS, TSconv, inclu2, getQ0), with R's
// mean of a double vector (src/main/summary.c:479-517).

//! RFC-0021 §S5: `ts.arima` (`x opts -- MAP`), R's `arima` for a series
//! with no regressor but the mean.
//!
//! `opts` takes `order` and `seasonal` (LISTs of three INTEGERs ≥ 0),
//! `period` (INTEGER ≥ 1, required when `seasonal` is not all 0, not read
//! otherwise), `include.mean` (BOOL, read when d + D = 0), `method`
//! (`"css-ml"`, `"ml"` or `"css"`), `transform.pars` (BOOL), `kappa` (a
//! positive number, 10⁶), and `maxit` and `reltol` as `optim.bfgs` reads
//! them (D275 3A), one `maxit` for both stages [W7].
//!
//! The work is R's, in R's order (`arima.R:135-370`): Δ by `TSconv`; the
//! intercept's start and `parscale` from the least squares of the series on
//! a column of 1s, in closed form, the mean and 10·s/√n (§S12 item 14); CSS,
//! ML, or CSS then ML, by `minimise.rs`'s `vmmin` over p/parscale and
//! `optimhess` with R's `parscale` steps [W8]; the variance through
//! `ARIMA_Gradtrans` under `transform.pars`; `maInvert` and the Hessian's
//! refit at the inverted point. Roots come from `spectrum` over the
//! companion matrix [W9]. With nothing to estimate, R's `no.optim` path.
//!
//! **Refused**, in this order, each E101 naming `x` unless said: n.used ≤ 0;
//! more parameters than n.used [author]; a constant series with a mean,
//! where R stops in `solve` or `vmmin`; an intercept `parscale` not positive
//! or not finite; a non-finite objective at a stage's start, as `vmmin`
//! stops; a non-stationary AR part from CSS; the ML stage, or `"css"`, at
//! `maxit`, E110 [W10]; a Hessian `solve` cannot invert, E106; a variance
//! diagonal that is not positive, E106 [author]; a σ² not positive or a
//! log-likelihood not finite [author]. The caps (§S10), E111 before the
//! work: n ≤ 10⁶, r ≤ 50, (r + d)²·n ≤ 10⁹, and the objective's calls
//! against RFC-0019's `CALL_CAP`.
//!
//! **Fused** (D286 A): each `x + a·b` that clang -O2 contracts in R's
//! compiled `arima.c` is one `f64::mul_add` here, at the same places,
//! marked `// D286`: 1 in `partrans`, 2 in `ARIMA_transPars`, 2 in
//! `invpartrans`, 1 in `TSconv`, 5 in `inclu2`, 1 in `getQ0`, 13 in
//! `ARIMA_Like` and 3 in `ARIMA_CSS`. `mul_add` rounds once on every host,
//! so the fused arithmetic does not depend on the machine; `tanh`, `atanh`
//! and `ln` are the platform's libm and may differ by an ulp between hosts.
//! `minimise.rs` is not fused.

use std::cell::Cell;
use std::collections::BTreeMap;

use bund2_api::{Error, Vm};
use bund2_value::{BundValue, LIST, STRING};
use nalgebra::{Complex, DMatrix};

use super::super::linalg::spectrum;
use super::super::mva::{flag, int, opts_map, unknown};
use super::super::operand::{WIDTH, domain, finite_list, operands};
use super::super::optim::minimise::{
    BFGS_MAXIT, CALL_CAP, Minimum, Objective, Outcome, Settings, bfgs_outcome, hessian,
};
use super::super::optim::{count, positive};
use super::super::refuse::Refusal;
use super::series;

/// The word.
const W: &str = "ts.arima";

/// §S10's caps.
const N_CAP: u64 = 1_000_000;
const R_CAP: u64 = 50;
const EVAL_CAP: u64 = 1_000_000_000;

/// `ARIMA_Like`'s gain above which a step does not count (`arima.c:714`).
const GAIN_MAX: f64 = 1e4;

/// `ARIMA_Gradtrans`'s forward-difference step (`arima.c:558`).
const GRAD_EPS: f64 = 1e-3;

/// R's mean of a double vector, `real_mean` (`summary.c:479-517`): the sum
/// over n, then the residuals' mean added; when the sum overflows, Σxᵢ/n
/// with the mean of (xᵢ − s)/n added. `LDOUBLE` is a double on the owner's
/// R (§S1, §S12 items 5 and 12). `describe::mean`, one pass, is unchanged.
pub(crate) fn real_mean(xs: &[f64]) -> f64 {
    let n = xs.len() as f64;
    let mut s = 0.0;
    for x in xs {
        s += x;
    }
    let finite_s = s.is_finite();
    if finite_s {
        s /= n;
    } else {
        s = 0.0;
        for x in xs {
            s += x / n;
        }
    }
    if finite_s && s.is_finite() {
        let mut t = 0.0;
        for x in xs {
            t += x - s;
        }
        s += t / n;
    } else if s.is_finite() {
        let mut t = 0.0;
        for x in xs {
            t += (x - s) / n;
        }
        s += t;
    }
    s
}

// The model's shape.

/// R's `arma`: (p, q, P, Q, s, d, D) (`arima.R:135-136`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Arma {
    pub(super) p: usize,
    pub(super) q: usize,
    pub(super) sp: usize,
    pub(super) sq: usize,
    pub(super) ns: usize,
    pub(super) d: usize,
    pub(super) sd: usize,
}

impl Arma {
    fn narma(&self) -> usize {
        self.p + self.q + self.sp + self.sq
    }
}

/// `"CSS-ML"`, `"ML"` or `"CSS"` (`arima.R:23`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Method {
    CssMl,
    Ml,
    Css,
}

impl Method {
    fn r(self) -> &'static str {
        match self {
            Method::CssMl => "CSS-ML",
            Method::Ml => "ML",
            Method::Css => "CSS",
        }
    }
}

/// What `opts` sets [W7].
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Opts {
    pub(super) order: [usize; 3],
    pub(super) seasonal: [usize; 3],
    pub(super) period: Option<usize>,
    pub(super) include_mean: bool,
    pub(super) method: Method,
    pub(super) transform_pars: bool,
    pub(super) kappa: f64,
    pub(super) maxit: u64,
    pub(super) reltol: f64,
}

impl Default for Opts {
    fn default() -> Self {
        Opts {
            order: [0; 3],
            seasonal: [0; 3],
            period: None,
            include_mean: true,
            method: Method::CssMl,
            transform_pars: true,
            kappa: 1e6,
            maxit: BFGS_MAXIT,
            reltol: f64::EPSILON.sqrt(),
        }
    }
}

/// A LIST of three INTEGERs ≥ 0, or E101 naming the key
/// (`arima.R:117-131`).
fn triple(key: &str, x: &BundValue) -> Result<[usize; 3], Error> {
    let bad = || domain(W, key, x.summary(WIDTH));
    let items = match x.as_list() {
        Some(items) if x.dt() == LIST && items.len() == 3 => items,
        _ => return Err(bad()),
    };
    let mut out = [0usize; 3];
    for (o, item) in out.iter_mut().zip(items) {
        *o = match item.unboxed() {
            BundValue::Int(i, _) if *i >= 0 => usize::try_from(*i).map_err(|_| bad())?,
            _ => return Err(bad()),
        };
    }
    Ok(out)
}

fn read_opts(v: &BundValue) -> Result<Opts, Error> {
    let mut o = Opts::default();
    for (k, x) in opts_map(W, v)? {
        match k.as_str() {
            "order" => o.order = triple(k, x)?,
            "seasonal" => o.seasonal = triple(k, x)?,
            "period" => o.period = Some(count(W, k, x)? as usize),
            "include.mean" => o.include_mean = flag(W, k, x)?,
            "method" => {
                o.method = match x.as_str() {
                    Some(t) if x.dt() == STRING => match t.as_str() {
                        "css-ml" => Method::CssMl,
                        "ml" => Method::Ml,
                        "css" => Method::Css,
                        _ => return Err(domain(W, k, x.summary(WIDTH))),
                    },
                    _ => return Err(domain(W, k, x.summary(WIDTH))),
                }
            }
            "transform.pars" => o.transform_pars = flag(W, k, x)?,
            "kappa" => o.kappa = positive(W, k, x)?,
            "maxit" => o.maxit = count(W, k, x)?,
            "reltol" => o.reltol = positive(W, k, x)?,
            _ => return Err(unknown(W, k)),
        }
    }
    if o.seasonal != [0; 3] && o.period.is_none() {
        return Err(domain(
            W,
            "period",
            "absent, where seasonal is not all 0".into(),
        ));
    }
    Ok(o)
}

// arima.c's transformations.

/// `partrans` (`arima.c:439-457`): tanh, then Durbin–Levinson. p ≤ 100 by
/// §S10's r ≤ 50.
fn partrans(raw: &[f64]) -> Vec<f64> {
    let p = raw.len();
    let mut new: Vec<f64> = raw.iter().map(|r| r.tanh()).collect();
    let mut work = new.clone();
    for j in 1..p {
        let a = new[j];
        for k in 0..j {
            work[k] = (-a).mul_add(new[j - k - 1], work[k]); // D286
        }
        new[..j].copy_from_slice(&work[..j]);
    }
    new
}

/// `ARIMA_undoPars` (`arima.c:459-472`).
fn undo_pars(par: &[f64], arma: &Arma) -> Vec<f64> {
    let mut params = par.to_vec();
    if arma.p > 0 {
        params[..arma.p].copy_from_slice(&partrans(&par[..arma.p]));
    }
    let v = arma.p + arma.q;
    if arma.sp > 0 {
        params[v..v + arma.sp].copy_from_slice(&partrans(&par[v..v + arma.sp]));
    }
    params
}

/// `ARIMA_transPars` (`arima.c:475-520`): φ and θ, the seasonal parts
/// expanded multiplicatively.
fn trans_pars(par: &[f64], arma: &Arma, trans: bool) -> (Vec<f64>, Vec<f64>) {
    let (mp, mq, msp, msq, ns) = (arma.p, arma.q, arma.sp, arma.sq, arma.ns);
    let p = mp + ns * msp;
    let q = mq + ns * msq;
    let params = if trans {
        undo_pars(par, arma)
    } else {
        par.to_vec()
    };
    let mut phi = vec![0.0f64; p];
    let mut theta = vec![0.0f64; q];
    if ns > 0 {
        phi[..mp].copy_from_slice(&params[..mp]);
        theta[..mq].copy_from_slice(&params[mp..mp + mq]);
        for j in 0..msp {
            phi[(j + 1) * ns - 1] += params[j + mp + mq];
            for i in 0..mp {
                phi[(j + 1) * ns + i] =
                    (-params[i]).mul_add(params[j + mp + mq], phi[(j + 1) * ns + i]); // D286
            }
        }
        for j in 0..msq {
            theta[(j + 1) * ns - 1] += params[j + mp + mq + msp];
            for i in 0..mq {
                theta[(j + 1) * ns + i] =
                    params[i + mp].mul_add(params[j + mp + mq + msp], theta[(j + 1) * ns + i]); // D286
            }
        }
    } else {
        phi[..mp].copy_from_slice(&params[..mp]);
        theta[..mq].copy_from_slice(&params[mp..mp + mq]);
    }
    (phi, theta)
}

/// `invpartrans` (`arima.c:525-542`): Durbin–Levinson backwards, then atanh.
fn invpartrans(phi: &[f64]) -> Vec<f64> {
    let p = phi.len();
    let mut new = phi.to_vec();
    let mut work = phi.to_vec();
    for j in (1..p).rev() {
        let a = new[j];
        for k in 0..j {
            work[k] = a.mul_add(new[j - k - 1], new[k]) / (-a).mul_add(a, 1.0); // D286
        }
        new[..j].copy_from_slice(&work[..j]);
    }
    new.iter().map(|v| v.atanh()).collect()
}

/// `ARIMA_Invtrans` (`arima.c:544-556`).
fn inv_trans(par: &[f64], arma: &Arma) -> Vec<f64> {
    let mut new = par.to_vec();
    if arma.p > 0 {
        new[..arma.p].copy_from_slice(&invpartrans(&par[..arma.p]));
    }
    let v = arma.p + arma.q;
    if arma.sp > 0 {
        new[v..v + arma.sp].copy_from_slice(&invpartrans(&par[v..v + arma.sp]));
    }
    new
}

/// `ARIMA_Gradtrans` (`arima.c:558-592`): the Jacobian of the transformation
/// by forward differences at 10⁻³, as rows (A[i][j] is R's `A[i + j*n]`).
fn grad_trans(par: &[f64], arma: &Arma) -> Vec<Vec<f64>> {
    let n = par.len();
    let mut a: Vec<Vec<f64>> = (0..n)
        .map(|i| (0..n).map(|j| if i == j { 1.0 } else { 0.0 }).collect())
        .collect();
    let mut block = |off: usize, m: usize| {
        let mut w1 = par[off..off + m].to_vec();
        let w2 = partrans(&w1);
        for i in 0..m {
            w1[i] += GRAD_EPS;
            let w3 = partrans(&w1);
            for j in 0..m {
                a[i + off][j + off] = (w3[j] - w2[j]) / GRAD_EPS;
            }
            w1[i] -= GRAD_EPS;
        }
    };
    if arma.p > 0 {
        block(0, arma.p);
    }
    if arma.sp > 0 {
        block(arma.p + arma.q, arma.sp);
    }
    a
}

/// `TSconv` (`arima.c:799-818`): the product of two polynomials.
fn ts_conv(a: &[f64], b: &[f64]) -> Vec<f64> {
    let mut ab = vec![0.0f64; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            ab[i + j] = x.mul_add(*y, ab[i + j]); // D286
        }
    }
    ab
}

/// Δ, the differencing polynomial less its leading 1, negated
/// (`arima.R:141-145`).
fn delta(arma: &Arma) -> Vec<f64> {
    let mut d = vec![1.0];
    for _ in 0..arma.d {
        d = ts_conv(&d, &[1.0, -1.0]);
    }
    for _ in 0..arma.sd {
        let mut s = vec![0.0; arma.ns + 1];
        s[0] = 1.0;
        s[arma.ns] = -1.0;
        d = ts_conv(&d, &s);
    }
    d[1..].iter().map(|v| -v).collect()
}

// The state space.

/// `makeARIMA`'s list, matrices column-major as R holds them (`i + rd*j`).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Model {
    pub(super) phi: Vec<f64>,
    pub(super) theta: Vec<f64>,
    pub(super) delta: Vec<f64>,
    pub(super) z: Vec<f64>,
    pub(super) a: Vec<f64>,
    pub(super) p: Vec<f64>,
    pub(super) t: Vec<f64>,
    pub(super) v: Vec<f64>,
    pub(super) h: f64,
    pub(super) pn: Vec<f64>,
}

impl Model {
    fn rd(&self) -> usize {
        self.a.len()
    }
}

/// `getQ0`'s one error: r above 350 (`arima.c:1016`), which §S10's cap
/// keeps out of reach; it reaches only [`arma_fn`]'s `double.xmax`.
#[derive(Debug, PartialEq)]
pub(super) struct LagTooLarge;

/// `inclu2` (`arima.c:822-855`), AS154's update of d, rbar and thetab by
/// one row.
#[expect(
    clippy::needless_range_loop,
    reason = "inclu2's index form, kept line for line"
)]
fn inclu2(
    np: usize,
    xnext: &[f64],
    xrow: &mut [f64],
    mut ynext: f64,
    d: &mut [f64],
    rbar: &mut [f64],
    thetab: &mut [f64],
) {
    xrow[..np].copy_from_slice(&xnext[..np]);
    let mut ithisr = 0usize;
    for i in 0..np {
        if xrow[i] != 0.0 {
            let xi = xrow[i];
            let di = d[i];
            let dpi = xi.mul_add(xi, di); // D286
            d[i] = dpi;
            let cbar = di / dpi;
            let sbar = xi / dpi;
            for k in i + 1..np {
                let xk = xrow[k];
                let rbthis = rbar[ithisr];
                xrow[k] = (-xi).mul_add(rbthis, xk); // D286
                rbar[ithisr] = cbar.mul_add(rbthis, sbar * xk); // D286
                ithisr += 1;
            }
            let xk = ynext;
            ynext = (-xi).mul_add(thetab[i], xk); // D286
            thetab[i] = cbar.mul_add(thetab[i], sbar * xk); // D286
            if di == 0.0 {
                return;
            }
        } else {
            ithisr = ithisr + np - i - 1;
        }
    }
}

/// `getQ0` (`arima.c:1000-1125`): Gardner, Harvey and Phillips' initial
/// state covariance, r×r column-major. The C's `size_t` indices that pass
/// below 0 wrap, as here.
#[expect(
    clippy::needless_range_loop,
    reason = "getQ0's index form, kept line for line"
)]
pub(super) fn get_q0(phi: &[f64], theta: &[f64]) -> Result<Vec<f64>, LagTooLarge> {
    let p = phi.len();
    let q = theta.len();
    let r = p.max(q + 1);
    if r > 350 {
        return Err(LagTooLarge);
    }
    let np = r * (r + 1) / 2;
    let nrbar = np * (np - 1) / 2;
    let mut xnext = vec![0.0f64; np];
    let mut xrow = vec![0.0f64; np];
    let mut rbar = vec![0.0f64; nrbar];
    let mut thetab = vec![0.0f64; np];
    let mut v = vec![0.0f64; np];
    let mut ind = 0usize;
    for j in 0..r {
        let vj = if j == 0 {
            1.0
        } else if j - 1 < q {
            theta[j - 1]
        } else {
            0.0
        };
        for i in j..r {
            let vi = if i == 0 {
                1.0
            } else if i - 1 < q {
                theta[i - 1]
            } else {
                0.0
            };
            v[ind] = vi * vj;
            ind += 1;
        }
    }
    let mut pm = vec![0.0f64; r * r];
    if r == 1 {
        pm[0] = if p == 0 {
            1.0
        } else {
            1.0 / (1.0 - phi[0] * phi[0])
        };
        return Ok(pm);
    }
    if p > 0 {
        // rbar, P[0..np], thetab and xnext start at 0.
        ind = 0;
        let mut ind1 = usize::MAX;
        let npr = np - r;
        let npr1 = npr + 1;
        let mut indj = npr;
        let mut ind2 = npr.wrapping_sub(1);
        for j in 0..r {
            let phij = if j < p { phi[j] } else { 0.0 };
            xnext[indj] = 0.0;
            indj += 1;
            let mut indi = npr1 + j;
            for i in j..r {
                let ynext = v[ind];
                ind += 1;
                let phii = if i < p { phi[i] } else { 0.0 };
                if j != r - 1 {
                    xnext[indj] = -phii;
                    if i != r - 1 {
                        xnext[indi] -= phij;
                        ind1 = ind1.wrapping_add(1);
                        xnext[ind1] = -1.0;
                    }
                }
                xnext[npr] = -phii * phij;
                ind2 = ind2.wrapping_add(1);
                if ind2 >= np {
                    ind2 = 0;
                }
                xnext[ind2] += 1.0;
                inclu2(
                    np,
                    &xnext,
                    &mut xrow,
                    ynext,
                    &mut pm,
                    &mut rbar,
                    &mut thetab,
                );
                xnext[ind2] = 0.0;
                if i != r - 1 {
                    xnext[indi] = 0.0;
                    indi += 1;
                    xnext[ind1] = 0.0;
                }
            }
        }
        let mut ithisr = nrbar.wrapping_sub(1);
        let mut im = np - 1;
        for i in 0..np {
            let mut bi = thetab[im];
            let mut jm = np - 1;
            for _ in 0..i {
                bi = (-rbar[ithisr]).mul_add(pm[jm], bi); // D286
                ithisr = ithisr.wrapping_sub(1);
                jm = jm.wrapping_sub(1);
            }
            pm[im] = bi;
            im = im.wrapping_sub(1);
        }
        // Re-order P.
        ind = npr;
        for i in 0..r {
            xnext[i] = pm[ind];
            ind += 1;
        }
        ind = np - 1;
        let mut ind1 = npr.wrapping_sub(1);
        for _ in 0..npr {
            pm[ind] = pm[ind1];
            ind = ind.wrapping_sub(1);
            ind1 = ind1.wrapping_sub(1);
        }
        pm[..r].copy_from_slice(&xnext[..r]);
    } else {
        // P0 by back-substitution for a moving average.
        let mut indn = np;
        ind = np;
        for i in 0..r {
            for j in 0..=i {
                ind -= 1;
                pm[ind] = v[ind];
                if j != 0 {
                    indn -= 1;
                    pm[ind] += pm[indn];
                }
            }
        }
    }
    // Unpack to a full matrix.
    ind = np;
    for i in (1..r).rev() {
        for j in (i..r).rev() {
            ind -= 1;
            pm[r * i + j] = pm[ind];
        }
    }
    for i in 0..r - 1 {
        for j in i + 1..r {
            pm[i + r * j] = pm[j + r * i];
        }
    }
    Ok(pm)
}

/// `makeARIMA` (`arima.R:450-488`), under Gardner's start.
pub(super) fn make_arima(
    phi: &[f64],
    theta: &[f64],
    delta: &[f64],
    kappa: f64,
) -> Result<Model, LagTooLarge> {
    let p = phi.len();
    let q = theta.len();
    let r = p.max(q + 1);
    let d = delta.len();
    let rd = r + d;
    let mut z = vec![0.0f64; rd];
    z[0] = 1.0;
    z[r..].copy_from_slice(delta);
    let mut t = vec![0.0f64; rd * rd];
    t[..p].copy_from_slice(phi);
    for i in 1..r {
        t[(i - 1) + rd * i] = 1.0;
    }
    if d > 0 {
        for (j, zj) in z.iter().enumerate() {
            t[r + rd * j] = *zj;
        }
        for i in r + 1..rd {
            t[i + rd * (i - 1)] = 1.0;
        }
    }
    let mut theta = theta.to_vec();
    if q < r - 1 {
        theta.resize(r - 1, 0.0);
    }
    let mut rr = vec![1.0];
    rr.extend_from_slice(&theta);
    rr.resize(rd, 0.0);
    let mut v = vec![0.0f64; rd * rd];
    for j in 0..rd {
        for i in 0..rd {
            v[i + rd * j] = rr[i] * rr[j];
        }
    }
    let mut pn = vec![0.0f64; rd * rd];
    if r > 1 {
        let q0 = get_q0(phi, &theta)?;
        for j in 0..r {
            for i in 0..r {
                pn[i + rd * j] = q0[i + r * j];
            }
        }
    } else {
        pn[0] = if p > 0 {
            1.0 / (1.0 - phi[0] * phi[0])
        } else {
            1.0
        };
    }
    for i in 0..d {
        pn[(r + i) + rd * (r + i)] = kappa;
    }
    Ok(Model {
        phi: phi.to_vec(),
        theta,
        delta: delta.to_vec(),
        z,
        a: vec![0.0; rd],
        p: vec![0.0; rd * rd],
        t,
        v,
        h: 0.0,
        pn,
    })
}

/// `upARIMA` (`arima.R:33-47`): the model at new φ and θ.
fn up_arima(m: &Model, phi: &[f64], theta: &[f64]) -> Result<Model, LagTooLarge> {
    let p = phi.len();
    let q = theta.len();
    let r = p.max(q + 1);
    let rd = m.rd();
    // getQ0 first: where it fails R answers double.xmax and nothing of the
    // model is read.
    let q0 = if r > 1 {
        Some(get_q0(phi, theta)?)
    } else {
        None
    };
    let mut out = m.clone();
    out.phi = phi.to_vec();
    out.theta = theta.to_vec();
    out.t[..p].copy_from_slice(phi);
    if let Some(q0) = q0 {
        for j in 0..r {
            for i in 0..r {
                out.pn[i + rd * j] = q0[i + r * j];
            }
        }
    } else {
        out.pn[0] = if p > 0 {
            1.0 / (1.0 - phi[0] * phi[0])
        } else {
            1.0
        };
    }
    for a in out.a.iter_mut() {
        *a = 0.0;
    }
    Ok(out)
}

/// What `ARIMA_Like` answers: the weighted sum of squares, Σ log gain, the
/// count of steps that counted, and the standardised innovations.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Like {
    pub(super) ssq: f64,
    pub(super) sumlog: f64,
    pub(super) nu: usize,
    pub(super) resid: Vec<f64>,
}

/// `ARIMA_Like` (`arima.c:595-748`) with `sUP` 0, line for line; `a`, `P`
/// and `Pn` are updated in place, as R's are. No series value is missing
/// (W11), so the NA arm (`:725-729`) is not taken.
#[expect(
    clippy::manual_memcpy,
    reason = "ARIMA_Like's index form, kept line for line"
)]
pub(super) fn arima_like(y: &[f64], m: &mut Model, give_resid: bool) -> Like {
    let n = y.len();
    let rd = m.rd();
    let p = m.phi.len();
    let q = m.theta.len();
    let d = m.delta.len();
    let r = rd - d;
    let (phi, theta, delta) = (&m.phi, &m.theta, &m.delta);
    let (a, pp, pnew) = (&mut m.a, &mut m.p, &mut m.pn);
    let mut sumlog = 0.0;
    let mut ssq = 0.0;
    let mut nu = 0usize;
    let mut anew = vec![0.0f64; rd];
    let mut mv = vec![0.0f64; rd];
    let mut mm = vec![0.0f64; if d > 0 { rd * rd } else { 0 }];
    let mut resid_out = if give_resid {
        vec![0.0f64; n]
    } else {
        Vec::new()
    };
    for l in 0..n {
        for i in 0..r {
            let mut tmp = if i < r - 1 { a[i + 1] } else { 0.0 };
            if i < p {
                tmp = phi[i].mul_add(a[0], tmp); // D286
            }
            anew[i] = tmp;
        }
        if d > 0 {
            for i in r + 1..rd {
                anew[i] = a[i - 1];
            }
            let mut tmp = a[0];
            for i in 0..d {
                tmp = delta[i].mul_add(a[r + i], tmp); // D286
            }
            anew[r] = tmp;
        }
        if l > 0 {
            if d == 0 {
                for i in 0..r {
                    let vi = if i == 0 {
                        1.0
                    } else if i - 1 < q {
                        theta[i - 1]
                    } else {
                        0.0
                    };
                    for j in 0..r {
                        let mut tmp = if j == 0 {
                            vi
                        } else if j - 1 < q {
                            vi * theta[j - 1]
                        } else {
                            0.0
                        };
                        if i < p && j < p {
                            tmp = (phi[i] * phi[j]).mul_add(pp[0], tmp); // D286
                        }
                        if i < r - 1 && j < r - 1 {
                            tmp += pp[i + 1 + r * (j + 1)];
                        }
                        if i < p && j < r - 1 {
                            tmp = phi[i].mul_add(pp[j + 1], tmp); // D286
                        }
                        if j < p && i < r - 1 {
                            tmp = phi[j].mul_add(pp[i + 1], tmp); // D286
                        }
                        pnew[i + r * j] = tmp;
                    }
                }
            } else {
                // mm = TP
                for i in 0..r {
                    for j in 0..rd {
                        let mut tmp = 0.0;
                        if i < p {
                            tmp = phi[i].mul_add(pp[rd * j], tmp); // D286
                        }
                        if i < r - 1 {
                            tmp += pp[i + 1 + rd * j];
                        }
                        mm[i + rd * j] = tmp;
                    }
                }
                for j in 0..rd {
                    let mut tmp = pp[rd * j];
                    for k in 0..d {
                        tmp = delta[k].mul_add(pp[r + k + rd * j], tmp); // D286
                    }
                    mm[r + rd * j] = tmp;
                }
                for i in 1..d {
                    for j in 0..rd {
                        mm[r + i + rd * j] = pp[r + i - 1 + rd * j];
                    }
                }
                // Pnew = mmT'
                for i in 0..r {
                    for j in 0..rd {
                        let mut tmp = 0.0;
                        if i < p {
                            tmp = phi[i].mul_add(mm[j], tmp); // D286
                        }
                        if i < r - 1 {
                            tmp += mm[rd * (i + 1) + j];
                        }
                        pnew[j + rd * i] = tmp;
                    }
                }
                for j in 0..rd {
                    let mut tmp = mm[j];
                    for k in 0..d {
                        tmp = delta[k].mul_add(mm[rd * (r + k) + j], tmp); // D286
                    }
                    pnew[rd * r + j] = tmp;
                }
                for i in 1..d {
                    for j in 0..rd {
                        pnew[rd * (r + i) + j] = mm[rd * (r + i - 1) + j];
                    }
                }
                // Pnew <- Pnew + (1 theta) %o% (1 theta)
                for i in 0..=q {
                    let vi = if i == 0 { 1.0 } else { theta[i - 1] };
                    for j in 0..=q {
                        pnew[i + rd * j] =
                            vi.mul_add(if j == 0 { 1.0 } else { theta[j - 1] }, pnew[i + rd * j]); // D286
                    }
                }
            }
        }
        let mut resid = y[l] - anew[0];
        for i in 0..d {
            resid = (-delta[i]).mul_add(anew[r + i], resid); // D286
        }
        for i in 0..rd {
            let mut tmp = pnew[i];
            for j in 0..d {
                tmp = pnew[i + (r + j) * rd].mul_add(delta[j], tmp); // D286
            }
            mv[i] = tmp;
        }
        let mut gain = mv[0];
        for j in 0..d {
            gain = delta[j].mul_add(mv[r + j], gain); // D286
        }
        if gain < GAIN_MAX {
            nu += 1;
            ssq += resid * resid / gain;
            sumlog += gain.ln();
        }
        if give_resid {
            resid_out[l] = resid / gain.sqrt();
        }
        for i in 0..rd {
            a[i] = anew[i] + mv[i] * resid / gain;
        }
        for i in 0..rd {
            for j in 0..rd {
                pp[i + j * rd] = pnew[i + j * rd] - mv[i] * mv[j] / gain;
            }
        }
    }
    Like {
        ssq,
        sumlog,
        nu,
        resid: resid_out,
    }
}

/// `ARIMA_CSS` (`arima.c:752-797`): the conditional mean square and the
/// residuals, the series differenced first.
pub(super) fn arima_css(
    y: &[f64],
    arma: &Arma,
    phi: &[f64],
    theta: &[f64],
    ncond: usize,
) -> (f64, Vec<f64>) {
    let n = y.len();
    let p = phi.len();
    let q = theta.len();
    let mut w = y.to_vec();
    for _ in 0..arma.d {
        for l in (1..n).rev() {
            w[l] -= w[l - 1];
        }
    }
    let ns = arma.ns;
    for _ in 0..arma.sd {
        for l in (ns..n).rev() {
            w[l] -= w[l - ns];
        }
    }
    let mut resid = vec![0.0f64; n];
    let mut ssq = 0.0;
    let mut nu = 0usize;
    for l in ncond..n {
        let mut tmp = w[l];
        for j in 0..p {
            tmp = (-phi[j]).mul_add(w[l - j - 1], tmp); // D286
        }
        for j in 0..(l - ncond).min(q) {
            tmp = (-theta[j]).mul_add(resid[l - j - 1], tmp); // D286
        }
        resid[l] = tmp;
        if !tmp.is_nan() {
            nu += 1;
            ssq = tmp.mul_add(tmp, ssq); // D286
        }
    }
    (ssq / nu as f64, resid)
}

// Roots [W9].

/// The eigenvalues of the companion matrix of wᵐ + c₁wᵐ⁻¹ + … + cₘ, the
/// reciprocals of the roots of 1 + c₁z + … + cₘzᵐ.
pub(super) fn reciprocal_roots(word: &str, c: &[f64]) -> Result<Vec<Complex<f64>>, Error> {
    let m = c.len();
    let mut a = DMatrix::<f64>::zeros(m, m);
    for (j, cj) in c.iter().enumerate() {
        a[(0, j)] = -cj;
    }
    for i in 1..m {
        a[(i, i - 1)] = 1.0;
    }
    spectrum(word, a)
}

/// `arCheck` (`arima.R:82-87`): every root of 1 − φ₁z − … outside the unit
/// circle, trailing zeros trimmed first.
fn ar_check(ar: &[f64]) -> Result<bool, Error> {
    let p = ar.iter().rposition(|v| *v != 0.0).map_or(0, |i| i + 1);
    if p == 0 {
        return Ok(true);
    }
    let c: Vec<f64> = ar[..p].iter().map(|v| -v).collect();
    Ok(reciprocal_roots(W, &c)?.iter().all(|l| l.norm() < 1.0))
}

/// `maInvert` (`arima.R:89-103`): the roots inside the unit circle
/// reflected; one coefficient by 1/θ₁ exactly.
fn ma_invert(ma: &[f64]) -> Result<Vec<f64>, Error> {
    let q = ma.len();
    let q0 = ma.iter().rposition(|v| *v != 0.0).map_or(0, |i| i + 1);
    if q0 == 0 {
        return Ok(ma.to_vec());
    }
    let lambda = reciprocal_roots(W, &ma[..q0])?;
    // |root| < 1 is |λ| > 1.
    if lambda.iter().all(|l| l.norm() <= 1.0) {
        return Ok(ma.to_vec());
    }
    if q0 == 1 {
        let mut out = vec![1.0 / ma[0]];
        out.resize(q, 0.0);
        return Ok(out);
    }
    // R's roots, those inside reflected: a root 1/λ inside becomes λ.
    let one = Complex::new(1.0, 0.0);
    let roots: Vec<Complex<f64>> = lambda
        .iter()
        .map(|l| if l.norm() > 1.0 { *l } else { one / l })
        .collect();
    let mut x = vec![one];
    for root in roots {
        let mut next = x.clone();
        next.push(Complex::new(0.0, 0.0));
        for (k, xk) in x.iter().enumerate() {
            next[k + 1] -= xk / root;
        }
        x = next;
    }
    let mut out: Vec<f64> = x[1..].iter().map(|c| c.re).collect();
    out.resize(q, 0.0);
    Ok(out)
}

// The objectives.

/// The series, the model's shape and what the objectives share.
pub(super) struct Problem {
    pub(super) x: Vec<f64>,
    pub(super) arma: Arma,
    /// 1 with an intercept, else 0.
    pub(super) ncxreg: usize,
    pub(super) ncond: usize,
    pub(super) calls: Cell<u64>,
}

impl Problem {
    /// The calls, against `CALL_CAP` (§S5).
    fn count(&self) -> Result<(), Error> {
        let c = self.calls.get() + 1;
        self.calls.set(c);
        if c > CALL_CAP {
            return Err(Refusal::Cap {
                what: "the count of objective calls".into(),
                cap: CALL_CAP,
            }
            .error(W));
        }
        Ok(())
    }

    /// x less the intercept, when there is one.
    fn centred(&self, par: &[f64]) -> Vec<f64> {
        if self.ncxreg > 0 {
            let c = par[self.arma.narma()];
            self.x.iter().map(|v| v - c).collect()
        } else {
            self.x.clone()
        }
    }

    /// `armaCSS` (`arima.R:71-80`).
    pub(super) fn arma_css(&self, par: &[f64]) -> Result<f64, Error> {
        self.count()?;
        let (phi, theta) = trans_pars(par, &self.arma, false);
        let x = self.centred(par);
        let (res, _) = arima_css(&x, &self.arma, &phi, &theta, self.ncond);
        Ok(0.5 * res.ln())
    }

    /// `armafn` (`arima.R:56-69`): `double.xmax` where the model cannot be
    /// set up (`:61-63`).
    pub(super) fn arma_fn(&self, m: &Model, par: &[f64], trans: bool) -> Result<f64, Error> {
        self.count()?;
        let (phi, theta) = trans_pars(par, &self.arma, trans);
        let Ok(mut z) = up_arima(m, &phi, &theta) else {
            return Ok(f64::MAX);
        };
        let x = self.centred(par);
        let res = arima_like(&x, &mut z, false);
        let nu = res.nu as f64;
        let s2 = res.ssq / nu;
        Ok(0.5 * (s2.ln() + res.sumlog / nu))
    }
}

// The optimiser's stage, under R's parscale.

/// R's `optim(par, fn, method = "BFGS")` on p/parscale (`optim.c:81`,
/// `:131-148`): the start divided by parscale, the answer multiplied back.
/// A non-finite value at the start is E101 naming `x`, as `vmmin` stops
/// (`src/appl/optim.c:147`).
fn stage(
    f: &mut Objective<'_>,
    init: &[f64],
    parscale: &[f64],
    o: &Opts,
    what: &str,
) -> Result<Outcome, Error> {
    let dpar: Vec<f64> = init.iter().zip(parscale).map(|(v, s)| v / s).collect();
    let mut scaled = |x: &[f64]| {
        let y: Vec<f64> = x.iter().zip(parscale).map(|(v, s)| v * s).collect();
        f(&y)
    };
    let f0 = scaled(&dpar)?;
    if !f0.is_finite() {
        return Err(domain(
            W,
            "x",
            format!("a series whose {what} objective at its start is {f0}"),
        ));
    }
    let ndeps = Settings::new(init.len()).ndeps;
    let unscale = |m: Minimum| Minimum {
        par: m.par.iter().zip(parscale).map(|(v, s)| v * s).collect(),
        ..m
    };
    Ok(
        match bfgs_outcome(W, &mut scaled, &dpar, o.reltol, &ndeps, o.maxit)? {
            Outcome::Converged(m) => Outcome::Converged(unscale(m)),
            Outcome::Capped(m) => Outcome::Capped(unscale(m)),
        },
    )
}

/// A stage at its cap, E110 [W10], where R warns.
fn converged(out: Outcome, maxit: u64) -> Result<Minimum, Error> {
    match out {
        Outcome::Converged(m) => Ok(m),
        Outcome::Capped(_) => Err(Refusal::NoConvergence {
            method: "BFGS".into(),
            cap: maxit,
        }
        .error(W)),
    }
}

// The variance.

/// R's `solve(a, b)` (`solve.R:36-37`; `La_solve`, `Lapack.c:1192-1272`):
/// E106 at an exact zero pivot of the LU, or at a 1-norm reciprocal
/// condition number below ε, computed from the inverse where LAPACK
/// estimates it (§S12 item 13). `word` names the word refused; RFC-0021
/// §S8's log-rank test solves by it too.
pub(crate) fn solve(word: &str, a: &DMatrix<f64>, b: &DMatrix<f64>) -> Result<DMatrix<f64>, Error> {
    let lu = a.clone().lu();
    let u = lu.u();
    if (0..u.nrows()).any(|i| u[(i, i)] == 0.0) {
        return Err(Refusal::Singular.error(word));
    }
    let Some(inv) = lu.try_inverse() else {
        return Err(Refusal::Singular.error(word));
    };
    let norm1 = |m: &DMatrix<f64>| {
        (0..m.ncols())
            .map(|j| m.column(j).iter().map(|v| v.abs()).sum::<f64>())
            .fold(0.0f64, f64::max)
    };
    let rcond = 1.0 / (norm1(a) * norm1(&inv));
    if rcond.is_nan() || rcond < f64::EPSILON {
        return Err(Refusal::Singular.error(word));
    }
    match a.clone().lu().solve(b) {
        Some(x) => Ok(x),
        None => Err(Refusal::Singular.error(word)),
    }
}

/// The variance: `solve(H·n.used)`, or under `transform.pars`
/// Aᵀ·solve(H·n.used, A) (`arima.R:263`, `:330-334`), then each diagonal
/// entry checked positive, E106 [author] (D283 choice 15).
pub(super) fn variance(
    h: &[Vec<f64>],
    n_used: usize,
    jacobian: Option<&[Vec<f64>]>,
) -> Result<Vec<Vec<f64>>, Error> {
    let k = h.len();
    let hn = DMatrix::from_fn(k, k, |i, j| h[i][j] * n_used as f64);
    let var = match jacobian {
        None => solve(W, &hn, &DMatrix::identity(k, k))?,
        Some(a) => {
            let a = DMatrix::from_fn(k, k, |i, j| a[i][j]);
            let x = solve(W, &hn, &a)?;
            a.transpose() * x
        }
    };
    for i in 0..k {
        let v = var[(i, i)];
        if v.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
            return Err(Refusal::NotPositiveDefinite {
                pivot: i + 1,
                value: v,
            }
            .error(W));
        }
    }
    Ok((0..k)
        .map(|i| (0..k).map(|j| var[(i, j)]).collect())
        .collect())
}

// The fit.

/// What [`fit`] answers before it is put in a MAP.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Fit {
    pub(super) coef: Vec<f64>,
    pub(super) names: Vec<String>,
    pub(super) var: Vec<Vec<f64>>,
    pub(super) sigma2: f64,
    pub(super) loglik: f64,
    pub(super) aic: Option<f64>,
    pub(super) residuals: Vec<f64>,
    pub(super) n_used: usize,
    pub(super) ncond: usize,
    pub(super) model: Model,
    pub(super) mean: f64,
    pub(super) arma: Arma,
}

/// The CSS stage of CSS-ML, as R runs it (`arima.R:269-270`); a test
/// replaces it to put the stage at its cap.
pub(super) type CssStage<'a> =
    dyn FnMut(&mut Objective<'_>, &[f64], &[f64], &Opts) -> Result<Outcome, Error> + 'a;

/// The production CSS stage.
pub(super) fn css_stage(
    f: &mut Objective<'_>,
    init: &[f64],
    parscale: &[f64],
    o: &Opts,
) -> Result<Outcome, Error> {
    stage(f, init, parscale, o, "CSS")
}

/// R's `arima` (`arima.R:105-370`) on a series already read.
pub(super) fn fit(x: Vec<f64>, o: &Opts, css: &mut CssStage<'_>) -> Result<Fit, Error> {
    let n = x.len();
    let [p, d, q] = o.order;
    let [sp, sd, sq] = o.seasonal;
    // `period` is read only when `seasonal` is not all 0; R's frequency of
    // a plain vector is 1 (`arima.R:133-134`).
    let ns = if o.seasonal == [0; 3] {
        1
    } else {
        o.period.unwrap_or(1)
    };
    let arma = Arma {
        p,
        q,
        sp,
        sq,
        ns,
        d,
        sd,
    };
    // §S10's caps, before any work.
    if n as u64 > N_CAP {
        return Err(Refusal::Cap {
            what: format!("n = {n}"),
            cap: N_CAP,
        }
        .error(W));
    }
    let big = |a: usize, b: usize| (a as u64).saturating_mul(b as u64);
    let r = big(ns, sp)
        .saturating_add(p as u64)
        .max(big(ns, sq).saturating_add(q as u64).saturating_add(1));
    if r > R_CAP {
        return Err(Refusal::Cap {
            what: format!("r = max(p + s·P, q + s·Q + 1) = {r}"),
            cap: R_CAP,
        }
        .error(W));
    }
    let nd = big(ns, sd).saturating_add(d as u64);
    let side = r.saturating_add(nd);
    let work = side.saturating_mul(side).saturating_mul(n as u64);
    if work > EVAL_CAP {
        return Err(Refusal::Cap {
            what: format!("(r + d)²·n = {work}"),
            cap: EVAL_CAP,
        }
        .error(W));
    }
    let delta = delta(&arma);
    let narma = arma.narma();
    let ncxreg = usize::from(o.include_mean && d + sd == 0);
    let n_used = n as i64 - delta.len() as i64;
    if n_used <= 0 {
        return Err(domain(
            W,
            "x",
            format!("{n} values, which leave n.used = {n_used} after differencing"),
        ));
    }
    let n_used = n_used as usize;
    let k = narma + ncxreg;
    if k > n_used {
        return Err(domain(
            W,
            "x",
            format!("{n} values, which leave n.used = {n_used} for {k} parameters"),
        ));
    }
    let method = o.method;
    let ncond = match method {
        Method::Css | Method::CssMl => d + sd * ns + p + ns * sp,
        Method::Ml => 0,
    };
    let no_optim = k == 0;
    let transform_pars = o.transform_pars && !no_optim;
    let mut init = vec![0.0f64; narma];
    let mut parscale = vec![1.0f64; narma];
    if ncxreg > 0 {
        if x.iter().all(|v| *v == x[0]) {
            return Err(domain(
                W,
                "x",
                format!("a constant series, every value {}, with a mean", x[0]),
            ));
        }
        // The least squares on a column of 1s, in closed form (§S12 item 14).
        let m = real_mean(&x);
        let ss: f64 = x.iter().map(|v| (v - m) * (v - m)).sum();
        let s = (ss / (n - 1) as f64).sqrt();
        let ses = s / (n as f64).sqrt();
        let ps = 10.0 * ses;
        if !(ps > 0.0 && ps.is_finite()) {
            return Err(domain(
                W,
                "x",
                format!("a series whose intercept parscale is {ps}"),
            ));
        }
        init.push(m);
        parscale.push(ps);
    }
    let pr = Problem {
        x,
        arma,
        ncxreg,
        ncond,
        calls: Cell::new(0),
    };
    let ndeps = Settings::new(k).ndeps;
    let (coef, var, value, sigma2, residuals, model, ncond) = if method == Method::Css {
        let (par, value, h) = if no_optim {
            (Vec::new(), pr.arma_css(&[])?, Vec::new())
        } else {
            let mut f = |par: &[f64]| pr.arma_css(par);
            let m = converged(stage(&mut f, &init, &parscale, o, "CSS")?, o.maxit)?;
            let h = hessian(W, &mut f, &m.par, &ndeps, &parscale)?;
            (m.par, m.value, h)
        };
        let (phi, theta) = trans_pars(&par, &arma, false);
        let mut model = make_arima(&phi, &theta, &delta, o.kappa).map_err(lag_cap)?;
        let xc = pr.centred(&par);
        arima_like(&xc, &mut model, true);
        let (sigma2, resid) = arima_css(&xc, &arma, &phi, &theta, ncond);
        let var = if no_optim {
            Vec::new()
        } else {
            variance(&h, n_used, None)?
        };
        (par, var, value, sigma2, resid, model, ncond)
    } else {
        if method == Method::CssMl {
            if !no_optim {
                let mut f = |par: &[f64]| pr.arma_css(par);
                // A CSS stage at its cap is discarded (`arima.R:271`).
                if let Outcome::Converged(m) = css(&mut f, &init, &parscale, o)? {
                    init = m.par;
                }
            }
            if p > 0 && !ar_check(&init[..p])? {
                return Err(domain(
                    W,
                    "x",
                    "a series whose AR part from CSS is not stationary".into(),
                ));
            }
            if sp > 0 && !ar_check(&init[p + q..p + q + sp])? {
                return Err(domain(
                    W,
                    "x",
                    "a series whose seasonal AR part from CSS is not stationary".into(),
                ));
            }
        }
        if transform_pars {
            init = inv_trans(&init, &arma);
            if q > 0 {
                let inv = ma_invert(&init[p..p + q])?;
                init[p..p + q].copy_from_slice(&inv);
            }
            if sq > 0 {
                let at = p + q + sp;
                let inv = ma_invert(&init[at..at + sq])?;
                init[at..at + sq].copy_from_slice(&inv);
            }
        }
        let (phi, theta) = trans_pars(&init, &arma, transform_pars);
        let model0 = make_arima(&phi, &theta, &delta, o.kappa).map_err(lag_cap)?;
        let mut f = |par: &[f64]| pr.arma_fn(&model0, par, transform_pars);
        let (mut coef, mut value, mut h) = if no_optim {
            (Vec::new(), f(&[])?, Vec::new())
        } else {
            let m = converged(stage(&mut f, &init, &parscale, o, "ML")?, o.maxit)?;
            let h = hessian(W, &mut f, &m.par, &ndeps, &parscale)?;
            (m.par, m.value, h)
        };
        let var = if transform_pars {
            let found = coef.clone();
            if q > 0 {
                let inv = ma_invert(&coef[p..p + q])?;
                coef[p..p + q].copy_from_slice(&inv);
            }
            if sq > 0 {
                let at = p + q + sp;
                let inv = ma_invert(&coef[at..at + sq])?;
                coef[at..at + sq].copy_from_slice(&inv);
            }
            if coef != found {
                // optim(..., maxit = 0, hessian = TRUE) (`arima.R:318-327`):
                // vmmin's one evaluation at the scaled point, then optimhess.
                let par: Vec<f64> = coef
                    .iter()
                    .zip(&parscale)
                    .map(|(v, s)| (v / s) * s)
                    .collect();
                value = f(&par)?;
                h = hessian(W, &mut f, &par, &ndeps, &parscale)?;
                coef = par;
            }
            let a = grad_trans(&coef, &arma);
            let var = variance(&h, n_used, Some(&a))?;
            coef = undo_pars(&coef, &arma);
            var
        } else if no_optim {
            Vec::new()
        } else {
            variance(&h, n_used, None)?
        };
        let (phi, theta) = trans_pars(&coef, &arma, false);
        let mut model = make_arima(&phi, &theta, &delta, o.kappa).map_err(lag_cap)?;
        let xc = pr.centred(&coef);
        let val = arima_like(&xc, &mut model, true);
        let sigma2 = val.ssq / n_used as f64;
        // R's ncond is 0 after the CSS stage (`arima.R:279`), and ML's is 0.
        (coef, var, value, sigma2, val.resid, model, 0)
    };
    let nu = n_used as f64;
    let dev = 2.0 * nu * value + nu + nu * (2.0 * std::f64::consts::PI).ln();
    let aic = (method != Method::Css).then_some(dev + 2.0 * k as f64 + 2.0);
    let loglik = -0.5 * dev;
    if !(sigma2 > 0.0 && sigma2.is_finite()) {
        return Err(domain(W, "x", format!("a series whose sigma2 is {sigma2}")));
    }
    if !loglik.is_finite() {
        return Err(domain(
            W,
            "x",
            format!("a series whose log-likelihood is {loglik}"),
        ));
    }
    let mut names = Vec::with_capacity(k);
    for (prefix, m) in [("ar", p), ("ma", q), ("sar", sp), ("sma", sq)] {
        names.extend((1..=m).map(|i| format!("{prefix}{i}")));
    }
    if ncxreg > 0 {
        names.push("intercept".into());
    }
    let mean = if ncxreg > 0 { coef[narma] } else { 0.0 };
    Ok(Fit {
        coef,
        names,
        var,
        sigma2,
        loglik,
        aic,
        residuals,
        n_used,
        ncond,
        model,
        mean,
        arma,
    })
}

/// `getQ0`'s r above 350, which §S10's cap of 50 keeps out of reach.
fn lag_cap(_: LagTooLarge) -> Error {
    Refusal::Cap {
        what: "r".into(),
        cap: 350,
    }
    .error(W)
}

// The answer.

/// A column-major rd×rd matrix as a LIST of rows.
fn rows(m: &[f64], rd: usize) -> Result<BundValue, Error> {
    let mut out = Vec::with_capacity(rd);
    for i in 0..rd {
        let row: Vec<f64> = (0..rd).map(|j| m[i + rd * j]).collect();
        out.push(finite_list(W, "a state-space matrix", row)?);
    }
    Ok(BundValue::list(out))
}

fn ints(xs: &[usize]) -> BundValue {
    BundValue::list(xs.iter().map(|v| int(*v)).collect())
}

fn answer(f: Fit, o: &Opts) -> Result<BundValue, Error> {
    let mut m = BTreeMap::new();
    let k = f.coef.len();
    let se: Vec<f64> = (0..k).map(|i| f.var[i][i].sqrt()).collect();
    let mut vcov = Vec::with_capacity(k);
    for row in &f.var {
        vcov.push(finite_list(W, "the covariance", row.clone())?);
    }
    m.insert("coef".to_string(), finite_list(W, "a coefficient", f.coef)?);
    m.insert(
        "names".to_string(),
        BundValue::list(f.names.iter().map(BundValue::str).collect()),
    );
    m.insert("se".to_string(), finite_list(W, "a standard error", se)?);
    m.insert("vcov".to_string(), BundValue::list(vcov));
    m.insert("sigma2".to_string(), BundValue::float(f.sigma2));
    m.insert("loglik".to_string(), BundValue::float(f.loglik));
    if let Some(aic) = f.aic {
        m.insert("aic".to_string(), BundValue::float(aic));
    }
    m.insert(
        "residuals".to_string(),
        finite_list(W, "a residual", f.residuals)?,
    );
    m.insert("nobs".to_string(), int(f.n_used));
    m.insert("n.cond".to_string(), int(f.ncond));
    m.insert("method".to_string(), BundValue::str(o.method.r()));
    m.insert("order".to_string(), ints(&o.order));
    m.insert("seasonal".to_string(), ints(&o.seasonal));
    m.insert("period".to_string(), int(f.arma.ns));
    let md = &f.model;
    let rd = md.rd();
    let mut mm = BTreeMap::new();
    mm.insert("phi".to_string(), finite_list(W, "phi", md.phi.clone())?);
    mm.insert(
        "theta".to_string(),
        finite_list(W, "theta", md.theta.clone())?,
    );
    mm.insert(
        "delta".to_string(),
        finite_list(W, "delta", md.delta.clone())?,
    );
    mm.insert("Z".to_string(), finite_list(W, "Z", md.z.clone())?);
    mm.insert("a".to_string(), finite_list(W, "a", md.a.clone())?);
    mm.insert("P".to_string(), rows(&md.p, rd)?);
    mm.insert("T".to_string(), rows(&md.t, rd)?);
    mm.insert("V".to_string(), rows(&md.v, rd)?);
    mm.insert("h".to_string(), BundValue::float(md.h));
    mm.insert("Pn".to_string(), rows(&md.pn, rd)?);
    mm.insert("mean".to_string(), BundValue::float(f.mean));
    m.insert("model".to_string(), BundValue::map(mm));
    Ok(BundValue::map(m))
}

/// `ts.arima` (`x opts -- MAP`).
pub(super) fn ts_arima(vm: &mut dyn Vm) -> Result<(), Error> {
    let v = operands(vm, W, 2)?;
    let x = series(W, &v[0])?;
    let o = read_opts(&v[1])?;
    let f = fit(x, &o, &mut css_stage)?;
    vm.push(answer(f, &o)?);
    Ok(())
}

pub(super) mod predict;

#[cfg(test)]
mod tests;
