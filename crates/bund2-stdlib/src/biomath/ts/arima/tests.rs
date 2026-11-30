//! RFC-0021 criteria 5 and 10, for §S5.
//!
//! `arima_r.txt` is R 4.6.2's answers and inputs, written once by
//! `arima.R`. No test runs R.

use std::collections::BTreeMap;

use bund2_api::Vm as _;
use bund2_value::BundValue;

use super::*;
use crate::biomath::operand::list;
use crate::biomath::testkit::{fixture, floats, run_on};

const R: &str = include_str!("../../fixtures/arima_r.txt");

/// Criterion 5's tolerance, 10⁻⁶ relative.
fn near(what: &str, got: &[f64], want: &[f64]) {
    assert_eq!(got.len(), want.len(), "{what}: {got:?} against {want:?}");
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        assert!(
            (g - w).abs() <= 1e-6 * w.abs() + 1e-12,
            "{what}[{i}]: {g} against {w}"
        );
    }
}

fn int(i: i64) -> BundValue {
    BundValue::int(i)
}

fn ints(xs: [i64; 3]) -> BundValue {
    BundValue::list(xs.iter().map(|v| int(*v)).collect())
}

fn opts(pairs: &[(&str, BundValue)]) -> BundValue {
    BundValue::map(
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect::<BTreeMap<_, _>>(),
    )
}

/// `ts.arima` on `x` with `opts`: the answer, or the refusal's text.
fn call(x: Vec<f64>, o: BundValue) -> Result<BTreeMap<String, BundValue>, String> {
    let mut i = run_on(&[list(x), o], None, "ts.arima")?;
    let v = i.pull().ok_or("an empty stack")?;
    Ok(v.as_map().ok_or(format!("{v:?}"))?.clone())
}

fn refused(x: Vec<f64>, o: BundValue) -> String {
    match call(x, o) {
        Ok(m) => panic!("answered {m:?}"),
        Err(e) => e,
    }
}

fn key(m: &BTreeMap<String, BundValue>, k: &str) -> Vec<f64> {
    floats(m.get(k).unwrap_or_else(|| panic!("no {k}")))
}

fn names(m: &BTreeMap<String, BundValue>) -> Vec<String> {
    m["names"]
        .as_list()
        .unwrap_or(&[])
        .iter()
        .map(|v| v.as_str().map(|s| s.to_string()).unwrap_or_default())
        .collect()
}

struct Case {
    label: &'static str,
    series: &'static str,
    opts: Vec<(&'static str, BundValue)>,
    names: &'static [&'static str],
    css: bool,
}

fn s(x: &str) -> BundValue {
    BundValue::str(x)
}

fn cases() -> Vec<Case> {
    let usa = || {
        vec![
            ("order", ints([0, 1, 1])),
            ("seasonal", ints([0, 1, 1])),
            ("period", int(12)),
        ]
    };
    let mut kappa = usa();
    kappa.push(("kappa", BundValue::float(1e4)));
    vec![
        Case {
            label: "a",
            series: "lh",
            opts: vec![("order", ints([1, 0, 0]))],
            names: &["ar1", "intercept"],
            css: false,
        },
        Case {
            label: "b",
            series: "lh",
            opts: vec![("order", ints([3, 0, 0])), ("method", s("css"))],
            names: &["ar1", "ar2", "ar3", "intercept"],
            css: true,
        },
        Case {
            label: "c",
            series: "usaccdeaths",
            opts: usa(),
            names: &["ma1", "sma1"],
            css: false,
        },
        Case {
            label: "c.kappa",
            series: "usaccdeaths",
            opts: kappa,
            names: &["ma1", "sma1"],
            css: false,
        },
        Case {
            label: "d.ma",
            series: "lh",
            opts: vec![("order", ints([0, 0, 1])), ("method", s("ml"))],
            names: &["ma1", "intercept"],
            css: false,
        },
        Case {
            label: "d.arma",
            series: "lh",
            opts: vec![
                ("order", ints([1, 0, 1])),
                ("transform.pars", BundValue::boolean(false)),
            ],
            names: &["ar1", "ma1", "intercept"],
            css: false,
        },
        Case {
            label: "e",
            series: "z20",
            opts: vec![("order", ints([0, 0, 2]))],
            names: &["ma1", "ma2", "intercept"],
            css: false,
        },
        Case {
            label: "f",
            series: "z4",
            opts: vec![("order", ints([0, 0, 1]))],
            names: &["ma1", "intercept"],
            css: false,
        },
        Case {
            label: "g",
            series: "lakehuron",
            opts: vec![("order", ints([2, 0, 0]))],
            names: &["ar1", "ar2", "intercept"],
            css: false,
        },
        Case {
            label: "h",
            series: "lh",
            opts: vec![
                ("order", ints([1, 0, 0])),
                ("include.mean", BundValue::boolean(false)),
            ],
            names: &["ar1"],
            css: false,
        },
        Case {
            label: "i",
            series: "one10",
            opts: vec![("order", ints([0, 1, 0]))],
            names: &[],
            css: false,
        },
    ]
}

