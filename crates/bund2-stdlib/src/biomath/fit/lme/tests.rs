//! RFC-0022 criteria 2 and 3, for §S2 and §S3.
//!
//! `lme_r.txt` is R 4.6.2's answers with nlme 3.1-171 and their inputs,
//! written once by `lme.R`, every factor relevelled to byte order there.
//! No test runs R.

use std::collections::BTreeMap;

use bund2_api::Vm as _;
use bund2_value::BundValue;

use super::qr::{dnrm2, dqrdc2};
use crate::biomath::testkit::{fixture, run_on};

const R: &str = include_str!("../../fixtures/lme_r.txt");

fn s(x: &str) -> BundValue {
    BundValue::str(x)
}

fn strs(xs: &[&str]) -> BundValue {
    BundValue::list(xs.iter().map(|x| s(x)).collect())
}

fn floats(xs: &[f64]) -> BundValue {
    BundValue::list(xs.iter().map(|x| BundValue::float(*x)).collect())
}

fn ints(xs: &[f64]) -> BundValue {
    BundValue::list(xs.iter().map(|x| BundValue::int(*x as i64)).collect())
}

/// A factor's cells from 1-based codes into `levels`.
fn factor(codes: &[f64], levels: &[&str]) -> BundValue {
    BundValue::list(codes.iter().map(|c| s(levels[*c as usize - 1])).collect())
}

fn map(kv: Vec<(&str, BundValue)>) -> BundValue {
    BundValue::map(
        kv.into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect::<BTreeMap<_, _>>(),
    )
}

fn frame(cols: Vec<(&str, BundValue)>, levels: Vec<(&str, BundValue)>) -> BundValue {
    let names: Vec<&str> = cols.iter().map(|(n, _)| *n).collect();
    map(vec![
        ("columns", strs(&names)),
        ("data", map(cols)),
        ("levels", map(levels)),
    ])
}

const SEX: [&str; 2] = ["Female", "Male"];
const TYPE: [&str; 4] = ["T1", "T2", "T3", "T4"];
const BLOCK: [&str; 6] = ["I", "II", "III", "IV", "V", "VI"];
const VARIETY: [&str; 3] = ["Golden Rain", "Marvellous", "Victory"];

fn orth() -> BundValue {
    let f = |k: &str| fixture(R, &format!("orth.{k}"));
    frame(
        vec![
            ("distance", floats(&f("distance"))),
            ("age", floats(&f("age"))),
            ("Subject", ints(&f("Subject"))),
            ("Sex", factor(&f("Sex"), &SEX)),
        ],
        vec![("Sex", strs(&SEX))],
    )
}

fn rail() -> BundValue {
    let f = |k: &str| fixture(R, &format!("rail.{k}"));
    frame(
        vec![("travel", floats(&f("travel"))), ("Rail", ints(&f("Rail")))],
        vec![],
    )
}

fn ergo() -> BundValue {
    let f = |k: &str| fixture(R, &format!("ergo.{k}"));
    frame(
        vec![
            ("effort", floats(&f("effort"))),
            ("Type", factor(&f("Type"), &TYPE)),
            ("Subject", ints(&f("Subject"))),
        ],
        vec![("Type", strs(&TYPE))],
    )
}

fn oats() -> BundValue {
    let f = |k: &str| fixture(R, &format!("oats.{k}"));
    frame(
        vec![
            ("yield", floats(&f("yield"))),
            ("nitro", floats(&f("nitro"))),
            ("Block", factor(&f("Block"), &BLOCK)),
            ("Variety", factor(&f("Variety"), &VARIETY)),
        ],
        vec![("Block", strs(&BLOCK)), ("Variety", strs(&VARIETY))],
    )
}

fn synth() -> BundValue {
    let f = |k: &str| fixture(R, &format!("synth.{k}"));
    frame(vec![("y", floats(&f("y"))), ("g", ints(&f("g")))], vec![])
}

fn random(groups: BundValue, terms: &[&str]) -> BundValue {
    map(vec![("groups", groups), ("terms", strs(terms))])
}

