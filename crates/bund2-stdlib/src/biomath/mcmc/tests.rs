//! RFC-0022 criteria 4 to 9 for §S4 to §S9: `mcmc.metropolis`,
//! `mcmc.slice`, `mcmc.ess` and `mcmc.rhat`.

use std::collections::BTreeMap;

use bund2_api::Vm as _;
use bund2_value::{BundValue, Metric};
use rand::distributions::Distribution as _;
use rand::{Rng as _, RngCore as _};

use super::ess::{ess, ess1, scaled, select, spectrum0};
use super::rhat::{Opts, kept, qf, rhat};
use super::{WORDS, mcmc_metropolis, mcmc_slice};
use crate::biomath::rng::{reseed, with_rng};
use crate::biomath::testkit::{err, fixture, floats, run, run_on};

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
    refused_before_any_draw_by(mcmc_metropolis, prelude, code, text);
}

fn refused_before_any_draw_by(
    word: fn(&mut dyn bund2_api::Vm) -> Result<(), bund2_api::Error>,
    prelude: &str,
    code: &str,
    text: &str,
) {
    let mut i = run(&format!("17 rng.seed {prelude}")).unwrap_or_else(|e| panic!("{prelude}: {e}"));
    let e = word(&mut i).expect_err(prelude).0;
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
fn the_samplers_are_opaque_and_plain_only_and_the_diagnostics_have_dot_forms() {
    let mut i = bund2_interp::Interp::new();
    crate::register_all(&mut i.registry);
    for w in &WORDS[..2] {
        let e = i.registry.effect_of(w).unwrap_or_else(|| panic!("{w}"));
        assert!(e.opaque, "{w}");
        assert_eq!(e.consumes, 3, "{w}");
        assert!(i.registry.effect_of(&format!("{w}.")).is_none(), "{w}.");
    }
    // The diagnostics: plain and `.`, the `.` form taking the plain word's
    // top operand from the workbench (D111).
    let mut dotted = 0;
    for (w, n) in WORDS[2..].iter().zip([1, 2, 2, 2, 2]) {
        let e = i.registry.effect_of(w).unwrap_or_else(|| panic!("{w}"));
        assert!(!e.opaque, "{w}");
        assert_eq!((e.consumes, e.produces), (n, 1), "{w}");
        let d = i
            .registry
            .effect_of(&format!("{w}."))
            .unwrap_or_else(|| panic!("{w}."));
        assert_eq!((d.consumes, d.produces), (n - 1, 0), "{w}.");
        dotted += 1;
    }
    assert_eq!(dotted, 5);
    let ours: Vec<String> = i
        .registry
        .word_names()
        .into_iter()
        .filter(|n| n.starts_with("mcmc."))
        .collect();
    assert_eq!(ours.len(), WORDS.len() + dotted, "{ours:?}");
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

// Criterion 5.

/// A slice chain over `NORMAL`, replayed by hand from the same seeded
/// `StdRng` in §S5's order: e, u, v, then a uniform per point tried. Answers
/// the kept draws and the count of ℓ's evaluations, the start's included.
fn replay_slice(seed: i64, x0: f64, w: f64, m: u64, steps: u64) -> (Vec<f64>, Vec<f64>, u64) {
    let mut vm = bund2_interp::Interp::new();
    reseed(&mut vm, seed);
    let exp = statrs::distribution::Exp::new(1.0).unwrap();
    let mut calls = 1u64;
    let mut ell = |x: f64| {
        calls += 1;
        x * x * -0.5
    };
    let (mut x, mut lx) = (x0, x0 * x0 * -0.5);
    let (mut xs, mut ls) = (Vec::new(), Vec::new());
    for _ in 0..steps {
        let e: f64 = with_rng(&mut vm, |g| exp.sample(g));
        let y = lx - e;
        let u: f64 = with_rng(&mut vm, |g| g.r#gen());
        let mut l = x - w * u;
        let mut r = l + w;
        let v: f64 = with_rng(&mut vm, |g| g.r#gen());
        let mut j = (m as f64 * v).floor() as u64;
        let mut k = (m - 1) - j;
        while j > 0 && ell(l) > y {
            l -= w;
            j -= 1;
        }
        while k > 0 && ell(r) > y {
            r += w;
            k -= 1;
        }
        loop {
            let u: f64 = with_rng(&mut vm, |g| g.r#gen());
            let x1 = l + u * (r - l);
            let l1 = ell(x1);
            if l1 > y {
                (x, lx) = (x1, l1);
                break;
            }
            if x1 < x {
                l = x1;
            } else {
                r = x1;
            }
        }
        xs.push(x);
        ls.push(lx);
    }
    (xs, ls, calls)
}

#[test]
fn slice_steps_are_the_hand_computed_ones() {
    for (seed, x0, w, m, steps) in [
        (7, 0.3, 1.5, 4, 1),
        (8, -1.2, 0.25, 100, 6),
        (9, 2.0, 3.0, 1, 5),
    ] {
        let got = answer(&format!(
            "{seed} rng.seed {NORMAL} [ {x0:?} ] dict \"steps\" {steps} set \"width\" {w:?} set \
             \"max.steps\" {m} set mcmc.slice"
        ));
        let (xs, ls, calls) = replay_slice(seed, x0, w, m, steps);
        let d: Vec<f64> = draws(&got).into_iter().flatten().collect();
        assert_eq!(bits(&d), bits(&xs), "seed {seed}");
        assert_eq!(bits(&key(&got, "logdensity")), bits(&ls), "seed {seed}");
        assert_eq!(key(&got, "evaluations"), vec![calls as f64], "seed {seed}");
    }
}

#[test]
fn a_slice_chain_repeats_after_the_same_seed() {
    let src = "5 rng.seed { dup car dup * swap cdr car dup * + -0.5 * } [ 0.1 0.2 ] \
               dict \"steps\" 200 set \"burnin\" 10 set \"thin\" 2 set \"width\" [ 1.0 2.0 ] set mcmc.slice";
    let a = answer(src);
    let b = answer(src);
    for k in ["logdensity", "evaluations"] {
        assert_eq!(bits(&key(&a, k)), bits(&key(&b, k)), "{k}");
    }
    let (da, db) = (draws(&a), draws(&b));
    assert_eq!(da.len(), 200);
    assert!(da.iter().all(|r| r.len() == 2));
    let flat = |d: Vec<Vec<f64>>| d.into_iter().flatten().collect::<Vec<_>>();
    assert_eq!(bits(&flat(da)), bits(&flat(db)));
    // At least one call a coordinate a step, and the start's.
    assert!(key(&a, "evaluations")[0] >= (2 * (10 + 400) + 1) as f64);
    let c = answer(&src.replacen("5 rng.seed", "6 rng.seed", 1));
    assert_ne!(bits(&key(&a, "logdensity")), bits(&key(&c, "logdensity")));
}

#[test]
fn the_slice_keeps_to_the_support() {
    let m = answer(
        "13 rng.seed { car dup dup * -0.5 * swap 0.0 > { drop float.-Inf } if } [ 1.0 ] \
         dict \"steps\" 500 set mcmc.slice",
    );
    let xs: Vec<f64> = draws(&m).into_iter().flatten().collect();
    assert_eq!(xs.len(), 500);
    assert!(xs.iter().all(|x| *x >= 0.0), "a draw outside the support");
}

#[test]
fn max_shrink_one_on_a_narrow_target_is_e110() {
    // sd 10⁻³ under a width of 1: the first point tried almost never lies
    // in the slice.
    let e =
        err("4 rng.seed { car dup * -500000.0 * } [ 0.0 ] dict \"max.shrink\" 1 set mcmc.slice");
    assert!(
        e.contains("E110")
            && e.contains("the slice's shrinkage did not converge within 1 iterations"),
        "{e}"
    );
}

#[test]
fn a_slice_point_that_overflows_is_e114() {
    let e = err(&format!(
        "2 rng.seed {{ drop 0.0 }} [ {:.1} ] dict \"width\" {:.1} set mcmc.slice",
        1.7e308, 1e308
    ));
    assert!(e.contains("E114") && e.contains("a slice point"), "{e}");
}

#[test]
fn the_slice_caps_refuse_before_any_draw() {
    refused_before_any_draw_by(
        mcmc_slice,
        &format!("{NORMAL} [ 0.0 ] dict \"steps\" 10000000 set"),
        "E111",
        "10000000 steps of 1 coordinates, each at least one call to the lambda, exceeds its cap of 10000000",
    );
    refused_before_any_draw_by(
        mcmc_slice,
        &format!(
            "{NORMAL} [ 0.0 ] dict \"steps\" 9223372036854775807 set \"burnin\" 9223372036854775807 set"
        ),
        "E111",
        "exceeds its cap of 10000000",
    );
    let start = format!("[ {} ]", vec!["0.0"; 101].join(" "));
    refused_before_any_draw_by(
        mcmc_slice,
        &format!("{{ drop 0.0 }} {start} dict"),
        "E111",
        "101 parameters exceeds its cap of 100",
    );
}

#[test]
fn the_slice_refuses_its_options_and_start_as_the_rfc_says() {
    let e = |opts: &str| err(&format!("{NORMAL} [ 0.0 0.0 ] dict {opts} mcmc.slice"));
    for (opts, key) in [
        ("\"width\" 0.0 set", "width"),
        ("\"width\" [ 1.0 ] set", "width"),
        ("\"max.steps\" 0 set", "max.steps"),
        ("\"max.shrink\" 0 set", "max.shrink"),
        ("\"steps\" 0 set", "steps"),
        ("\"scale\" 1.0 set", "opts"),
        ("\"cov\" [ [ 1.0 0.0 ] [ 0.0 1.0 ] ] matrix set", "opts"),
    ] {
        let m = e(opts);
        assert!(m.contains("E101") && m.contains(key), "{opts}: {m}");
    }
    let s = |f: &str| err(&format!("1 rng.seed {f} [ 1.0 ] dict mcmc.slice"));
    assert!(s("{ drop float.NaN }").contains("E112"));
    assert!(s("{ drop float.+Inf }").contains("E112"));
    let m = s("{ drop float.-Inf }");
    assert!(m.contains("E101") && m.contains("start"), "{m}");
    let m = s("{ car dup 0.0 * swap 0.0 > { drop float.NaN } if }");
    assert!(m.contains("E112"), "{m}");
}

// Criterion 7.

const ESS: &str = include_str!("../fixtures/mcmc_ess_r.txt");

/// A case's chains, each a LIST of columns.
fn ess_case(case: &str) -> Vec<Vec<Vec<f64>>> {
    let dims = fixture(ESS, &format!("ess.{case}.dims"));
    let (c, n, k) = (dims[0] as usize, dims[1] as usize, dims[2] as usize);
    (1..=c)
        .map(|i| {
            let cells = fixture(ESS, &format!("ess.{case}.chain{i}"));
            assert_eq!(cells.len(), n * k, "{case} chain {i}");
            cells.chunks(n).map(<[f64]>::to_vec).collect()
        })
        .collect()
}

const CASES: [&str; 10] = [
    "ar0", "ar4", "ar1", "three", "matrix", "matrices", "short", "constant", "half", "twice",
];

#[test]
fn ess_is_codas_effective_size() {
    for case in CASES {
        let chains = ess_case(case);
        let want = fixture(ESS, &format!("ess.{case}.answer"));
        let got = ess("mcmc.ess", &chains).unwrap_or_else(|e| panic!("{case}: {e:?}"));
        assert_eq!(got.len(), want.len(), "{case}");
        for (g, w) in got.iter().zip(&want) {
            assert!(
                (g - w).abs() <= 1e-9 * w.abs(),
                "{case}: {g} against R's {w}"
            );
        }
        // And ar's order, chain by chain, variable by variable.
        let orders: Vec<f64> = chains
            .iter()
            .flat_map(|c| c.iter().map(|x| spectrum0("mcmc.ess", x).unwrap().1 as f64))
            .collect();
        assert_eq!(orders, fixture(ESS, &format!("ess.{case}.order")), "{case}");
    }
    // The order above 3, and the constant test's three cases.
    assert_eq!(fixture(ESS, "ess.ar4.order"), [4.0]);
    for case in ["constant", "half"] {
        assert_eq!(fixture(ESS, &format!("ess.{case}.answer")), [0.0], "{case}");
    }
    assert!(fixture(ESS, "ess.twice.answer")[0] > 0.0);
}

/// A chain as Bund source: a LIST, or a MATRIX of rows.
fn bund_chain(cols: &[Vec<f64>]) -> String {
    let num = |x: &f64| format!("{x:?}");
    if cols.len() == 1 {
        let xs: Vec<String> = cols[0].iter().map(num).collect();
        return format!("[ {} ]", xs.join(" "));
    }
    let rows: Vec<String> = (0..cols[0].len())
        .map(|r| {
            let cells: Vec<String> = cols.iter().map(|c| num(&c[r])).collect();
            format!("[ {} ]", cells.join(" "))
        })
        .collect();
    format!("[ {} ] matrix", rows.join(" "))
}

#[test]
fn ess_reads_one_chain_and_several_through_the_word() {
    for case in ["ar1", "matrix", "three", "matrices"] {
        let chains = ess_case(case);
        // Each chain evaluated, so that a MATRIX is one; several in a LIST.
        let each: Vec<BundValue> = chains
            .iter()
            .map(|c| run(&bund_chain(c)).unwrap().pull().unwrap())
            .collect();
        let operand = if each.len() == 1 {
            each[0].clone()
        } else {
            BundValue::list(each)
        };
        let direct = ess("mcmc.ess", &chains).unwrap();
        let mut i = run_on(std::slice::from_ref(&operand), None, "mcmc.ess")
            .unwrap_or_else(|e| panic!("{case}: {e}"));
        let got = floats(&i.pull().unwrap());
        assert_eq!(i.depth(), 0, "{case}");
        assert_eq!(bits(&got), bits(&direct), "{case}");
        // The `.` form, its operand on the workbench, its answer there too.
        let mut i =
            run_on(&[], Some(&operand), "mcmc.ess.").unwrap_or_else(|e| panic!("{case}: {e}"));
        let v = i.pull_workbench().unwrap();
        assert_eq!(i.depth(), 0, "{case}.");
        assert_eq!(bits(&floats(&v)), bits(&direct), "{case}.");
    }
}

fn top_floats(src: &str) -> Vec<f64> {
    let mut i = run(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    let v = i.pull().unwrap_or_else(|| panic!("{src}: empty"));
    assert_eq!(i.depth(), 0, "{src}");
    floats(&v)
}

#[test]
fn ess_refuses_as_the_rfc_says() {
    let e = |src: &str| err(&format!("{src} mcmc.ess"));
    // n < 2.
    let m = e("[ 1.5 ]");
    assert!(
        m.contains("E101") && m.contains("chains") && m.contains("order.max"),
        "{m}"
    );
    // Shapes that disagree.
    let m = e("[ [ 1.0 2.0 3.0 ] [ 1.0 2.0 ] ]");
    assert!(m.contains("E102") && m.contains("draws"), "{m}");
    let m3 = run("[ [ 1.0 2.0 ] [ 3.0 4.0 ] [ 5.0 7.0 ] ] matrix")
        .unwrap()
        .pull()
        .unwrap();
    let l3 = run("[ 1.0 2.0 3.0 ]").unwrap().pull().unwrap();
    let m = match run_on(&[BundValue::list(vec![m3, l3])], None, "mcmc.ess") {
        Ok(_) => panic!("chains of 2 and 1 variables were taken"),
        Err(m) => m,
    };
    assert!(m.contains("E102") && m.contains("variables"), "{m}");
    // Kinds.
    for src in ["\"x\"", "dict", "1.5"] {
        let m = e(src);
        assert!(m.contains("E101") && m.contains("chains"), "{src}: {m}");
    }
    let metrics = BundValue::metrics(vec![Metric::new(1.0), Metric::new(4.0), Metric::new(9.5)]);
    let m = match run_on(&[metrics], None, "mcmc.ess") {
        Ok(_) => panic!("a METRICS was taken"),
        Err(m) => m,
    };
    assert!(m.contains("E101") && m.contains("chains"), "{m}");
    // A computed non-finite cell, and a word in a literal LIST.
    let m = e("[ 1.0 2.0 ] float.NaN push");
    assert!(m.contains("E101") || m.contains("E103"), "{m}");
    let m = e("[ 1.0 float.NaN 2.0 ]");
    assert!(m.contains("E103"), "{m}");
    // D291, reached: squares that overflow make the residual sd infinite.
    let big = format!("[ {:.1} {:.1} {:.1} {:.1} ]", 1e200, -1e200, 3e200, 2e200);
    let m = e(&big);
    assert!(m.contains("E101") && m.contains("is not finite"), "{m}");
}

#[test]
fn an_exact_aic_tie_and_a_divisor_of_zero_are_e101() {
    // D290 2: R stops on a tie (`ar.R:147`).
    let m = select("mcmc.ess", &[3.0, 1.25, 2.0, 1.25]).unwrap_err().0;
    assert!(
        m.contains("E101") && m.contains("tied at orders 1 and 3"),
        "{m}"
    );
    assert_eq!(select("mcmc.ess", &[3.0, 1.25, 2.0]).unwrap(), 1);
    let m = select("mcmc.ess", &[3.0, f64::NAN]).unwrap_err().0;
    assert!(m.contains("E101") && m.contains("AIC at order 1"), "{m}");
    // D291: order n − 1 divides by n − (order + 1) = 0. The guard is
    // checked here; RFC-0023's `mcmc_summary_r.txt` holds a chain of six
    // draws whose AIC selects order 5, reached through `spectrum0` in
    // `summary/tests.rs`.
    let m = scaled("mcmc.ess", 0.5, 6, 5).unwrap_err().0;
    assert!(m.contains("E101") && m.contains("var.pred"), "{m}");
    assert_eq!(scaled("mcmc.ess", 0.5, 6, 1).unwrap(), 0.5 * 6.0 / 4.0);
}

// Criterion 6, for both samplers: a seeded chain of 10⁵ kept draws from a
// two-dimensional normal with unit variances and correlation 0.8.

/// ℓ(x, y) = −(x² + y² − 1.6xy)/(2·0.36). Bund's `a b /` divides b by a,
/// so the constant is multiplied in.
const BIVARIATE: &str = "{ dup dup car dup * swap cdr car dup * + swap dup car swap cdr car * -1.6 * + \
                         -1.3888888888888888 * }";

/// Each mean within five MCSEs of 0, and each variance and the covariance
/// within five MCSEs of the truth, the MCSE sd(p)/√ESS(p) of the series p
/// of centred products about the true means.
fn correct_in_distribution(what: &str, d: &[Vec<f64>]) {
    assert_eq!(d.len(), 100_000, "{what}");
    let col = |j: usize| d.iter().map(|r| r[j]).collect::<Vec<f64>>();
    let (x, y) = (col(0), col(1));
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let within = |name: &str, p: &[f64], truth: f64| {
        let e = ess1("mcmc.ess", p).unwrap_or_else(|e| panic!("{what} {name}: {e:?}"));
        let sd = crate::biomath::describe::variance(p).sqrt();
        let mcse = sd / e.sqrt();
        let m = mean(p);
        assert!(
            (m - truth).abs() <= 5.0 * mcse,
            "{what} {name}: {m} against {truth}, MCSE {mcse}, ESS {e}"
        );
    };
    within("mean x", &x, 0.0);
    within("mean y", &y, 0.0);
    let xx: Vec<f64> = x.iter().map(|a| a * a).collect();
    let yy: Vec<f64> = y.iter().map(|b| b * b).collect();
    let xy: Vec<f64> = x.iter().zip(&y).map(|(a, b)| a * b).collect();
    within("var x", &xx, 1.0);
    within("var y", &yy, 1.0);
    within("cov", &xy, 0.8);
}

#[test]
fn the_metropolis_sampler_is_correct_in_distribution() {
    // ℓ at a point, as the lambda computes it.
    let l = top_floats(&format!("[ 2.0 3.0 ] {BIVARIATE} !"));
    assert!(
        (l[0] - -(4.0 + 9.0 - 1.6 * 6.0) / 0.72).abs() < 1e-12,
        "{l:?}"
    );
    let m = answer(&format!(
        "2026 rng.seed {BIVARIATE} [ 0.0 0.0 ] dict \"steps\" 100000 set \"burnin\" 1000 set \
         \"scale\" 1.0 set mcmc.metropolis"
    ));
    correct_in_distribution("metropolis", &draws(&m));
}

#[test]
fn the_slice_sampler_is_correct_in_distribution() {
    let m = answer(&format!(
        "2027 rng.seed {BIVARIATE} [ 0.0 0.0 ] dict \"steps\" 100000 set \"burnin\" 1000 set \
         mcmc.slice"
    ));
    correct_in_distribution("slice", &draws(&m));
}

// Criterion 8.

const RHAT: &str = include_str!("../fixtures/mcmc_rhat_r.txt");

const RHAT_CASES: [&str; 8] = [
    "two", "two.all", "four", "four.all", "four.uni", "five", "shift", "near",
];

/// A case's chains, each a LIST of columns, and its options.
fn rhat_case(case: &str) -> (Vec<Vec<Vec<f64>>>, Opts) {
    let dims = fixture(RHAT, &format!("rhat.{case}.dims"));
    let (c, n, k) = (dims[0] as usize, dims[1] as usize, dims[2] as usize);
    let chains = (1..=c)
        .map(|i| {
            let cells = fixture(RHAT, &format!("rhat.{case}.chain{i}"));
            assert_eq!(cells.len(), n * k, "{case} chain {i}");
            cells.chunks(n).map(<[f64]>::to_vec).collect()
        })
        .collect();
    let o = fixture(RHAT, &format!("rhat.{case}.opts"));
    let opts = Opts {
        confidence: o[0],
        autoburnin: o[1] == 1.0,
        multivariate: o[2] == 1.0,
    };
    (chains, opts)
}

fn close(case: &str, what: &str, got: &[f64], want: &[f64]) {
    assert_eq!(got.len(), want.len(), "{case} {what}");
    for (g, w) in got.iter().zip(want) {
        assert!(
            (g - w).abs() <= 1e-9 * w.abs(),
            "{case} {what}: {g} against R's {w}"
        );
    }
}

#[test]
fn rhat_is_codas_gelman_diag() {
    for case in RHAT_CASES {
        let (chains, o) = rhat_case(case);
        let r = rhat("mcmc.rhat", &chains, o).unwrap_or_else(|e| panic!("{case}: {e:?}"));
        close(
            case,
            "psrf",
            &r.psrf,
            &fixture(RHAT, &format!("rhat.{case}.psrf")),
        );
        close(
            case,
            "upper",
            &r.upper,
            &fixture(RHAT, &format!("rhat.{case}.upper")),
        );
        let mpsrf: Vec<f64> = r.mpsrf.into_iter().collect();
        close(
            case,
            "mpsrf",
            &mpsrf,
            &fixture(RHAT, &format!("rhat.{case}.mpsrf")),
        );
    }
    // The cases the criterion names: two and four chains, one and three
    // variables, autoburnin both ways, n = 5, and W.df infinite.
    assert_eq!(fixture(RHAT, "rhat.two.dims"), [2.0, 500.0, 1.0]);
    assert_eq!(fixture(RHAT, "rhat.four.dims"), [4.0, 400.0, 3.0]);
    assert_eq!(fixture(RHAT, "rhat.four.all.opts")[1], 0.0);
    assert_eq!(fixture(RHAT, "rhat.five.dims"), [3.0, 5.0, 1.0]);
    assert_eq!(fixture(RHAT, "rhat.four.uni.mpsrf"), [] as [f64; 0]);
}

#[test]
fn burnin_keeps_what_window_mcmc_keeps() {
    // `window(x, start = end(x)/2 + 1)` when start(x) < end(x)/2.
    assert_eq!(kept(5, true), 3..5);
    assert_eq!(kept(4, true), 2..4);
    assert_eq!(kept(3, true), 2..3);
    assert_eq!(kept(2, true), 0..2);
    assert_eq!(kept(1, true), 0..1);
    assert_eq!(kept(500, true), 250..500);
    assert_eq!(kept(5, false), 0..5);
}

#[test]
fn qf_takes_rs_branches() {
    let w = "mcmc.rhat";
    // W.df infinite, and finite above 4e5: qchisq(p, df1)/df1 both.
    let inf = qf(w, 0.9, 2.0, f64::INFINITY).unwrap();
    assert_eq!(inf, qf(w, 0.9, 2.0, 5e5).unwrap());
    let chisq = crate::biomath::dist::Family::ChiSq { df: 2.0 };
    assert_eq!(inf, chisq.quantile(w, 0.95).unwrap() / 2.0);
    // df1 above 4e5: df2/qchisq(p, df2, upper).
    let big = qf(w, 0.95, 5e5, 10.0).unwrap();
    let ten = crate::biomath::dist::Family::ChiSq { df: 10.0 };
    assert_eq!(big, 10.0 / ten.quantile(w, (1.0 - 0.95) / 2.0).unwrap());
    // Otherwise the F quantile.
    let f = crate::biomath::dist::Family::F {
        df1: 3.0,
        df2: 40.0,
    };
    assert_eq!(
        qf(w, 0.95, 3.0, 40.0).unwrap(),
        f.quantile(w, 0.975).unwrap()
    );
}

fn opts(pairs: &[(&str, BundValue)]) -> BundValue {
    BundValue::map(
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), v.clone()))
            .collect(),
    )
}

fn rhat_operand(chains: &[Vec<Vec<f64>>]) -> BundValue {
    BundValue::list(
        chains
            .iter()
            .map(|c| run(&bund_chain(c)).unwrap().pull().unwrap())
            .collect(),
    )
}

#[test]
fn rhat_reads_chains_and_options_through_the_word() {
    for case in ["two", "four", "four.uni", "shift"] {
        let (chains, o) = rhat_case(case);
        let options = opts(&[
            ("confidence", BundValue::float(o.confidence)),
            ("autoburnin", BundValue::boolean(o.autoburnin)),
            ("multivariate", BundValue::boolean(o.multivariate)),
        ]);
        let operand = rhat_operand(&chains);
        let direct = rhat("mcmc.rhat", &chains, o).unwrap();
        let check = |v: &BundValue, what: &str| {
            let m = v.as_map().unwrap_or_else(|| panic!("{what}: {v:?}"));
            assert_eq!(bits(&key(m, "psrf")), bits(&direct.psrf), "{what}");
            assert_eq!(bits(&key(m, "upper")), bits(&direct.upper), "{what}");
            match direct.mpsrf {
                Some(p) => assert_eq!(bits(&key(m, "mpsrf")), bits(&[p]), "{what}"),
                None => assert!(!m.contains_key("mpsrf"), "{what}"),
            }
            assert_eq!(m.len(), 2 + usize::from(direct.mpsrf.is_some()), "{what}");
        };
        let mut i = run_on(&[operand.clone(), options.clone()], None, "mcmc.rhat")
            .unwrap_or_else(|e| panic!("{case}: {e}"));
        check(&i.pull().unwrap(), case);
        assert_eq!(i.depth(), 0, "{case}");
        // The `.` form: the plain word's top operand, the options, on the
        // workbench (D111), the chains on the stack; the answer to the
        // workbench.
        let mut i = run_on(std::slice::from_ref(&operand), Some(&options), "mcmc.rhat.")
            .unwrap_or_else(|e| panic!("{case}.: {e}"));
        check(&i.pull_workbench().unwrap(), &format!("{case}."));
        assert_eq!(i.depth(), 0, "{case}.");
    }
    // The defaults: confidence 0.95, autoburnin and multivariate true.
    let (chains, o) = rhat_case("four");
    assert!(o.autoburnin && o.multivariate && o.confidence == 0.95);
    let direct = rhat("mcmc.rhat", &chains, Opts::default()).unwrap();
    let mut i = run_on(&[rhat_operand(&chains), opts(&[])], None, "mcmc.rhat").unwrap();
    let v = i.pull().unwrap();
    let m = v.as_map().unwrap();
    assert_eq!(bits(&key(m, "psrf")), bits(&direct.psrf));
    assert_eq!(bits(&key(m, "mpsrf")), bits(&[direct.mpsrf.unwrap()]));
}

fn rhat_err(chains: BundValue, options: BundValue) -> String {
    match run_on(&[chains, options], None, "mcmc.rhat") {
        Ok(_) => panic!("taken"),
        Err(m) => m,
    }
}

fn no_burnin() -> BundValue {
    opts(&[("autoburnin", BundValue::boolean(false))])
}

fn chains_of(src: &str) -> BundValue {
    run(src).unwrap().pull().unwrap()
}

#[test]
fn rhat_refuses_as_the_rfc_says() {
    let is = |m: &str, text: &str| {
        assert!(
            m.contains("E101") && m.contains("chains") && m.contains(text),
            "{m}"
        );
    };
    // One chain, of one variable and of two.
    is(
        &rhat_err(chains_of("[ 1.0 2.0 3.0 4.0 ]"), opts(&[])),
        "1 chain, where gelman.diag needs at least two",
    );
    is(
        &rhat_err(
            chains_of("[ [ 1.0 2.0 ] [ 2.0 5.0 ] [ 3.0 4.0 ] ] matrix"),
            opts(&[]),
        ),
        "at least two",
    );
    // Three draws with autoburnin keep one (D289 3); without, all three.
    let three = "[ [ 1.0 2.0 4.0 ] [ 2.0 3.5 3.0 ] ]";
    is(
        &rhat_err(chains_of(three), opts(&[])),
        "chains of 1 draw after burn-in",
    );
    assert!(run_on(&[chains_of(three), no_burnin()], None, "mcmc.rhat").is_ok());
    // Equal means and variances: coda's NaN (D290 1).
    assert!(RHAT.contains("rhat.equal.R NaN NaN"));
    is(
        &rhat_err(
            chains_of("[ [ 1.0 2.0 3.0 4.0 ] [ 1.0 2.0 3.0 4.0 ] ]"),
            no_burnin(),
        ),
        "equal means and equal variances in variable 1, where var.V is 0",
    );
    // W not positive definite, where chol stops (D289 3, D290 1).
    assert!(RHAT.contains("rhat.singular.R error: the leading minor of order 2 is not positive"));
    let singular = BundValue::list(vec![
        chains_of("[ [ 0.0 0.0 ] [ 1.0 2.0 ] [ 2.0 4.0 ] ] matrix"),
        chains_of("[ [ 5.0 1.0 ] [ 6.0 3.0 ] [ 7.0 5.0 ] ] matrix"),
    ]);
    is(
        &rhat_err(singular.clone(), no_burnin()),
        "W is not positive definite, at pivot 2",
    );
    // Without the multivariate PSRF, chol is not asked.
    let univariate = opts(&[
        ("autoburnin", BundValue::boolean(false)),
        ("multivariate", BundValue::boolean(false)),
    ]);
    assert!(run_on(&[singular, univariate], None, "mcmc.rhat").is_ok());
    // A variable with no within-chain variance (D288 7).
    is(
        &rhat_err(
            chains_of("[ [ 2.0 2.0 2.0 ] [ 3.0 3.0 3.0 ] ]"),
            no_burnin(),
        ),
        "variable 1 has no within-chain variance",
    );
    // The options.
    let chains = chains_of("[ [ 1.0 2.0 4.0 ] [ 2.0 3.5 3.0 ] ]");
    for bad in [
        opts(&[("confidence", BundValue::float(1.0))]),
        opts(&[("confidence", BundValue::float(0.0))]),
        opts(&[("autoburnin", BundValue::float(1.0))]),
        opts(&[("transform", BundValue::boolean(true))]),
    ] {
        let m = rhat_err(chains.clone(), bad);
        assert!(m.contains("E101"), "{m}");
    }
    let m = rhat_err(chains, BundValue::float(0.95));
    assert!(m.contains("E101") && m.contains("opts"), "{m}");
    // The chains' kinds and shapes, as `mcmc.ess` reads them.
    let m = rhat_err(chains_of("[ [ 1.0 2.0 3.0 ] [ 1.0 2.0 ] ]"), opts(&[]));
    assert!(m.contains("E102") && m.contains("draws"), "{m}");
    let metrics = BundValue::metrics(vec![Metric::new(1.0), Metric::new(4.0), Metric::new(9.5)]);
    let m = rhat_err(metrics, opts(&[]));
    assert!(m.contains("E101") && m.contains("chains"), "{m}");
}
