//! RFC-0023 criterion 8 and the rest of 9: `mcmc.geweke` against `coda`'s
//! `geweke.diag` (`fixtures/mcmc_hpd_geweke.R`, `mcmc_hpd_geweke_r.txt`).

use bund2_api::Vm as _;
use bund2_value::BundValue;

use super::{FRAC1, FRAC2, geweke, windows, zscore};
use crate::biomath::mcmc::testkit::{bits, empty, fixture_chains, held, of, operand, opts};
use crate::biomath::testkit::{err, fixture, floats, run_on};

const FIX: &str = include_str!("../../fixtures/mcmc_hpd_geweke_r.txt");

const CASES: [&str; 4] = ["one", "given", "four", "held"];

fn frac(name: &str) -> (f64, f64) {
    let f = fixture(FIX, &format!("gw.{name}.frac"));
    (f[0], f[1])
}

/// The worst ε over a key, in the criteria's preamble form: |a − b| ≤
/// ε·|b| + ε·s, s the largest |b| of the key in the case.
fn worst(got: &[f64], want: &[f64]) -> f64 {
    assert_eq!(got.len(), want.len());
    let s = want.iter().fold(0.0f64, |a, b| a.max(b.abs()));
    got.iter()
        .zip(want)
        .map(|(a, b)| {
            let d = (a - b).abs();
            if d == 0.0 { 0.0 } else { d / (b.abs() + s) }
        })
        .fold(0.0, f64::max)
}

#[test]
fn geweke_is_codas_geweke_diag() {
    for name in CASES {
        let chains = fixture_chains(FIX, &format!("gw.{name}"));
        let (f1, f2) = frac(name);
        let mut eps = 0.0f64;
        for (c, chain) in chains.iter().enumerate() {
            let z =
                geweke("mcmc.geweke", chain, f1, f2).unwrap_or_else(|e| panic!("{name}: {e:?}"));
            let want = fixture(FIX, &format!("gw.{name}.z{}", c + 1));
            let e = worst(&z, &want);
            assert!(e <= 1e-9, "{name} chain {c}: ε {e:e}");
            eps = eps.max(e);
            assert_eq!(
                fixture(FIX, &format!("gw.{name}.frac{}", c + 1)),
                [f1, f2],
                "{name}"
            );
        }
        println!("{name}: ε {eps:e}");
    }
    // The cases the criterion names: the default fractions and given ones,
    // and windows whose bounds round.
    assert_eq!(frac("one"), (FRAC1, FRAC2));
    assert_eq!(fixture(FIX, "gw.one.dims"), [1.0, 500.0, 3.0]);
    assert_eq!(windows(500, 0.1, 0.5), (51, 250));
    assert_eq!(frac("given"), (0.2, 0.45));
    assert_eq!(windows(203, 0.2, 0.45), (42, 112));
    assert_eq!(fixture(FIX, "gw.four.dims"), [4.0, 300.0, 2.0]);
    assert_eq!(fixture(FIX, "gw.held.dims"), [1.0, 240.0, 1.0]);
}

#[test]
fn zscore_refuses_an_overflowing_difference() {
    // m₁ − m₂ overflows where R answers ±∞ (B12). No chain reaches this
    // through `spectrum0`, which refuses such windows first (below).
    let m = zscore("mcmc.geweke", 0, [1.5e308, -1.5e308], [1.0, 1.0])
        .unwrap_err()
        .0;
    assert_eq!(
        m,
        "MCMC.GEWEKE: E114 the answer overflows a FLOAT: m1 - m2 of variable 1"
    );
    // z overflows on a denominator near 0.
    let m = zscore("mcmc.geweke", 1, [1e300, -1e300], [1e-300, 0.0])
        .unwrap_err()
        .0;
    assert_eq!(
        m,
        "MCMC.GEWEKE: E114 the answer overflows a FLOAT: z of variable 2"
    );
    assert_eq!(
        zscore("mcmc.geweke", 0, [3.0, 1.0], [1.0, 3.0]).unwrap(),
        1.0
    );
}

/// The answer's MAP against `geweke` called directly.
fn check(v: &BundValue, chain: &[Vec<f64>], f: (f64, f64), what: &str) {
    let direct = geweke("mcmc.geweke", chain, f.0, f.1).unwrap();
    let m = v.as_map().unwrap_or_else(|| panic!("{what}: {v:?}"));
    let keys: Vec<&str> = m.keys().map(String::as_str).collect();
    assert_eq!(keys, ["frac", "z"], "{what}");
    assert_eq!(bits(&floats(&m["z"])), bits(&direct), "{what}");
    assert_eq!(bits(&floats(&m["frac"])), bits(&[f.0, f.1]), "{what}");
}

fn fracs(f: (f64, f64)) -> BundValue {
    BundValue::map(
        [
            ("frac1".to_string(), BundValue::float(f.0)),
            ("frac2".to_string(), BundValue::float(f.1)),
        ]
        .into_iter()
        .collect(),
    )
}