/// A LIST of LISTs, by rows.
fn flat(v: &BundValue) -> Vec<f64> {
    floats(v)
}

// Criterion 5.

#[test]
fn every_fit_is_rs() {
    for c in cases() {
        let l = c.label;
        let m = call(fixture(R, c.series), opts(&c.opts)).unwrap_or_else(|e| panic!("{l}: {e}"));
        let f = |k: &str| fixture(R, &format!("{l}.{k}"));
        near(&format!("{l} coef"), &key(&m, "coef"), &f("coef"));
        near(&format!("{l} se"), &key(&m, "se"), &f("se"));
        near(&format!("{l} sigma2"), &key(&m, "sigma2"), &f("sigma2"));
        near(&format!("{l} loglik"), &key(&m, "loglik"), &f("loglik"));
        if c.css {
            assert!(!m.contains_key("aic"), "{l}: aic under css");
        } else {
            near(&format!("{l} aic"), &key(&m, "aic"), &f("aic"));
        }
        assert_eq!(key(&m, "nobs"), f("nobs"), "{l} nobs");
        assert_eq!(key(&m, "n.cond"), f("ncond"), "{l} n.cond");
        assert_eq!(names(&m), c.names, "{l} names");
        assert_eq!(f("code"), [0.0], "{l}: R converged");
    }
}

#[test]
fn residuals_vcov_and_model_are_rs_on_a_and_c() {
    for c in cases()
        .into_iter()
        .filter(|c| c.label == "a" || c.label == "c")
    {
        let l = c.label;
        let m = call(fixture(R, c.series), opts(&c.opts)).unwrap_or_else(|e| panic!("{l}: {e}"));
        let f = |k: &str| fixture(R, &format!("{l}.{k}"));
        near(
            &format!("{l} residuals"),
            &key(&m, "residuals"),
            &f("residuals"),
        );
        near(&format!("{l} vcov"), &flat(&m["vcov"]), &f("vcov"));
        let model = m["model"].as_map().unwrap_or_else(|| panic!("{l}: model"));
        for (ours, rs) in [
            ("phi", "phi"),
            ("theta", "theta"),
            ("delta", "Delta"),
            ("Z", "Z"),
            ("a", "a"),
            ("h", "h"),
            ("P", "P"),
            ("T", "T"),
            ("V", "V"),
            ("Pn", "Pn"),
        ] {
            near(
                &format!("{l} model.{ours}"),
                &flat(&model[ours]),
                &f(&format!("model.{rs}")),
            );
        }
    }
}

#[test]
fn the_answer_names_rs_method_and_the_model_shape() {
    let m = call(fixture(R, "lh"), opts(&[("order", ints([1, 0, 0]))])).unwrap_or_default();
    assert_eq!(
        m["method"].as_str().map(|s| s.to_string()),
        Some("CSS-ML".into())
    );
    assert_eq!(key(&m, "order"), [1.0, 0.0, 0.0]);
    assert_eq!(key(&m, "seasonal"), [0.0, 0.0, 0.0]);
    assert_eq!(key(&m, "period"), [1.0]);
    let model = m["model"].as_map().cloned().unwrap_or_default();
    near("mean", &floats(&model["mean"]), &fixture(R, "a.coef")[1..]);
    let b = call(
        fixture(R, "lh"),
        opts(&[("order", ints([3, 0, 0])), ("method", s("css"))]),
    )
    .unwrap_or_default();
    assert_eq!(
        b["method"].as_str().map(|s| s.to_string()),
        Some("CSS".into())
    );
    let c = call(
        fixture(R, "usaccdeaths"),
        opts(&[
            ("order", ints([0, 1, 1])),
            ("seasonal", ints([0, 1, 1])),
            ("period", int(12)),
        ]),
    )
    .unwrap_or_default();
    assert_eq!(key(&c, "period"), [12.0]);
    let cm = c["model"].as_map().cloned().unwrap_or_default();
    assert_eq!(floats(&cm["mean"]), [0.0]);
}

