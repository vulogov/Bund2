//! RFC-0021 criteria 2, 3, 4 and 10, for §S2 to §S4.
//!
//! `ts_r.txt` is R 4.6.2's answers and inputs, written once by `ts.R`;
//! `ts.txt` is the definitional fixture, by mpmath from `ts.py`. No test
//! runs R or Python.

use std::collections::BTreeMap;

use bund2_api::Vm as _;
use bund2_value::{BundValue, Metric};

use super::{WORDS, work_cap};
use crate::biomath::testkit::{err, fixture, floats, run, run_on};

const R: &str = include_str!("../fixtures/ts_r.txt");
const DEF: &str = include_str!("../fixtures/ts.txt");

/// A float as a Bund literal.
fn lit(x: f64) -> String {
    let s = format!("{x:?}");
    match s.find('e') {
        Some(i) if !s[..i].contains('.') => format!("{}.0{}", &s[..i], &s[i..]),
        _ => s,
    }
}

/// A fixture input as a Bund LIST literal.
fn input(label: &str) -> String {
    let cells: Vec<String> = fixture(R, label).iter().map(|x| lit(*x)).collect();
    format!("[ {} ]", cells.join(" "))
}

fn answer(src: &str) -> BTreeMap<String, BundValue> {
    let mut i = run(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    let v = i.pull().unwrap_or_else(|| panic!("{src}: empty"));
    v.as_map().unwrap_or_else(|| panic!("{src}: {v:?}")).clone()
}

fn key(m: &BTreeMap<String, BundValue>, k: &str) -> Vec<f64> {
    floats(m.get(k).unwrap_or_else(|| panic!("no {k} in {m:?}")))
}

/// The criteria's tolerance, |a − b| ≤ 10⁻⁹|b| + 10⁻¹².
fn near(what: &str, got: &[f64], want: &[f64]) {
    assert_eq!(got.len(), want.len(), "{what}: {got:?} against {want:?}");
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        assert!(
            (g - w).abs() <= 1e-9 * w.abs() + 1e-12,
            "{what}[{i}]: {g} against {w}"
        );
    }
}

/// Against the definition and against R, each to the tolerance.
fn both(what: &str, got: &[f64], label: &str) {
    near(&format!("{what}, mpmath"), got, &fixture(DEF, label));
    near(&format!("{what}, R"), got, &fixture(R, label));
}

const SERIES: [&str; 3] = ["lh", "x10", "lakehuron"];

// Criterion 1: registration.

#[test]
fn every_word_is_registered_with_its_dot_form() {
    let mut i = bund2_interp::Interp::new();
    crate::register_all(&mut i.registry);
    for w in WORDS {
        assert!(i.registry.effect_of(w).is_some(), "{w}");
        assert!(i.registry.effect_of(&format!("{w}.")).is_some(), "{w}.");
    }
    let ours = i
        .registry
        .word_names()
        .into_iter()
        .filter(|n| n.starts_with("ts.") || n.starts_with("stat.test.box"))
        .count();
    assert_eq!(ours, 2 * WORDS.len());
}

// Criterion 2: `ts.acf` and `ts.pacf`.

#[test]
fn acf_matches_the_definition_and_r() {
    for s in SERIES {
        let x = input(s);
        for (tag, lag) in [("default", ""), ("lag5", " \"lag.max\" 5 set")] {
            for ty in ["correlation", "covariance"] {
                for (dm, flag) in [("demean", "true"), ("raw", "false")] {
                    let src =
                        format!("{x} dict{lag} \"type\" \"{ty}\" set \"demean\" {flag} set ts.acf");
                    let m = answer(&src);
                    let label = format!("acf.{s}.{tag}.{ty}.{dm}");
                    both(&label, &key(&m, "acf"), &label);
                    let n = fixture(R, s).len() as f64;
                    assert_eq!(key(&m, "n"), [n], "{label}");
                    assert_eq!(key(&m, "lag.max"), [key(&m, "acf").len() as f64 - 1.0]);
                    assert_eq!(m.contains_key("band"), ty == "correlation", "{label}");
                    assert_eq!(m.contains_key("band.ma"), ty == "correlation", "{label}");
                }
            }
            for ci in ["0.95", "0.99"] {
                let m = answer(&format!("{x} dict{lag} \"ci\" {ci} set ts.acf"));
                let label = format!("band.{s}.{tag}.{ci}");
                both(&label, &key(&m, "band"), &label);
                let label = format!("band.ma.{s}.{tag}.{ci}");
                both(&label, &key(&m, "band.ma"), &label);
            }
        }
    }
}