/// `fit.lme`: the answer, or the refusal.
fn lme(
    f: &BundValue,
    y: &str,
    fixed: &[&str],
    random: BundValue,
    opts: BundValue,
) -> Result<BTreeMap<String, BundValue>, String> {
    let mut i = run_on(
        &[f.clone(), s(y), strs(fixed), random, opts],
        None,
        "fit.lme",
    )?;
    let v = i.pull().ok_or("an empty stack")?;
    Ok(v.as_map().ok_or(format!("{v:?}"))?.clone())
}

fn refused(f: &BundValue, y: &str, fixed: &[&str], random: BundValue, opts: BundValue) -> String {
    match lme(f, y, fixed, random, opts) {
        Ok(m) => panic!("answered {m:?}"),
        Err(e) => e,
    }
}

/// A STRING or a LIST of STRINGs, as text.
fn text(v: &BundValue) -> Vec<String> {
    match v.as_list() {
        Some(xs) => xs.iter().flat_map(text).collect(),
        None => vec![v.as_str().unwrap_or_else(|| panic!("{v:?}"))],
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

/// A MATRIX's cells by columns, as R writes a matrix.
fn by_columns(v: &BundValue) -> Vec<f64> {
    let rows: Vec<Vec<f64>> = v
        .as_matrix()
        .unwrap_or_else(|| panic!("{v:?}"))
        .iter()
        .map(|r| r.iter().flat_map(nums).collect())
        .collect();
    let cols = rows.first().map_or(0, Vec::len);
    (0..cols)
        .flat_map(|c| rows.iter().map(move |r| r[c]))
        .collect()
}

/// Criterion 3: |a − b| ≤ 10⁻⁶·|b| + 10⁻⁶·s, s the largest |b| of the key.
fn near(what: &str, got: &[f64], want: &[f64]) {
    assert_eq!(got.len(), want.len(), "{what}: {got:?} against {want:?}");
    let s = want.iter().fold(0.0f64, |m, w| m.max(w.abs()));
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        assert!(
            (g - w).abs() <= 1e-6 * w.abs() + 1e-6 * s,
            "{what}[{i}]: {g} against {w}"
        );
    }
}

/// Within `tol` relative to R's.
fn rel(what: &str, got: &[f64], want: &[f64], tol: f64) {
    assert_eq!(got.len(), want.len(), "{what}");
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        assert!(
            (g - w).abs() <= tol * w.abs(),
            "{what}[{i}]: {g} against {w}, {:e} relative",
            (g - w).abs() / w.abs()
        );
    }
}

