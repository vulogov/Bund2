//! RFC-0022 §S4 and §S6: the random-walk Metropolis sampler,
//! `mcmc.metropolis` (`logdensity start opts -- chain`).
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
//! Opaque, plain only (B10).

use std::collections::BTreeMap;

use bund2_api::{Error, Registry, StackEffect, Vm, WordKind};
use bund2_value::{BundValue, INTEGER, LIST, MATRIX};
use rand::Rng as _;
use rand::distributions::Distribution as _;
use statrs::distribution as sd;

use super::dynamics::{call1_density, lambda};
use super::infer::table;
use super::mva::{opts_map, unknown};
use super::operand::{WIDTH, domain, list, operands};
use super::optim::minimise::{CALL_CAP, start};
use super::optim::{count, positive};
use super::refuse::Refusal;
use super::rng::with_rng;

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

/// Register the `mcmc.` words: the samplers opaque and plain only (§S1).
pub fn register(r: &mut Registry) {
    r.register_native(
        "mcmc.metropolis",
        mcmc_metropolis,
        StackEffect::opaque(3),
        WordKind::Sync,
    );
}

/// The `mcmc.` words.
pub const WORDS: [&str; 1] = ["mcmc.metropolis"];

#[cfg(test)]
mod tests;
