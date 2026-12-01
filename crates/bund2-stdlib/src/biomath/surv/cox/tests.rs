//! RFC-0021 criteria 9, 10 and 1, for §S9.
//!
//! `cox_r.txt` is R 4.6.2's answers with survival 3.8-12 and their inputs,
//! written once by `cox.R`. No test runs R.

use std::collections::BTreeMap;

use bund2_api::Vm as _;
use bund2_value::BundValue;

use super::*;
use crate::biomath::testkit::{fixture, run, run_on};

const R: &str = include_str!("../../fixtures/cox_r.txt");

fn s(x: &str) -> BundValue {
    BundValue::str(x)
}

fn strs(xs: &[&str]) -> BundValue {
    BundValue::list(xs.iter().map(|x| s(x)).collect())
}

fn floats_v(xs: &[f64]) -> BundValue {
    BundValue::list(xs.iter().map(|x| BundValue::float(*x)).collect())
}

fn ints_v(xs: &[f64]) -> BundValue {
    BundValue::list(xs.iter().map(|x| BundValue::int(*x as i64)).collect())
}

fn map(kv: Vec<(&str, BundValue)>) -> BundValue {
    BundValue::map(
        kv.into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect::<BTreeMap<_, _>>(),
    )
}

/// A frame of the named columns.
fn frame(cols: Vec<(&str, BundValue)>, levels: Vec<(&str, BundValue)>) -> BundValue {
    let names: Vec<&str> = cols.iter().map(|(n, _)| *n).collect();
    map(vec![
        ("columns", strs(&names)),
        ("data", map(cols)),
        ("levels", map(levels)),
    ])
}

/// `model.matrix` of `f` with response `y`.
fn design_of(f: &BundValue, y: &str, terms: &[&str], opts: BundValue) -> BundValue {
    let mut i = run_on(&[f.clone(), s(y), strs(terms), opts], None, "model.matrix")
        .unwrap_or_else(|e| panic!("{e}"));
    i.pull()
        .unwrap_or_else(|| panic!("model.matrix left nothing"))
}

/// `surv.cox`: the answer, or the refusal.
fn cox(
    design: &BundValue,
    status: BundValue,
    o: BundValue,
) -> Result<BTreeMap<String, BundValue>, String> {
    let mut i = run_on(&[design.clone(), status, o], None, "surv.cox")?;
    let v = i.pull().ok_or("an empty stack")?;
    Ok(v.as_map().ok_or(format!("{v:?}"))?.clone())
}

fn refused(design: &BundValue, status: BundValue, o: BundValue) -> String {
    match cox(design, status, o) {
        Ok(m) => panic!("answered {m:?}"),
        Err(e) => e,
    }
}

fn nums(v: &BundValue) -> Vec<f64> {
    if let Some(xs) = v.as_list() {
        return xs.iter().flat_map(nums).collect();
    }
    match v.unboxed() {
        BundValue::Float(f, _) => vec![*f],
        BundValue::Int(i, _) => vec![*i as f64],
        other => panic!("{other:?}"),
    }
}

/// Criterion 9's tolerance, 10⁻⁸ relative.
fn near(what: &str, got: &[f64], want: &[f64]) {
    assert_eq!(got.len(), want.len(), "{what}: {got:?} against {want:?}");
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        assert!(
            (g - w).abs() <= 1e-8 * w.abs() + 1e-12,
            "{what}[{i}]: {g} against {w}"
        );
    }
}

fn test_of(m: &BTreeMap<String, BundValue>, k: &str) -> Vec<f64> {
    let t = m[k].as_map().unwrap_or_else(|| panic!("{k}"));
    vec![
        nums(&t["statistic"])[0],
        nums(&t["df"])[0],
        nums(&t["p"])[0],
    ]
}

