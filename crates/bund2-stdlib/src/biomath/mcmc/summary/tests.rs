//! RFC-0023 criterion 6 and part of 9: `mcmc.summary` against `coda`'s
//! `summary` (`fixtures/mcmc_summary.R`, `mcmc_summary_r.txt`).

use bund2_api::Vm as _;
use bund2_value::BundValue;

use super::{PROBS, r_mean, r_quantile, r_var, summary};
use crate::biomath::mcmc::testkit::{bits, bund_chain, of, operand, opts};
use crate::biomath::testkit::{err, fixture, floats, run_on};

const SUM: &str = include_str!("../../fixtures/mcmc_summary_r.txt");

const CASES: [&str; 8] = [
    "one", "one.q", "matrix", "four", "four.one", "draw1", "aic", "mixed",
];

/// A case's chains, each a LIST of columns, and its quantiles.
fn case(name: &str) -> (Vec<Vec<Vec<f64>>>, Vec<f64>) {
    let dims = fixture(SUM, &format!("sum.{name}.dims"));
    let (c, n, k) = (dims[0] as usize, dims[1] as usize, dims[2] as usize);
    let chains = (1..=c)
        .map(|i| {
            let cells = fixture(SUM, &format!("sum.{name}.chain{i}"));
            assert_eq!(cells.len(), n * k, "{name} chain {i}");
            cells.chunks(n).map(<[f64]>::to_vec).collect()
        })
        .collect();
    (chains, fixture(SUM, &format!("sum.{name}.probs")))
}

