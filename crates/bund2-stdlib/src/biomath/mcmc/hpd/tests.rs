//! RFC-0023 criterion 7 and part of 9: `mcmc.hpd` against `coda`'s
//! `HPDinterval` (`fixtures/mcmc_hpd_geweke.R`, `mcmc_hpd_geweke_r.txt`).

use bund2_api::Vm as _;
use bund2_value::BundValue;

use super::{gap, hpd};
use crate::biomath::mcmc::testkit::{bits, empty, fixture_chains, held, of, operand, opts};
use crate::biomath::testkit::{err, fixture, floats, run_on};

const FIX: &str = include_str!("../../fixtures/mcmc_hpd_geweke_r.txt");

const CASES: [&str; 10] = [
    "one", "half", "all", "four", "tie.down", "tie.up", "tie.six", "first", "flat", "held",
];

fn prob(name: &str) -> f64 {
    fixture(FIX, &format!("hpd.{name}.prob"))[0]
}

#[test]
fn hpd_is_codas_hpdinterval_exactly() {
    for name in CASES {
        let chains = fixture_chains(FIX, &format!("hpd.{name}"));
        let p = prob(name);
        for (c, chain) in chains.iter().enumerate() {
            let h = hpd("mcmc.hpd", chain, p).unwrap_or_else(|e| panic!("{name}: {e:?}"));
            let at = |k: &str| fixture(FIX, &format!("hpd.{name}.{k}{}", c + 1));
            assert_eq!(bits(&h.lower), bits(&at("lower")), "{name} {c} lower");
            assert_eq!(bits(&h.upper), bits(&at("upper")), "{name} {c} upper");
            assert_eq!(h.prob.to_bits(), at("p")[0].to_bits(), "{name} {c} prob");
        }
    }
    // The cases the criterion names.
    assert_eq!(fixture(FIX, "hpd.one.dims"), [1.0, 400.0, 3.0]);
    assert_eq!(fixture(FIX, "hpd.four.dims"), [4.0, 250.0, 2.0]);
    assert_eq!([prob("one"), prob("half"), prob("all")], [0.95, 0.5, 1.0]);
    // prob 1: gap n − 1.
    assert_eq!(fixture(FIX, "hpd.all.p1"), [399.0 / 400.0]);
    // n·prob half-way: 2.5 to 2, 7.5 to 8, 1.5 to 2, ties to even.
    assert_eq!([gap(10, 0.25), gap(10, 0.75), gap(6, 0.25)], [2, 8, 2]);
    assert_eq!(fixture(FIX, "hpd.tie.down.p1"), [0.2]);
    assert_eq!(fixture(FIX, "hpd.tie.up.p1"), [0.8]);
    assert_eq!(fixture(FIX, "hpd.tie.six.p1"), [2.0 / 6.0]);
    // Equal widths: the first decides, at i = 2 of 5 and of a flat run.
    assert_eq!(fixture(FIX, "hpd.first.lower1"), [10.0]);
    assert_eq!(fixture(FIX, "hpd.flat.lower1"), [0.0]);
    // R clamps prob 0 to gap 1 and answers it; mcmc.hpd refuses
    // ([author 4]). One draw: R stops.
    assert!(FIX.contains("hpd.prob0.R -0.121 -0.083"));
    assert!(FIX.contains("hpd.single.R error: obj must have nsamp > 1"));
}

/// The answer's MAP against `hpd` called directly.
fn check(v: &BundValue, chain: &[Vec<f64>], p: f64, what: &str) {
    let direct = hpd("mcmc.hpd", chain, p).unwrap();
    let m = v.as_map().unwrap_or_else(|| panic!("{what}: {v:?}"));
    let keys: Vec<&str> = m.keys().map(String::as_str).collect();
    assert_eq!(keys, ["lower", "prob", "upper"], "{what}");
    assert_eq!(bits(&floats(&m["lower"])), bits(&direct.lower), "{what}");
    assert_eq!(bits(&floats(&m["upper"])), bits(&direct.upper), "{what}");
    assert_eq!(m["prob"], BundValue::float(direct.prob), "{what}");
}