/// Our fit against R's `case`.
fn against_r(case: &str, m: &BTreeMap<String, BundValue>) {
    let f = |k: &str| fixture(R, &format!("{case}.{k}"));
    for k in [
        "coef", "se", "z", "p", "hr", "lower", "upper", "means", "loglik",
    ] {
        near(&format!("{case} {k}"), &nums(&m[k]), &f(k));
    }
    for k in ["lr", "wald", "score"] {
        near(&format!("{case} {k}"), &test_of(m, k), &f(k));
    }
    // vcov by rows; R's var by columns, symmetric.
    let rows = m["vcov"].as_list().unwrap_or_else(|| panic!("vcov"));
    let kk = rows.len();
    let flat: Vec<f64> = (0..kk)
        .flat_map(|c| (0..kk).map(move |r| (r, c)))
        .map(|(r, c)| nums(&rows[r])[c])
        .collect();
    near(&format!("{case} vcov"), &flat, &f("var"));
    assert_eq!(nums(&m["iter"]), f("iter"), "{case} iter");
    assert_eq!(nums(&m["n"]), f("n"), "{case} n");
    assert_eq!(nums(&m["nevent"]), f("nevent"), "{case} nevent");
}

/// `lung`, status 0/1, with `w` 1 + (i mod 3), `o` i/100 and a copy of age.
fn lung() -> (BundValue, BundValue) {
    let time = fixture(R, "lung.time");
    let n = time.len();
    let w: Vec<f64> = (1..=n).map(|i| 1.0 + (i % 3) as f64).collect();
    let o: Vec<f64> = (1..=n).map(|i| i as f64 / 100.0).collect();
    let mut o1000 = vec![0.0; n];
    o1000[0] = 1000.0;
    let f = frame(
        vec![
            ("time", ints_v(&time)),
            ("age", ints_v(&fixture(R, "lung.age"))),
            ("sex", ints_v(&fixture(R, "lung.sex"))),
            ("age2", ints_v(&fixture(R, "lung.age"))),
            ("w", floats_v(&w)),
            ("o", floats_v(&o)),
            ("o1000", floats_v(&o1000)),
        ],
        vec![],
    );
    (f, ints_v(&fixture(R, "lung.status")))
}

fn age_sex(f: &BundValue) -> BundValue {
    design_of(f, "time", &["age", "sex"], map(vec![]))
}

fn opts(kv: Vec<(&str, BundValue)>) -> BundValue {
    map(kv)
}

// Criterion 9.

#[test]
fn lung_under_efron_breslow_and_conf_level_is_rs() {
    let (f, st) = lung();
    let d = age_sex(&f);
    let m = cox(&d, st.clone(), opts(vec![])).unwrap();
    against_r("lung.efron", &m);
    assert_eq!(m["ties"].as_str().as_deref(), Some("efron"));
    assert_eq!(
        format!("{:?}", m["names"]),
        format!("{:?}", strs(&["age", "sex"]))
    );
    let m = cox(
        &d,
        st.clone(),
        opts(vec![("conf.level", BundValue::float(0.9))]),
    )
    .unwrap();
    against_r("lung.efron.90", &m);
    let m = cox(&d, st, opts(vec![("ties", s("breslow"))])).unwrap();
    against_r("lung.breslow", &m);
    assert_eq!(m["ties"].as_str().as_deref(), Some("breslow"));
}

#[test]
fn lung_with_strata_weights_init_and_offset_is_rs() {
    let (f, st) = lung();
    let d = design_of(&f, "time", &["age"], map(vec![]));
    let sex = ints_v(&fixture(R, "lung.sex"));
    let m = cox(&d, st.clone(), opts(vec![("strata", sex)])).unwrap();
    against_r("lung.strata", &m);
    let d = design_of(&f, "time", &["age", "sex"], map(vec![("weights", s("w"))]));
    against_r("lung.weights", &cox(&d, st.clone(), opts(vec![])).unwrap());
    let d = age_sex(&f);
    let m = cox(
        &d,
        st.clone(),
        opts(vec![("init", floats_v(&[0.01, -0.4]))]),
    )
    .unwrap();
    against_r("lung.init", &m);
    let d = design_of(&f, "time", &["age", "sex"], map(vec![("offset", s("o"))]));
    against_r("lung.offset", &cox(&d, st, opts(vec![])).unwrap());
}

#[test]
fn lung_at_iter_max_0_and_1_is_rs() {
    let (f, st) = lung();
    let d = age_sex(&f);
    let it = |n: i64| ("iter.max", BundValue::int(n));
    against_r(
        "lung.iter0",
        &cox(&d, st.clone(), opts(vec![it(0)])).unwrap(),
    );
    // The first step accepted: iter 2, as R answers it with no warning.
    against_r(
        "lung.iter1",
        &cox(&d, st.clone(), opts(vec![it(1)])).unwrap(),
    );
    // From R's converged beta, the step converges: iter 1.
    let init = floats_v(&fixture(R, "lung.converged"));
    let m = cox(&d, st, opts(vec![it(1), ("init", init)])).unwrap();
    against_r("lung.iter1.converged", &m);
}

