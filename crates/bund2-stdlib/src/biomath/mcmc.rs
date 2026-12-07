//! RFC-0022 §S4 to §S6: the random-walk Metropolis sampler,
//! `mcmc.metropolis`, and the slice sampler, `mcmc.slice`, each
//! `logdensity start opts -- chain`.
//!
//! **The log-density** is a LAMBDA `x -- y`, x a LIST of k FLOATs, run by
//! the bridge as `fit.mle`'s lambda is, and read by
//! [`super::dynamics::call1_density`]: a finite number, an INTEGER
//! converting, or −∞, a point of density 0, whose proposal is rejected
//! (X8). NaN, +∞ and anything else are E112. At the start NaN and +∞ are
//! E112 as anywhere, and −∞ is E101 naming `start` (D289 8).
//!
//! **A step** draws k standard normals z from the VM's generator, in
//! coordinate order (`statrs`'s `Normal`, as `dist.sample` draws), and
//! proposes x′ = x + scale ⊙ z, or x′ = x + Lz with L the lower Cholesky
//! factor of `cov` (X7). A proposal with a coordinate that is not finite is
//! E114 (D289 6). Then one uniform u by `gen::<f64>()`, and x′ is accepted
//! when log u < ℓ(x′) − ℓ(x), on the log scale (D288 3). The uniform is
//! drawn on every step, so the stream advances k + 1 draws a step whatever
//! is accepted. The lambda runs after the step's draws and may draw from
//! the same generator; its draws interleave (D288 4).
//!
//! **The chain** is `burnin + steps·thin` steps from `start`; the first
//! `burnin` are discarded, then every `thin`-th kept. One chain per call
//! (X6): several are several calls, each after `rng.derive`'s seed and
//! `rng.seed`.
//!
//! **Work (§S6, D39).** k above `K_CAP` is E111, as the minimisers refuse
//! it (D289 7); then the calls, `burnin + steps·thin + 1`, above
//! `CALL_CAP`; then the draws, `(burnin + steps·thin)·(k + 1)`, above 10⁸;
//! then the answer's `steps·k` cells above 10⁸. Each is E111 before the
//! first call and the first draw, the counts saturating. A refusal
//! mid-chain consumes the operands and pushes nothing (D36).
//!
//! **The answer** is a MAP: `draws`, a MATRIX of `steps` rows and k
//! columns; `logdensity`, the kept ℓ values; `accepted`, the count of
//! accepted proposals over all the steps; `rate`, that count over them.
//!
//! **`mcmc.slice` (§S5)** updates each coordinate in order by Neal's
//! stepping-out and shrinkage (Neal 2003, Figures 3 and 5), ℓ evaluated
//! with the other coordinates fixed. For each: an Exp(1) draw e by
//! `statrs`'s `Exp`, and the level y = ℓ(x₀) − e, ℓ(x₀) carried from the
//! last accepted point; u, and L = x₀ − w·u, R = L + w; v, and
//! J = ⌊m·v⌋, K = (m − 1) − J, L stepped left by w while J > 0 and
//! ℓ(L) > y, all the left steps first, then R right while K > 0 and
//! ℓ(R) > y; then a uniform u′ per point tried, x₁ = L + u′·(R − L),
//! accepted when ℓ(x₁) > y, else L or R shrunk to x₁ on x₁'s side of x₀.
//! A slice point that is not finite is E114 (D289 6), and `max.shrink`
//! points tried without acceptance are E110. Options: the chain's
//! length as above, `width` (w, a positive number or a LIST of k, default
//! 1), `max.steps` (m, default 100) and `max.shrink` (default 10⁴). Its
//! certain calls, k·(`burnin + steps·thin`) + 1, above `CALL_CAP` are
//! E111 before any draw; past them the count depends on the draws, and the
//! call past the cap is E111 mid-chain. It answers `draws` and
//! `logdensity` as above, and `evaluations`, every call of the lambda,
//! the start's included.
//!
//! The samplers are opaque, plain only (B10). **`mcmc.ess`** (§S7, §S8)
//! reads chains and answers `coda`'s `effectiveSize`, in [`ess`], and
//! **`mcmc.rhat`** (§S9) reads chains and options and answers `coda`'s
//! `gelman.diag`, in [`rhat`]; **`mcmc.summary`** (RFC-0023 §S4) reads
//! chains and options and answers `coda`'s `summary`, in [`summary`];
//! **`mcmc.hpd`** (§S5) and **`mcmc.geweke`** (§S6) answer `coda`'s
//! `HPDinterval` and `geweke.diag` per chain, in [`hpd`] and [`geweke`], a
//! MAP for one chain and a LIST of MAPs for a LIST of chains, even of one.
//! They call no lambda and have the plain and `.` forms.