/// Our fit against R's `case`, both checks of criterion 3. `labels`
/// renders a level's label (outermost level 1) as R's codes.
fn against_r(
    case: &str,
    m: &BTreeMap<String, BundValue>,
    labels: &dyn Fn(usize, &BundValue) -> Vec<f64>,
) {
    let f = |k: &str| fixture(R, &format!("{case}.{k}"));
    for k in ["coef", "se", "t", "sigma", "loglik", "aic", "bic"] {
        near(&format!("{case} {k}"), &nums(&m[k]), &f(k));
    }
    // p: within criterion 3's tolerance of R's, relative.
    near(&format!("{case} p"), &nums(&m["p"]), &f("p"));
    near(&format!("{case} vcov"), &by_columns(&m["vcov"]), &f("vcov"));
    assert_eq!(nums(&m["df"]), f("df"), "{case} df");
    assert_eq!(nums(&m["df.loglik"]), f("dfloglik"), "{case} df.loglik");
    assert_eq!(nums(&m["n"]), f("n"), "{case} n");
    assert_eq!(nums(&m["ngroups"]), f("ngroups"), "{case} ngroups");
    let levels = m["random"].as_list().unwrap_or_else(|| panic!("random"));
    let mut sds = Vec::new();
    for (i, lv) in levels.iter().enumerate() {
        let l = i + 1;
        let lm = lv.as_map().unwrap_or_else(|| panic!("level {l}"));
        let g = |k: &str| fixture(R, &format!("{case}.re{l}.{k}"));
        near(&format!("{case} re{l} sd"), &nums(&lm["sd"]), &g("sd"));
        sds.extend(nums(&lm["sd"]));
        let corr = by_columns(&lm["corr"]);
        for (a, b) in corr.iter().zip(g("corr")) {
            assert!((a - b).abs() <= 1e-6, "{case} re{l} corr: {a} against {b}");
        }
        near(
            &format!("{case} re{l} effects"),
            &by_columns(&lm["effects"]),
            &g("effects"),
        );
        let ls = lm["levels"].as_list().unwrap_or_else(|| panic!("levels"));
        // R writes the label codes by columns: level 1's, then level 2's…
        let mut codes: Vec<Vec<f64>> = vec![Vec::new(); l];
        for v in ls.iter() {
            for (k, c) in labels(l, v).into_iter().enumerate() {
                codes[k].push(c);
            }
        }
        assert_eq!(codes.concat(), g("labels"), "{case} re{l} levels");
    }
    near(
        &format!("{case} fitted"),
        &by_columns(&m["fitted"]),
        &f("fitted"),
    );
    near(
        &format!("{case} residuals"),
        &by_columns(&m["residuals"]),
        &f("residuals"),
    );
    // The second check, against R's default optimiser, nlminb.
    rel(
        &format!("{case} nlminb coef"),
        &nums(&m["coef"]),
        &f("nlminb.coef"),
        1e-7,
    );
    rel(
        &format!("{case} nlminb loglik"),
        &nums(&m["loglik"]),
        &f("nlminb.loglik"),
        1e-9,
    );
    rel(
        &format!("{case} nlminb sigma"),
        &nums(&m["sigma"]),
        &f("nlminb.sigma"),
        1e-5,
    );
    rel(&format!("{case} nlminb sd"), &sds, &f("nlminb.sd"), 1e-4);
}

fn int_label(_: usize, v: &BundValue) -> Vec<f64> {
    nums(v)
}

/// "Block/Variety" labels, by names, as codes.
fn oats_label(l: usize, v: &BundValue) -> Vec<f64> {
    let t = v.as_str().unwrap_or_else(|| panic!("{v:?}"));
    let parts: Vec<&str> = t.split('/').collect();
    assert_eq!(parts.len(), l, "{t}");
    let code = |names: &[&str], p: &str| {
        names
            .iter()
            .position(|n| *n == p)
            .unwrap_or_else(|| panic!("{p}")) as f64
            + 1.0
    };
    let mut out = vec![code(&BLOCK, parts[0])];
    if l > 1 {
        out.push(code(&VARIETY, parts[1]));
    }
    out
}

fn opts(kv: Vec<(&str, BundValue)>) -> BundValue {
    map(kv)
}

fn ml() -> BundValue {
    opts(vec![("method", s("ml"))])
}