#[test]
fn lh_has_rs_correlations_and_seventeen_lags() {
    let m = answer(&format!("{} dict ts.acf", input("lh")));
    let r = key(&m, "acf");
    assert_eq!(r.len(), 17);
    for (got, want) in r[1..5]
        .iter()
        .zip([0.575524, 0.181818, -0.144755, -0.174825])
    {
        assert!((got - want).abs() < 5e-7, "{got} against {want}");
    }
    assert_eq!(key(&m, "lag.max"), [16.0]);
}

#[test]
fn pacf_matches_the_definition_and_r() {
    for s in SERIES {
        let x = input(s);
        for (tag, lag) in [("default", ""), ("lag3", " \"lag.max\" 3 set")] {
            let m = answer(&format!("{x} dict{lag} ts.pacf"));
            let label = format!("pacf.{s}.{tag}");
            both(&label, &key(&m, "pacf"), &label);
            assert_eq!(key(&m, "lag.max"), [key(&m, "pacf").len() as f64]);
            let band = format!("band.{s}.default.0.95");
            both(&band, &key(&m, "band"), &band);
        }
    }
}

#[test]
fn a_constant_series_is_refused_and_one_value_answers_one() {
    assert_eq!(
        err("[ 3 3 3 ] dict ts.acf"),
        "TS.ACF: E101 x is outside ts.acf's domain: a series whose lag-0 covariance is 0"
    );
    assert_eq!(
        err("[ 3 3 3 ] dict ts.pacf"),
        "TS.PACF: E101 x is outside ts.pacf's domain: a series whose lag-0 covariance is 0"
    );
    let m = answer("[ 7 ] dict ts.acf");
    assert_eq!(key(&m, "acf"), [1.0]);
    assert_eq!(key(&m, "lag.max"), [0.0]);
    assert_eq!(key(&m, "band.ma"), Vec::<f64>::new());
    // Covariances of a constant series are answered: R's are 0 too.
    let m = answer("[ 3 3 3 ] dict \"type\" \"covariance\" set ts.acf");
    assert_eq!(key(&m, "acf"), [0.0, 0.0, 0.0]);
}

#[test]
fn a_partial_correlation_of_one_is_refused() {
    // The denominator b is Π(1 − φₖₖ²) over the earlier lags, so it is 0
    // after a partial correlation of ±1. A series' correlations reach that
    // only at the clamp of `acf0`, so the recursion is tested on its own:
    // correlations all 1 give φ₁₁ = 1 and b = 0 at the next lag.
    assert_eq!(
        super::uni_pacf("ts.pacf", &[1.0, 1.0, 1.0, 1.0], 3).map_err(|e| e.0),
        Err(
            "TS.PACF: E101 x is outside ts.pacf's domain: a series whose partial \
             autocorrelation at lag 1 is ±1"
                .to_string()
        )
    );
}

// Criterion 3: `ts.diff`.

#[test]
fn diff_is_rs_exactly_on_whole_numbers() {
    let sq = input("squares");
    for (lag, d) in [(1, 1), (1, 2), (2, 1), (3, 2), (4, 2)] {
        let got = floats(
            &run(&format!(
                "{sq} dict \"lag\" {lag} set \"differences\" {d} set ts.diff"
            ))
            .unwrap()
            .pull()
            .unwrap(),
        );
        assert_eq!(
            got,
            fixture(R, &format!("diff.squares.{lag}.{d}")),
            "{lag} {d}"
        );
    }
    let x = input("x10");
    for (label, opts) in [
        ("diff.x10.1.1", "dict"),
        ("diff.x10.2.2", "dict \"lag\" 2 set \"differences\" 2 set"),
    ] {
        let got = floats(&run(&format!("{x} {opts} ts.diff")).unwrap().pull().unwrap());
        both(label, &got, label);
    }
}