#[test]
fn ovarian_with_rx_a_factor_and_a_number_is_rs() {
    let rx = fixture(R, "ovarian.rx");
    let rxs: Vec<&str> = rx
        .iter()
        .map(|v| if *v == 1.0 { "1" } else { "2" })
        .collect();
    let f = frame(
        vec![
            ("time", ints_v(&fixture(R, "ovarian.time"))),
            ("age", floats_v(&fixture(R, "ovarian.age"))),
            ("rx", ints_v(&rx)),
            ("rxf", strs(&rxs)),
        ],
        vec![("rxf", strs(&["1", "2"]))],
    );
    let st = ints_v(&fixture(R, "ovarian.status"));
    let d = design_of(&f, "time", &["age", "rxf"], map(vec![]));
    let m = cox(&d, st.clone(), opts(vec![])).unwrap();
    against_r("ovarian.factor", &m);
    let d = design_of(&f, "time", &["age", "rx"], map(vec![]));
    against_r("ovarian.numeric", &cox(&d, st, opts(vec![])).unwrap());
}

#[test]
fn amls_null_model_answers_loglik_n_and_nevent() {
    let f = frame(vec![("time", ints_v(&fixture(R, "aml.time")))], vec![]);
    let d = design_of(&f, "time", &[], map(vec![]));
    let st = ints_v(&fixture(R, "aml.status"));
    for it in [20, 0, 1] {
        let m = cox(&d, st.clone(), opts(vec![("iter.max", BundValue::int(it))])).unwrap();
        let case = format!("aml.null{it}");
        near(
            &case,
            &nums(&m["loglik"]),
            &fixture(R, &format!("{case}.loglik")),
        );
        assert_eq!(nums(&m["n"]), fixture(R, &format!("{case}.n")));
        assert_eq!(nums(&m["nevent"]), fixture(R, &format!("{case}.nevent")));
        let mut keys: Vec<&str> = m.keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(keys, ["loglik", "n", "nevent", "ties"]);
    }
}

#[test]
fn near_ties_are_rs_under_timefix_and_without() {
    let f = frame(
        vec![
            ("t", floats_v(&[1.0, 1.0 + 1e-10, 2.0, 3.0])),
            ("x", ints_v(&[0.0, 1.0, 0.0, 1.0])),
        ],
        vec![],
    );
    let d = design_of(&f, "t", &["x"], map(vec![]));
    let st = || ints_v(&[1.0, 1.0, 1.0, 0.0]);
    against_r("near.fix", &cox(&d, st(), opts(vec![])).unwrap());
    let m = cox(&d, st(), opts(vec![("timefix", BundValue::boolean(false))])).unwrap();
    against_r("near.nofix", &m);
}

#[test]
fn a_first_step_rejected_at_iter_max_1_is_rs_and_its_infinite_bound_e114() {
    // R's fit: beta init, loglik l(init) twice, iter 2, its variance at the
    // rejected point; its upper bound is Inf, which B12 refuses.
    let f = frame(
        vec![
            ("t", ints_v(&fixture(R, "reject.time"))),
            ("x", floats_v(&fixture(R, "reject.x"))),
        ],
        vec![],
    );
    let d = design_of(&f, "t", &["x"], map(vec![]));
    let st = ints_v(&fixture(R, "reject.status"));
    let o = || {
        opts(vec![
            ("iter.max", BundValue::int(1)),
            ("init", floats_v(&[-3.1])),
        ])
    };
    let e = refused(&d, st, o());
    assert!(
        e.contains("SURV.COX: E114") && e.contains("an upper bound"),
        "{e}"
    );
    // The fit itself, by coxfit6 on the same data.
    let x: Vec<Vec<f64>> = fixture(R, "reject.x").iter().map(|v| vec![*v]).collect();
    let time = fixture(R, "reject.time");
    let status: Vec<bool> = fixture(R, "reject.status")
        .iter()
        .map(|v| *v == 1.0)
        .collect();
    let n = time.len();
    let mut data = sorted(&time, &status, &x, &vec![0.0; n], &vec![1.0; n], None);
    let fit = coxfit6(
        1,
        &mut data,
        true,
        1e-9,
        f64::EPSILON.powf(0.75),
        &[-3.1],
        &[true],
    )
    .unwrap_or_else(|e| panic!("{}", e.0));
    near("reject coef", &fit.coef, &fixture(R, "reject.coef"));
    near("reject loglik", &fit.loglik, &fixture(R, "reject.loglik"));
    near("reject var", &[fit.imat[0][0]], &fixture(R, "reject.var"));
    near(
        "reject score",
        &[fit.sctest],
        &fixture(R, "reject.score")[..1],
    );
    assert_eq!(fit.iter, 2);
    assert_eq!(fit.flag, 1000);
}