#[test]
fn orthodont_random_slope_reml_and_ml() {
    let f = orth();
    let m = lme(
        &f,
        "distance",
        &["age"],
        random(s("Subject"), &["age"]),
        opts(vec![]),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(text(&m["method"]), ["REML"]);
    assert_eq!(text(&m["names"]), ["(intercept)", "age"]);
    against_r("orth.slope", &m, &int_label);
    let m = lme(
        &f,
        "distance",
        &["age"],
        random(s("Subject"), &["age"]),
        ml(),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(text(&m["method"]), ["ML"]);
    against_r("orth.slope.ml", &m, &int_label);
}

#[test]
fn rail_ergo_and_the_ml_factor_fit() {
    let m = lme(&rail(), "travel", &[], random(s("Rail"), &[]), opts(vec![]))
        .unwrap_or_else(|e| panic!("{e}"));
    against_r("rail", &m, &int_label);
    let m = lme(
        &ergo(),
        "effort",
        &["Type"],
        random(s("Subject"), &[]),
        opts(vec![]),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        text(&m["names"]),
        ["(intercept)", "Type.T2", "Type.T3", "Type.T4"]
    );
    against_r("ergo", &m, &int_label);
    // Sex in byte order: Female is the baseline, as R's after relevelling.
    let m = lme(
        &orth(),
        "distance",
        &["age", "Sex"],
        random(s("Subject"), &[]),
        ml(),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(text(&m["names"]), ["(intercept)", "age", "Sex.Male"]);
    against_r("orth.sex.ml", &m, &int_label);
}

#[test]
fn oats_nested_groups() {
    let g = strs(&["Block", "Variety"]);
    let m = lme(
        &oats(),
        "yield",
        &["nitro"],
        random(g.clone(), &[]),
        opts(vec![]),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    against_r("oats.nitro", &m, &oats_label);
    let m = lme(
        &oats(),
        "yield",
        &["nitro", "Variety"],
        random(g, &[]),
        opts(vec![]),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    // The Variety columns are estimated at the Variety-in-Block stratum.
    assert_eq!(nums(&m["df"]), vec![53.0, 53.0, 10.0, 10.0]);
    let levels = m["random"].as_list().unwrap_or_else(|| panic!("random"));
    let inner = levels[1].as_map().unwrap_or_else(|| panic!("inner"));
    assert_eq!(text(&inner["group"]), ["Block/Variety"]);
    assert_eq!(text(&inner["levels"])[0], "I/Golden Rain");
    against_r("oats.variety", &m, &oats_label);
}

#[test]
fn intercept_only_df_is_the_largest_stratum() {
    let m = lme(&synth(), "y", &[], random(s("g"), &[]), opts(vec![]))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(nums(&m["df"]), vec![7.0]);
    against_r("synth", &m, &int_label);
}

#[test]
fn dnrm2_thresholds_are_powers_of_two() {
    assert_eq!(super::qr::dnrm2(&[3.0, 4.0]), 5.0);
    // tsml, tbig, ssml and sbig as blas2.f90 derives them.
    let tiny = 2f64.powi(-600);
    assert_eq!(dnrm2(&[tiny]), tiny);
    let huge = 2f64.powi(600);
    assert_eq!(dnrm2(&[huge, huge]), huge * 2f64.sqrt());
}

#[test]
fn dqrdc2_moves_a_dependent_column_to_the_end() {
    // X = [1, a, 2a, b]: 2a is pivoted out, pivot (0, 1, 3, 2), rank 3.
    let a = [1.0, 2.0, 4.0, 3.0, 7.0];
    let b = [0.5, -1.0, 2.0, 0.0, 1.5];
    let mut x: Vec<f64> = Vec::new();
    x.extend([1.0; 5]);
    x.extend(a);
    x.extend(a.iter().map(|v| 2.0 * v));
    x.extend(b);
    let mut qraux = vec![0.0; 4];
    let mut pivot: Vec<usize> = (0..4).collect();
    let rank = dqrdc2(
        &mut x,
        0,
        5,
        5,
        4,
        f64::EPSILON.sqrt(),
        &mut qraux,
        &mut pivot,
    );
    assert_eq!(rank, 3);
    assert_eq!(pivot, vec![0, 1, 3, 2]);
}

// Criterion 2: the operands and refusals.

fn e101(op: &str, t: &str) -> String {
    format!("FIT.LME: E101 {op} is outside fit.lme's domain: {t}")
}

#[test]
fn refusals_pinned() {
    let f = orth();
    let r = || random(s("Subject"), &[]);
    let o = || opts(vec![]);
    assert_eq!(
        refused(&f, "nope", &["age"], r(), o()),
        e101("response", "no column \"nope\"")
    );
    assert_eq!(
        refused(&f, "distance", &["nope"], r(), o()),
        e101("fixed", "no column \"nope\"")
    );
    assert_eq!(
        refused(&f, "distance", &["age"], random(s("Nope"), &[]), o()),
        e101("random.groups", "no column \"Nope\"")
    );
    assert_eq!(
        refused(
            &f,
            "distance",
            &["age"],
            random(s("Subject"), &["nope"]),
            o()
        ),
        e101("random.terms", "no column \"nope\"")
    );
    assert_eq!(
        refused(&f, "distance", &["age"], s("Subject"), o()),
        e101("random", "\"Subject\"")
    );
    assert_eq!(
        refused(
            &f,
            "distance",
            &["age"],
            map(vec![
                ("groups", s("Subject")),
                ("intercept", BundValue::boolean(false))
            ]),
            o()
        ),
        e101("random", "no columns, with no intercept and no terms")
    );
    assert_eq!(
        refused(
            &f,
            "distance",
            &["age"],
            r(),
            opts(vec![("method", s("REML"))])
        ),
        e101("method", "\"REML\"")
    );
    assert_eq!(
        refused(
            &f,
            "distance",
            &["age"],
            r(),
            opts(vec![("maxit", BundValue::int(0))])
        ),
        e101("maxit", "0")
    );
    assert_eq!(
        refused(
            &f,
            "distance",
            &["age"],
            r(),
            opts(vec![("reltol", BundValue::float(0.0))])
        ),
        e101("reltol", "0.0")
    );
    assert_eq!(
        refused(
            &f,
            "distance",
            &["age"],
            r(),
            opts(vec![("niter.em", BundValue::int(-1))])
        ),
        e101("niter.em", "-1")
    );
    assert!(
        refused(
            &f,
            "distance",
            &["age"],
            r(),
            opts(vec![("weights", s("age"))])
        )
        .starts_with("FIT.LME: E101 weights is outside fit.lme's domain")
    );
    assert_eq!(
        refused(
            &f,
            "distance",
            &["age"],
            r(),
            opts(vec![("bogus", BundValue::int(1))])
        ),
        e101("opts", "an unknown key \"bogus\"")
    );
}

#[test]
fn a_float_grouping_column_is_refused() {
    let y = fixture(R, "synth.y");
    let g: Vec<f64> = fixture(R, "synth.g");
    let f = frame(vec![("y", floats(&y)), ("g", floats(&g))], vec![]);
    let e = refused(&f, "y", &[], random(s("g"), &[]), opts(vec![]));
    assert!(e.starts_with("FIT.LME: E101 random.groups"), "{e}");
}

#[test]
fn fewer_observations_than_random_effects_in_every_group() {
    // Two rows a group and three random effects.
    let n = 12;
    let y: Vec<f64> = (0..n)
        .map(|i| ((i * 7) % 5) as f64 + 0.5 * i as f64)
        .collect();
    let a: Vec<f64> = (0..n).map(|i| i as f64).collect();
    let b: Vec<f64> = (0..n).map(|i| ((i * i) % 7) as f64).collect();
    let g: Vec<f64> = (0..n).map(|i| (i / 2) as f64).collect();
    let f = frame(
        vec![
            ("y", floats(&y)),
            ("a", floats(&a)),
            ("b", floats(&b)),
            ("g", ints(&g)),
        ],
        vec![],
    );
    let e = refused(&f, "y", &["a"], random(s("g"), &["a", "b"]), opts(vec![]));
    assert_eq!(
        e,
        e101(
            "random",
            "fewer observations than random effects (3) in every group of \"g\""
        )
    );
}

#[test]
fn a_dependent_fixed_column_is_e106_naming_it() {
    // X = [1, a, 2a, b]: the refusal names 2a, the column dqrdc2 pivots out.
    let n = 12;
    let a: Vec<f64> = (0..n).map(|i| ((i * 5) % 7) as f64).collect();
    let a2: Vec<f64> = a.iter().map(|v| 2.0 * v).collect();
    let b: Vec<f64> = (0..n).map(|i| ((i * 3) % 4) as f64 - 1.5).collect();
    let y: Vec<f64> = (0..n)
        .map(|i| a[i] + 0.3 * b[i] + ((i * 11) % 3) as f64)
        .collect();
    let g: Vec<f64> = (0..n).map(|i| (i / 3) as f64).collect();
    let f = frame(
        vec![
            ("y", floats(&y)),
            ("a", floats(&a)),
            ("a2", floats(&a2)),
            ("b", floats(&b)),
            ("g", ints(&g)),
        ],
        vec![],
    );
    for niter in [25, 0] {
        let e = refused(
            &f,
            "y",
            &["a", "a2", "b"],
            random(s("g"), &[]),
            opts(vec![("niter.em", BundValue::int(niter))]),
        );
        assert_eq!(
            e, "FIT.LME: E106 the matrix is singular: column \"a2\" depends on those before it",
            "niter.em {niter}"
        );
    }
}

#[test]
fn maxit_one_is_e110() {
    let e = refused(
        &orth(),
        "distance",
        &["age"],
        random(s("Subject"), &["age"]),
        opts(vec![("maxit", BundValue::int(1))]),
    );
    assert!(e.starts_with("FIT.LME: E110"), "{e}");
    assert!(e.contains("BFGS"), "{e}");
}

#[test]
fn fourteen_random_columns_are_e111_before_the_work() {
    let n = 30;
    let mut cols = vec![("y", floats(&(0..n).map(|i| i as f64).collect::<Vec<_>>()))];
    let names: Vec<String> = (1..=13).map(|k| format!("x{k}")).collect();
    for (k, name) in names.iter().enumerate() {
        let v: Vec<f64> = (0..n).map(|i| ((i * (k + 2)) % 11) as f64).collect();
        cols.push((name.as_str(), floats(&v)));
    }
    let g: Vec<f64> = (0..n).map(|i| (i / 5) as f64).collect();
    cols.push(("g", ints(&g)));
    let f = frame(cols, vec![]);
    let terms: Vec<&str> = names.iter().map(String::as_str).collect();
    let e = refused(&f, "y", &[], random(s("g"), &terms), opts(vec![]));
    assert_eq!(
        e,
        "FIT.LME: E111 105 variance parameters exceeds its cap of 100"
    );
}

#[test]
fn the_dot_form_takes_its_answer_to_the_workbench() {
    let f = synth();
    let mut i = run_on(
        &[f, s("y"), strs(&[]), random(s("g"), &[])],
        Some(&opts(vec![])),
        "fit.lme.",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert!(i.pull().is_none());
}

// RFC-0023 criterion 3: the internal fixed-weights path, against R 4.6.2's
// nlme 3.1-171 lme(…, method = "ML", weights = varFixed(~ v)), and M1's
// threaded word and shared count. `lme_weighted_r.txt` is written once by
// `lme_weighted.R`; no test runs R.

const RW: &str = include_str!("../../fixtures/lme_weighted_r.txt");

/// The levels R wrote for a factor, from its "# … levels:" comment.
fn levels_of(key: &str) -> Vec<String> {
    let head = format!("# {key} levels: ");
    let line = RW
        .lines()
        .find(|l| l.starts_with(&head))
        .unwrap_or_else(|| panic!("{key} has no levels line"));
    line[head.len()..]
        .trim_end()
        .split(" | ")
        .map(str::to_string)
        .collect()
}

fn w_factor(key: &str) -> (BundValue, BundValue) {
    let ls = levels_of(key);
    let cells = BundValue::list(
        fixture(RW, key)
            .iter()
            .map(|c| s(&ls[*c as usize - 1]))
            .collect(),
    );
    (cells, BundValue::list(ls.iter().map(|l| s(l)).collect()))
}

fn w_orth() -> BundValue {
    let f = |k: &str| fixture(RW, &format!("orth.{k}"));
    let (sex, sex_levels) = w_factor("orth.Sex");
    frame(
        vec![
            ("distance", floats(&f("distance"))),
            ("age", floats(&f("age"))),
            ("Subject", ints(&f("Subject"))),
            ("Sex", sex),
        ],
        vec![("Sex", sex_levels)],
    )
}

fn w_oats() -> BundValue {
    let f = |k: &str| fixture(RW, &format!("oats.{k}"));
    let (block, bl) = w_factor("oats.Block");
    let (variety, vl) = w_factor("oats.Variety");
    frame(
        vec![
            ("yield", floats(&f("yield"))),
            ("nitro", floats(&f("nitro"))),
            ("Block", block),
            ("Variety", variety),
        ],
        vec![("Block", bl), ("Variety", vl)],
    )
}

fn w_bact() -> BundValue {
    let f = |k: &str| fixture(RW, &format!("bact.{k}"));
    let (trt, tl) = w_factor("bact.trt");
    frame(
        vec![
            ("z", floats(&f("z"))),
            ("week2", floats(&f("week2"))),
            ("trt", trt),
            ("ID", ints(&f("ID"))),
        ],
        vec![("trt", tl)],
    )
}

/// The weighted fit, as `fit.glmm` will reach it: by ML, its refusals
/// naming `word`, its calls counted from `calls`.
fn weighted(
    word: &str,
    f: &BundValue,
    y: &str,
    fixed: &[&str],
    random: BundValue,
    v: &[f64],
    calls: &mut u64,
) -> Result<BTreeMap<String, BundValue>, String> {
    let o = super::read_opts(&ml()).map_err(|e| e.0.to_string())?;
    let ops = [f, &s(y), &strs(fixed), &random];
    let a = super::fit(word, ops, &o, Some(v), calls).map_err(|e| e.0.to_string())?;
    Ok(a.map)
}

/// Criterion 3's keys and tolerances against R's `case`.
fn against_weighted(
    case: &str,
    m: &BTreeMap<String, BundValue>,
    labels: &dyn Fn(usize, &BundValue) -> Vec<f64>,
) {
    let f = |k: &str| fixture(RW, &format!("{case}.{k}"));
    for k in ["coef", "se", "sigma", "t"] {
        near(&format!("{case} {k}"), &nums(&m[k]), &f(k));
    }
    // loglik, with varFixed's constant, within 10⁻⁸.
    let (ll, want) = (nums(&m["loglik"])[0], f("loglik")[0]);
    assert!(
        (ll - want).abs() <= 1e-8 * want.abs() * 2.0,
        "{case} loglik: {ll} against {want}"
    );
    near(&format!("{case} vcov"), &by_columns(&m["vcov"]), &f("vcov"));
    assert_eq!(nums(&m["df"]), f("df"), "{case} df");
    assert_eq!(nums(&m["df.loglik"]), f("dfloglik"), "{case} df.loglik");
    assert_eq!(nums(&m["n"]), f("n"), "{case} n");
    assert_eq!(nums(&m["ngroups"]), f("ngroups"), "{case} ngroups");
    let levels = m["random"].as_list().unwrap_or_else(|| panic!("random"));
    for (i, lv) in levels.iter().enumerate() {
        let l = i + 1;
        let lm = lv.as_map().unwrap_or_else(|| panic!("level {l}"));
        let g = |k: &str| fixture(RW, &format!("{case}.re{l}.{k}"));
        near(&format!("{case} re{l} sd"), &nums(&lm["sd"]), &g("sd"));
        for (a, b) in by_columns(&lm["corr"]).iter().zip(g("corr")) {
            assert!((a - b).abs() <= 1e-6, "{case} re{l} corr: {a} against {b}");
        }
        near(
            &format!("{case} re{l} effects"),
            &by_columns(&lm["effects"]),
            &g("effects"),
        );
        let ls = lm["levels"].as_list().unwrap_or_else(|| panic!("levels"));
        let mut codes: Vec<Vec<f64>> = vec![Vec::new(); l];
        for v in ls.iter() {
            for (k, c) in labels(l, v).into_iter().enumerate() {
                codes[k].push(c);
            }
        }
        assert_eq!(codes.concat(), g("labels"), "{case} re{l} levels");
    }
    near(
        &format!("{case} fitted"),
        &by_columns(&m["fitted"]),
        &f("fitted"),
    );
    near(
        &format!("{case} residuals"),
        &by_columns(&m["residuals"]),
        &f("residuals"),
    );
}

#[test]
fn weighted_one_level() {
    let v = fixture(RW, "orth.v");
    let mut calls = 0;
    let m = weighted(
        "fit.lme",
        &w_orth(),
        "distance",
        &["age", "Sex"],
        random(s("Subject"), &[]),
        &v,
        &mut calls,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(text(&m["method"]), ["ML"]);
    against_weighted("w.orth", &m, &int_label);
}

#[test]
fn weighted_nested_levels_with_a_negative_covariate() {
    // v = nitro − 0.3 is negative for nitro 0 and 0.2: varFixed takes |v|
    // (D296).
    let v = fixture(RW, "oats.v");
    assert!(v.iter().any(|x| *x < 0.0));
    let mut calls = 0;
    let m = weighted(
        "fit.lme",
        &w_oats(),
        "yield",
        &["nitro"],
        random(strs(&["Block", "Variety"]), &[]),
        &v,
        &mut calls,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    against_weighted("w.oats", &m, &oats_label);
}

#[test]
fn weighted_random_slope() {
    let v = fixture(RW, "orth.v10");
    let mut calls = 0;
    let m = weighted(
        "fit.lme",
        &w_orth(),
        "distance",
        &["age"],
        random(s("Subject"), &["age"]),
        &v,
        &mut calls,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    against_weighted("w.slope", &m, &int_label);
}

#[test]
fn weighted_first_pql_fit_of_bacteria() {
    // glmmPQL's first linear mixed fit: z and invwt from glm's start.
    let v = fixture(RW, "bact.invwt");
    let mut calls = 0;
    let t = std::time::Instant::now();
    let m = weighted(
        "fit.glmm",
        &w_bact(),
        "z",
        &["trt", "week2"],
        random(s("ID"), &[]),
        &v,
        &mut calls,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    eprintln!(
        "RFC-0023 §S11 2: bacteria's weighted fit, 220 rows, 50 groups: {:?}, {calls} calls",
        t.elapsed()
    );
    assert_eq!(
        text(&m["names"]),
        ["(intercept)", "trt.drug+", "trt.placebo", "week2"]
    );
    against_weighted("w.bact", &m, &int_label);
}

#[test]
fn weighted_refusals_name_the_word_and_share_the_count() {
    let v = fixture(RW, "orth.v");
    let r = || random(s("Subject"), &[]);
    let mut calls = 0;
    let e = weighted("fit.glmm", &w_orth(), "nope", &["age"], r(), &v, &mut calls)
        .err()
        .unwrap_or_else(|| panic!("answered"));
    assert_eq!(
        e,
        "FIT.GLMM: E101 response is outside fit.glmm's domain: no column \"nope\""
    );
    // A count already near the cap is the caller's, shared.
    let mut calls = super::CALL_CAP - 3;
    let e = weighted(
        "fit.glmm",
        &w_orth(),
        "distance",
        &["age"],
        r(),
        &v,
        &mut calls,
    )
    .err()
    .unwrap_or_else(|| panic!("answered"));
    assert_eq!(
        e,
        "FIT.GLMM: E111 the count of objective calls exceeds its cap of 10000000"
    );
    // v = 0 makes the weight ∞, where R's optim stops on its first value.
    let mut zero = v.clone();
    zero[5] = 0.0;
    let mut calls = 0;
    let e = weighted(
        "fit.glmm",
        &w_orth(),
        "distance",
        &["age"],
        r(),
        &zero,
        &mut calls,
    )
    .err()
    .unwrap_or_else(|| panic!("answered"));
    assert!(e.starts_with("FIT.GLMM: E114"), "{e}");
    assert!(e.contains("the variance weights"), "{e}");
}

#[test]
fn fit_lme_counts_from_a_fresh_count() {
    // fit.lme's own fit is unchanged by the shared count: the same answer
    // through the word and through `fit` with a fresh count.
    let via_word = lme(
        &orth(),
        "distance",
        &["age"],
        random(s("Subject"), &["age"]),
        ml(),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let o = super::read_opts(&ml()).unwrap_or_else(|e| panic!("{}", e.0));
    let mut calls = 0;
    let direct = super::fit(
        "fit.lme",
        [
            &orth(),
            &s("distance"),
            &strs(&["age"]),
            &random(s("Subject"), &["age"]),
        ],
        &o,
        None,
        &mut calls,
    )
    .unwrap_or_else(|e| panic!("{}", e.0));
    assert_eq!(
        BundValue::map(via_word).display(),
        BundValue::map(direct.map).display()
    );
    assert!(calls > 0);
}