#[test]
fn diff_under_no_options_is_vec_diff() {
    for x in ["[ 1 4 9 16 ]", "[ 2.5 -1.0 7.25 ]", "list", "[ 5 ]"] {
        let a = run(&format!("{x} dict ts.diff")).unwrap().pull().unwrap();
        let b = run(&format!("{x} vec.diff")).unwrap().pull().unwrap();
        assert_eq!(format!("{a:?}"), format!("{b:?}"), "{x}");
    }
    let m = BundValue::metrics(vec![Metric::new(1.0), Metric::new(4.0), Metric::new(9.5)]);
    let a = run_on(std::slice::from_ref(&m), None, "dict ts.diff")
        .unwrap()
        .pull()
        .unwrap();
    let b = run_on(&[m], None, "vec.diff").unwrap().pull().unwrap();
    assert_eq!(format!("{a:?}"), format!("{b:?}"));
    assert_eq!(floats(&a), [3.0, 5.5]);
}

#[test]
fn diff_with_many_differences_stops_once_empty() {
    let got = run("[ 1 2 3 ] dict \"differences\" 9223372036854775807 set ts.diff")
        .unwrap()
        .pull()
        .unwrap();
    assert_eq!(floats(&got), Vec::<f64>::new());
    assert_eq!(
        err("[ -1.0e308 1.0e308 ] dict ts.diff"),
        "TS.DIFF: E114 the answer overflows a FLOAT: the difference at 1"
    );
}

// Criterion 4: `stat.test.box`.

#[test]
fn box_matches_the_definition_and_r() {
    let lh = input("lh");
    for (ty, method) in [
        ("Box-Pierce", "Box-Pierce test"),
        ("Ljung-Box", "Box-Ljung test"),
    ] {
        let t = ty.to_lowercase();
        let mut cases: Vec<(String, String, String)> = [1, 5, 10]
            .iter()
            .map(|l| {
                (
                    lh.clone(),
                    format!("dict \"lag\" {l} set \"type\" \"{t}\" set"),
                    format!("box.lh.{ty}.{l}.0"),
                )
            })
            .collect();
        cases.push((
            lh.clone(),
            format!("dict \"lag\" 10 set \"fitdf\" 1 set \"type\" \"{t}\" set"),
            format!("box.lh.{ty}.10.1"),
        ));
        cases.push((
            "[ 1 3 2 5 4 ]".into(),
            format!("dict \"lag\" 4 set \"type\" \"{t}\" set"),
            format!("box.small.{ty}.4.0"),
        ));
        for (x, opts, label) in cases {
            let m = answer(&format!("{x} {opts} stat.test.box"));
            let got = [key(&m, "statistic")[0], key(&m, "df")[0], key(&m, "p")[0]];
            let def = fixture(DEF, &label);
            near(&format!("{label} statistic and df"), &got[..2], &def[..2]);
            // A p below 10⁻⁶ is compared absolutely (§Acceptance criteria).
            if def[2] < 1e-6 {
                assert!((got[2] - def[2]).abs() <= 1e-12, "{label} p");
            } else {
                near(&format!("{label} p"), &got[2..], &def[2..]);
            }
            let r = fixture(R, &label);
            near(&format!("{label} statistic and df, R"), &got[..2], &r[..2]);
            // R's 1 − pchisq loses about 10⁻¹⁶ absolutely (§S4).
            assert!((got[2] - r[2]).abs() <= 1e-12, "{label} p, R");
            assert_eq!(
                m.get("method").and_then(|v| v.as_str()).as_deref(),
                Some(method)
            );
        }
    }
}

#[test]
fn box_at_rs_quoted_values() {
    let lh = input("lh");
    let m = answer(&format!(
        "{lh} dict \"lag\" 10 set \"type\" \"ljung-box\" set stat.test.box"
    ));
    assert!((key(&m, "statistic")[0] - 25.35093).abs() < 5e-6);
    assert!((key(&m, "p")[0] - 0.004718557).abs() < 5e-10);
    let m = answer(&format!("{lh} dict \"lag\" 5 set stat.test.box"));
    assert!((key(&m, "statistic")[0] - 21.033572).abs() < 5e-7);
    assert!((key(&m, "p")[0] - 0.0007983137).abs() < 5e-11);
}