// Criterion 10: the refusals.

#[test]
fn separation_is_e110_e101_and_e106_as_r_warns_and_marks() {
    let sep = |t: Vec<f64>, x: Vec<f64>| {
        let f = frame(vec![("t", floats_v(&t)), ("x", ints_v(&x))], vec![]);
        (design_of(&f, "t", &["x"], map(vec![])), ints_v(&x))
    };
    let t: Vec<f64> = (1..=10).map(f64::from).collect();
    let alt: Vec<f64> = (0..10).map(|i| f64::from(u8::from(i % 2 == 0))).collect();
    let blocks: Vec<f64> = (0..10).map(|i| f64::from(u8::from(i < 5))).collect();
    let (d, st) = sep(t.clone(), alt);
    let e = refused(&d, st, opts(vec![]));
    assert!(
        e.contains("SURV.COX: E110 Newton-Raphson did not converge within 20 iterations"),
        "{e}"
    );
    let (d, st) = sep(t.clone(), blocks.clone());
    let e = refused(&d, st, opts(vec![]));
    assert!(
        e.contains(
            "SURV.COX: E101 x is outside surv.cox's domain: a coefficient that may be infinite"
        ),
        "{e}"
    );
    let rev: Vec<f64> = t.iter().rev().copied().collect();
    let (d, st) = sep(rev, blocks);
    let e = refused(&d, st, opts(vec![]));
    assert!(
        e.contains(
            "SURV.COX: E106 the matrix is singular: column \"x\" depends on those before it"
        ),
        "{e}"
    );
    assert!(R.contains("# sep.alternating: coef 21.20289472; var diag 323094958.8; iter 21"));
    assert!(R.contains("# sep.blocks warns: Loglik converged before variable  1 ;"));
    assert!(R.contains("# sep.reversed: coef NA; var diag 0; iter 1"));
}

#[test]
fn a_copy_of_age_is_e106_at_every_iter_max() {
    let (f, st) = lung();
    let d = design_of(&f, "time", &["age", "sex", "age2"], map(vec![]));
    let it = |n: i64| ("iter.max", BundValue::int(n));
    let mut conv = fixture(R, "lung.converged");
    conv.push(0.0);
    for o in [
        opts(vec![]),
        opts(vec![it(1)]),
        opts(vec![it(0)]),
        opts(vec![it(1), ("init", floats_v(&conv))]),
    ] {
        let e = refused(&d, st.clone(), o);
        assert!(
            e.contains(
                "SURV.COX: E106 the matrix is singular: column \"age2\" depends on those before it"
            ),
            "{e}"
        );
    }
    assert!(R.contains("# copy.iter1: coef  0.01642817418 -0.48711064096  0.00000000000"));
}