/// R's time-series SEs as written: a number, or `None` for NA, NaN, Inf.
fn r_tsse(name: &str) -> Vec<Option<f64>> {
    let key = format!("sum.{name}.tsse [");
    let line = SUM
        .lines()
        .find(|l| l.starts_with(&key))
        .unwrap_or_else(|| panic!("{key}"));
    line[key.len()..]
        .trim_end_matches(']')
        .split_whitespace()
        .map(|t| t.parse::<f64>().ok().filter(|x| x.is_finite()))
        .collect()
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
fn summary_is_codas_summary() {
    for name in CASES {
        let (chains, probs) = case(name);
        let s =
            summary("mcmc.summary", &chains, &probs).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let mut eps: Vec<(&str, f64)> = Vec::new();
        for (key, got) in [("mean", &s.mean), ("sd", &s.sd), ("naivese", &s.naive_se)] {
            let e = worst(got, &fixture(SUM, &format!("sum.{name}.{key}")));
            assert!(e <= 1e-12, "{name} {key}: ε {e:e}");
            eps.push((key, e));
        }
        let q: Vec<f64> = s.quantiles.concat();
        let e = worst(&q, &fixture(SUM, &format!("sum.{name}.quantiles")));
        assert!(e <= 1e-12, "{name} quantiles: ε {e:e}");
        eps.push(("quantiles", e));
        // ts.se: within 10⁻⁹ where R answers a number, NONE where R's is
        // NA, Inf or NaN (Y9).
        let want = r_tsse(name);
        assert_eq!(s.ts_se.len(), want.len(), "{name}");
        let finite: Vec<(f64, f64)> = s
            .ts_se
            .iter()
            .zip(&want)
            .filter_map(|(g, w)| match (g, w) {
                (Some(g), Some(w)) => Some((*g, *w)),
                (None, None) => None,
                _ => panic!("{name} ts.se: {g:?} against R's {w:?}"),
            })
            .collect();
        if !finite.is_empty() {
            let (g, w): (Vec<f64>, Vec<f64>) = finite.into_iter().unzip();
            let e = worst(&g, &w);
            assert!(e <= 1e-9, "{name} ts.se: ε {e:e}");
            eps.push(("ts.se", e));
        }
        let dims = fixture(SUM, &format!("sum.{name}.dims"));
        assert_eq!(
            (s.chains as f64, s.draws as f64),
            (dims[0], dims[1]),
            "{name}"
        );
        println!("{name}: {eps:?}");
    }
    // The cases the criterion names.
    assert_eq!(fixture(SUM, "sum.one.dims"), [1.0, 500.0, 1.0]);
    assert_eq!(fixture(SUM, "sum.matrix.dims"), [1.0, 300.0, 3.0]);
    assert_eq!(fixture(SUM, "sum.four.dims"), [4.0, 200.0, 3.0]);
    assert_eq!(fixture(SUM, "sum.one.q.probs"), [0.0, 0.1, 0.5, 0.9, 1.0]);
    assert_eq!(fixture(SUM, "sum.one.probs"), PROBS);
    assert_eq!(fixture(SUM, "sum.draw1.dims"), [4.0, 1.0, 1.0]);
    assert_eq!(r_tsse("draw1"), [None]);
    assert!(SUM.contains("sum.draw1.tsse [NA]"));
    assert!(SUM.contains("sum.aic.tsse [Inf]"));
    // Bund2's `spectrum0` selects R's order 5 there and refuses the
    // division by n − (order + 1) = 0 (D291), so the cell is NONE.
    let (aic, _) = case("aic");
    let m = super::spectrum0("mcmc.summary", &aic[0][0]).unwrap_err().0;
    assert!(m.contains("E101") && m.contains("var.pred"), "{m}");
    assert!(SUM.contains("sum.mixed.tsse [Inf 0.13582676451466916]"));
    assert_eq!(fixture(SUM, "sum.mixed.dims"), [4.0, 6.0, 2.0]);
}

#[test]
fn r_mean_takes_its_overflow_branch() {
    // Σx overflows: the terms over n, then t = Σ(x − s)/n.
    let xs = [1e308, 1e308, -1e308];
    let mut s = 0.0;
    for x in xs {
        s += x / 3.0;
    }
    let mut t = 0.0;
    for x in xs {
        t += (x - s) / 3.0;
    }
    assert_eq!(r_mean(&xs), s + t);
    assert!(r_mean(&xs).is_finite());
    // Otherwise two passes.
    let ys = [0.1, 0.2, 0.7];
    let m = (0.1 + 0.2 + 0.7) / 3.0;
    let t = ((0.1 - m) + (0.2 - m)) + (0.7 - m);
    assert_eq!(r_mean(&ys), m + t / 3.0);
}

#[test]
fn r_var_fuses_its_sum_and_quantile_is_type_7() {
    let xs: [f64; 4] = [0.1, 0.7, 0.2, 1.3];
    let n = 4.0;
    let mut m: f64 = ((0.1 + 0.7) + 0.2 + 1.3) / n;
    m += ((((0.1 - m) + (0.7 - m)) + (0.2 - m)) + (1.3 - m)) / n;
    let mut sum = 0.0f64;
    for x in xs {
        sum = (x - m).mul_add(x - m, sum);
    }
    assert_eq!(r_var(&xs), sum / 3.0);
    // index = 1 + (n − 1)p; (1 − h)·x[lo] + h·x[hi].
    let sorted = [0.1, 0.2, 0.7, 1.3];
    let h = (1.0 + 3.0 * 0.4) - 2.0;
    assert_eq!(r_quantile(&sorted, 0.4), (1.0 - h) * 0.2 + h * 0.7);
    assert_eq!(r_quantile(&sorted, 0.0), 0.1);
    assert_eq!(r_quantile(&sorted, 1.0), 1.3);
    // Equal neighbours answer x[lo] itself.
    assert_eq!(r_quantile(&[2.0, 2.0, 2.0], 0.3), 2.0);
}

fn quantiles(probs: &[f64]) -> BundValue {
    BundValue::map(
        [(
            "quantiles".to_string(),
            BundValue::list(probs.iter().map(|p| BundValue::float(*p)).collect()),
        )]
        .into_iter()
        .collect(),
    )
}

/// The answer's MAP against `summary` called directly.
fn check(v: &BundValue, chains: &[Vec<Vec<f64>>], probs: &[f64], what: &str) {
    let direct = summary("mcmc.summary", chains, probs).unwrap();
    let m = v.as_map().unwrap_or_else(|| panic!("{what}: {v:?}"));
    let keys: Vec<&str> = m.keys().map(String::as_str).collect();
    assert_eq!(
        keys,
        [
            "chains",
            "draws",
            "mean",
            "naive.se",
            "probs",
            "quantiles",
            "sd",
            "ts.se"
        ],
        "{what}"
    );
    let get = |k: &str| m.get(k).unwrap_or_else(|| panic!("{what}: {k}"));
    assert_eq!(bits(&floats(get("mean"))), bits(&direct.mean), "{what}");
    assert_eq!(bits(&floats(get("sd"))), bits(&direct.sd), "{what}");
    assert_eq!(
        bits(&floats(get("naive.se"))),
        bits(&direct.naive_se),
        "{what}"
    );
    let ts: Vec<Option<u64>> = get("ts.se")
        .as_list()
        .unwrap()
        .iter()
        .map(|t| {
            if *t == BundValue::none() {
                None
            } else {
                Some(floats(t)[0].to_bits())
            }
        })
        .collect();
    let want: Vec<Option<u64>> = direct.ts_se.iter().map(|t| t.map(f64::to_bits)).collect();
    assert_eq!(ts, want, "{what}");
    let q = get("quantiles").as_list().unwrap();
    assert_eq!(q.len(), direct.quantiles.len(), "{what}");
    for (g, w) in q.iter().zip(&direct.quantiles) {
        assert_eq!(bits(&floats(g)), bits(w), "{what}");
    }
    assert_eq!(bits(&floats(get("probs"))), bits(probs), "{what}");
    assert_eq!(*get("draws"), BundValue::int(direct.draws as i64), "{what}");
    assert_eq!(
        *get("chains"),
        BundValue::int(direct.chains as i64),
        "{what}"
    );
}

#[test]
fn summary_reads_chains_and_options_through_the_word() {
    for name in ["one.q", "matrix", "four", "four.one", "mixed"] {
        let (chains, probs) = case(name);
        let chains_v = operand(&chains);
        let opts = quantiles(&probs);
        let mut i = run_on(&[chains_v.clone(), opts.clone()], None, "mcmc.summary")
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        check(&i.pull().unwrap(), &chains, &probs, name);
        assert_eq!(i.depth(), 0, "{name}");
        // The `.` form: the options on the workbench, the answer there.
        let mut i = run_on(
            std::slice::from_ref(&chains_v),
            Some(&opts),
            "mcmc.summary.",
        )
        .unwrap_or_else(|e| panic!("{name}.: {e}"));
        check(&i.pull_workbench().unwrap(), &chains, &probs, name);
        assert_eq!(i.depth(), 0, "{name}.");
    }
    // `{}` gives coda's default quantiles; a LIST holding one chain is that
    // chain; and a NONE in ts.se reaches the answer.
    let (chains, _) = case("one");
    let empty = BundValue::map(std::collections::BTreeMap::new());
    let mut i = run_on(&[operand(&chains), empty.clone()], None, "mcmc.summary").unwrap();
    check(&i.pull().unwrap(), &chains, &PROBS, "default");
    let held = BundValue::list(vec![bund_chain(&chains[0])]);
    let mut i = run_on(&[held, empty.clone()], None, "mcmc.summary").unwrap();
    check(&i.pull().unwrap(), &chains, &PROBS, "held");
    let (chains, _) = case("mixed");
    let mut i = run_on(&[operand(&chains), empty], None, "mcmc.summary").unwrap();
    let v = i.pull().unwrap();
    let ts = v.as_map().unwrap().get("ts.se").unwrap().as_list().unwrap();
    assert_eq!(ts[0], BundValue::none());
    assert!(floats(&ts[1])[0] > 0.0);
    // Integers among the quantiles are numbers.
    let ints = opts(
        "quantiles",
        BundValue::list(vec![BundValue::int(0), BundValue::int(1)]),
    );
    let mut i = run_on(&[of("[ 1.0 2.0 4.0 3.0 ]"), ints], None, "mcmc.summary").unwrap();
    let v = i.pull().unwrap();
    let q = v.as_map().unwrap().get("quantiles").unwrap().clone();
    assert_eq!(floats(&q), [1.0, 4.0]);
}

fn refused(chains: BundValue, opts: BundValue) -> String {
    match run_on(&[chains, opts], None, "mcmc.summary") {
        Ok(_) => panic!("taken"),
        Err(m) => m,
    }
}

#[test]
fn summary_refuses_as_the_rfc_says() {
    let empty = || BundValue::map(std::collections::BTreeMap::new());
    // n·m < 2, where R's var is NA (B12).
    assert!(SUM.contains("sum.single.R 2.5 NA NA NA"));
    assert_eq!(
        refused(of("[ 2.5 ]"), empty()),
        "MCMC.SUMMARY: E101 chains is outside mcmc.summary's domain: 1 draw in all, where R's var needs two"
    );
    // Draws near 10³⁰⁸ whose variance overflows, where R answers Inf.
    assert!(SUM.contains("sum.overflow.R 0 Inf Inf NA"));
    let big = format!("[ {:.1} {:.1} {:.1} {:.1} ]", 1e308, -1e308, 1e308, -1e308);
    assert_eq!(
        refused(of(&big), empty()),
        "MCMC.SUMMARY: E114 the answer overflows a FLOAT: the variance of variable 1"
    );
    // The options.
    let f = BundValue::float;
    for (bad, text) in [
        (opts("quantiles", f(0.5)), "quantiles"),
        (
            opts("quantiles", BundValue::list(vec![f(0.5), f(1.5)])),
            "quantiles",
        ),
        (
            opts("quantiles", BundValue::list(vec![f(-0.1)])),
            "quantiles",
        ),
        (
            opts("quantiles", BundValue::list(vec![f(f64::NAN)])),
            "quantiles",
        ),
        (
            opts("quantiles", BundValue::list(vec![BundValue::str("a")])),
            "quantiles",
        ),
        (opts("quantiles", BundValue::none()), "quantiles"),
        (opts("probs", BundValue::list(vec![f(0.5)])), "probs"),
    ] {
        let m = refused(of("[ 1.0 2.0 3.0 ]"), bad.clone());
        assert!(m.contains("E101") && m.contains(text), "{bad:?}: {m}");
    }
    let m = refused(of("[ 1.0 2.0 3.0 ]"), BundValue::float(0.5));
    assert!(m.contains("E101") && m.contains("opts"), "{m}");
    // The chains, as `mcmc.ess` reads them.
    let m = err("[ [ 1.0 2.0 3.0 ] [ 1.0 2.0 ] ] dict mcmc.summary");
    assert!(m.contains("E102") && m.contains("draws"), "{m}");
    let m = err("\"x\" dict mcmc.summary");
    assert!(m.contains("E101") && m.contains("chains"), "{m}");
}