/// CSS-ML's first stage at its cap is discarded, and ML starts from the
/// default start: R's `arima(lh, order = c(1, 0, 0), method = "ML")`.
#[test]
fn a_css_stage_at_its_cap_is_discarded() {
    let o = Opts {
        order: [1, 0, 0],
        ..Opts::default()
    };
    let mut capped = |_: &mut Objective<'_>, _: &[f64], _: &[f64], _: &Opts| {
        Ok(Outcome::Capped(Minimum {
            par: vec![0.9, 100.0],
            value: 0.0,
            iterations: 100,
            evaluations: 0,
        }))
    };
    let fit = fit(fixture(R, "lh"), &o, &mut capped).unwrap_or_else(|e| panic!("{}", e.0));
    near("coef", &fit.coef, &fixture(R, "ml.coef"));
    let se: Vec<f64> = (0..2).map(|i| fit.var[i][i].sqrt()).collect();
    near("se", &se, &fixture(R, "ml.se"));
    near("sigma2", &[fit.sigma2], &fixture(R, "ml.sigma2"));
    near("loglik", &[fit.loglik], &fixture(R, "ml.loglik"));
    // And R's own CSS-ML, whose CSS stage converged, is not that fit.
    let full = fit_default(&o);
    assert!((full.coef[0] - fit.coef[0]).abs() > 1e-7);
}

fn fit_default(o: &Opts) -> Fit {
    fit(fixture(R, "lh"), o, &mut css_stage).unwrap_or_else(|e| panic!("{}", e.0))
}

#[test]
fn a_model_that_cannot_be_set_up_is_double_xmax() {
    // getQ0's one failure, r above 350, which §S10's cap keeps from the
    // word: the objective answers double.xmax (`arima.R:61-63`).
    let arma = Arma {
        p: 351,
        q: 0,
        sp: 0,
        sq: 0,
        ns: 1,
        d: 0,
        sd: 0,
    };
    let pr = Problem {
        x: vec![1.0, 2.0, 3.0],
        arma,
        ncxreg: 0,
        ncond: 0,
        calls: Cell::new(0),
    };
    let m = make_arima(&[0.5], &[], &[], 1e6).unwrap_or_else(|_| panic!("r = 1"));
    assert_eq!(pr.arma_fn(&m, &vec![0.0; 351], false), Ok(f64::MAX));
}

// Criterion 10.

fn lh() -> Vec<f64> {
    fixture(R, "lh")
}

#[test]
fn a_constant_series_with_a_mean_is_e101() {
    for x in [vec![3.0; 20], vec![0.1; 20]] {
        let e = refused(x, opts(&[("order", ints([0, 0, 1]))]));
        assert!(
            e.contains("E101 x is outside ts.arima's domain: a constant series"),
            "{e}"
        );
    }
}

#[test]
fn a_parscale_that_overflows_is_e101() {
    let x: Vec<f64> = [1.0, -1.0, 2.0, -2.0, 3.0, -3.0, 1.0, -1.0]
        .iter()
        .map(|v| v * 1e154)
        .collect();
    let e = refused(x, opts(&[]));
    assert!(
        e.contains("E101 x is outside ts.arima's domain: a series whose intercept parscale is inf"),
        "{e}"
    );
}

#[test]
fn one_value_at_0_0_1_is_more_parameters_than_n_used() {
    let e = refused(vec![7.0], opts(&[("order", ints([0, 0, 1]))]));
    assert!(
        e.contains(
            "E101 x is outside ts.arima's domain: 1 values, which leave n.used = 1 for 2 parameters"
        ),
        "{e}"
    );
    let e = refused(vec![7.0], opts(&[("order", ints([0, 1, 0]))]));
    assert!(e.contains("n.used = 0 after differencing"), "{e}");
}