#[test]
fn each_refusal_is_its_template() {
    let (f, st) = lung();
    let d = age_sex(&f);
    let e101 = |op: &str, t: &str| format!("SURV.COX: E101 {op} is outside surv.cox's domain: {t}");
    let cases: Vec<(BundValue, BundValue, BundValue, String)> = vec![
        (
            d.clone(),
            st.clone(),
            opts(vec![("init", floats_v(&[1000.0, 0.0]))]),
            e101("init", "initial values whose exp(Xβ) overflows"),
        ),
        (
            d.clone(),
            st.clone(),
            opts(vec![("init", floats_v(&[0.01]))]),
            e101("init", "1 values, where the design has 2 coefficients"),
        ),
        (
            design_of(
                &f,
                "time",
                &["age", "sex"],
                map(vec![("offset", s("o1000"))]),
            ),
            st.clone(),
            opts(vec![]),
            e101("design", "an offset whose exp is not finite"),
        ),
        (
            d.clone(),
            ints_v(&vec![0.0; 228]),
            opts(vec![]),
            e101("status", "no events"),
        ),
        (
            design_of(
                &f,
                "time",
                &["age", "sex"],
                map(vec![("intercept", BundValue::boolean(false))]),
            ),
            st.clone(),
            opts(vec![]),
            e101("design", "a design without an intercept"),
        ),
        (
            d.clone(),
            st.clone(),
            opts(vec![("ties", s("exact"))]),
            e101("ties", "\"exact\""),
        ),
        (
            d.clone(),
            st.clone(),
            opts(vec![("iter.max", BundValue::int(-1))]),
            e101("iter.max", "-1"),
        ),
        (
            d.clone(),
            st.clone(),
            opts(vec![("iter.max", BundValue::float(2.0))]),
            e101("iter.max", "2.0"),
        ),
        (
            d.clone(),
            st.clone(),
            opts(vec![("eps", BundValue::float(0.0))]),
            e101("eps", "0.0"),
        ),
        (
            d.clone(),
            st.clone(),
            opts(vec![("toler.chol", BundValue::int(-1))]),
            e101("toler.chol", "-1"),
        ),
        (
            d.clone(),
            st.clone(),
            opts(vec![("conf.level", BundValue::float(1.0))]),
            e101("conf.level", "1.0"),
        ),
        (
            d.clone(),
            st.clone(),
            opts(vec![("timefix", s("yes"))]),
            e101("timefix", "\"yes\""),
        ),
        (
            d.clone(),
            st.clone(),
            opts(vec![("init", s("x"))]),
            e101("init", "\"x\""),
        ),
        (
            d.clone(),
            st.clone(),
            opts(vec![("init", floats_v(&[0.0, f64::NAN]))]),
            "SURV.COX: E101 init".into(),
        ),
        (
            d.clone(),
            st.clone(),
            opts(vec![("strata", ints_v(&[1.0, 2.0]))]),
            "SURV.COX: E102 the labels of strata and the times".into(),
        ),
        (
            d.clone(),
            st.clone(),
            opts(vec![("strata", floats_v(&vec![1.0; 228]))]),
            "SURV.COX: E101 strata".into(),
        ),
        (
            d.clone(),
            st.clone(),
            opts(vec![("toler.inf", BundValue::float(1e-5))]),
            e101("opts", "an unknown key \"toler.inf\""),
        ),
        (
            d.clone(),
            ints_v(&[1.0, 0.0]),
            opts(vec![]),
            "SURV.COX: E102 the statuses and the times".into(),
        ),
        (
            d.clone(),
            ints_v(&vec![2.0; 228]),
            opts(vec![]),
            e101("status", "2"),
        ),
        (
            s("x"),
            st.clone(),
            opts(vec![]),
            "SURV.COX: E101 design".into(),
        ),
        (
            d.clone(),
            st.clone(),
            floats_v(&[]),
            "SURV.COX: E101 opts".into(),
        ),
    ];
    for (design, status, o, text) in cases {
        let e = refused(&design, status, o);
        assert!(e.contains(&text), "{text}: {e}");
    }
    // The R behaviour each refusal stands for.
    for line in [
        "# init.overflow: stop: initial values lead to overflow or underflow of the exp function",
        "# init.length: stop: wrong length for init argument",
        "# offset.1000: stop: offsets must lead to a finite risk score",
        "# no.events: coef NA NA; var diag 0 0; iter 0",
    ] {
        assert!(R.contains(line), "{line}");
    }
}

#[test]
fn a_design_that_dropped_rows_is_e101() {
    let f = frame(
        vec![
            (
                "t",
                BundValue::list(vec![
                    BundValue::float(1.0),
                    BundValue::float(2.0),
                    BundValue::float(3.0),
                    BundValue::float(4.0),
                ]),
            ),
            (
                "x",
                BundValue::list(vec![
                    BundValue::float(1.0),
                    BundValue::none(),
                    BundValue::float(0.5),
                    BundValue::float(2.0),
                ]),
            ),
        ],
        vec![],
    );
    let d = design_of(&f, "t", &["x"], map(vec![("na", s("omit"))]));
    let e = refused(&d, ints_v(&[1.0, 1.0, 0.0]), opts(vec![]));
    assert!(
        e.contains(
            "SURV.COX: E101 design is outside surv.cox's domain: a design that dropped 1 rows"
        ),
        "{e}"
    );
}

