//! RFC-0021 criteria 7, 8, 10 and 1, for §S7 and §S8.
//!
//! `surv_r.txt` and `logrank_r.txt` are R 4.6.2's answers with survival
//! 3.8-12 and their inputs, written once by `surv.R` and `logrank.R`. No
//! test runs R.

use std::collections::BTreeMap;

use bund2_api::Vm as _;
use bund2_value::BundValue;

use super::km::{ConfType, confint};
use super::*;
use crate::biomath::operand::list;
use crate::biomath::testkit::{fixture, run, run_on};

const R: &str = include_str!("../fixtures/surv_r.txt");
const LR: &str = include_str!("../fixtures/logrank_r.txt");

/// A fixture line with R's NA, NaN and ±Inf as None.
fn cells_of(key: &str) -> Vec<Option<f64>> {
    let line = R
        .lines()
        .find(|l| l.starts_with(&format!("{key} ")))
        .unwrap_or_else(|| panic!("{key} is not in the fixture"));
    let i = line.find('[').unwrap_or_else(|| panic!("{line}"));
    line[i + 1..]
        .trim_end_matches(']')
        .split_whitespace()
        .map(|v| match v {
            "NA" | "NaN" | "Inf" | "-Inf" => None,
            _ => Some(v.parse().unwrap_or_else(|_| panic!("{line}"))),
        })
        .collect()
}

/// A curve's LIST, NONE as None.
fn got_cells(v: &BundValue) -> Vec<Option<f64>> {
    v.as_list()
        .unwrap_or_else(|| panic!("{v:?}"))
        .iter()
        .map(|x| match x.unboxed() {
            BundValue::Float(f, _) => Some(*f),
            BundValue::Int(i, _) => Some(*i as f64),
            BundValue::None(_) => None,
            other => panic!("{other:?}"),
        })
        .collect()
}

/// The default tolerance, 10⁻⁹ relative, NONE by position exactly.
fn agree(what: &str, got: &[Option<f64>], want: &[Option<f64>]) {
    assert_eq!(got.len(), want.len(), "{what}: {got:?} against {want:?}");
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        match (g, w) {
            (Some(g), Some(w)) => {
                assert!(
                    (g - w).abs() <= 1e-9 * w.abs() + 1e-12,
                    "{what}[{i}]: {g} against {w}"
                )
            }
            (None, None) => {}
            _ => panic!("{what}[{i}]: {g:?} against {w:?}"),
        }
    }
}

fn opts(pairs: &[(&str, BundValue)]) -> BundValue {
    BundValue::map(
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect::<BTreeMap<_, _>>(),
    )
}

fn ints(xs: &[f64]) -> BundValue {
    BundValue::list(xs.iter().map(|x| BundValue::int(*x as i64)).collect())
}

/// `surv.km` on `time`, `status` and `o`: the answer, or the refusal.
fn km(
    time: BundValue,
    status: BundValue,
    o: BundValue,
) -> Result<BTreeMap<String, BundValue>, String> {
    let mut i = run_on(&[time, status, o], None, "surv.km")?;
    let v = i.pull().ok_or("an empty stack")?;
    Ok(v.as_map().ok_or(format!("{v:?}"))?.clone())
}

fn refused(time: BundValue, status: BundValue, o: BundValue) -> String {
    match km(time, status, o) {
        Ok(m) => panic!("answered {m:?}"),
        Err(e) => e,
    }
}

fn curves(m: &BTreeMap<String, BundValue>) -> Vec<BTreeMap<String, BundValue>> {
    m["curves"]
        .as_list()
        .unwrap_or(&[])
        .iter()
        .map(|c| c.as_map().cloned().unwrap_or_else(|| panic!("{c:?}")))
        .collect()
}