use std::collections::BTreeMap;

use bund2_api::{Error, Registry, StackEffect, Vm, WordKind};
use bund2_value::{BundValue, INTEGER, LIST, MATRIX};

use rand::Rng as _;
use rand::distributions::Distribution as _;
use statrs::distribution as sd;

use super::dynamics::{call1_density, lambda};
use super::infer::table;
use super::mva::{flag, opts_map, unknown};
use super::operand::{WIDTH, domain, list, operands, real};
use super::optim::minimise::{CALL_CAP, start};
use super::optim::{count, positive};
use super::refuse::Refusal;
use super::rng::with_rng;

mod ess;
mod geweke;
mod hpd;
mod rhat;
mod summary;

/// The most draws one chain makes, and the most cells its `draws` holds
/// (§S6), as `boot.sample`'s R·n.
const DRAW_CAP: u64 = 100_000_000;

/// A lambda `x -- y` read as a log-density, its calls counted against
/// [`CALL_CAP`] (§S6, X9).
struct Density {
    word: &'static str,
    f: Vec<BundValue>,
    calls: u64,
}

impl Density {
    fn new(word: &'static str, f: Vec<BundValue>) -> Self {
        Density { word, f, calls: 0 }
    }

    /// ℓ(x): finite or −∞, else E112; the call past [`CALL_CAP`] is E111.
    fn at(&mut self, vm: &mut dyn Vm, x: &[f64]) -> Result<f64, Error> {
        self.calls += 1;
        if self.calls > CALL_CAP {
            return Err(Refusal::Cap {
                what: "the count of lambda calls".into(),
                cap: CALL_CAP,
            }
            .error(self.word));
        }
        call1_density(vm, self.word, &self.f, list(x.to_vec()))
    }

    /// ℓ at the start: −∞ there is E101 naming `start` (D289 8).
    fn at_start(&mut self, vm: &mut dyn Vm, x: &[f64]) -> Result<f64, Error> {
        let y = self.at(vm, x)?;
        if y == f64::NEG_INFINITY {
            return Err(domain(
                self.word,
                "start",
                "a point whose log-density is −∞".into(),
            ));
        }
        Ok(y)
    }
}

/// `steps`, `burnin` and `thin`, as both samplers read them (§S4).
#[derive(Clone, Copy, Debug)]
struct Length {
    steps: u64,
    burnin: u64,
    thin: u64,
}

impl Length {
    fn new() -> Self {
        Length {
            steps: 1000,
            burnin: 0,
            thin: 1,
        }
    }