#[test]
fn box_refuses_its_lag_and_fitdf() {
    assert_eq!(
        err("[ 1 3 2 5 4 ] dict \"lag\" 5 set stat.test.box"),
        "STAT.TEST.BOX: E101 lag is outside stat.test.box's domain: 5, above n − 1 = 4"
    );
    assert_eq!(
        err("[ 1 3 2 5 4 ] dict \"lag\" 3 set \"fitdf\" 3 set stat.test.box"),
        "STAT.TEST.BOX: E101 fitdf is outside stat.test.box's domain: 3, which leaves \
         lag − fitdf = 0 df"
    );
    assert_eq!(
        err("[ 7 ] dict stat.test.box"),
        "STAT.TEST.BOX: E101 lag is outside stat.test.box's domain: 1, above n − 1 = 0"
    );
}

// Criterion 10: refusals.

#[test]
fn each_refusal_is_its_template() {
    for (src, want) in [
        (
            "list dict ts.acf",
            "TS.ACF: E101 x is outside ts.acf's domain: an empty series",
        ),
        (
            "list dict ts.pacf",
            "TS.PACF: E101 x is outside ts.pacf's domain: an empty series",
        ),
        (
            "[ 7 ] dict ts.pacf",
            "TS.PACF: E101 x is outside ts.pacf's domain: a series of 1 value",
        ),
        (
            "list dict stat.test.box",
            "STAT.TEST.BOX: E101 x is outside stat.test.box's domain: an empty series",
        ),
        (
            "list float.NaN push dict ts.acf",
            "TS.ACF: E101 x is outside ts.acf's domain: NaN at 1",
        ),
        (
            "[ 1 \"a\" ] dict ts.diff",
            "TS.DIFF: E103 x is not a LIST of numbers: \"a\"",
        ),
        (
            "list 1 push na push dict ts.acf",
            "TS.ACF: E103 x is not a LIST of numbers: none",
        ),
        (
            "3 dict ts.acf",
            "TS.ACF: E115 x must be a LIST or METRICS; a drained series is not allowed here",
        ),
        (
            "[ 1 2 3 ] dict \"lag.max\" -1 set ts.acf",
            "TS.ACF: E101 lag.max is outside ts.acf's domain: -1",
        ),
        (
            "[ 1 2 3 ] dict \"lag.max\" 0 set ts.pacf",
            "TS.PACF: E101 lag.max is outside ts.pacf's domain: 0",
        ),
        (
            "[ 1 2 3 ] dict \"lag.max\" 2.0 set ts.acf",
            "TS.ACF: E101 lag.max is outside ts.acf's domain: 2.0",
        ),
        (
            "[ 1 2 3 ] dict \"type\" \"partial\" set ts.acf",
            "TS.ACF: E101 type is outside ts.acf's domain: \"partial\"",
        ),
        (
            "[ 1 2 3 ] dict \"demean\" 1 set ts.acf",
            "TS.ACF: E101 demean is outside ts.acf's domain: 1",
        ),
        (
            "[ 1 2 3 ] dict \"ci\" 1 set ts.acf",
            "TS.ACF: E101 ci is outside ts.acf's domain: 1",
        ),
        // An unread key is checked: `ci` under covariances.
        (
            "[ 1 2 3 ] dict \"type\" \"covariance\" set \"ci\" 0 set ts.acf",
            "TS.ACF: E101 ci is outside ts.acf's domain: 0",
        ),
        (
            "[ 1 2 3 ] dict \"ci\" na set ts.pacf",
            "TS.PACF: E101 ci is outside ts.pacf's domain: none",
        ),
        (
            "[ 1 2 3 ] dict \"lag\" 0 set ts.diff",
            "TS.DIFF: E101 lag is outside ts.diff's domain: 0",
        ),
        (
            "[ 1 2 3 ] dict \"differences\" 0 set ts.diff",
            "TS.DIFF: E101 differences is outside ts.diff's domain: 0",
        ),
        (
            "[ 1 2 3 ] dict \"type\" \"Box-Pierce\" set stat.test.box",
            "STAT.TEST.BOX: E101 type is outside stat.test.box's domain: \"Box-Pierce\"",
        ),
        (
            "[ 1 2 3 ] dict \"fitdf\" -1 set stat.test.box",
            "STAT.TEST.BOX: E101 fitdf is outside stat.test.box's domain: -1",
        ),
        (
            "[ 1 2 3 ] dict \"lag.max\" 1 set ts.diff",
            "TS.DIFF: E101 opts is outside ts.diff's domain: an unknown key \"lag.max\"",
        ),
        (
            "[ 1 2 3 ] 1 ts.acf",
            "TS.ACF: E101 opts is outside ts.acf's domain: 1",
        ),
    ] {
        assert_eq!(err(src), want, "{src}");
    }
}

