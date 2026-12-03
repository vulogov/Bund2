//! RFC-0022 criteria 4 and 9 for §S4 and §S6, `mcmc.metropolis`.

use std::collections::BTreeMap;

use bund2_api::Vm as _;
use bund2_value::BundValue;
use rand::distributions::Distribution as _;
use rand::{Rng as _, RngCore as _};

use super::{WORDS, mcmc_metropolis};
use crate::biomath::rng::{reseed, with_rng};
use crate::biomath::testkit::{err, floats, run};

/// The one-dimensional standard normal's log-density, up to a constant.
const NORMAL: &str = "{ car dup * -0.5 * }";

fn answer(src: &str) -> BTreeMap<String, BundValue> {
    let mut i = run(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    let v = i.pull().unwrap_or_else(|| panic!("{src}: empty"));
    assert_eq!(i.depth(), 0, "{src}");
    v.as_map().unwrap_or_else(|| panic!("{src}: {v:?}")).clone()
}

fn key(m: &BTreeMap<String, BundValue>, k: &str) -> Vec<f64> {
    floats(m.get(k).unwrap_or_else(|| panic!("no {k} in {m:?}")))
}

/// `draws`, row by row.
fn draws(m: &BTreeMap<String, BundValue>) -> Vec<Vec<f64>> {
    let v = m.get("draws").unwrap_or_else(|| panic!("no draws"));
    v.as_matrix()
        .unwrap_or_else(|| panic!("draws is not a MATRIX: {v:?}"))
        .iter()
        .map(|r| r.iter().flat_map(floats).collect())
        .collect()
}

fn bits(xs: &[f64]) -> Vec<u64> {
    xs.iter().map(|x| x.to_bits()).collect()
}

/// A chain over `NORMAL`, replayed by hand from the same seeded `StdRng`:
/// each step's normal, then its uniform, then ℓ(x′) (§S4).
fn replay(
    seed: i64,
    x0: f64,
    scale: f64,
    burnin: u64,
    steps: u64,
    thin: u64,
) -> (Vec<f64>, Vec<f64>, u64) {
    let mut vm = bund2_interp::Interp::new();
    reseed(&mut vm, seed);
    let normal = statrs::distribution::Normal::new(0.0, 1.0).unwrap();
    let ell = |x: f64| x * x * -0.5;
    let (mut x, mut lx) = (x0, ell(x0));
    let (mut xs, mut ls, mut accepted) = (Vec::new(), Vec::new(), 0);
    for s in 1..=burnin + steps * thin {
        let z: f64 = with_rng(&mut vm, |g| normal.sample(g));
        let y = x + scale * z;
        let u: f64 = with_rng(&mut vm, |g| g.r#gen());
        let ly = ell(y);
        if u.ln() < ly - lx {
            (x, lx) = (y, ly);
            accepted += 1;
        }
        if s > burnin && (s - burnin).is_multiple_of(thin) {
            xs.push(x);
            ls.push(lx);
        }
    }
    (xs, ls, accepted)
}

// Criterion 4.

#[test]
fn a_chain_of_five_steps_is_the_hand_computed_one() {
    let m = answer(&format!(
        "7 rng.seed {NORMAL} [ 0.5 ] dict \"steps\" 5 set \"scale\" 1.5 set mcmc.metropolis"
    ));
    let (xs, ls, accepted) = replay(7, 0.5, 1.5, 0, 5, 1);
    let got: Vec<f64> = draws(&m).into_iter().flatten().collect();
    assert_eq!(bits(&got), bits(&xs));
    assert_eq!(bits(&key(&m, "logdensity")), bits(&ls));
    assert_eq!(key(&m, "accepted"), vec![accepted as f64]);
    assert!(
        accepted > 0 && accepted < 5,
        "{accepted}: the case should both accept and reject"
    );
    assert_eq!(key(&m, "rate"), vec![accepted as f64 / 5.0]);
}

#[test]
fn burnin_and_thin_keep_the_steps_the_rfc_names() {
    let m = answer(&format!(
        "11 rng.seed {NORMAL} [ -0.25 ] dict \"steps\" 4 set \"burnin\" 3 set \"thin\" 2 set \
         \"scale\" [ 0.8 ] set mcmc.metropolis"
    ));
    let (xs, ls, accepted) = replay(11, -0.25, 0.8, 3, 4, 2);
    let d = draws(&m);
    assert_eq!(d.len(), 4);
    let got: Vec<f64> = d.into_iter().flatten().collect();
    assert_eq!(bits(&got), bits(&xs));
    assert_eq!(bits(&key(&m, "logdensity")), bits(&ls));
    assert_eq!(key(&m, "accepted"), vec![accepted as f64]);
    assert_eq!(key(&m, "rate"), vec![accepted as f64 / 11.0]);
}

#[test]
fn a_chain_repeats_after_the_same_seed() {
    let src = "5 rng.seed { dup car dup * swap cdr car dup * + -0.5 * } [ 0.1 0.2 ] \
               dict \"steps\" 300 set \"cov\" [ [ 1.0 0.5 ] [ 0.5 2.0 ] ] matrix set mcmc.metropolis";
    let a = answer(src);
    let b = answer(src);
    for k in ["logdensity", "accepted", "rate"] {
        assert_eq!(bits(&key(&a, k)), bits(&key(&b, k)), "{k}");
    }
    let (da, db) = (draws(&a), draws(&b));
    assert_eq!(da.len(), 300);
    assert!(da.iter().all(|r| r.len() == 2));
    let flat = |d: Vec<Vec<f64>>| d.into_iter().flatten().collect::<Vec<_>>();
    assert_eq!(bits(&flat(da)), bits(&flat(db)));
    // Another seed, another chain.
    let c = answer(&src.replacen("5 rng.seed", "6 rng.seed", 1));
    assert_ne!(bits(&key(&a, "logdensity")), bits(&key(&c, "logdensity")));
}

#[test]
fn cov_proposes_by_its_lower_cholesky_factor() {
    // cov = L·Lᵀ with L = [[2, 0], [1, 3]]; a log-density of 0 accepts
    // every proposal, so the draws are the start plus the summed steps.
    let m = answer(
        "3 rng.seed { drop 0.0 } [ 1.0 -1.0 ] dict \"steps\" 3 set \
         \"cov\" [ [ 4.0 2.0 ] [ 2.0 10.0 ] ] matrix set mcmc.metropolis",
    );
    let mut vm = bund2_interp::Interp::new();
    reseed(&mut vm, 3);
    let normal = statrs::distribution::Normal::new(0.0, 1.0).unwrap();
    let mut x = [1.0f64, -1.0];
    let mut want = Vec::new();
    for _ in 0..3 {
        let z: Vec<f64> = (0..2)
            .map(|_| with_rng(&mut vm, |g| normal.sample(g)))
            .collect();
        let _: f64 = with_rng(&mut vm, |g| g.r#gen());
        x = [x[0] + 2.0 * z[0], x[1] + (1.0 * z[0] + 3.0 * z[1])];
        want.extend(x);
    }
    let got: Vec<f64> = draws(&m).into_iter().flatten().collect();
    assert_eq!(bits(&got), bits(&want));
    assert_eq!(key(&m, "accepted"), vec![3.0]);
}

#[test]
fn minus_infinity_rejects_the_proposal() {
    // A half-normal: ℓ is −∞ below 0 (`x 0.0 >` reads 0 > x).
    let m = answer(
        "13 rng.seed { car dup dup * -0.5 * swap 0.0 > { drop float.-Inf } if } [ 1.0 ] \
         dict \"steps\" 2000 set \"scale\" 2.0 set mcmc.metropolis",
    );
    let xs: Vec<f64> = draws(&m).into_iter().flatten().collect();
    assert_eq!(xs.len(), 2000);
    assert!(xs.iter().all(|x| *x >= 0.0), "a draw outside the support");
    assert!(key(&m, "logdensity").iter().all(|l| l.is_finite()));
    let accepted = key(&m, "accepted")[0];
    assert!(accepted > 0.0 && accepted < 2000.0, "{accepted}");
}

#[test]
fn the_lambdas_answers_are_refused_as_the_rfc_says() {
    let run_with = |f: &str, opts: &str| {
        err(&format!(
            "1 rng.seed {f} [ 1.0 ] dict {opts} mcmc.metropolis"
        ))
    };
    // Mid-chain: NaN below 0, after a start of finite density.
    let e = run_with(
        "{ car dup 0.0 * swap 0.0 > { drop float.NaN } if }",
        "\"steps\" 1000 set",
    );
    assert!(
        e.contains("E112") && e.contains("one finite number or −∞"),
        "{e}"
    );
    // At the start: NaN and +∞ are E112, −∞ is E101 naming `start`.
    let e = run_with("{ drop float.NaN }", "");
    assert!(e.contains("E112"), "{e}");
    let e = run_with("{ drop float.+Inf }", "");
    assert!(e.contains("E112"), "{e}");
    let e = run_with("{ drop float.-Inf }", "");
    assert!(e.contains("E101") && e.contains("start"), "{e}");
    let e = run_with("{ drop \"x\" }", "");
    assert!(e.contains("E112"), "{e}");
}

#[test]
fn a_proposal_that_overflows_is_e114() {
    // Bund has no exponent literals, so the numbers are written out.
    let e = err(&format!(
        "2 rng.seed {{ drop 0.0 }} [ {:.1} ] dict \"scale\" {:.1} set mcmc.metropolis",
        1.7e308, 1e308
    ));
    assert!(e.contains("E114") && e.contains("a proposal"), "{e}");
}

/// Runs `prelude`, which leaves the three operands, then the word itself,
/// and asserts it refused with `code` before drawing: the generator's next
/// u64 is the seed's first.
fn refused_before_any_draw(prelude: &str, code: &str, text: &str) {
    let mut i = run(&format!("17 rng.seed {prelude}")).unwrap_or_else(|e| panic!("{prelude}: {e}"));
    let e = mcmc_metropolis(&mut i).expect_err(prelude).0;
    assert!(e.contains(code) && e.contains(text), "{prelude}: {e}");
    let next = with_rng(&mut i, |g| g.next_u64());
    let mut fresh = bund2_interp::Interp::new();
    reseed(&mut fresh, 17);
    assert_eq!(
        next,
        with_rng(&mut fresh, |g| g.next_u64()),
        "{prelude}: drew"
    );
}

#[test]
fn the_caps_refuse_before_any_draw() {
    // Calls: 10⁷ steps and the start's call.
    refused_before_any_draw(
        &format!("{NORMAL} [ 0.0 ] dict \"steps\" 10000000 set"),
        "E111",
        "10000000 steps and the start's call to the lambda exceeds its cap of 10000000",
    );
    // Calls, through thin, saturating.
    refused_before_any_draw(
        &format!(
            "{NORMAL} [ 0.0 ] dict \"steps\" 9223372036854775807 set \"thin\" 9223372036854775807 set"
        ),
        "E111",
        "exceeds its cap of 10000000",
    );
    // Draws: 10⁶ steps of 101 draws, k = 100.
    let start = format!("[ {} ]", vec!["0.0"; 100].join(" "));
    refused_before_any_draw(
        &format!("{{ drop 0.0 }} {start} dict \"steps\" 1000000 set"),
        "E111",
        "1000000 steps of 101 draws exceeds its cap of 100000000",
    );
    // k = 101.
    let start = format!("[ {} ]", vec!["0.0"; 101].join(" "));
    refused_before_any_draw(
        &format!("{{ drop 0.0 }} {start} dict"),
        "E111",
        "101 parameters exceeds its cap of 100",
    );
}

#[test]
fn the_options_are_refused_as_the_rfc_says() {
    let e = |opts: &str| err(&format!("{NORMAL} [ 0.0 0.0 ] dict {opts} mcmc.metropolis"));
    for (opts, key) in [
        ("\"steps\" 0 set", "steps"),
        ("\"steps\" 1.0 set", "steps"),
        ("\"burnin\" -1 set", "burnin"),
        ("\"burnin\" 1.0 set", "burnin"),
        ("\"thin\" 0 set", "thin"),
        ("\"scale\" 0.0 set", "scale"),
        ("\"scale\" [ 1.0 ] set", "scale"),
        ("\"scale\" [ 1.0 -1.0 ] set", "scale"),
        (
            "\"cov\" [ [ 1.0 0.0 ] [ 0.0 1.0 ] ] matrix set \"scale\" 1.0 set",
            "scale",
        ),
        ("\"cov\" [ [ 1.0 0.5 ] [ 0.4 1.0 ] ] matrix set", "cov"),
        ("\"cov\" [ [ 1.0 2.0 ] [ 2.0 1.0 ] ] matrix set", "cov"),
        ("\"cov\" [ [ 1.0 ] ] matrix set", "cov"),
        ("\"cov\" [ 1.0 1.0 ] set", "cov"),
        ("\"chains\" 2 set", "opts"),
    ] {
        let m = e(opts);
        assert!(m.contains("E101") && m.contains(key), "{opts}: {m}");
    }
    let e = err(&format!("{NORMAL} list dict mcmc.metropolis"));
    assert!(e.contains("E101") && e.contains("an empty LIST"), "{e}");
    // A word in a literal LIST is not evaluated, so it is not a number.
    let e = err(&format!("{NORMAL} [ 1.0 float.NaN ] dict mcmc.metropolis"));
    assert!(e.contains("E103") && e.contains("start"), "{e}");
    assert!(err("\"f\" [ 0.0 ] dict mcmc.metropolis").contains("logdensity"));
}

// Criterion 9.

#[test]
fn the_sampler_is_opaque_and_plain_only() {
    let mut i = bund2_interp::Interp::new();
    crate::register_all(&mut i.registry);
    for (w, n) in WORDS.iter().zip([3]) {
        let e = i.registry.effect_of(w).unwrap_or_else(|| panic!("{w}"));
        assert!(e.opaque, "{w}");
        assert_eq!(e.consumes, n, "{w}");
        assert!(i.registry.effect_of(&format!("{w}.")).is_none(), "{w}.");
    }
    let ours: Vec<String> = i
        .registry
        .word_names()
        .into_iter()
        .filter(|n| n.starts_with("mcmc."))
        .collect();
    assert_eq!(ours.len(), WORDS.len(), "{ours:?}");
}

#[test]
fn every_word_reading_through_call1_on_still_refuses_minus_infinity() {
    for src in [
        "{ drop float.-Inf } [ 0.0 ] dict optim.bfgs",
        "{ drop float.-Inf } [ 0.0 ] dict fit.mle",
        "[ 1.0 2.0 3.0 ] { drop float.-Inf } 10 dict boot.sample",
    ] {
        let e = err(src);
        assert!(
            e.contains("E112") && e.contains("one finite number"),
            "{src}: {e}"
        );
    }
}