#[test]
fn a_zero_variance_diagonal_is_e106() {
    // R answers var.coef 0 here, ar1 0.999999999999997 (on R 4.6.2).
    assert_eq!(fixture(R, "zero.se"), [0.0]);
    let e = refused(
        vec![3.0; 20],
        opts(&[
            ("order", ints([1, 0, 0])),
            ("include.mean", BundValue::boolean(false)),
            ("method", s("ml")),
        ]),
    );
    // A knife edge: ar1 sits at tanh(atanh(1 − 3·10⁻¹⁵)), where the
    // Hessian's difference quotient is 0 or not by the host's libm
    // `tanh` and `ln`. macOS answers a 0 diagonal, glibc a 0 Hessian; both
    // are E106, criterion 10. The diagonal's own refusal is pinned by
    // `the_variance_step_refuses_what_is_not_positive`.
    assert!(
        e.contains("E106 the Hessian of -loglik at par is not positive definite: pivot 1 is 0")
            || e.contains("E106 the matrix is singular"),
        "{e}"
    );
}

#[test]
fn the_variance_step_refuses_what_is_not_positive() {
    let e = variance(&[vec![1.0, 2.0], vec![2.0, 1.0]], 1, None)
        .err()
        .map(|e| e.0)
        .unwrap_or_default();
    assert!(e.contains("E106") && e.contains("pivot 1"), "{e}");
    let e = variance(&[vec![1.0, 1.0], vec![1.0, 1.0]], 3, None)
        .err()
        .map(|e| e.0)
        .unwrap_or_default();
    assert!(e.contains("E106 the matrix is singular"), "{e}");
    // A Hessian at the edge of `solve`'s condition test.
    let e = variance(&[vec![1.0, 0.0], vec![0.0, 1e-17]], 1, None)
        .err()
        .map(|e| e.0)
        .unwrap_or_default();
    assert!(e.contains("E106 the matrix is singular"), "{e}");
    let ok = variance(&[vec![2.0, 0.0], vec![0.0, 4.0]], 2, None).unwrap_or_default();
    assert_eq!(ok, [vec![0.25, 0.0], vec![0.0, 0.125]]);
}

#[test]
fn the_ml_stage_at_its_cap_is_e110() {
    let e = refused(lh(), opts(&[("order", ints([1, 0, 0])), ("maxit", int(1))]));
    assert!(
        e.contains("E110 BFGS did not converge within 1 iterations"),
        "{e}"
    );
    let e = refused(
        lh(),
        opts(&[
            ("order", ints([1, 0, 0])),
            ("maxit", int(1)),
            ("method", s("css")),
        ]),
    );
    assert!(e.contains("E110"), "{e}");
}

#[test]
fn a_non_finite_difference_quotient_is_e114() {
    let mut f = |x: &[f64]| Ok(if x[0] > 0.0 { f64::MAX } else { -f64::MAX });
    let e = stage(&mut f, &[0.0], &[1.0], &Opts::default(), "ML")
        .err()
        .map(|e| e.0)
        .unwrap_or_default();
    assert!(e.contains("E114"), "{e}");
}

#[test]
fn a_non_finite_start_is_e101() {
    let mut f = |_: &[f64]| Ok(f64::NAN);
    let e = stage(&mut f, &[0.0], &[1.0], &Opts::default(), "CSS")
        .err()
        .map(|e| e.0)
        .unwrap_or_default();
    assert!(
        e.contains(
            "E101 x is outside ts.arima's domain: a series whose CSS objective at its start is NaN"
        ),
        "{e}"
    );
}

#[test]
fn the_calls_are_counted() {
    let pr = Problem {
        x: lh(),
        arma: Arma {
            p: 1,
            q: 0,
            sp: 0,
            sq: 0,
            ns: 1,
            d: 0,
            sd: 0,
        },
        ncxreg: 0,
        ncond: 1,
        calls: Cell::new(CALL_CAP),
    };
    let e = pr.arma_css(&[0.1]).err().map(|e| e.0).unwrap_or_default();
    assert!(
        e.contains("E111 the count of objective calls exceeds its cap of 10000000"),
        "{e}"
    );
}

#[test]
fn each_cap_at_its_first_refused_size() {
    let e = refused(vec![0.0; 1_000_001], opts(&[]));
    assert!(
        e.contains("E111 n = 1000001 exceeds its cap of 1000000"),
        "{e}"
    );
    let e = refused(
        lh(),
        opts(&[("seasonal", ints([1, 0, 0])), ("period", int(51))]),
    );
    assert!(
        e.contains("E111 r = max(p + s·P, q + s·Q + 1) = 51 exceeds its cap of 50"),
        "{e}"
    );
    let e = refused(vec![0.0; 976_563], opts(&[("order", ints([31, 1, 0]))]));
    assert!(
        e.contains("E111 (r + d)²·n = 1000000512 exceeds its cap of 1000000000"),
        "{e}"
    );
}