#[test]
fn each_cap_at_its_first_refused_size() {
    // k: 1001 coefficients.
    let wide = |k: usize, n: usize| {
        let names: Vec<String> = (0..k).map(|j| format!("c{j}")).collect();
        let mut cols = vec![(
            "t".to_string(),
            floats_v(&(0..n).map(|i| i as f64).collect::<Vec<_>>()),
        )];
        for (j, nm) in names.iter().enumerate() {
            let v: Vec<f64> = (0..n).map(|i| ((i * (j + 3)) % 7) as f64).collect();
            cols.push((nm.clone(), floats_v(&v)));
        }
        let col_names: Vec<&str> = cols.iter().map(|(n, _)| n.as_str()).collect();
        let f = map(vec![
            ("columns", strs(&col_names)),
            (
                "data",
                BundValue::map(cols.iter().cloned().collect::<BTreeMap<_, _>>()),
            ),
            ("levels", map(vec![])),
        ]);
        let terms: Vec<&str> = names.iter().map(String::as_str).collect();
        design_of(&f, "t", &terms, map(vec![]))
    };
    let d = wide(1001, 1003);
    let e = refused(&d, ints_v(&vec![1.0; 1003]), opts(vec![]));
    assert!(
        e.contains("SURV.COX: E111 k = 1001 exceeds its cap of 1000"),
        "{e}"
    );
    // iter.max.
    let (f, st) = lung();
    let e = refused(
        &age_sex(&f),
        st,
        opts(vec![("iter.max", BundValue::int(1001))]),
    );
    assert!(
        e.contains("SURV.COX: E111 iter.max = 1001 exceeds its cap of 1000"),
        "{e}"
    );
    // (iter.max + 1)·n·k²: 1000·1001·100² = 1.001·10¹⁰.
    let d = wide(100, 1001);
    let e = refused(
        &d,
        ints_v(&vec![1.0; 1001]),
        opts(vec![("iter.max", BundValue::int(999))]),
    );
    assert!(
        e.contains(
            "SURV.COX: E111 (iter.max + 1)·n·k² = 1000·1001·100² exceeds its cap of 10000000000"
        ),
        "{e}"
    );
}

// The fit's steps, by unit tests (criterion 9's last paragraph).

fn fit_of(coef: Vec<f64>, u: Vec<f64>, imat: Vec<Vec<f64>>, flag: i64) -> Fit {
    Fit {
        means: vec![0.0; coef.len()],
        coef,
        u,
        imat,
        loglik: [-1.0, -0.5],
        sctest: 0.0,
        iter: 3,
        flag,
    }
}

#[test]
fn the_singular_rule_reads_the_variance_not_the_flag() {
    let names = vec!["a".to_string(), "b".to_string()];
    let ok = vec![vec![1.0, 0.1], vec![0.1, 2.0]];
    let sing = vec![vec![1.0, 0.0], vec![0.0, 0.0]];
    // flag −2, converged during halving, no zero diagonal: answered.
    let f = fit_of(vec![0.5, 0.5], vec![0.0, 0.0], ok.clone(), -2);
    assert!(verdict(&f, &variance(&f).unwrap(), &names, 20, 1e-9).is_ok());
    // A zero diagonal with flag below k: E106 naming it.
    let f = fit_of(vec![0.5, 0.0], vec![0.0, 0.0], sing.clone(), 1);
    let e = verdict(&f, &variance(&f).unwrap(), &names, 20, 1e-9).unwrap_err();
    assert!(
        e.0.contains("E106 the matrix is singular: column \"b\""),
        "{}",
        e.0
    );
    // flag k at iter.max 2 or more: R does not test, nor does the port.
    let f = fit_of(vec![0.5, 0.0], vec![0.0, 0.0], sing.clone(), 2);
    assert!(verdict(&f, &variance(&f).unwrap(), &names, 20, 1e-9).is_ok());
    // At iter.max 0 and 1 every fit is tested, whatever flag is (D285).
    for maxiter in [0, 1] {
        for flag in [2, 1000] {
            let f = fit_of(vec![0.5, 0.0], vec![0.0, 0.0], sing.clone(), flag);
            let e = verdict(&f, &variance(&f).unwrap(), &names, maxiter, 1e-9).unwrap_err();
            assert!(e.0.contains("E106"), "{}", e.0);
        }
    }
    // Out of iterations is E110 before the singular test.
    let f = fit_of(vec![0.5, 0.0], vec![0.0, 0.0], sing, 1000);
    let e = verdict(&f, &variance(&f).unwrap(), &names, 20, 1e-9).unwrap_err();
    assert!(
        e.0.contains("E110 Newton-Raphson did not converge within 20"),
        "{}",
        e.0
    );
}