/// Our curves, stacked as R stacks its strata, against R's `case`.
fn against_r(case: &str, m: &BTreeMap<String, BundValue>, has_bounds: bool) {
    let cs = curves(m);
    let stack =
        |k: &str| -> Vec<Option<f64>> { cs.iter().flat_map(|c| got_cells(&c[k])).collect() };
    let pairs = [
        ("time", "time"),
        ("n.risk", "n.risk"),
        ("n.event", "n.event"),
        ("n.censor", "n.censor"),
        ("surv", "surv"),
        ("se.log", "std.err"),
        ("se", "se"),
        ("cumhaz", "cumhaz"),
        ("se.cumhaz", "std.chaz"),
    ];
    for (ours, rs) in pairs {
        agree(
            &format!("{case} {ours}"),
            &stack(ours),
            &cells_of(&format!("{case}.{rs}")),
        );
    }
    let ns: Vec<Option<f64>> = cs
        .iter()
        .flat_map(|c| got_cells(&BundValue::list(vec![c["n"].clone()])))
        .collect();
    agree(&format!("{case} n"), &ns, &cells_of(&format!("{case}.n")));
    if has_bounds {
        agree(
            &format!("{case} lower"),
            &stack("lower"),
            &cells_of(&format!("{case}.lower")),
        );
        agree(
            &format!("{case} upper"),
            &stack("upper"),
            &cells_of(&format!("{case}.upper")),
        );
    } else {
        for c in &cs {
            assert!(
                !c.contains_key("lower") && !c.contains_key("upper"),
                "{case}"
            );
        }
    }
    if cs.len() > 1 {
        let rows: Vec<f64> = cs
            .iter()
            .map(|c| got_cells(&c["time"]).len() as f64)
            .collect();
        assert_eq!(rows, fixture(R, &format!("{case}.strata")), "{case} strata");
    }
}

const TYPES: [&str; 6] = ["log", "log-log", "plain", "logit", "arcsin", "none"];

fn aml() -> (BundValue, BundValue, BundValue) {
    (
        list(fixture(R, "aml.time")),
        ints(&fixture(R, "aml.status")),
        ints(&fixture(R, "aml.x")),
    )
}

/// R's level labels for `aml$x`, 0 and 1 as the fixture codes them.
fn conf_int(ci: &str) -> f64 {
    ci.parse().unwrap_or_else(|_| panic!("{ci}"))
}

// Criterion 7.

#[test]
fn aml_under_each_type_and_level_is_rs() {
    let (time, status, x) = aml();
    for t in TYPES {
        for ci in ["0.95", "0.9"] {
            let mut o = vec![
                ("conf.type", BundValue::str(t)),
                ("conf.int", BundValue::float(conf_int(ci))),
            ];
            let all = km(time.clone(), status.clone(), opts(&o)).unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(all["levels"].as_list().map(|l| l.len()), Some(0));
            against_r(&format!("aml.all.{t}.{ci}"), &all, t != "none");
            o.push(("groups", x.clone()));
            let by = km(time.clone(), status.clone(), opts(&o)).unwrap_or_else(|e| panic!("{e}"));
            against_r(&format!("aml.x.{t}.{ci}"), &by, t != "none");
        }
    }
}

#[test]
fn the_nonmaintained_groups_last_row_is_none() {
    let (time, status, x) = aml();
    for t in TYPES.iter().filter(|t| **t != "none") {
        let o = opts(&[("conf.type", BundValue::str(*t)), ("groups", x.clone())]);
        let m = km(time.clone(), status.clone(), o).unwrap_or_else(|e| panic!("{e}"));
        let cs = curves(&m);
        let last = &cs[1];
        for k in ["se.log", "se", "lower", "upper"] {
            assert_eq!(got_cells(&last[k]).last(), Some(&None), "{t} {k}");
        }
        assert_eq!(got_cells(&last["surv"]).last(), Some(&Some(0.0)), "{t}");
    }
}