#[test]
fn each_option_is_checked() {
    for (k, v) in [
        ("order", ints([1, 0, -1])),
        ("order", BundValue::list(vec![int(1), int(0)])),
        ("order", BundValue::float(1.0)),
        (
            "seasonal",
            BundValue::list(vec![int(0), BundValue::float(1.0), int(0)]),
        ),
        ("period", int(0)),
        ("include.mean", int(1)),
        ("method", s("CSS")),
        ("transform.pars", s("yes")),
        ("kappa", BundValue::float(0.0)),
        ("maxit", int(0)),
        ("reltol", BundValue::float(-1.0)),
    ] {
        let e = refused(lh(), opts(&[(k, v)]));
        assert!(
            e.contains(&format!("E101 {k} is outside ts.arima's domain")),
            "{k}: {e}"
        );
    }
    // A key is checked where it is not read: include.mean under
    // differencing, and period with no seasonal part.
    let e = refused(
        lh(),
        opts(&[("order", ints([0, 1, 0])), ("include.mean", int(1))]),
    );
    assert!(e.contains("E101 include.mean"), "{e}");
    assert!(call(lh(), opts(&[("period", int(4))])).is_ok());
    let e = refused(lh(), opts(&[("seasonal", ints([0, 0, 1]))]));
    assert!(
        e.contains("E101 period is outside ts.arima's domain: absent"),
        "{e}"
    );
    let e = refused(lh(), opts(&[("xreg", int(1))]));
    assert!(
        e.contains("E101 opts is outside ts.arima's domain: an unknown key \"xreg\""),
        "{e}"
    );
}

#[test]
fn the_series_is_read_as_the_family_reads_one() {
    let e = refused(Vec::new(), opts(&[]));
    assert!(
        e.contains("E101 x is outside ts.arima's domain: an empty series"),
        "{e}"
    );
    let mut i = run_on(
        &[
            BundValue::list(vec![BundValue::float(1.0), BundValue::none()]),
            opts(&[]),
        ],
        None,
        "ts.arima",
    );
    let e = match i.as_mut() {
        Ok(_) => String::new(),
        Err(e) => e.clone(),
    };
    assert!(e.contains("E103"), "{e}");
}

// The pieces against R's own arithmetic.

#[test]
fn partrans_and_its_inverse_round_trip() {
    let raw = [0.3, -0.7, 1.2];
    let back = invpartrans(&partrans(&raw));
    near("round trip", &back, &raw);
}

#[test]
fn ma_invert_reflects_roots_inside_the_unit_circle() {
    // One coefficient, the exact branch.
    assert_eq!(ma_invert(&[2.0, 0.0]).ok(), Some(vec![0.5, 0.0]));
    // Inside already: unchanged.
    assert_eq!(ma_invert(&[0.5]).ok(), Some(vec![0.5]));
    // (1 + 2z)(1 + 0.5z) = 1 + 2.5z + z²: the root −0.5 reflects to −2,
    // giving (1 + 0.5z)² = 1 + z + 0.25z².
    let got = ma_invert(&[2.5, 1.0]).unwrap_or_default();
    near("reflected", &got, &[1.0, 0.25]);
    assert_eq!(ma_invert(&[0.0, 0.0]).ok(), Some(vec![0.0, 0.0]));
}

#[test]
fn ar_check_reads_the_moduli() {
    assert_eq!(ar_check(&[0.5]).ok(), Some(true));
    assert_eq!(ar_check(&[1.5]).ok(), Some(false));
    assert_eq!(ar_check(&[0.0, 0.0]).ok(), Some(true));
    assert_eq!(ar_check(&[0.5, 0.0]).ok(), Some(true));
}

#[test]
fn the_mean_is_rs() {
    assert_eq!(real_mean(&[1.0, 2.0, 4.0]), 7.0 / 3.0);
    // The sum overflows: Σxᵢ/n.
    assert_eq!(real_mean(&[f64::MAX, f64::MAX]), f64::MAX);
}