    /// Reads `key` if it is one of the three; false if it is not.
    fn read(&mut self, word: &str, key: &str, x: &BundValue) -> Result<bool, Error> {
        match key {
            "steps" => self.steps = count(word, key, x)?,
            "thin" => self.thin = count(word, key, x)?,
            "burnin" => {
                self.burnin = match x.unboxed() {
                    BundValue::Int(i, _) if x.dt() == INTEGER && *i >= 0 => i.unsigned_abs(),
                    _ => return Err(domain(word, key, x.summary(WIDTH))),
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// `burnin + steps·thin`, saturating (§S6).
    fn total(self) -> u64 {
        self.burnin
            .saturating_add(self.steps.saturating_mul(self.thin))
    }

    /// Whether step `s`, 1-based, is kept.
    fn kept(self, s: u64) -> bool {
        s > self.burnin && (s - self.burnin).is_multiple_of(self.thin)
    }
}

/// How a proposal's step is made from z.
enum Proposal {
    /// scale ⊙ z.
    Scale(Vec<f64>),
    /// Lz, L lower triangular, row by row.
    Chol(Vec<Vec<f64>>),
}

impl Proposal {
    fn step(&self, z: &[f64]) -> Vec<f64> {
        match self {
            Proposal::Scale(s) => s.iter().zip(z).map(|(s, z)| s * z).collect(),
            Proposal::Chol(l) => l
                .iter()
                .map(|row| row.iter().zip(z).map(|(a, z)| a * z).sum())
                .collect(),
        }
    }
}

/// A positive number for every coordinate, or a LIST of k positive numbers.
fn per_coordinate(word: &str, key: &str, x: &BundValue, k: usize) -> Result<Vec<f64>, Error> {
    if x.dt() == LIST {
        let bad = || domain(word, key, x.summary(WIDTH));
        let items = x.as_list().unwrap_or(&[]);
        if items.len() != k {
            return Err(bad());
        }
        items
            .iter()
            .map(|item| positive(word, key, item).map_err(|_| bad()))
            .collect()
    } else {
        Ok(vec![positive(word, key, x)?; k])
    }
}

/// `cov`'s lower Cholesky factor: a k × k symmetric MATRIX whose every
/// pivot is above 0, else E101 naming `cov`.
#[expect(clippy::needless_range_loop, reason = "Cholesky's index form")]
fn cov_factor(word: &str, x: &BundValue, k: usize) -> Result<Vec<Vec<f64>>, Error> {
    if x.dt() != MATRIX {
        return Err(domain(word, "cov", x.summary(WIDTH)));
    }
    let a = table(word, "cov", x)?;
    if a.len() != k || a.iter().any(|r| r.len() != k) {
        return Err(domain(
            word,
            "cov",
            format!("a MATRIX of {} rows, where {k} × {k} is required", a.len()),
        ));
    }
    for i in 0..k {
        for j in 0..i {
            if a[i][j] != a[j][i] {
                return Err(domain(
                    word,
                    "cov",
                    format!("a MATRIX that is not symmetric at [{}, {}]", i + 1, j + 1),
                ));
            }
        }
    }
    let mut l = vec![vec![0.0f64; k]; k];
    for j in 0..k {
        let mut d = a[j][j];
        for m in 0..j {
            d -= l[j][m] * l[j][m];
        }
        if d.is_nan() || d <= 0.0 {
            return Err(domain(
                word,
                "cov",
                format!("a MATRIX that is not positive definite (pivot {})", j + 1),
            ));
        }
        let d = d.sqrt();
        l[j][j] = d;
        for i in j + 1..k {
            let mut s = a[i][j];
            for m in 0..j {
                s -= l[i][m] * l[j][m];
            }
            l[i][j] = s / d;
        }
    }
    Ok(l)
}

/// `mcmc.metropolis`'s options.
fn metropolis_opts(word: &str, v: &BundValue, k: usize) -> Result<(Length, Proposal), Error> {
    let mut len = Length::new();
    let mut scale = None;
    let mut cov = None;
    for (key, x) in opts_map(word, v)? {
        if len.read(word, key, x)? {
            continue;
        }
        match key.as_str() {
            "scale" => scale = Some(per_coordinate(word, key, x, k)?),
            "cov" => cov = Some(cov_factor(word, x, k)?),
            _ => return Err(unknown(word, key)),
        }
    }
    let proposal = match (scale, cov) {
        (Some(_), Some(_)) => {
            return Err(domain(
                word,
                "scale",
                "a scale given with cov, which sets the proposal's scale".into(),
            ));
        }
        (_, Some(l)) => Proposal::Chol(l),
        (Some(s), None) => Proposal::Scale(s),
        (None, None) => Proposal::Scale(vec![1.0; k]),
    };
    Ok((len, proposal))
}

/// E111 when `n` exceeds `cap`, naming `what`.
fn capped(word: &str, n: u64, cap: u64, what: impl FnOnce() -> String) -> Result<(), Error> {
    if n > cap {
        return Err(Refusal::Cap { what: what(), cap }.error(word));
    }
    Ok(())
}

/// k standard normal draws, in coordinate order, as `dist.sample` draws.
fn normals(g: &mut rand::rngs::StdRng, k: usize) -> Result<Vec<f64>, Error> {
    let d = sd::Normal::new(0.0, 1.0)
        .map_err(|e| Error::internal(format!("the standard normal refused its parameters: {e}")))?;
    Ok((0..k).map(|_| d.sample(g)).collect())
}

/// The chain's answer.
fn answer(draws: Vec<Vec<f64>>, logdensity: Vec<f64>, extra: Vec<(&str, BundValue)>) -> BundValue {
    let mut m = BTreeMap::new();
    m.insert(
        "draws".to_string(),
        BundValue::matrix(
            draws
                .into_iter()
                .map(|r| r.into_iter().map(BundValue::float).collect())
                .collect(),
        ),
    );
    m.insert("logdensity".to_string(), list(logdensity));
    for (k, v) in extra {
        m.insert(k.to_string(), v);
    }
    BundValue::map(m)
}

fn int(x: u64) -> BundValue {
    BundValue::int(i64::try_from(x).unwrap_or(i64::MAX))
}

/// `mcmc.metropolis` (`logdensity start opts -- chain`).
fn mcmc_metropolis(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "mcmc.metropolis";
    let v = operands(vm, W, 3)?;
    let f = lambda(W, "logdensity", &v[0])?.to_vec();
    let mut x = start(W, "start", &v[1])?;
    let k = x.len();
    let (len, proposal) = metropolis_opts(W, &v[2], k)?;
    let total = len.total();
    let kk = k as u64;
    capped(W, total.saturating_add(1), CALL_CAP, || {
        format!("{total} steps and the start's call to the lambda")
    })?;
    capped(W, total.saturating_mul(kk + 1), DRAW_CAP, || {
        format!("{total} steps of {} draws", kk + 1)
    })?;
    capped(W, len.steps.saturating_mul(kk), DRAW_CAP, || {
        format!("{} kept draws of {k} coordinates", len.steps)
    })?;
    let mut ell = Density::new(W, f);
    let mut lx = ell.at_start(vm, &x)?;
    let mut draws = Vec::with_capacity(len.steps as usize);
    let mut kept = Vec::with_capacity(len.steps as usize);
    let mut accepted = 0u64;
    for s in 1..=total {
        let z = with_rng(vm, |g| normals(g, k))?;
        let eps = proposal.step(&z);
        let y: Vec<f64> = x.iter().zip(&eps).map(|(a, e)| a + e).collect();
        if let Some(i) = y.iter().position(|c| !c.is_finite()) {
            return Err(Refusal::Overflow {
                expression: format!("a proposal, at coordinate {}", i + 1),
            }
            .error(W));
        }
        let u: f64 = with_rng(vm, |g| g.r#gen());
        let ly = ell.at(vm, &y)?;
        if u.ln() < ly - lx {
            x = y;
            lx = ly;
            accepted += 1;
        }
        if len.kept(s) {
            draws.push(x.clone());
            kept.push(lx);
        }
    }
    let rate = accepted as f64 / total as f64;
    vm.push(answer(
        draws,
        kept,
        vec![
            ("accepted", int(accepted)),
            ("rate", BundValue::float(rate)),
        ],
    ));
    Ok(())
}

/// `mcmc.slice`'s options: `width`, `max.steps` and `max.shrink` beside
/// the chain's length (§S5).
struct SliceOpts {
    len: Length,
    width: Vec<f64>,
    max_steps: u64,
    max_shrink: u64,
}

fn slice_opts(word: &str, v: &BundValue, k: usize) -> Result<SliceOpts, Error> {
    let mut o = SliceOpts {
        len: Length::new(),
        width: vec![1.0; k],
        max_steps: 100,
        max_shrink: 10_000,
    };
    for (key, x) in opts_map(word, v)? {
        if o.len.read(word, key, x)? {
            continue;
        }
        match key.as_str() {
            "width" => o.width = per_coordinate(word, key, x, k)?,
            "max.steps" => o.max_steps = count(word, key, x)?,
            "max.shrink" => o.max_shrink = count(word, key, x)?,
            _ => return Err(unknown(word, key)),
        }
    }
    Ok(o)
}

/// A slice point, finite or E114 (D289 6).
fn slice_point(word: &str, p: f64, i: usize) -> Result<f64, Error> {
    if p.is_finite() {
        Ok(p)
    } else {
        Err(Refusal::Overflow {
            expression: format!("a slice point, at coordinate {}", i + 1),
        }
        .error(word))
    }
}

/// ℓ at `x` with coordinate `i` set to `p`.
fn at_coordinate(
    vm: &mut dyn Vm,
    ell: &mut Density,
    x: &[f64],
    i: usize,
    p: f64,
) -> Result<f64, Error> {
    let mut y = x.to_vec();
    y[i] = p;
    ell.at(vm, &y)
}

/// One coordinate's update by Neal's stepping-out and shrinkage (Neal
/// 2003, Figures 3 and 5), from `x` whose log-density is `lx`; answers
/// the new coordinate and its log-density.
fn slice_coordinate(
    vm: &mut dyn Vm,
    ell: &mut Density,
    x: &[f64],
    lx: f64,
    i: usize,
    o: &SliceOpts,
) -> Result<(f64, f64), Error> {
    let word = ell.word;
    let (x0, w, m) = (x[i], o.width[i], o.max_steps);
    // 1. The level, from the carried ℓ(x₀).
    let exp =
        sd::Exp::new(1.0).map_err(|e| Error::internal(format!("Exp(1) refused its rate: {e}")))?;
    let e: f64 = with_rng(vm, |g| exp.sample(g));
    let y = lx - e;
    // 2. The interval about x₀.
    let u: f64 = with_rng(vm, |g| g.r#gen());
    let mut l = slice_point(word, x0 - w * u, i)?;
    let mut r = slice_point(word, l + w, i)?;
    // 3. Stepping out, the left steps first.
    let v: f64 = with_rng(vm, |g| g.r#gen());
    let mut j = (m as f64 * v).floor() as u64;
    let mut kk = (m - 1) - j.min(m - 1);
    while j > 0 && at_coordinate(vm, ell, x, i, l)? > y {
        l = slice_point(word, l - w, i)?;
        j -= 1;
    }
    while kk > 0 && at_coordinate(vm, ell, x, i, r)? > y {
        r = slice_point(word, r + w, i)?;
        kk -= 1;
    }
    // 4. Shrinkage.
    for _ in 0..o.max_shrink {
        let u: f64 = with_rng(vm, |g| g.r#gen());
        let x1 = slice_point(word, l + u * (r - l), i)?;
        let l1 = at_coordinate(vm, ell, x, i, x1)?;
        if l1 > y {
            return Ok((x1, l1));
        }
        if x1 < x0 {
            l = x1;
        } else {
            r = x1;
        }
    }
    Err(Refusal::NoConvergence {
        method: "the slice's shrinkage".into(),
        cap: o.max_shrink,
    }
    .error(word))
}

/// `mcmc.slice` (`logdensity start opts -- chain`).
fn mcmc_slice(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "mcmc.slice";
    let v = operands(vm, W, 3)?;
    let f = lambda(W, "logdensity", &v[0])?.to_vec();
    let mut x = start(W, "start", &v[1])?;
    let k = x.len();
    let o = slice_opts(W, &v[2], k)?;
    let total = o.len.total();
    let kk = k as u64;
    capped(
        W,
        total.saturating_mul(kk).saturating_add(1),
        CALL_CAP,
        || format!("{total} steps of {k} coordinates, each at least one call to the lambda,"),
    )?;
    capped(W, o.len.steps.saturating_mul(kk), DRAW_CAP, || {
        format!("{} kept draws of {k} coordinates", o.len.steps)
    })?;
    let mut ell = Density::new(W, f);
    let mut lx = ell.at_start(vm, &x)?;
    let mut draws = Vec::with_capacity(o.len.steps as usize);
    let mut kept = Vec::with_capacity(o.len.steps as usize);
    for s in 1..=total {
        for i in 0..k {
            let (xi, li) = slice_coordinate(vm, &mut ell, &x, lx, i, &o)?;
            x[i] = xi;
            lx = li;
        }
        if o.len.kept(s) {
            draws.push(x.clone());
            kept.push(lx);
        }
    }
    vm.push(answer(draws, kept, vec![("evaluations", int(ell.calls))]));
    Ok(())
}

/// One chain's columns: a LIST of numbers is one variable; a MATRIX has the
/// draws as rows and the variables as columns (§S7). A non-finite cell is
/// E101 and a NONE E103; any other kind is E101 naming `chains` (D289 11).
fn chain_columns(word: &str, v: &BundValue) -> Result<Vec<Vec<f64>>, Error> {
    let cols = match v.dt() {
        LIST => vec![super::operand::whole(word, "chains", v)?],
        MATRIX => {
            let rows = table(word, "chains", v)?;
            let k = rows.first().map_or(0, Vec::len);
            (0..k)
                .map(|j| rows.iter().map(|r| r[j]).collect())
                .collect()
        }
        _ => return Err(domain(word, "chains", v.summary(WIDTH))),
    };
    if cols.is_empty() || cols[0].is_empty() {
        return Err(domain(word, "chains", "an empty chain".into()));
    }
    for col in &cols {
        if let Some(x) = col.iter().find(|x| !x.is_finite()) {
            return Err(domain(word, "chains", format!("a chain with the cell {x}")));
        }
    }
    Ok(cols)
}

/// Whether `chains` is a LIST of chains rather than one chain: its first
/// item a LIST or a MATRIX. `read_chains` reads by it, and `mcmc.hpd` and
/// `mcmc.geweke` shape their answers by it (RFC-0023 §S7).
fn several(v: &BundValue) -> bool {
    v.dt() == LIST
        && v.as_list()
            .and_then(|items| items.first())
            .is_some_and(|c| c.dt() == LIST || c.dt() == MATRIX)
}

/// `chains`: one chain, or a LIST of chains of one shape, E102 otherwise.
fn read_chains(word: &str, v: &BundValue) -> Result<Vec<Vec<Vec<f64>>>, Error> {
    if !several(v) {
        return Ok(vec![chain_columns(word, v)?]);
    }
    let items = v.as_list().unwrap_or(&[]);
    let chains = items
        .iter()
        .map(|c| chain_columns(word, c))
        .collect::<Result<Vec<_>, _>>()?;
    let shape = |c: &Vec<Vec<f64>>| (c[0].len(), c.len());
    let first = shape(&chains[0]);
    for c in &chains[1..] {
        let s = shape(c);
        if s.1 != first.1 {
            return Err(Refusal::Disagree {
                what: "the chains' variables".into(),
                n: first.1,
                m: s.1,
            }
            .error(word));
        }
        if s.0 != first.0 {
            return Err(Refusal::Disagree {
                what: "the chains' draws".into(),
                n: first.0,
                m: s.0,
            }
            .error(word));
        }
    }
    Ok(chains)
}

/// `mcmc.ess` (`chains -- ess`): `coda`'s `effectiveSize`, a LIST per
/// variable (§S8).
fn mcmc_ess(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "mcmc.ess";
    let v = operands(vm, W, 1)?;
    let chains = read_chains(W, &v[0])?;
    vm.push(list(ess::ess(W, &chains)?));
    Ok(())
}

/// `mcmc.rhat`'s options: `confidence` in (0, 1), `autoburnin` and
/// `multivariate` (§S9).
fn rhat_opts(word: &str, v: &BundValue) -> Result<rhat::Opts, Error> {
    let mut o = rhat::Opts::default();
    for (key, x) in opts_map(word, v)? {
        match key.as_str() {
            "confidence" => {
                let c = real(word, key, x)?;
                if !(c > 0.0 && c < 1.0) {
                    return Err(domain(word, key, x.summary(WIDTH)));
                }
                o.confidence = c;
            }
            "autoburnin" => o.autoburnin = flag(word, key, x)?,
            "multivariate" => o.multivariate = flag(word, key, x)?,
            _ => return Err(unknown(word, key)),
        }
    }
    Ok(o)
}

/// `mcmc.rhat` (`chains opts -- rhat`): `coda`'s `gelman.diag`, a MAP of
/// `psrf` and `upper`, a LIST per variable, and `mpsrf` when there are two
/// or more variables and `multivariate` is true (§S9).
fn mcmc_rhat(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "mcmc.rhat";
    let v = operands(vm, W, 2)?;
    let o = rhat_opts(W, &v[1])?;
    let chains = read_chains(W, &v[0])?;
    let r = rhat::rhat(W, &chains, o)?;
    let mut m = BTreeMap::new();
    m.insert("psrf".to_string(), list(r.psrf));
    m.insert("upper".to_string(), list(r.upper));
    if let Some(p) = r.mpsrf {
        m.insert("mpsrf".to_string(), BundValue::float(p));
    }
    vm.push(BundValue::map(m));
    Ok(())
}

/// `mcmc.summary`'s options: `quantiles`, a LIST of numbers in [0, 1]
/// (RFC-0023 §S4).
fn summary_opts(word: &str, v: &BundValue) -> Result<Vec<f64>, Error> {
    let mut probs = summary::PROBS.to_vec();
    for (key, x) in opts_map(word, v)? {
        match key.as_str() {
            "quantiles" => {
                let items = match x.dt() {
                    LIST => x.as_list().unwrap_or(&[]),
                    _ => return Err(domain(word, key, x.summary(WIDTH))),
                };
                probs = items
                    .iter()
                    .map(|p| {
                        let q = real(word, key, p)?;
                        if (0.0..=1.0).contains(&q) {
                            Ok(q)
                        } else {
                            Err(domain(word, key, p.summary(WIDTH)))
                        }
                    })
                    .collect::<Result<_, _>>()?;
            }
            _ => return Err(unknown(word, key)),
        }
    }
    Ok(probs)
}

/// `mcmc.summary` (`chains opts -- summary`): `coda`'s `summary`, a MAP of
/// `mean`, `sd`, `naive.se` and `ts.se` (a LIST per variable, `ts.se` NONE
/// where `spectrum0` refuses), `quantiles` (a LIST per variable), `probs`,
/// `draws` and `chains` (RFC-0023 §S4).
fn mcmc_summary(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "mcmc.summary";
    let v = operands(vm, W, 2)?;
    let probs = summary_opts(W, &v[1])?;
    let chains = read_chains(W, &v[0])?;
    let s = summary::summary(W, &chains, &probs)?;
    let mut m = BTreeMap::new();
    m.insert("mean".to_string(), list(s.mean));
    m.insert("sd".to_string(), list(s.sd));
    m.insert("naive.se".to_string(), list(s.naive_se));
    m.insert(
        "ts.se".to_string(),
        BundValue::list(
            s.ts_se
                .into_iter()
                .map(|t| t.map_or_else(BundValue::none, BundValue::float))
                .collect(),
        ),
    );
    m.insert(
        "quantiles".to_string(),
        BundValue::list(s.quantiles.into_iter().map(list).collect()),
    );
    m.insert("probs".to_string(), list(probs));
    m.insert("draws".to_string(), int(s.draws as u64));
    m.insert("chains".to_string(), int(s.chains as u64));
    vm.push(BundValue::map(m));
    Ok(())
}

/// `mcmc.hpd`'s options: `prob`, a number in (0, 1] (RFC-0023 §S5,
/// [author 4]).
fn hpd_opts(word: &str, v: &BundValue) -> Result<f64, Error> {
    let mut prob = 0.95;
    for (key, x) in opts_map(word, v)? {
        match key.as_str() {
            "prob" => {
                let p = real(word, key, x)?;
                if !(p > 0.0 && p <= 1.0) {
                    return Err(domain(word, key, x.summary(WIDTH)));
                }
                prob = p;
            }
            _ => return Err(unknown(word, key)),
        }
    }
    Ok(prob)
}

/// One answer per chain: a MAP for one chain, a LIST of MAPs for a LIST of
/// chains, even of one (RFC-0023 §S5, §S6, Y8).
fn per_chain(
    v: &BundValue,
    chains: &[Vec<Vec<f64>>],
    mut one: impl FnMut(&[Vec<f64>]) -> Result<BundValue, Error>,
) -> Result<BundValue, Error> {
    let maps = chains
        .iter()
        .map(|c| one(c))
        .collect::<Result<Vec<_>, _>>()?;
    if several(v) {
        return Ok(BundValue::list(maps));
    }
    let mut maps = maps.into_iter();
    match (maps.next(), maps.next()) {
        (Some(m), None) => Ok(m),
        _ => Err(Error::internal(
            "read_chains answers exactly one chain for an operand that is not a LIST of chains",
        )),
    }
}

/// `mcmc.hpd` (`chains opts -- intervals`): `coda`'s `HPDinterval`, per
/// chain a MAP of `lower` and `upper` (a LIST per variable) and `prob`,
/// gap/n (RFC-0023 §S5).
fn mcmc_hpd(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "mcmc.hpd";
    let v = operands(vm, W, 2)?;
    let prob = hpd_opts(W, &v[1])?;
    let chains = read_chains(W, &v[0])?;
    let answer = per_chain(&v[0], &chains, |c| {
        let h = hpd::hpd(W, c, prob)?;
        let mut m = BTreeMap::new();
        m.insert("lower".to_string(), list(h.lower));
        m.insert("upper".to_string(), list(h.upper));
        m.insert("prob".to_string(), BundValue::float(h.prob));
        Ok(BundValue::map(m))
    })?;
    vm.push(answer);
    Ok(())
}

/// `mcmc.geweke`'s options: `frac1` and `frac2`, each in [0, 1], their sum
/// at most 1 (RFC-0023 §S6, `geweke.R:3-11`).
fn geweke_opts(word: &str, v: &BundValue) -> Result<(f64, f64), Error> {
    let (mut f1, mut f2) = (geweke::FRAC1, geweke::FRAC2);
    for (key, x) in opts_map(word, v)? {
        let slot = match key.as_str() {
            "frac1" => &mut f1,
            "frac2" => &mut f2,
            _ => return Err(unknown(word, key)),
        };
        let f = real(word, key, x)?;
        if !(0.0..=1.0).contains(&f) {
            return Err(domain(word, key, x.summary(WIDTH)));
        }
        *slot = f;
    }
    if f1 + f2 > 1.0 {
        return Err(domain(
            word,
            "frac1 and frac2",
            format!("{f1} and {f2}, whose windows overlap"),
        ));
    }
    Ok((f1, f2))
}

/// `mcmc.geweke` (`chains opts -- diagnostic`): `coda`'s `geweke.diag`, per
/// chain a MAP of `z` (a LIST per variable) and `frac`, `[frac1 frac2]`
/// (RFC-0023 §S6).
fn mcmc_geweke(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "mcmc.geweke";
    let v = operands(vm, W, 2)?;
    let (f1, f2) = geweke_opts(W, &v[1])?;
    let chains = read_chains(W, &v[0])?;
    let answer = per_chain(&v[0], &chains, |c| {
        let z = geweke::geweke(W, c, f1, f2)?;
        let mut m = BTreeMap::new();
        m.insert("z".to_string(), list(z));
        m.insert("frac".to_string(), list(vec![f1, f2]));
        Ok(BundValue::map(m))
    })?;
    vm.push(answer);
    Ok(())
}

/// Register the `mcmc.` words: the samplers opaque and plain only (§S1).
pub fn register(r: &mut Registry) {
    r.register_native(
        "mcmc.metropolis",
        mcmc_metropolis,
        StackEffect::opaque(3),
        WordKind::Sync,
    );
    r.register_native(
        "mcmc.slice",
        mcmc_slice,
        StackEffect::opaque(3),
        WordKind::Sync,
    );
    r.register_native(
        "mcmc.ess",
        mcmc_ess,
        StackEffect::fixed(1, 1),
        WordKind::Sync,
    );
    crate::wb::bench!(r, "mcmc.ess", mcmc_ess, 1, 0);
    r.register_native(
        "mcmc.rhat",
        mcmc_rhat,
        StackEffect::fixed(2, 1),
        WordKind::Sync,
    );
    crate::wb::bench!(r, "mcmc.rhat", mcmc_rhat, 2, 0);
    r.register_native(
        "mcmc.summary",
        mcmc_summary,
        StackEffect::fixed(2, 1),
        WordKind::Sync,
    );
    crate::wb::bench!(r, "mcmc.summary", mcmc_summary, 2, 0);
    r.register_native(
        "mcmc.hpd",
        mcmc_hpd,
        StackEffect::fixed(2, 1),
        WordKind::Sync,
    );
    crate::wb::bench!(r, "mcmc.hpd", mcmc_hpd, 2, 0);
    r.register_native(
        "mcmc.geweke",
        mcmc_geweke,
        StackEffect::fixed(2, 1),
        WordKind::Sync,
    );
    crate::wb::bench!(r, "mcmc.geweke", mcmc_geweke, 2, 0);
}

/// The `mcmc.` words: the samplers, then the diagnostics, whose `.` forms
/// are registered beside them.
pub const WORDS: [&str; 7] = [
    "mcmc.metropolis",
    "mcmc.slice",
    "mcmc.ess",
    "mcmc.rhat",
    "mcmc.summary",
    "mcmc.hpd",
    "mcmc.geweke",
];

#[cfg(test)]
mod tests;

#[cfg(test)]
mod testkit;