#[test]
fn a_first_row_with_se_0_is_rs_and_none_under_arcsin() {
    for t in TYPES {
        let m = km(
            list(vec![1.0, 2.0, 3.0]),
            ints(&[0.0, 1.0, 1.0]),
            opts(&[("conf.type", BundValue::str(t))]),
        )
        .unwrap_or_else(|e| panic!("{e}"));
        against_r(&format!("first.{t}"), &m, t != "none");
        let c = &curves(&m)[0];
        match t {
            "log-log" | "plain" | "log" | "logit" => {
                assert_eq!(got_cells(&c["lower"])[0], Some(1.0), "{t}");
                assert_eq!(got_cells(&c["upper"])[0], Some(1.0), "{t}");
            }
            "arcsin" => {
                assert_eq!(got_cells(&c["lower"])[0], None);
                assert_eq!(got_cells(&c["upper"])[0], None);
            }
            _ => {}
        }
    }
}

#[test]
fn a_boolean_status_answers_what_0_and_1_answer() {
    let (time, status, x) = aml();
    let flags = BundValue::list(
        fixture(R, "aml.status")
            .iter()
            .map(|s| BundValue::boolean(*s == 1.0))
            .collect(),
    );
    let o = opts(&[("groups", x)]);
    let a = km(time.clone(), status, o.clone()).unwrap_or_else(|e| panic!("{e}"));
    let b = km(time, flags, o).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(format!("{a:?}"), format!("{b:?}"));
}

