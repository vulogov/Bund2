//! RFC-0023 M2: `fit.glmm` against R 4.6.2's MASS 7.3-66 `glmmPQL` with
//! `nlme` 3.1-171 (criterion 4, `fixtures/glmm_r.txt`, written by
//! `glmm.R`), and its refusals (criterion 5). No test runs R.

use std::collections::BTreeMap;

use bund2_api::Vm as _;
use bund2_value::{BundValue, NONE};

use crate::biomath::optim::minimise::CALL_CAP;
use crate::biomath::testkit::{fixture, run_on};

const R: &str = include_str!("../../fixtures/glmm_r.txt");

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

fn levels_of(key: &str) -> Vec<String> {
    let head = format!("# {key} levels: ");
    let line = R
        .lines()
        .find(|l| l.starts_with(&head))
        .unwrap_or_else(|| panic!("{key} has no levels line"));
    line[head.len()..]
        .trim_end()
        .split(" | ")
        .map(str::to_string)
        .collect()
}

/// A factor column and its levels, from the fixture's codes.
fn factor(key: &str) -> (BundValue, BundValue) {
    let ls = levels_of(key);
    let cells = BundValue::list(
        fixture(R, key)
            .iter()
            .map(|c| s(&ls[*c as usize - 1]))
            .collect(),
    );
    (cells, BundValue::list(ls.iter().map(|l| s(l)).collect()))
}

fn bact() -> BundValue {
    let f = |k: &str| fixture(R, &format!("bact.{k}"));
    let (trt, tl) = factor("bact.trt");
    frame(
        vec![
            ("y", floats(&f("y"))),
            ("week2", floats(&f("week2"))),
            ("trt", trt),
            ("ID", ints(&f("ID"))),
        ],
        vec![("trt", tl)],
    )
}

fn bagg() -> BundValue {
    let f = |k: &str| fixture(R, &format!("bagg.{k}"));
    let (trt, tl) = factor("bagg.trt");
    frame(
        vec![
            ("p", floats(&f("p"))),
            ("n", floats(&f("n"))),
            ("week2", floats(&f("week2"))),
            ("trt", trt),
            ("ID", ints(&f("ID"))),
        ],
        vec![("trt", tl)],
    )
}

fn epil() -> BundValue {
    let f = |k: &str| fixture(R, &format!("epil.{k}"));
    let (trt, tl) = factor("epil.trt");
    frame(
        vec![
            ("y", floats(&f("y"))),
            ("lbase", floats(&f("lbase"))),
            ("trt", trt),
            ("lage", floats(&f("lage"))),
            ("V4", floats(&f("V4"))),
            ("subject", ints(&f("subject"))),
            ("lb4", floats(&f("lb4"))),
        ],
        vec![("trt", tl)],
    )
}

fn neg() -> BundValue {
    let f = |k: &str| fixture(R, &format!("neg.{k}"));
    frame(
        vec![
            ("y", floats(&f("y"))),
            ("x", floats(&f("x"))),
            ("id", ints(&f("id"))),
        ],
        vec![],
    )
}

fn random(group: &str, terms: &[&str]) -> BundValue {
    map(vec![("groups", s(group)), ("terms", strs(terms))])
}

/// The fixed terms as a LIST, an inner slice an interaction.
fn terms(ts: &[&[&str]]) -> BundValue {
    BundValue::list(
        ts.iter()
            .map(|t| match t {
                [one] => s(one),
                many => strs(many),
            })
            .collect(),
    )
}

/// `fit.glmm`: the answer, or the refusal.
fn glmm(
    f: &BundValue,
    y: &str,
    fixed: BundValue,
    random: BundValue,
    opts: BundValue,
) -> Result<BTreeMap<String, BundValue>, String> {
    let mut i = run_on(&[f.clone(), s(y), fixed, random, opts], None, "fit.glmm")?;
    let v = i.pull().ok_or("an empty stack")?;
    Ok(v.as_map().ok_or(format!("{v:?}"))?.clone())
}