#[test]
fn the_work_cap_is_reached_before_the_work() {
    assert!(work_cap("ts.acf", 100_000, 9_999).is_ok());
    assert_eq!(
        work_cap("ts.acf", 100_000, 10_000).map_err(|e| e.0),
        Err("TS.ACF: E111 n·(lag.max + 1) = 1000100000 exceeds its cap of 1000000000".into())
    );
    // The first refused size through the word: n = 31623 at lag.max n − 1.
    let x = BundValue::list(
        (0..31_623)
            .map(|i| BundValue::float(f64::from(i % 7)))
            .collect(),
    );
    let e = run_on(&[x], None, "dict \"lag.max\" 40000 set ts.acf").map(|_| ());
    assert_eq!(
        e,
        Err("TS.ACF: E111 n·(lag.max + 1) = 1000014129 exceeds its cap of 1000000000".into())
    );
}

#[test]
fn no_operand_aborts() {
    let operands = [
        "float.NaN",
        "3",
        "\"x\"",
        "list",
        "dict",
        "[ 7 ]",
        "[ 3 3 3 ]",
        "[ 1 2 ]",
        "[ 1 3 2 5 4 ]",
        "[ 1.0e300 -1.0e300 1.0e300 ]",
        "[ 1.0e-320 0 2.0e-320 ]",
        "list 1 push na push",
        "list 1 push float.+Inf push",
        "[ 1 \"2\" 3 ]",
        "[ [ 1 2 ] [ 3 4 ] ] matrix",
    ];
    let opts = [
        "dict",
        "\"x\"",
        "float.NaN",
        "dict \"lag.max\" 1 set",
        "dict \"lag.max\" 9223372036854775807 set",
        "dict \"lag\" 2 set",
        "dict \"lag\" 9223372036854775807 set",
        "dict \"differences\" 3 set",
        "dict \"fitdf\" 1 set \"lag\" 2 set",
        "dict \"type\" \"ljung-box\" set",
        "dict \"type\" \"covariance\" set \"demean\" false set",
        "dict \"ci\" 0.5 set",
        "dict \"ci\" float.NaN set",
    ];
    for w in WORDS {
        for a in operands {
            for b in opts {
                for src in [format!("{a} {b} {w}"), format!("{a} {b} . {w}.")] {
                    if let Err(e) = run(&src) {
                        assert!(
                            e.contains(": E1") || e.contains("too shallow"),
                            "{src}: {e}"
                        );
                    }
                }
            }
            let src = format!("{a} {w}");
            if let Err(e) = run(&src) {
                assert!(
                    e.contains(": E1") || e.contains("too shallow"),
                    "{src}: {e}"
                );
            }
        }
    }
}

// The `.` forms, and a program's own word.

#[test]
fn each_dot_form_answers_on_the_workbench() {
    for w in WORDS {
        // `ts.arima.predict`'s operand is a fit, the series' own.
        let series = "[ 1.5 3 2 5 4 6.5 ]";
        let fit = format!("{series} dict ts.arima");
        let x = if w == "ts.arima.predict" {
            fit.as_str()
        } else {
            series
        };
        let plain = run(&format!("{x} dict {w}")).unwrap().pull().unwrap();
        let mut i = run(&format!("7 {x} dict . {w}.")).unwrap();
        let shown: Vec<String> = i.snapshot().iter().map(BundValue::display).collect();
        assert_eq!(shown, ["7"], "{w}.");
        let got = i.pull_workbench().unwrap();
        assert_eq!(format!("{got:?}"), format!("{plain:?}"), "{w}.");
    }
}

#[test]
fn a_program_defining_the_name_calls_its_own() {
    let mut i = run(":ts.acf { 42 } register 1 ts.acf").unwrap();
    assert_eq!(i.pull().and_then(|v| v.as_int()), Some(42));
}