#[test]
fn negative_times_are_rs() {
    let m = km(
        list(vec![-1.0, 2.0, 3.0]),
        ints(&[1.0, 1.0, 0.0]),
        opts(&[]),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    against_r("negative", &m, true);
}

#[test]
fn near_ties_are_one_time_under_timefix_and_two_without() {
    let near = list(fixture(R, "near.input"));
    let status = ints(&[1.0, 1.0, 1.0, 0.0]);
    let fix = km(near.clone(), status.clone(), opts(&[])).unwrap_or_else(|e| panic!("{e}"));
    against_r("near.fix", &fix, true);
    assert_eq!(got_cells(&curves(&fix)[0]["time"]).len(), 3);
    let nofix = km(
        near,
        status,
        opts(&[("timefix", BundValue::boolean(false))]),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    against_r("near.nofix", &nofix, true);
    assert_eq!(got_cells(&curves(&nofix)[0]["time"]).len(), 4);
}

#[test]
fn aeq_surv_maps_a_run_to_its_first() {
    assert_eq!(
        aeq_surv(&[1.0, 1.0 + 1e-10, 2.0, 3.0]),
        [1.0, 1.0, 2.0, 3.0]
    );
    assert_eq!(aeq_surv(&[3.0, 1.0 + 1e-10, 1.0]), [3.0, 1.0, 1.0]);
    // A relative tie: 1e10 and 1e10 + 1, relative difference 1e-10.
    assert_eq!(aeq_surv(&[1e10 + 1.0, 1e10]), [1e10, 1e10]);
    // Nothing tied: the times as given.
    assert_eq!(aeq_surv(&[2.0, 1.0]), [2.0, 1.0]);
    assert_eq!(aeq_surv(&[5.0]), [5.0]);
}

#[test]
fn a_near_tie_across_groups_is_merged() {
    // §S12 item 10: the mapping runs before groups are read.
    let m = km(
        list(vec![1.0, 1.0 + 1e-10, 2.0]),
        ints(&[1.0, 1.0, 1.0]),
        opts(&[("groups", ints(&[0.0, 1.0, 1.0]))]),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(got_cells(&curves(&m)[1]["time"]), [Some(1.0), Some(2.0)]);
}

#[test]
fn string_labels_order_by_bytes() {
    let (time, status, x) = aml();
    let names = BundValue::list(
        fixture(R, "aml.x")
            .iter()
            .map(|g| {
                BundValue::str(if *g == 0.0 {
                    "Maintained"
                } else {
                    "Nonmaintained"
                })
            })
            .collect(),
    );
    let m = km(time, status, opts(&[("groups", names)])).unwrap_or_else(|e| panic!("{e}"));
    let levels: Vec<String> = m["levels"]
        .as_list()
        .unwrap_or(&[])
        .iter()
        .map(|v| v.as_str().map(|s| s.to_string()).unwrap_or_default())
        .collect();
    assert_eq!(levels, ["Maintained", "Nonmaintained"]);
    let _ = x;
    against_r("aml.x.log.0.95", &m, true);
}

#[test]
fn confint_at_s_0_is_nan_under_every_type() {
    for t in [
        ConfType::Log,
        ConfType::LogLog,
        ConfType::Plain,
        ConfType::Logit,
        ConfType::Arcsin,
    ] {
        let (lo, hi) = confint(0.0, f64::INFINITY, 1.96, t);
        assert!(lo.is_nan() && hi.is_nan(), "{t:?}: {lo} {hi}");
    }
}

// Criterion 10: the refusals.

#[test]
fn each_refusal_is_its_template() {
    let t = || list(vec![1.0, 2.0, 3.0]);
    let s = || ints(&[1.0, 0.0, 1.0]);
    let cases: Vec<(BundValue, BundValue, BundValue, &str)> = vec![
        (
            list(vec![]),
            ints(&[]),
            opts(&[]),
            "E101 time is outside surv.km's domain: no subjects",
        ),
        (
            list(vec![1.0, f64::NAN]),
            ints(&[1.0, 1.0]),
            opts(&[]),
            "E101 time",
        ),
        (
            BundValue::list(vec![BundValue::float(1.0), BundValue::none()]),
            ints(&[1.0, 1.0]),
            opts(&[]),
            "E103",
        ),
        (
            t(),
            ints(&[1.0, 2.0, 0.0]),
            opts(&[]),
            "E101 status is outside surv.km's domain: 2",
        ),
        (t(), list(vec![1.0, 0.0, 1.0]), opts(&[]), "E101 status"),
        (t(), BundValue::int(1), opts(&[]), "E101 status"),
        (
            t(),
            ints(&[1.0, 0.0]),
            opts(&[]),
            "E102 the statuses and the times do not agree: 2 and 3",
        ),
        (
            t(),
            s(),
            opts(&[("groups", ints(&[0.0, 1.0]))]),
            "E102 the labels of groups and the times do not agree: 2 and 3",
        ),
        (
            t(),
            s(),
            opts(&[("groups", list(vec![0.0, 1.0, 1.0]))]),
            "E101 groups",
        ),
        (
            t(),
            s(),
            opts(&[("conf.int", BundValue::float(1.0))]),
            "E101 conf.int",
        ),
        (
            t(),
            s(),
            opts(&[("conf.int", BundValue::float(0.0))]),
            "E101 conf.int",
        ),
        (
            t(),
            s(),
            opts(&[("conf.int", BundValue::str("x"))]),
            "E101 conf.int",
        ),
        (
            t(),
            s(),
            opts(&[("conf.type", BundValue::str("Log"))]),
            "E101 conf.type",
        ),
        (
            t(),
            s(),
            opts(&[("conf.type", BundValue::int(1))]),
            "E101 conf.type",
        ),
        (
            t(),
            s(),
            opts(&[("timefix", BundValue::int(1))]),
            "E101 timefix",
        ),
        (
            t(),
            s(),
            opts(&[("timefix", BundValue::none())]),
            "E101 timefix",
        ),
        (
            t(),
            s(),
            opts(&[("conf.lower", BundValue::str("usual"))]),
            "E101 opts is outside surv.km's domain: an unknown key \"conf.lower\"",
        ),
        (t(), s(), list(vec![]), "E101 opts"),
    ];
    for (time, status, o, text) in cases {
        let e = refused(time, status, o);
        assert!(e.contains(text), "{text}: {e}");
    }
}

#[test]
fn the_cap_at_its_first_refused_size() {
    let n = 10_000_001;
    let e = refused(list(vec![1.0; n]), ints(&vec![0.0; n]), opts(&[]));
    assert!(
        e.contains("E111 n = 10000001 exceeds its cap of 10000000"),
        "{e}"
    );
}

// Criterion 1: registration and forms.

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
        .filter(|n| n.starts_with("surv.") || n.starts_with("stat.test.logrank"))
        .count();
    assert_eq!(ours, 2 * WORDS.len());
}

#[test]
fn the_dot_form_answers_on_the_workbench() {
    let src = "[ 1 2 2 3 ] [ 1 0 1 1 ] dict";
    let plain = run(&format!("{src} surv.km")).unwrap().pull().unwrap();
    let mut i = run(&format!("7 {src} . surv.km.")).unwrap();
    let shown: Vec<String> = i.snapshot().iter().map(BundValue::display).collect();
    assert_eq!(shown, ["7"]);
    let got = i.pull_workbench().unwrap();
    assert_eq!(format!("{got:?}"), format!("{plain:?}"));
}

#[test]
fn no_operand_aborts() {
    let operands = [
        "[ 0 ]",
        "[ 1 2 ]",
        "\"x\"",
        "1",
        "dict",
        "[ 1.5 float.NaN ]",
    ];
    for a in operands {
        for b in operands {
            for c in ["dict", "[ 1 ]", "dict \"conf.type\" \"none\" set"] {
                for src in [
                    format!("{a} {b} {c} surv.km"),
                    format!("{a} {b} {c} . surv.km."),
                ] {
                    if let Err(e) = run(&src) {
                        assert!(
                            e.contains(": E1") || e.contains("too shallow"),
                            "{src}: {e}"
                        );
                    }
                }
            }
        }
    }
}

// Criterion 8: `stat.test.logrank`.

/// `stat.test.logrank` on its four operands: the answer, or the refusal.
fn logrank(
    time: BundValue,
    status: BundValue,
    groups: BundValue,
    o: BundValue,
) -> Result<BTreeMap<String, BundValue>, String> {
    let mut i = run_on(&[time, status, groups, o], None, "stat.test.logrank")?;
    let v = i.pull().ok_or("an empty stack")?;
    Ok(v.as_map().ok_or(format!("{v:?}"))?.clone())
}

fn logrank_refused(time: BundValue, status: BundValue, groups: BundValue, o: BundValue) -> String {
    match logrank(time, status, groups, o) {
        Ok(m) => panic!("answered {m:?}"),
        Err(e) => e,
    }
}

fn some(xs: &[f64]) -> Vec<Option<f64>> {
    xs.iter().map(|x| Some(*x)).collect()
}

fn scalar(m: &BTreeMap<String, BundValue>, k: &str) -> f64 {
    match m[k].unboxed() {
        BundValue::Float(f, _) => *f,
        other => panic!("{k}: {other:?}"),
    }
}

/// `var`, by columns as R writes it.
fn by_columns(v: &BundValue) -> Vec<Option<f64>> {
    let rows = v.as_matrix().unwrap_or_else(|| panic!("{v:?}"));
    let g = rows.len();
    (0..g)
        .flat_map(|c| (0..g).map(move |r| (r, c)))
        .map(|(r, c)| match rows[r][c].unboxed() {
            BundValue::Float(f, _) => Some(*f),
            other => panic!("{other:?}"),
        })
        .collect()
}

/// Our answer against R's `case`; `df` and `p` as R's where R has a test.
fn logrank_against_r(case: &str, m: &BTreeMap<String, BundValue>) {
    let f = |k: &str| fixture(LR, &format!("{case}.{k}"));
    agree(
        &format!("{case} statistic"),
        &[Some(scalar(m, "statistic"))],
        &some(&f("chisq")),
    );
    agree(
        &format!("{case} observed"),
        &got_cells(&m["observed"]),
        &some(&f("obs")),
    );
    agree(
        &format!("{case} expected"),
        &got_cells(&m["expected"]),
        &some(&f("exp")),
    );
    agree(
        &format!("{case} var"),
        &by_columns(&m["var"]),
        &some(&f("var")),
    );
    agree(&format!("{case} n"), &got_cells(&m["n"]), &some(&f("n")));
    if f("df")[0] >= 1.0 {
        assert_eq!(scalar(m, "df"), f("df")[0], "{case} df");
        agree(
            &format!("{case} p"),
            &[Some(scalar(m, "p"))],
            &some(&f("p")),
        );
    }
}

fn labels(xs: &[&str]) -> BundValue {
    BundValue::list(xs.iter().map(|x| BundValue::str(*x)).collect())
}

/// `aml`'s x as R's labels.
fn aml_x() -> BundValue {
    let x: Vec<&str> = fixture(LR, "aml.x")
        .iter()
        .map(|v| {
            if *v == 0.0 {
                "Maintained"
            } else {
                "Nonmaintained"
            }
        })
        .collect();
    labels(&x)
}

#[test]
fn aml_at_each_rho_is_rs() {
    for (case, rho, method) in [
        ("aml.rho0", 0.0, "Log-rank test"),
        ("aml.rho1", 1.0, "Fleming-Harrington G^rho test"),
        ("aml.rho05", 0.5, "Fleming-Harrington G^rho test"),
    ] {
        let m = logrank(
            list(fixture(LR, "aml.time")),
            ints(&fixture(LR, "aml.status")),
            aml_x(),
            opts(&[("rho", BundValue::float(rho))]),
        )
        .unwrap_or_else(|e| panic!("{case}: {e}"));
        logrank_against_r(case, &m);
        assert_eq!(m["method"].as_str().as_deref(), Some(method), "{case}");
        assert_eq!(
            format!("{:?}", m["levels"]),
            format!("{:?}", labels(&["Maintained", "Nonmaintained"]))
        );
    }
    // The criterion's printed values (on R 4.6.2).
    let m = logrank(
        list(fixture(LR, "aml.time")),
        ints(&fixture(LR, "aml.status")),
        aml_x(),
        opts(&[]),
    )
    .unwrap();
    assert!((scalar(&m, "statistic") - 3.39639).abs() < 5e-6);
    assert!((scalar(&m, "p") - 0.06534).abs() < 5e-6);
}

#[test]
fn lung_by_sex_with_and_without_ecog_strata_and_by_ecog_are_rs() {
    let t = || list(fixture(LR, "lung.time"));
    let s = || ints(&fixture(LR, "lung.status"));
    let sex = || ints(&fixture(LR, "lung.sex"));
    let ecog = || ints(&fixture(LR, "lung.ecog"));
    let m = logrank(t(), s(), sex(), opts(&[])).unwrap();
    logrank_against_r("lung.sex", &m);
    let m = logrank(t(), s(), sex(), opts(&[("strata", ecog())])).unwrap();
    logrank_against_r("lung.strata", &m);
    let m = logrank(
        t(),
        s(),
        sex(),
        opts(&[("strata", ecog()), ("rho", BundValue::int(1))]),
    )
    .unwrap();
    logrank_against_r("lung.strata.rho1", &m);
    let m = logrank(t(), s(), ecog(), opts(&[])).unwrap();
    logrank_against_r("lung.ecog", &m);
    assert_eq!(scalar(&m, "df"), 3.0);
}

#[test]
fn ovarian_by_rx_is_rs() {
    let m = logrank(
        list(fixture(LR, "ovarian.time")),
        ints(&fixture(LR, "ovarian.status")),
        ints(&fixture(LR, "ovarian.rx")),
        opts(&[]),
    )
    .unwrap();
    logrank_against_r("ovarian", &m);
}

#[test]
fn fewer_than_two_groups_with_expected_deaths_answer_0_0_and_1() {
    let t = || list(vec![1.0, 2.0, 5.0, 6.0]);
    let g = || labels(&["b", "b", "a", "a"]);
    for (case, status) in [("one", [0.0, 0.0, 1.0, 1.0]), ("none", [0.0; 4])] {
        let m = logrank(t(), ints(&status), g(), opts(&[])).unwrap();
        logrank_against_r(case, &m);
        // R: df 0 and p 1 for "one"; df -1 and p NaN for "none" (D284 choice 1).
        assert_eq!(scalar(&m, "statistic"), 0.0, "{case}");
        assert_eq!(scalar(&m, "df"), 0.0, "{case}");
        assert_eq!(scalar(&m, "p"), 1.0, "{case}");
    }
    assert_eq!(fixture(LR, "one.df"), [0.0]);
    assert_eq!(fixture(LR, "one.p"), [1.0]);
    assert_eq!(fixture(LR, "none.df"), [-1.0]);
}

#[test]
fn near_ties_are_one_time_under_timefix_and_ordered_without() {
    let t = || list(vec![1.0, 1.0 + 1e-10, 2.0, 3.0]);
    let s = || ints(&[1.0, 1.0, 1.0, 0.0]);
    let g = || labels(&["a", "a", "b", "b"]);
    let m = logrank(t(), s(), g(), opts(&[])).unwrap();
    logrank_against_r("near.fix", &m);
    // timefix false: R's survdiff on 1, 1.5, 2, 3, the same order.
    let m = logrank(
        t(),
        s(),
        g(),
        opts(&[("timefix", BundValue::boolean(false))]),
    )
    .unwrap();
    logrank_against_r("near.nofix", &m);
    assert!((scalar(&m, "statistic") - 2.882352941).abs() < 1e-9);
}

#[test]
fn a_singular_variance_is_e106_where_rs_solve_stops() {
    assert!(LR.contains("# singular: Lapack routine dgesv: system is exactly singular"));
    let e = logrank_refused(
        list(vec![1.0, 2.0]),
        ints(&[1.0, 1.0]),
        labels(&["a", "b"]),
        opts(&[("strata", labels(&["x", "y"]))]),
    );
    assert!(
        e.contains("STAT.TEST.LOGRANK: E106 the matrix is singular"),
        "{e}"
    );
}

#[test]
fn a_status_of_booleans_answers_what_0_and_1_answer() {
    let t = || list(fixture(LR, "aml.time"));
    let st = fixture(LR, "aml.status");
    let b = BundValue::list(st.iter().map(|s| BundValue::boolean(*s == 1.0)).collect());
    let by_ints = logrank(t(), ints(&st), aml_x(), opts(&[])).unwrap();
    let by_bools = logrank(t(), b, aml_x(), opts(&[])).unwrap();
    assert_eq!(format!("{by_ints:?}"), format!("{by_bools:?}"));
}

#[test]
fn each_logrank_refusal_is_its_template() {
    let t = || list(vec![1.0, 2.0, 3.0]);
    let s = || ints(&[1.0, 0.0, 1.0]);
    let g = || ints(&[1.0, 2.0, 1.0]);
    let cases: Vec<(BundValue, BundValue, BundValue, BundValue, &str)> = vec![
        (
            list(vec![]),
            ints(&[]),
            ints(&[]),
            opts(&[]),
            "E101 time is outside stat.test.logrank's domain: no subjects",
        ),
        (
            list(vec![1.0, f64::INFINITY, 2.0]),
            s(),
            g(),
            opts(&[]),
            "E101 time",
        ),
        (
            t(),
            ints(&[1.0, 2.0, 0.0]),
            g(),
            opts(&[]),
            "E101 status is outside stat.test.logrank's domain: 2",
        ),
        (
            t(),
            ints(&[1.0, 0.0]),
            g(),
            opts(&[]),
            "E102 the statuses and the times",
        ),
        (
            t(),
            s(),
            ints(&[1.0, 1.0, 1.0]),
            opts(&[]),
            "E101 groups is outside stat.test.logrank's domain: one group",
        ),
        (
            t(),
            s(),
            ints(&[1.0, 2.0]),
            opts(&[]),
            "E102 the labels of groups and the times",
        ),
        (
            t(),
            s(),
            list(vec![1.0, 2.0, 1.0]),
            opts(&[]),
            "E101 groups",
        ),
        (
            t(),
            s(),
            g(),
            opts(&[("strata", ints(&[1.0, 2.0]))]),
            "E102 the labels of strata and the times",
        ),
        (
            t(),
            s(),
            g(),
            opts(&[("strata", list(vec![1.0, 2.0, 1.0]))]),
            "E101 strata",
        ),
        (
            t(),
            s(),
            g(),
            opts(&[("rho", BundValue::float(f64::NAN))]),
            "E101 rho",
        ),
        (
            t(),
            s(),
            g(),
            opts(&[("rho", BundValue::str("1"))]),
            "E101 rho",
        ),
        (
            t(),
            s(),
            g(),
            opts(&[("timefix", BundValue::int(1))]),
            "E101 timefix",
        ),
        (
            t(),
            s(),
            g(),
            opts(&[("groups", g())]),
            "E101 opts is outside stat.test.logrank's domain: an unknown key \"groups\"",
        ),
        (t(), s(), g(), list(vec![]), "E101 opts"),
    ];
    for (time, status, groups, o, text) in cases {
        let e = logrank_refused(time, status, groups, o);
        assert!(e.contains(text), "{text}: {e}");
    }
}

#[test]
fn each_logrank_cap_at_its_first_refused_size() {
    // n.
    let n = 10_000_001;
    let g: Vec<f64> = (0..n).map(|i| (i % 2) as f64).collect();
    let e = logrank_refused(list(vec![1.0; n]), ints(&vec![0.0; n]), ints(&g), opts(&[]));
    assert!(
        e.contains("E111 n = 10000001 exceeds its cap of 10000000"),
        "{e}"
    );
    // deaths·g²: 1001 deaths among 1000 groups.
    let n = 1001;
    let g: Vec<f64> = (0..n).map(|i| (i % 1000) as f64).collect();
    let t: Vec<f64> = (0..n).map(|i| i as f64).collect();
    let e = logrank_refused(list(t), ints(&vec![1.0; n]), ints(&g), opts(&[]));
    assert!(
        e.contains("E111 deaths·g² = 1001·1000² exceeds its cap of 1000000000"),
        "{e}"
    );
    // g·strata: 11 groups by 909091 strata, 10000001 cells.
    let n = 909_091;
    let g: Vec<f64> = (0..n).map(|i| (i % 11) as f64).collect();
    let st: Vec<f64> = (0..n).map(|i| i as f64).collect();
    let e = logrank_refused(
        list(vec![1.0; n]),
        ints(&vec![0.0; n]),
        ints(&g),
        opts(&[("strata", ints(&st))]),
    );
    assert!(
        e.contains("E111 g·strata = 11·909091 exceeds its cap of 10000000"),
        "{e}"
    );
}

#[test]
fn the_logrank_dot_form_answers_on_the_workbench() {
    let src = "[ 1 2 2 3 ] [ 1 0 1 1 ] [ 0 0 1 1 ] dict";
    let plain = run(&format!("{src} stat.test.logrank"))
        .unwrap()
        .pull()
        .unwrap();
    let mut i = run(&format!("7 {src} . stat.test.logrank.")).unwrap();
    let shown: Vec<String> = i.snapshot().iter().map(BundValue::display).collect();
    assert_eq!(shown, ["7"]);
    let got = i.pull_workbench().unwrap();
    assert_eq!(format!("{got:?}"), format!("{plain:?}"));
}

#[test]
fn no_logrank_operand_aborts() {
    let operands = ["[ 0 ]", "[ 1 2 ]", "\"x\"", "dict", "[ 1.5 float.NaN ]"];
    for a in operands {
        for b in operands {
            for c in operands {
                for o in ["dict", "[ 1 ]", "dict \"rho\" 1 set"] {
                    for src in [
                        format!("{a} {b} {c} {o} stat.test.logrank"),
                        format!("{a} {b} {c} {o} . stat.test.logrank."),
                    ] {
                        if let Err(e) = run(&src) {
                            assert!(
                                e.contains(": E1") || e.contains("too shallow"),
                                "{src}: {e}"
                            );
                        }
                    }
                }
            }
        }
    }
}