fn refused(f: &BundValue, y: &str, fixed: BundValue, random: BundValue, opts: BundValue) -> String {
    match glmm(f, y, fixed, random, opts) {
        Ok(m) => panic!("answered {m:?}"),
        Err(e) => e,
    }
}

fn boolean(v: &BundValue) -> Option<bool> {
    match v.unboxed() {
        BundValue::Bool(b, _) => Some(*b),
        _ => None,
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

/// The worst agreement of `got` with R's `want` in the criteria's preamble
/// form: the least ε with |a − b| ≤ ε·|b| + ε·s, s the largest |b|.
fn worst(what: &str, got: &[f64], want: &[f64]) -> f64 {
    assert_eq!(got.len(), want.len(), "{what}: {got:?} against {want:?}");
    let s = want.iter().fold(0.0f64, |m, w| m.max(w.abs()));
    got.iter()
        .zip(want)
        .map(|(g, w)| {
            let d = (g - w).abs();
            if d == 0.0 { 0.0 } else { d / (w.abs() + s) }
        })
        .fold(0.0, f64::max)
}

/// Criterion 4's tolerance.
const TOL: f64 = 1e-5;

/// Criterion 4's keys against R's `case`; answers the case's worst
/// agreement over its keys in the preamble form.
fn against_r(case: &str, m: &BTreeMap<String, BundValue>, family: &str, link: &str) -> f64 {
    let f = |k: &str| fixture(R, &format!("{case}.{k}"));
    let mut seen: Vec<(String, f64)> = Vec::new();
    let mut check = |k: &str, got: &[f64], want: &[f64]| {
        let e = worst(&format!("{case} {k}"), got, want);
        assert!(e <= TOL, "{case} {k}: {e:e} beyond {TOL:e}");
        seen.push((k.to_string(), e));
    };
    for k in ["coef", "se", "sigma", "mu"] {
        check(k, &nums(&m[k]), &f(k));
    }
    check("vcov", &by_columns(&m["vcov"]), &f("vcov"));
    check("fitted", &by_columns(&m["fitted"]), &f("fitted"));
    check("residuals", &by_columns(&m["residuals"]), &f("residuals"));
    let levels = m["random"].as_list().unwrap_or_else(|| panic!("random"));
    for (i, lv) in levels.iter().enumerate() {
        let l = i + 1;
        let lm = lv.as_map().unwrap_or_else(|| panic!("level {l}"));
        let g = |k: &str| fixture(R, &format!("{case}.re{l}.{k}"));
        check(&format!("re{l}.sd"), &nums(&lm["sd"]), &g("sd"));
        check(
            &format!("re{l}.effects"),
            &by_columns(&lm["effects"]),
            &g("effects"),
        );
        for (a, b) in by_columns(&lm["corr"]).iter().zip(g("corr")) {
            assert!((a - b).abs() <= TOL, "{case} re{l} corr: {a} against {b}");
        }
        let codes: Vec<f64> = nums(&lm["levels"]);
        assert_eq!(codes, g("labels"), "{case} re{l} levels");
    }
    assert_eq!(nums(&m["df"]), f("df"), "{case} df");
    assert_eq!(nums(&m["df.loglik"]), f("dfloglik"), "{case} df.loglik");
    assert_eq!(nums(&m["n"]), f("n"), "{case} n");
    assert_eq!(nums(&m["ngroups"]), f("ngroups"), "{case} ngroups");
    for k in ["loglik", "aic", "bic"] {
        assert!(m[k].dt() == NONE, "{case} {k}: {:?}", m[k]);
    }
    assert_eq!(m["family"].as_str().as_deref(), Some(family));
    assert_eq!(m["link"].as_str().as_deref(), Some(link));
    assert_eq!(m["method"].as_str().as_deref(), Some("ML"));
    // converged, exactly: R stopped on its test within niter 10.
    let ratio = f("ratio");
    let r_converged = ratio.last().is_some_and(|r| *r < 1e-6);
    assert_eq!(
        boolean(&m["converged"]),
        Some(r_converged),
        "{case} converged"
    );
    // pql.iterations, exactly, where §S11 1 admits the count: R's ratio
    // at the stopping iteration below 10⁻⁶·10⁻⁰·⁵ and the one before above
    // 10⁻⁶·10⁰·⁵.
    let n = ratio.len();
    let admitted =
        n >= 2 && ratio[n - 1] < 1e-6 * 10f64.powf(-0.5) && ratio[n - 2] > 1e-6 * 10f64.powf(0.5);
    if admitted {
        assert_eq!(
            nums(&m["pql.iterations"]),
            f("iter"),
            "{case} pql.iterations"
        );
    }
    let (k, e) = seen
        .iter()
        .cloned()
        .fold((String::new(), 0.0), |a, b| if b.1 > a.1 { b } else { a });
    println!(
        "{case}: worst {e:.2e} at {k}; pql.iterations {} against R's {} (admitted: \
         {admitted})",
        nums(&m["pql.iterations"])[0],
        f("iter")[0]
    );
    e
}

fn opts(kv: Vec<(&str, BundValue)>) -> BundValue {
    map(kv)
}

/// §S11 4: the start's z and W against R's `fit0`.
fn start_against_r(
    case: &str,
    f: &BundValue,
    y: &str,
    fixed: BundValue,
    random: BundValue,
    o: BundValue,
    tol: f64,
) {
    let o = super::read_opts(&o).unwrap_or_else(|e| panic!("{}", e.0));
    let (_, start) =
        super::begin([f, &s(y), &fixed, &random], &o).unwrap_or_else(|e| panic!("{}", e.0));
    for (k, got) in [("z", &start.z), ("w", &start.w)] {
        let want = fixture(R, &format!("{case}.start.{k}"));
        let e = worst(&format!("{case} start.{k}"), got, &want);
        assert!(e <= tol, "{case} start.{k}: {e:e} beyond {tol:e}");
    }
}

fn bact_fixed() -> BundValue {
    terms(&[&["trt"], &["week2"]])
}

#[test]
fn bacteria_logit() {
    let m = glmm(&bact(), "y", bact_fixed(), random("ID", &[]), opts(vec![]))
        .unwrap_or_else(|e| panic!("{e}"));
    against_r("g.bact", &m, "binomial", "logit");
    start_against_r(
        "g.bact",
        &bact(),
        "y",
        bact_fixed(),
        random("ID", &[]),
        opts(vec![]),
        1e-10,
    );
}

#[test]
fn bacteria_probit() {
    let o = || opts(vec![("link", s("probit"))]);
    let m =
        glmm(&bact(), "y", bact_fixed(), random("ID", &[]), o()).unwrap_or_else(|e| panic!("{e}"));
    against_r("g.probit", &m, "binomial", "probit");
    // §S3: probit's arithmetic agrees with R's to rounding, not bit for
    // bit, so its start is held to criterion 4's tolerance.
    start_against_r(
        "g.probit",
        &bact(),
        "y",
        bact_fixed(),
        random("ID", &[]),
        o(),
        TOL,
    );
}

fn epil_fixed() -> BundValue {
    terms(&[&["lbase"], &["trt"], &["lage"], &["V4"], &["lbase", "trt"]])
}

#[test]
fn epil_poisson() {
    let o = || opts(vec![("family", s("poisson"))]);
    let t = std::time::Instant::now();
    let m = glmm(&epil(), "y", epil_fixed(), random("subject", &[]), o())
        .unwrap_or_else(|e| panic!("{e}"));
    // §S11 2: the time the whole PQL fit takes, printed, not asserted.
    println!(
        "g.epil: {} PQL fits in {:.1} ms",
        nums(&m["pql.iterations"])[0],
        t.elapsed().as_secs_f64() * 1e3
    );
    against_r("g.epil", &m, "poisson", "log");
    start_against_r(
        "g.epil",
        &epil(),
        "y",
        epil_fixed(),
        random("subject", &[]),
        o(),
        1e-10,
    );
}

#[test]
fn binomial_trials_as_weights() {
    let o = || opts(vec![("weights", s("n"))]);
    let m =
        glmm(&bagg(), "p", bact_fixed(), random("ID", &[]), o()).unwrap_or_else(|e| panic!("{e}"));
    against_r("g.trials", &m, "binomial", "logit");
    start_against_r(
        "g.trials",
        &bagg(),
        "p",
        bact_fixed(),
        random("ID", &[]),
        o(),
        1e-10,
    );
}

#[test]
fn poisson_with_an_offset() {
    let fixed = || terms(&[&["trt"], &["lage"], &["V4"]]);
    let o = || opts(vec![("family", s("poisson")), ("offset", s("lb4"))]);
    let m =
        glmm(&epil(), "y", fixed(), random("subject", &[]), o()).unwrap_or_else(|e| panic!("{e}"));
    against_r("g.offset", &m, "poisson", "log");
    start_against_r(
        "g.offset",
        &epil(),
        "y",
        fixed(),
        random("subject", &[]),
        o(),
        1e-10,
    );
    // With an offset, fitted + residuals is not z (glmmPQL.R:113).
    let fitted = by_columns(&m["fitted"]);
    let resid = by_columns(&m["residuals"]);
    let lb4 = fixture(R, "epil.lb4");
    let n = lb4.len();
    for i in 0..n {
        let z_inner = fitted[n + i] + resid[n + i] - lb4[i];
        let z_outer = fitted[i] + resid[i] - lb4[i];
        assert!((z_inner - z_outer).abs() <= 1e-9 * z_inner.abs().max(1.0));
    }
}

#[test]
fn bacteria_random_slope() {
    let m = glmm(
        &bact(),
        "y",
        bact_fixed(),
        random("ID", &["week2"]),
        opts(vec![]),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    against_r("g.slope", &m, "binomial", "logit");
}

#[test]
fn a_negative_working_weight_is_fitted_by_its_absolute_root() {
    // R's updates reach μ > 1 under the binomial's log link, so W < 0,
    // which varFixed takes by √|W| (D296).
    assert!(fixture(R, "g.neg.wmin")[0] < 0.0);
    let o = || opts(vec![("link", s("log"))]);
    let fixed = || terms(&[&["x"]]);
    let m = glmm(&neg(), "y", fixed(), random("id", &[]), o()).unwrap_or_else(|e| panic!("{e}"));
    against_r("g.neg", &m, "binomial", "log");
    assert!(nums(&m["mu"]).iter().any(|mu| *mu > 1.0));
    start_against_r("g.neg", &neg(), "y", fixed(), random("id", &[]), o(), 1e-10);
}

#[test]
fn the_dot_form_takes_its_options_from_the_workbench() {
    let mut i = run_on(
        &[bact(), s("y"), bact_fixed(), random("ID", &[])],
        Some(&opts(vec![("niter", BundValue::int(1))])),
        "fit.glmm.",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert!(i.pull().is_none(), "the form leaves nothing on the stack");
    let v = i.pull_workbench().unwrap_or_else(|| panic!("no answer"));
    let m = v.as_map().unwrap_or_else(|| panic!("{v:?}"));
    assert_eq!(nums(&m["pql.iterations"]), [1.0]);
}

fn e101(op: &str, t: &str) -> String {
    format!("FIT.GLMM: E101 {op} is outside fit.glmm's domain: {t}")
}

#[test]
fn refusals_pinned() {
    let r = |o: BundValue| refused(&bact(), "y", bact_fixed(), random("ID", &[]), o);
    assert_eq!(
        r(opts(vec![("family", s("gamma"))])),
        e101("family", "\"gamma\"")
    );
    assert_eq!(
        r(opts(vec![("link", s("identity"))])),
        e101("link", "\"identity\": not a binomial link")
    );
    assert_eq!(
        r(opts(vec![("family", s("poisson")), ("link", s("logit"))])),
        e101("link", "\"logit\": not a poisson link")
    );
    assert_eq!(
        r(opts(vec![("method", s("ml"))])),
        e101("method", "\"ml\": PQL fits by ML")
    );
    assert_eq!(
        r(opts(vec![("niter", BundValue::int(0))])),
        e101("niter", "0")
    );
    assert_eq!(
        r(opts(vec![("bogus", BundValue::int(0))])),
        e101("opts", "an unknown key \"bogus\"")
    );
    // niter·niter.em above CALL_CAP, before any work.
    assert_eq!(
        r(opts(vec![
            ("niter", BundValue::int(10_000)),
            ("niter.em", BundValue::int(10_000)),
        ])),
        format!(
            "FIT.GLMM: E111 10000 PQL iterations of 10000 EM iterations exceeds its cap \
             of {CALL_CAP}"
        )
    );
}

#[test]
fn a_none_in_a_used_column_is_refused_under_refuse() {
    let f = |k: &str| fixture(R, &format!("bact.{k}"));
    let (trt, tl) = factor("bact.trt");
    let mut y: Vec<BundValue> = f("y").iter().map(|x| BundValue::float(*x)).collect();
    y[4] = BundValue::none();
    let frame = frame(
        vec![
            ("y", BundValue::list(y)),
            ("week2", floats(&f("week2"))),
            ("trt", trt),
            ("ID", ints(&f("ID"))),
        ],
        vec![("trt", tl)],
    );
    assert_eq!(
        refused(&frame, "y", bact_fixed(), random("ID", &[]), opts(vec![])),
        e101("frame", "column \"y\" row 5 is none (na \"refuse\")")
    );
}

#[test]
fn a_separated_start_is_refused_as_fit_glm_refuses_it() {
    let x: Vec<f64> = (0..40).map(|i| f64::from(i) / 10.0).collect();
    let y: Vec<f64> = x.iter().map(|x| if *x > 2.0 { 1.0 } else { 0.0 }).collect();
    let g: Vec<f64> = (0..40).map(|i| f64::from(i % 5 + 1)).collect();
    let frame = frame(
        vec![("y", floats(&y)), ("x", floats(&x)), ("g", ints(&g))],
        vec![],
    );
    let e = refused(
        &frame,
        "y",
        terms(&[&["x"]]),
        random("g", &[]),
        opts(vec![]),
    );
    assert_eq!(
        e,
        "FIT.GLMM: E101 design is outside fit.glmm's domain: fitted probabilities \
         numerically 0 or 1: X separates y"
    );
}

#[test]
fn the_running_call_cap_counts_every_fit() {
    let o = super::read_opts(&opts(vec![])).unwrap_or_else(|e| panic!("{}", e.0));
    let f = bact();
    let (y, fixed, rnd) = (s("y"), bact_fixed(), random("ID", &[]));
    // The first fit makes some hundred calls; start the count just short
    // of the cap, as RFC-0022's samplers' tests lower theirs.
    let mut calls = CALL_CAP - 50;
    let e = super::fit([&f, &y, &fixed, &rnd], &o, &mut calls)
        .err()
        .unwrap_or_else(|| panic!("answered"));
    assert_eq!(
        e.0,
        format!("FIT.GLMM: E111 the count of objective calls exceeds its cap of {CALL_CAP}")
    );
    // With a fresh count the fit answers, and its calls span every fit.
    let mut calls = 0;
    let a =
        super::fit([&f, &y, &fixed, &rnd], &o, &mut calls).unwrap_or_else(|e| panic!("{}", e.0));
    let m = a.as_map().unwrap_or_else(|| panic!("{a:?}"));
    let last = nums(&m["evaluations"])[0];
    assert!(calls as f64 > last, "{calls} calls, {last} in the last fit");
}

#[test]
fn niter_one_answers_unconverged() {
    let m = glmm(
        &bact(),
        "y",
        bact_fixed(),
        random("ID", &[]),
        opts(vec![("niter", BundValue::int(1))]),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(boolean(&m["converged"]), Some(false));
    assert_eq!(nums(&m["pql.iterations"]), [1.0]);
    assert!(fixture(R, "g.bact.iter")[0] > 1.0);
}