#[test]
fn hpd_answers_per_chain_through_the_word() {
    for name in ["one", "four", "first", "held"] {
        let chains = fixture_chains(FIX, &format!("hpd.{name}"));
        let p = prob(name);
        // `held` is one chain held in a LIST: the operand's form decides.
        let v = if name == "held" {
            held(&chains)
        } else {
            operand(&chains)
        };
        let o = opts("prob", BundValue::float(p));
        let mut i = run_on(&[v.clone(), o.clone()], None, "mcmc.hpd")
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let got = i.pull().unwrap();
        assert_eq!(i.depth(), 0, "{name}");
        // The `.` form: the options on the workbench, the answer there.
        let mut d = run_on(std::slice::from_ref(&v), Some(&o), "mcmc.hpd.")
            .unwrap_or_else(|e| panic!("{name}.: {e}"));
        let dotted = d.pull_workbench().unwrap();
        assert_eq!(d.depth(), 0, "{name}.");
        for got in [got, dotted] {
            if chains.len() == 1 && name != "held" {
                check(&got, &chains[0], p, name);
            } else {
                let items = got.as_list().unwrap_or_else(|| panic!("{name}: {got:?}"));
                assert_eq!(items.len(), chains.len(), "{name}");
                for (g, c) in items.iter().zip(&chains) {
                    check(g, c, p, name);
                }
            }
        }
    }
    // `{}` is prob 0.95, and an INTEGER 1 is a number.
    let chains = fixture_chains(FIX, "hpd.one");
    let mut i = run_on(&[operand(&chains), empty()], None, "mcmc.hpd").unwrap();
    check(&i.pull().unwrap(), &chains[0], 0.95, "default");
    let mut i = run_on(
        &[operand(&chains), opts("prob", BundValue::int(1))],
        None,
        "mcmc.hpd",
    )
    .unwrap();
    check(&i.pull().unwrap(), &chains[0], 1.0, "int");
}

fn refused(chains: BundValue, opts: BundValue) -> String {
    match run_on(&[chains, opts], None, "mcmc.hpd") {
        Ok(_) => panic!("taken"),
        Err(m) => m,
    }
}

#[test]
fn hpd_refuses_as_the_rfc_says() {
    let ten = of("[ 3.0 1.0 2.0 5.0 4.0 ]");
    // prob 0, which R clamps to gap 1 ([author 4]).
    assert_eq!(
        refused(ten.clone(), opts("prob", BundValue::float(0.0))),
        "MCMC.HPD: E101 prob is outside mcmc.hpd's domain: 0.0"
    );
    // One draw, where R stops (`HPDinterval.R:7`).
    assert_eq!(
        refused(of("[ 2.5 ]"), empty()),
        "MCMC.HPD: E101 chains is outside mcmc.hpd's domain: a chain of 1 draw, where HPDinterval needs two"
    );
    // The option's other refusals.
    let f = BundValue::float;
    for bad in [
        opts("prob", f(1.5)),
        opts("prob", f(-0.5)),
        opts("prob", f(f64::NAN)),
        opts("prob", BundValue::str("a")),
        opts("prob", BundValue::none()),
    ] {
        let m = refused(ten.clone(), bad.clone());
        assert!(m.contains("E101") && m.contains("prob"), "{bad:?}: {m}");
    }
    let m = refused(ten.clone(), opts("level", f(0.5)));
    assert!(m.contains("E101") && m.contains("level"), "{m}");
    let m = refused(ten, f(0.5));
    assert!(m.contains("E101") && m.contains("opts"), "{m}");
    // The chains, as `mcmc.ess` reads them.
    let m = err("[ [ 1.0 2.0 3.0 ] [ 1.0 2.0 ] ] dict mcmc.hpd");
    assert!(m.contains("E102") && m.contains("draws"), "{m}");
    let m = err("\"x\" dict mcmc.hpd");
    assert!(m.contains("E101") && m.contains("chains"), "{m}");
}