#[test]
fn geweke_answers_per_chain_through_the_word() {
    for name in CASES {
        let chains = fixture_chains(FIX, &format!("gw.{name}"));
        let f = frac(name);
        let v = if name == "held" {
            held(&chains)
        } else {
            operand(&chains)
        };
        let o = fracs(f);
        let mut i = run_on(&[v.clone(), o.clone()], None, "mcmc.geweke")
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let got = i.pull().unwrap();
        assert_eq!(i.depth(), 0, "{name}");
        // The `.` form: the options on the workbench, the answer there.
        let mut d = run_on(std::slice::from_ref(&v), Some(&o), "mcmc.geweke.")
            .unwrap_or_else(|e| panic!("{name}.: {e}"));
        let dotted = d.pull_workbench().unwrap();
        assert_eq!(d.depth(), 0, "{name}.");
        for got in [got, dotted] {
            if chains.len() == 1 && name != "held" {
                check(&got, &chains[0], f, name);
            } else {
                let items = got.as_list().unwrap_or_else(|| panic!("{name}: {got:?}"));
                assert_eq!(items.len(), chains.len(), "{name}");
                for (g, c) in items.iter().zip(&chains) {
                    check(g, c, f, name);
                }
            }
        }
    }
    // `{}` is the default fractions; one key leaves the other's default.
    let chains = fixture_chains(FIX, "gw.one");
    let mut i = run_on(&[operand(&chains), empty()], None, "mcmc.geweke").unwrap();
    check(&i.pull().unwrap(), &chains[0], (FRAC1, FRAC2), "default");
    let mut i = run_on(
        &[operand(&chains), opts("frac2", BundValue::float(0.3))],
        None,
        "mcmc.geweke",
    )
    .unwrap();
    check(&i.pull().unwrap(), &chains[0], (FRAC1, 0.3), "frac2");
}

fn refused(chains: BundValue, opts: BundValue) -> String {
    match run_on(&[chains, opts], None, "mcmc.geweke") {
        Ok(_) => panic!("taken"),
        Err(m) => m,
    }
}

fn chain1(name: &str) -> BundValue {
    let cells = fixture(FIX, &format!("gw.{name}.chain1"));
    operand(&[vec![cells]])
}

#[test]
fn geweke_refuses_as_the_rfc_says() {
    let base = of("[ 0.3 -1.2 0.8 0.1 -0.4 1.5 -0.9 0.6 0.2 -0.7 1.1 -0.2 ]");
    let f = BundValue::float;
    // The fractions, where R stops (`geweke.R:3-11`).
    assert!(FIX.contains("gw.frac1.low.R error: frac1 invalid"));
    assert_eq!(
        refused(base.clone(), opts("frac1", f(-0.1))),
        "MCMC.GEWEKE: E101 frac1 is outside mcmc.geweke's domain: -0.1"
    );
    assert!(FIX.contains("gw.frac2.high.R error: frac2 invalid"));
    assert_eq!(
        refused(base.clone(), opts("frac2", f(1.5))),
        "MCMC.GEWEKE: E101 frac2 is outside mcmc.geweke's domain: 1.5"
    );
    assert!(FIX.contains("gw.sum.R error: start and end sequences are overlapping"));
    assert_eq!(
        refused(base.clone(), fracs((0.6, 0.5))),
        "MCMC.GEWEKE: E101 frac1 and frac2 is outside mcmc.geweke's domain: 0.6 and 0.5, whose windows overlap"
    );
    // frac1 0: a one-draw window, where `ar` stops.
    assert!(FIX.contains("gw.frac1.zero.R error: 'order.max' must be >= 1"));
    assert_eq!(
        refused(base.clone(), opts("frac1", f(0.0))),
        "MCMC.GEWEKE: E101 chains is outside mcmc.geweke's domain: a chain of 1 draw, where ar's order.max is below 1"
    );
    // Two windows each of one repeated value: R's z is −∞.
    assert!(FIX.contains("gw.flat.R -Inf 0.1"));
    assert_eq!(
        refused(chain1("flat"), empty()),
        "MCMC.GEWEKE: E101 chains is outside mcmc.geweke's domain: a chain whose windows are each constant in variable 1"
    );
    // A short window whose AIC picks order n − 1: R's z is 0 (D291).
    assert!(FIX.contains("gw.aic.R -0 0.1"));
    let m = refused(chain1("aic"), empty());
    assert!(
        m.starts_with("MCMC.GEWEKE: E101 chains") && m.contains("var.pred"),
        "{m}"
    );
    // Windows near +1.5e308 and −1.5e308: `spectrum0` refuses them before
    // m₁ − m₂ is taken, its residual sd not finite; R stops there too, in
    // `spectrum0.ar`'s constant test.
    assert!(FIX.contains("gw.overflow.R error: missing value where TRUE/FALSE needed"));
    assert_eq!(
        refused(chain1("overflow"), empty()),
        "MCMC.GEWEKE: E101 chains is outside mcmc.geweke's domain: a chain whose residual sd is not finite"
    );
    // The options' other refusals.
    for bad in [
        opts("frac1", f(f64::NAN)),
        opts("frac2", BundValue::str("a")),
        opts("frac1", BundValue::none()),
    ] {
        let m = refused(base.clone(), bad.clone());
        assert!(m.contains("E101") && m.contains("frac"), "{bad:?}: {m}");
    }
    let m = refused(base.clone(), opts("frac", f(0.5)));
    assert!(m.contains("E101") && m.contains("frac"), "{m}");
    let m = refused(base, f(0.5));
    assert!(m.contains("E101") && m.contains("opts"), "{m}");
    // The chains, as `mcmc.ess` reads them.
    let m = err("[ [ 1.0 2.0 3.0 ] [ 1.0 2.0 ] ] dict mcmc.geweke");
    assert!(m.contains("E102") && m.contains("draws"), "{m}");
    let m = err("\"x\" dict mcmc.geweke");
    assert!(m.contains("E101") && m.contains("chains"), "{m}");
}