#[test]
fn a_variance_that_is_not_finite_is_e114() {
    // As after a first step rejected at a point whose information is not
    // finite (coxfit6.c:271-277, :296), where R answers it.
    let f = fit_of(
        vec![0.5, 0.5],
        vec![0.0, 0.0],
        vec![vec![f64::NAN, 0.0], vec![0.0, 1.0]],
        1000,
    );
    let e = variance(&f).unwrap_err();
    assert!(
        e.0.contains("SURV.COX: E114") && e.0.contains("the variance"),
        "{}",
        e.0
    );
}

#[test]
fn a_log_likelihood_at_init_that_is_not_finite_is_e114() {
    // Two censored subjects whose risk scores each near exp(709.7): their
    // sum overflows, so l(init) is -Inf, where coxfit6 answers at init.
    let time = [1.0, 2.0, 3.0];
    let status = [true, false, false];
    let x = vec![vec![0.0], vec![1.0], vec![1.0]];
    let mut data = sorted(&time, &status, &x, &[0.0; 3], &[1.0; 3], None);
    let e = coxfit6(20, &mut data, true, 1e-9, 1e-12, &[709.7], &[false])
        .err()
        .unwrap_or_else(|| panic!("answered"));
    assert!(
        e.0.contains("SURV.COX: E114") && e.0.contains("the log-likelihood at init"),
        "{}",
        e.0
    );
}

#[test]
fn cholesky_solve_and_inverse_answer_a_known_matrix() {
    // [[4, 2], [2, 3]]: its inverse is [[3, -2], [-2, 4]]/8.
    let mut m = vec![vec![4.0, 2.0], vec![2.0, 3.0]];
    assert_eq!(cholesky2(&mut m, 2, 1e-12), 2);
    let mut y = vec![1.0, 1.0];
    chsolve2(&m, 2, &mut y);
    near("solve", &y, &[0.125, 0.25]);
    chinv2(&mut m, 2);
    near(
        "inverse",
        &[m[0][0], m[0][1], m[1][1]],
        &[0.375, -0.25, 0.5],
    );
    assert!((wtest(&[vec![4.0, 2.0], vec![2.0, 3.0]], &[1.0, 1.0], 1e-12) - 0.375).abs() < 1e-15);
}

// Criterion 1: registration and forms.

#[test]
fn the_dot_form_answers_on_the_workbench() {
    let (f, st) = lung();
    let d = age_sex(&f);
    let plain = cox(&d, st.clone(), opts(vec![])).unwrap();
    let mut i = run_on(
        &[BundValue::int(7), d, st, opts(vec![])],
        None,
        ". surv.cox.",
    )
    .unwrap();
    let shown: Vec<String> = i.snapshot().iter().map(BundValue::display).collect();
    assert_eq!(shown, ["7"]);
    let got = i.pull_workbench().unwrap();
    assert_eq!(format!("{:?}", got.as_map()), format!("{:?}", Some(&plain)));
}

#[test]
fn no_operand_aborts() {
    let operands = ["[ 0 ]", "\"x\"", "1", "dict", "[ 1 float.NaN ]"];
    for a in operands {
        for b in operands {
            for c in ["dict", "[ 1 ]", "dict \"ties\" \"breslow\" set"] {
                for src in [
                    format!("{a} {b} {c} surv.cox"),
                    format!("{a} {b} {c} . surv.cox."),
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
