// SPDX-License-Identifier: GPL-2.0-or-later
// Ports nlme 3.1-171's lme.formula for the random-effects structure alone
// (R/lme.R:125-461): its sort by groups (:238-259), the check of the
// observations per group (:292-298), its optimiser call under
// lmeControl(opt = "optim") (:319-346), MEestimate's estimates (:685-740),
// the fitted values and residuals of fitted.lmeStruct (:2735-2770), and
// summary.lme's tTable (:2510-2530); and, for RFC-0023's fixed variance
// weights, varFixed's weights and constant (R/varFunc.R:199-240),
// recalc.varFunc (:166-172), recalc.modelStruct's order
// (R/modelStruct.R:78-85), logLik.reStruct's non-finite test
// (R/reStruct.R:279-282) and MEestimate's log-likelihood with the
// constant (R/lme.R:707-729). nlme is GPL (>= 2).

//! RFC-0022 §S2, §S3: `fit.lme` (`frame response fixed random opts --
//! fit`), a linear mixed-effects model as `nlme`'s `lme` fits it under
//! `lmeControl(opt = "optim", msTol = 1e-12)` [X3].
//!
//! **Operands** (§S2): `frame`, `response` and `fixed` are `model.matrix`'s
//! `frame`, `response` and `terms`, coded by the same functions; `random`
//! a MAP of `groups` (a STRING or a LIST of STRINGs, outermost first),
//! `terms` (a LIST in `model.matrix`'s form) and `intercept` (BOOL, true).
//! The rows are those with no NONE in any column the three parts read.
//!
//! **Options:** `method` (`"reml"`, the default, or `"ml"`), `na`
//! (`"refuse"` or `"omit"`), `intercept` (the fixed part's, true),
//! `maxit` (an INTEGER ≥ 1, 50), `reltol` (a positive number, 10⁻¹²),
//! `niter.em` (an INTEGER ≥ 0, 25). `weights` and `offset` are E101:
//! `lme` takes variance weights and refuses an offset, and Bund2's
//! `fit.lme` refuses both (RFC-0023 Y12).
//!
//! **Fixed variance weights** (RFC-0023 §S3 step 3) are an internal path,
//! for `fit.glmm`: `varFixed(~ v)`, each row's weight 1/√|v| carried with it
//! through the sort, the start and EM on the unweighted model, then no
//! decomposition, every objective call weighting the rows and adding the
//! constant Σ log of the weights.
//!
//! **The fit** (§S3) is `nlme`'s, step for step: the rows sorted by the
//! groups, the condensed model and its decomposition, the start and its EM
//! iterations, BFGS over the negated profiled log-likelihood, and the
//! estimates by backsolving (`lme/nlme.rs`, `lme/qr.rs`).
//!
//! **Refusals** (§S3): E101 for an operand, an option, fewer observations
//! than random effects in every innermost group, a random part with no
//! columns, and σ = 0; E106 for a design whose fixed part is rank
//! deficient, naming the first column `dqrdc2` pivots out, and for any
//! other singular backsolve; E110 at BFGS's `maxit`; E111 past `CAP`'s
//! cells, `K_CAP`'s variance parameters or `CALL_CAP`'s calls; E114 for a
//! gradient quotient or an answer that is not finite.

use std::collections::{BTreeMap, BTreeSet};

use bund2_api::{Error, Vm};
use bund2_value::{BOOL, BundValue, INTEGER, LIST, MAP, STRING};

use super::super::frame::check::{self, Frame, Kind};
use super::super::frame::opts::Missing;
use super::super::frame::render;
use super::super::infer::t_p;
use super::super::model::code::{self, CAP, Column};
use super::super::mva::{groups, opts_map, unknown};
use super::super::operand::{WIDTH, domain, operands};
use super::super::optim::minimise::{CALL_CAP, K_CAP, bfgs};
use super::super::optim::{count, positive};
use super::super::refuse::Refusal;

mod nlme;
mod qr;

/// The word, which [`fit_lme`] passes to the functions below; another
/// word reaching them passes its own (RFC-0023 §S3).
const W: &str = "fit.lme";

/// `lmeControl`'s `msMaxIter` and `niterEM`, and X3's `reltol`.
const MAXIT: u64 = 50;
const NITER_EM: u64 = 25;
const RELTOL: f64 = 1e-12;

/// `optim`'s `ndeps` (§S3 step 4).
const NDEPS: f64 = 1e-3;

/// The options.
pub(super) struct Opts {
    pub(super) reml: bool,
    pub(super) missing: Missing,
    pub(super) intercept: bool,
    pub(super) maxit: u64,
    pub(super) reltol: f64,
    pub(super) niter_em: u64,
}

impl Opts {
    /// `fit.lme`'s defaults: REML, `"refuse"`, an intercept, 50, 10⁻¹², 25.
    pub(super) fn defaults() -> Opts {
        Opts {
            reml: true,
            missing: Missing::Refuse,
            intercept: true,
            maxit: MAXIT,
            reltol: RELTOL,
            niter_em: NITER_EM,
        }
    }
}

fn read_opts(v: &BundValue) -> Result<Opts, Error> {
    let mut o = Opts::defaults();
    for (k, x) in opts_map(W, v)? {
        let bad = || domain(W, k, x.summary(WIDTH));
        let text = || x.as_str().filter(|_| x.dt() == STRING);
        match k.as_str() {
            "method" => {
                o.reml = match text().as_deref() {
                    Some("reml") => true,
                    Some("ml") => false,
                    _ => return Err(bad()),
                }
            }
            "na" => {
                o.missing = match text().as_deref() {
                    Some("refuse") => Missing::Refuse,
                    Some("omit") => Missing::Omit,
                    _ => return Err(bad()),
                }
            }
            "intercept" => o.intercept = boolean(W, k, x)?,
            "maxit" => o.maxit = count(W, k, x)?,
            "reltol" => o.reltol = positive(W, k, x)?,
            "niter.em" => {
                o.niter_em = match x.unboxed() {
                    BundValue::Int(i, _) if x.dt() == INTEGER && *i >= 0 => i.unsigned_abs(),
                    _ => return Err(bad()),
                }
            }
            "weights" | "offset" => {
                return Err(domain(
                    W,
                    k,
                    format!("{}: lme takes no {k}", x.summary(WIDTH)),
                ));
            }
            _ => return Err(unknown(W, k)),
        }
    }
    Ok(o)
}

pub(super) fn boolean(w: &str, key: &str, x: &BundValue) -> Result<bool, Error> {
    match x.unboxed() {
        BundValue::Bool(b, _) if x.dt() == BOOL => Ok(*b),
        _ => Err(domain(w, key, x.summary(WIDTH))),
    }
}

/// The random part.
struct Random {
    groups: Vec<String>,
    terms: Vec<Vec<String>>,
    intercept: bool,
}

fn read_random(w: &str, f: &Frame, v: &BundValue) -> Result<Random, Error> {
    let m = match v.as_map() {
        Some(m) if v.dt() == MAP => m,
        _ => return Err(domain(w, "random", v.summary(WIDTH))),
    };
    let mut groups_v = None;
    let mut terms = Vec::new();
    let mut intercept = true;
    for (k, x) in m {
        match k.as_str() {
            "groups" => groups_v = Some(x),
            "terms" => terms = code::read_terms_as(w, "random.terms", f, x)?,
            "intercept" => intercept = boolean(w, "random.intercept", x)?,
            _ => {
                return Err(domain(
                    w,
                    "random",
                    format!("an unknown key {}", render::text(k)),
                ));
            }
        }
    }
    let bad = |x: &BundValue| domain(w, "random.groups", x.summary(WIDTH));
    let Some(gv) = groups_v else {
        return Err(domain(w, "random", "no key \"groups\"".into()));
    };
    let names: Vec<String> = if gv.dt() == STRING {
        vec![gv.as_str().ok_or_else(|| bad(gv))?]
    } else if gv.dt() == LIST {
        let xs = gv.as_list().unwrap_or(&[]);
        if xs.is_empty() {
            return Err(bad(gv));
        }
        xs.iter()
            .map(|x| {
                x.as_str()
                    .filter(|_| x.dt() == STRING)
                    .ok_or_else(|| bad(x))
            })
            .collect::<Result<_, _>>()?
    } else {
        return Err(bad(gv));
    };
    for (i, n) in names.iter().enumerate() {
        if f.index(n).is_none() {
            return Err(domain(
                w,
                "random.groups",
                format!("no column {}", render::text(n)),
            ));
        }
        if names[..i].contains(n) {
            return Err(domain(
                w,
                "random.groups",
                format!("{} twice", render::text(n)),
            ));
        }
    }
    if !intercept && terms.is_empty() {
        return Err(domain(
            w,
            "random",
            "no columns, with no intercept and no terms".into(),
        ));
    }
    Ok(Random {
        groups: names,
        terms,
        intercept,
    })
}

/// A column's index, which an earlier step found.
fn index(w: &str, f: &Frame, n: &str) -> Result<usize, Error> {
    f.index(n).ok_or_else(|| {
        Error::internal(format!(
            "{w}: column {n:?} was found by an earlier step and is gone"
        ))
    })
}

/// Each term column's kind, refusing a STRING or a column of no kind as
/// `model.matrix` does, E101 naming `op`.
fn kinds_of(
    w: &str,
    f: &Frame,
    op: &str,
    terms: &[Vec<String>],
    kinds: &mut BTreeMap<String, Kind>,
) -> Result<(), Error> {
    for c in code::variable_order(terms) {
        let k = f.kind(index(w, f, &c)?);
        if matches!(k, Kind::Text | Kind::Unknown) {
            return Err(domain(
                w,
                op,
                format!("column {} is {}", render::text(&c), k.word()),
            ));
        }
        kinds.insert(c, k);
    }
    Ok(())
}

/// The columns of one part: each factor's used levels, a single-factor
/// term with one used level refused, the plan, and two columns of one name
/// refused, as `model.matrix` codes a design (RFC-0018 §S2).
fn columns_of(
    w: &str,
    f: &Frame,
    op: &str,
    terms: &[Vec<String>],
    kinds: &BTreeMap<String, Kind>,
    rows: &[usize],
    intercept: bool,
) -> Result<Vec<Column>, Error> {
    let mut used: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for c in code::variable_order(terms) {
        if kinds.get(&c) != Some(&Kind::Factor) {
            continue;
        }
        let cells = f.column(&c).unwrap_or(&[]);
        let seen: BTreeSet<String> = rows
            .iter()
            .filter_map(|&r| cells.get(r).and_then(BundValue::as_str))
            .collect();
        let all = f.levels.get(&c).cloned().unwrap_or_default();
        used.insert(c, all.into_iter().filter(|l| seen.contains(l)).collect());
    }
    for (t, members) in terms.iter().enumerate() {
        let [m] = members.as_slice() else { continue };
        if let Some(ls) = used.get(m)
            && ls.len() < 2
        {
            let level = ls.first().map_or("none".to_string(), |l| render::text(l));
            return Err(domain(
                w,
                op,
                format!(
                    "term {}, {}, has one used level, {level}",
                    t + 1,
                    render::text(m)
                ),
            ));
        }
    }
    let columns = code::plan(w, terms, kinds, &used, intercept)?;
    for (j, c) in columns.iter().enumerate() {
        if let Some(e) = columns
            .get(..j)
            .and_then(|b| b.iter().find(|e| e.name == c.name))
        {
            return Err(domain(
                w,
                op,
                format!(
                    "column name {} is both {} and {}",
                    render::text(&c.name),
                    e.source,
                    c.source
                ),
            ));
        }
    }
    Ok(columns)
}

/// A label as text, for a nested level's `outer/inner`.
fn label_text(v: &BundValue) -> String {
    match v.unboxed() {
        BundValue::Int(i, _) => i.to_string(),
        _ => v.as_str().unwrap_or_default(),
    }
}

/// The grouping of the sorted rows, outermost level first: each row's
/// group at each level, numbered in the sorted order, and each group's
/// label (a level's own label, joined `outer/inner` below the outermost).
struct Grouping {
    /// Per level, per sorted row, the group.
    of_row: Vec<Vec<usize>>,
    /// Per level, per group, its label.
    labels: Vec<Vec<BundValue>>,
}

fn grouping(codes: &[Vec<usize>], names: &[Vec<BundValue>], order: &[usize]) -> Grouping {
    let levels = codes.len();
    let mut of_row = vec![Vec::with_capacity(order.len()); levels];
    let mut labels: Vec<Vec<BundValue>> = vec![Vec::new(); levels];
    for l in 0..levels {
        let mut last: Option<Vec<usize>> = None;
        let mut g = 0usize;
        for &r in order {
            let key: Vec<usize> = (0..=l).map(|k| codes[k][r]).collect();
            if last.as_ref() != Some(&key) {
                if last.is_some() {
                    g += 1;
                }
                let label = if l == 0 {
                    names[0][key[0]].clone()
                } else {
                    let parts: Vec<String> =
                        (0..=l).map(|k| label_text(&names[k][key[k]])).collect();
                    BundValue::str(parts.join("/"))
                };
                labels[l].push(label);
                last = Some(key);
            }
            of_row[l].push(g);
        }
    }
    Grouping { of_row, labels }
}

/// Every value finite, or E114 naming it (B12).
pub(super) fn finite(w: &str, what: &str, xs: &[f64]) -> Result<(), Error> {
    if xs.iter().all(|x| x.is_finite()) {
        Ok(())
    } else {
        Err(Refusal::Overflow {
            expression: what.into(),
        }
        .error(w))
    }
}

fn floats(xs: &[f64]) -> BundValue {
    BundValue::list(xs.iter().map(|x| BundValue::float(*x)).collect())
}

fn strings(xs: &[String]) -> BundValue {
    BundValue::list(xs.iter().map(|x| BundValue::str(x.clone())).collect())
}

fn int(n: usize) -> BundValue {
    BundValue::int(i64::try_from(n).unwrap_or(i64::MAX))
}

fn count_of(n: u64) -> BundValue {
    BundValue::int(i64::try_from(n).unwrap_or(i64::MAX))
}

/// A MATRIX from `rows × cols` values, row-major.
fn matrix(rows: usize, cols: usize, at: impl Fn(usize, usize) -> f64) -> BundValue {
    BundValue::matrix(
        (0..rows)
            .map(|r| (0..cols).map(|c| BundValue::float(at(r, c))).collect())
            .collect(),
    )
}

/// σ = 0: an exact fit (`internal_EM`'s "Overfitted model!").
fn overfitted(w: &str) -> Error {
    domain(
        w,
        "response",
        "an exact fit: the residual standard deviation is 0".into(),
    )
}

/// E106 for a singular backsolve: at the fixed level, naming the first
/// column `dqrdc2` pivoted out.
fn singular(
    w: &str,
    level: usize,
    fixed: usize,
    pivot: &[usize],
    rank: usize,
    names: &[String],
) -> Error {
    if level == fixed
        && let Some(name) = pivot.get(rank).and_then(|&c| names.get(c))
    {
        return Refusal::SingularColumn {
            column: render::text(name),
        }
        .error(w);
    }
    Refusal::Singular.error(w)
}

/// `fit.lme` (`frame response fixed random opts -- fit`).
pub(crate) fn fit_lme(vm: &mut dyn Vm) -> Result<(), Error> {
    let v = operands(vm, W, 5)?;
    let [frame_v, response_v, fixed_v, random_v, opts_v] = v.as_slice() else {
        return Err(Error::internal(format!(
            "{W}: five operands were pulled and {} are held",
            v.len()
        )));
    };
    let o = read_opts(opts_v)?;
    let mut calls: u64 = 0;
    let answer = fit(
        W,
        [frame_v, response_v, fixed_v, random_v],
        &o,
        None,
        &mut calls,
    )?;
    vm.push(BundValue::map(answer.map));
    Ok(())
}

/// The fit of `fit.lme`'s four operands under `o`, every refusal naming
/// `w`. `covariate`, when given, is `varFixed`'s covariate v for each of
/// the frame's rows, the rows weighted by 1/√|v| (RFC-0023 §S3 step 3);
/// `calls` counts the EM iterations and objective calls against
/// `CALL_CAP`, so that a caller fitting repeatedly shares one count.
fn fit(
    w: &str,
    ops: [&BundValue; 4],
    o: &Opts,
    covariate: Option<&[f64]>,
    calls: &mut u64,
) -> Result<Answer, Error> {
    let m = prepare(w, ops, o, Prior::default())?;
    let v = match covariate {
        None => None,
        Some(v) => Some(
            m.rows
                .iter()
                .map(|&r| {
                    v.get(r).copied().ok_or_else(|| {
                        Error::internal(format!(
                            "{w}: the variance covariate has {} rows and the frame row {} \
                             was kept",
                            v.len(),
                            r + 1
                        ))
                    })
                })
                .collect::<Result<Vec<f64>, Error>>()?,
        ),
    };
    m.run(w, o, &m.y, v.as_deref(), calls)
}

/// The prior weights' and offset's columns `fit.glmm` names (RFC-0023 §S2),
/// read as `model.matrix` reads them; `fit.lme` names neither.
#[derive(Default)]
pub(super) struct Prior<'a> {
    pub(super) weights: Option<&'a str>,
    pub(super) offset: Option<&'a str>,
}

/// The model of `fit.lme`'s four operands, coded once, its rows in the
/// frame's order: what each fit of it reads (RFC-0023 §S3 step 1).
pub(super) struct Model {
    /// The kept rows' indices in the frame.
    rows: Vec<usize>,
    pub(super) n: usize,
    p: usize,
    q: usize,
    levels: usize,
    x: Vec<Vec<f64>>,
    z: Vec<Vec<f64>>,
    /// The response column.
    pub(super) y: Vec<f64>,
    /// The prior weights, 1 where `Prior` names none.
    pub(super) weights: Vec<f64>,
    /// The offset, 0 where `Prior` names none.
    pub(super) offset: Vec<f64>,
    order: Vec<usize>,
    grp: Grouping,
    pub(super) xnames: Vec<String>,
    znames: Vec<String>,
    groups: Vec<String>,
}

impl Model {
    /// The fixed part's cells, row by row.
    pub(super) fn fixed(&self) -> &[Vec<f64>] {
        &self.x
    }

    /// The frame's 1-based row number of kept row `i`.
    pub(super) fn frame_row(&self, i: usize) -> usize {
        self.rows.get(i).map_or(0, |r| r + 1)
    }
}

/// Read and code the operands under `o`, every refusal naming `w`.
pub(super) fn prepare(
    w: &str,
    [frame_v, response_v, fixed_v, random_v]: [&BundValue; 4],
    o: &Opts,
    prior: Prior,
) -> Result<Model, Error> {
    let f = check::check(w, "frame", frame_v)?;
    // The response, as model.matrix reads it.
    let response = match response_v.as_str() {
        Some(s) if response_v.dt() == STRING => s,
        _ => return Err(domain(w, "response", response_v.summary(WIDTH))),
    };
    let ri = f.index(&response).ok_or_else(|| {
        domain(
            w,
            "response",
            format!("no column {}", render::text(&response)),
        )
    })?;
    let fixed = code::read_terms_as(w, "fixed", &f, fixed_v)?;
    if !o.intercept && fixed.is_empty() {
        return Err(domain(
            w,
            "fixed",
            "no columns, with no intercept and no terms".into(),
        ));
    }
    let random = read_random(w, &f, random_v)?;
    for (op, terms) in [("fixed", &fixed), ("random.terms", &random.terms)] {
        if let Some(t) = terms.iter().position(|t| t.contains(&response)) {
            return Err(domain(
                w,
                op,
                format!(
                    "term {} reads the response {}",
                    t + 1,
                    render::text(&response)
                ),
            ));
        }
    }
    let rk = f.kind(ri);
    if !matches!(rk, Kind::Numeric | Kind::Logical) {
        return Err(domain(
            w,
            "response",
            format!("column {} is {}", render::text(&response), rk.word()),
        ));
    }
    let mut kinds: BTreeMap<String, Kind> = BTreeMap::new();
    kinds_of(w, &f, "fixed", &fixed, &mut kinds)?;
    kinds_of(w, &f, "random.terms", &random.terms, &mut kinds)?;
    let wi = prior_column(w, &f, "weights", prior.weights, &response)?;
    let oi = prior_column(w, &f, "offset", prior.offset, &response)?;
    if let (Some(a), Some(b)) = (prior.weights, prior.offset)
        && a == b
    {
        return Err(domain(
            w,
            "offset",
            format!("{} names the column weights names", render::text(b)),
        ));
    }
    // The rows: no NONE in any column the three parts, the weights and the
    // offset read.
    let mut reads = vec![ri];
    for c in code::variable_order(&fixed)
        .iter()
        .chain(code::variable_order(&random.terms).iter())
        .chain(random.groups.iter())
    {
        let i = index(w, &f, c)?;
        if !reads.contains(&i) {
            reads.push(i);
        }
    }
    for i in [wi, oi].into_iter().flatten() {
        if !reads.contains(&i) {
            reads.push(i);
        }
    }
    let rows = code::kept(w, &f, &reads, o.missing)?;
    if rows.is_empty() {
        return Err(domain(w, "frame", "no rows".into()));
    }
    let n = rows.len();
    let column_values = |i: Option<usize>, default: f64| -> Result<Vec<f64>, Error> {
        rows.iter()
            .map(|&r| match i {
                Some(i) => f
                    .cols
                    .get(i)
                    .and_then(|c| c.get(r))
                    .map_or(Ok(default), code::cell_value),
                None => Ok(default),
            })
            .collect()
    };
    let prior_weights = column_values(wi, 1.0)?;
    let offset = column_values(oi, 0.0)?;
    // model.matrix's refusal of a weight ≤ 0 (model/code.rs).
    if let Some(i) = prior_weights.iter().position(|x| *x <= 0.0) {
        let aside = if prior_weights[i] == 0.0 {
            "; frame.filter sets a row aside"
        } else {
            ""
        };
        return Err(domain(
            w,
            "weights",
            format!(
                "row {} is {}{aside}",
                rows[i] + 1,
                BundValue::float(prior_weights[i]).summary(WIDTH)
            ),
        ));
    }
    // The groups, each read as RFC-0020's `groups` reads labels.
    let mut codes = Vec::with_capacity(random.groups.len());
    let mut names = Vec::with_capacity(random.groups.len());
    for g in &random.groups {
        let cells = f.column(g).unwrap_or(&[]);
        let labels: Vec<BundValue> = rows
            .iter()
            .map(|&r| cells.get(r).cloned().unwrap_or_else(BundValue::none))
            .collect();
        let (c, ls) = groups(w, "random.groups", "the rows", &BundValue::list(labels), n)?;
        codes.push(c);
        names.push(ls);
    }
    let xcols = columns_of(w, &f, "fixed", &fixed, &kinds, &rows, o.intercept)?;
    let zcols = columns_of(
        w,
        &f,
        "random.terms",
        &random.terms,
        &kinds,
        &rows,
        random.intercept,
    )?;
    let (p, q, levels) = (xcols.len(), zcols.len(), random.groups.len());
    if n <= p {
        return Err(domain(
            w,
            "frame",
            format!("{n} observations for {p} coefficients"),
        ));
    }
    if (n as u64).saturating_mul((p + q) as u64) > CAP {
        return Err(Refusal::Cap {
            what: "the designs' cells".into(),
            cap: CAP,
        }
        .error(w));
    }
    let npar = levels * q * (q + 1) / 2;
    if npar as u64 > K_CAP {
        return Err(Refusal::Cap {
            what: format!("{npar} variance parameters"),
            cap: K_CAP,
        }
        .error(w));
    }
    if o.niter_em > CALL_CAP {
        return Err(Refusal::Cap {
            what: format!("{} EM iterations", o.niter_em),
            cap: CALL_CAP,
        }
        .error(w));
    }
    let x = code::cells(w, &f, &xcols, &rows)?;
    let z = code::cells(w, &f, &zcols, &rows)?;
    let yv: Vec<f64> = rows
        .iter()
        .map(|&r| {
            f.cols
                .get(ri)
                .and_then(|c| c.get(r))
                .map_or(Ok(0.0), code::cell_value)
        })
        .collect::<Result<_, _>>()?;
    // The sort (lme.R:246): by the groups, outermost first, stable.
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| {
        codes
            .iter()
            .map(|c| c[a].cmp(&c[b]))
            .find(|o| o.is_ne())
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let grp = grouping(&codes, &names, &order);
    Ok(Model {
        rows,
        n,
        p,
        q,
        levels,
        x,
        z,
        y: yv,
        weights: prior_weights,
        offset,
        order,
        grp,
        xnames: xcols.iter().map(|c| c.name.clone()).collect(),
        znames: zcols.iter().map(|c| c.name.clone()).collect(),
        groups: random.groups,
    })
}

/// A prior column `fit.glmm` names: a numeric column other than the
/// response, E101 naming `key` (RFC-0023 §S2, as `model.matrix` reads it).
fn prior_column(
    w: &str,
    f: &Frame,
    key: &str,
    name: Option<&str>,
    response: &str,
) -> Result<Option<usize>, Error> {
    let Some(name) = name else { return Ok(None) };
    let Some(i) = f.index(name) else {
        return Err(domain(w, key, format!("no column {}", render::text(name))));
    };
    if name == response {
        return Err(domain(
            w,
            key,
            format!("{} is the response", render::text(name)),
        ));
    }
    let k = f.kind(i);
    if k != Kind::Numeric {
        return Err(domain(
            w,
            key,
            format!("column {} is {}", render::text(name), k.word()),
        ));
    }
    Ok(Some(i))
}

impl Model {
    /// One fit of `y`, a value for each kept row, under `o`; `covariate`,
    /// when given, is `varFixed`'s v for each kept row, the rows weighted by
    /// 1/√|v| (RFC-0023 §S3 step 3); `calls` counts the EM iterations and
    /// objective calls against `CALL_CAP`, so that a caller fitting
    /// repeatedly shares one count.
    pub(super) fn run(
        &self,
        w: &str,
        o: &Opts,
        y: &[f64],
        covariate: Option<&[f64]>,
        calls: &mut u64,
    ) -> Result<Answer, Error> {
        if y.len() != self.n || covariate.is_some_and(|v| v.len() != self.n) {
            return Err(Error::internal(format!(
                "{w}: a fit of {} rows was given a response or covariate of another length",
                self.n
            )));
        }
        // varFixed's weights, each row's carried with it (varFunc.R:236-238).
        let weights: Option<Vec<f64>> =
            covariate.map(|v| v.iter().map(|c| 1.0 / c.abs().sqrt()).collect());
        if let Some(wv) = &weights {
            finite(w, "the variance weights", wv)?;
        }
        let fit = Fit {
            word: w,
            n: self.n,
            p: self.p,
            q: self.q,
            levels: self.levels,
            reml: o.reml,
            x: &self.x,
            z: &self.z,
            y,
            weights: weights.as_deref(),
            order: &self.order,
            grp: &self.grp,
            xnames: self.xnames.clone(),
            znames: self.znames.clone(),
        };
        fit.run(o, &self.groups, calls)
    }
}

/// A fit's answer: its MAP, and its fitted values, per row in the frame's
/// order, levels 0 to Q.
pub(super) struct Answer {
    pub(super) map: BTreeMap<String, BundValue>,
    pub(super) fitted: Vec<Vec<f64>>,
}

/// The model, coded and sorted.
struct Fit<'a> {
    word: &'a str,
    n: usize,
    p: usize,
    q: usize,
    levels: usize,
    reml: bool,
    x: &'a [Vec<f64>],
    z: &'a [Vec<f64>],
    y: &'a [f64],
    /// `varFixed`'s weight of each kept row, in the frame's order.
    weights: Option<&'a [f64]>,
    order: &'a [usize],
    grp: &'a Grouping,
    xnames: Vec<String>,
    znames: Vec<String>,
}

impl Fit<'_> {
    fn run(&self, o: &Opts, group_names: &[String], calls: &mut u64) -> Result<Answer, Error> {
        let w = self.word;
        let (n, p, q, ql) = (self.n, self.p, self.q, self.levels);
        let rml = usize::from(self.reml);
        // MEdims: ncols innermost first, then p, then 1.
        let mut ncols = vec![q; ql];
        ncols.push(p);
        ncols.push(1);
        let mut dd = nlme::me_dims(&self.grp.of_row, &ncols);
        // lme.R:292-298: the innermost level, dims' first.
        if dd.zx_len[0].iter().copied().max().unwrap_or(0) < q {
            return Err(domain(
                w,
                "random",
                format!(
                    "fewer observations than random effects ({q}) in every group of {}",
                    render::text(&group_names[ql - 1])
                ),
            ));
        }
        // Xy: Z for each level, innermost first, then X, then y, sorted.
        let mut zxy = vec![0.0f64; n * dd.zx_cols];
        for (s, &r) in self.order.iter().enumerate() {
            for l in 0..ql {
                for k in 0..q {
                    zxy[s + (l * q + k) * n] = self.z[r][k];
                }
            }
            for k in 0..p {
                zxy[s + (ql * q + k) * n] = self.x[r][k];
            }
            zxy[s + (ql * q + p) * n] = self.y[r];
        }
        let xs: Vec<f64> = (0..p)
            .flat_map(|k| (0..n).map(move |s| (k, s)))
            .map(|(k, s)| zxy[s + (ql * q + k) * n])
            .collect();
        let ngrps_outer: Vec<usize> = self.grp.labels.iter().map(Vec::len).collect();
        let df = nlme::fix_df(&xs, n, p, &self.grp.of_row, &ngrps_outer);
        // The start: Initialize.reStruct's diagonal precision.
        let mut pars = Vec::with_capacity(ql * q * (q + 1) / 2);
        for l in 0..ql {
            let mut m = vec![0.0f64; q * q];
            for k in 0..q {
                let c = (l * q + k) * n;
                let mut s = 0.0;
                for r in 0..n {
                    let v = zxy[c + r];
                    s += v * v;
                }
                m[k + k * q] = 0.375 * 0.375 * s / dd.ngrp[l] as f64;
            }
            pars.extend(nlme::chol_pars(&m, q).ok_or_else(|| Refusal::Singular.error(w))?);
        }
        let tick = |calls: &mut u64| -> Result<(), Error> {
            *calls += 1;
            if *calls > CALL_CAP {
                return Err(Refusal::Cap {
                    what: "the count of objective calls".into(),
                    cap: CALL_CAP,
                }
                .error(w));
            }
            Ok(())
        };
        // MEEM, on the unweighted model under weights too: Initialize.lmeStruct
        // initialises the reStruct before varFixed's weights apply
        // (lme.R:2774-2778).
        if o.niter_em > 0 {
            let mut dm = nlme::dm_half(&dd, &pars);
            let stop = nlme::em(&dd, &zxy, &mut dm, o.niter_em, rml, || tick(calls))?;
            match stop {
                Ok(()) => {}
                Err(nlme::EmStop::Overfitted) => return Err(overfitted(w)),
                Err(nlme::EmStop::Singular(s, pivot, rank)) => {
                    return Err(singular(w, s.level, ql, &pivot, rank, &self.xnames));
                }
            }
            pars.clear();
            for l in 0..ql {
                let m = nlme::crossprod(&dm, dd.dm_off[l], q);
                pars.extend(nlme::chol_pars(&m, q).ok_or_else(|| Refusal::Singular.error(w))?);
            }
        }
        // The model the objective reads, and the constant it adds.
        let constant = match self.weights {
            // MEdecomp (lme.R:306-311), with no constant.
            None => {
                nlme::decompose(&mut dd, &mut zxy);
                0.0
            }
            // No MEdecomp: recalc.varFunc's Xy * varWeights, row by row in
            // the sorted order (varFunc.R:168), and its logLik, the sum of
            // the weights' logarithms in that order (:237-238). The weighted
            // model does not depend on the parameters, so it is formed once;
            // a cell that is not finite makes logLik.reStruct's −∞ at every
            // parameter (reStruct.R:281), where optim stops on its initial
            // value, and is E114 here.
            Some(wt) => {
                let sorted: Vec<f64> = self.order.iter().map(|&r| wt[r]).collect();
                for c in 0..dd.zx_cols {
                    for (s, ws) in sorted.iter().enumerate() {
                        zxy[s + c * n] *= ws;
                    }
                }
                finite(w, "the weighted model", &zxy)?;
                sorted.iter().fold(0.0f64, |a, ws| a + ws.ln())
            }
        };
        // BFGS over −loglik, recalc.modelStruct's sum: the constant, then
        // logLik.reStruct's value (modelStruct.R:78-85, reStruct.R:419-424).
        let mut evaluations: u64 = 0;
        let mut objective = |par: &[f64]| -> Result<f64, Error> {
            tick(calls)?;
            evaluations += 1;
            let mut zx = zxy.clone();
            let ll = nlme::loglik(&dd, &mut zx, &nlme::dm_half(&dd, par), rml, None);
            if ll.value != -f64::MAX && ll.lrss == f64::NEG_INFINITY {
                return Err(overfitted(w));
            }
            Ok(-(constant + ll.value))
        };
        let k = pars.len();
        let min = bfgs(w, &mut objective, &pars, o.reltol, &vec![NDEPS; k], o.maxit)?;
        // MEestimate, on the model the objective read.
        let dm = nlme::dm_half(&dd, &min.par);
        let mut dc = vec![0.0f64; dd.srows * dd.zx_cols];
        let mut zx = zxy.clone();
        let ll = nlme::loglik(&dd, &mut zx, &dm, rml, Some(&mut dc));
        if ll.value == -f64::MAX {
            return Err(Refusal::Singular.error(w));
        }
        if ll.lrss == f64::NEG_INFINITY {
            return Err(overfitted(w));
        }
        if let Err(s) = nlme::estimate(&dd, &mut dc) {
            return Err(singular(
                w,
                s.level,
                ql,
                &ll.fixed_pivot,
                ll.fixed_rank,
                &self.xnames,
            ));
        }
        // rConLin$logLik: the constant plus the reStruct's (lme.R:707, :728).
        let value = if self.weights.is_some() {
            constant + ll.value
        } else {
            ll.value
        };
        self.answer(group_names, &dd, &dc, &dm, value, &df, &min, evaluations)
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "the estimates MEestimate reads, each from its own step"
    )]
    fn answer(
        &self,
        group_names: &[String],
        dd: &nlme::Dims,
        dc: &[f64],
        dm: &[f64],
        value: f64,
        df: &[f64],
        min: &super::super::optim::minimise::Minimum,
        evaluations: u64,
    ) -> Result<Answer, Error> {
        let w = self.word;
        let (n, p, q, ql) = (self.n, self.p, self.q, self.levels);
        let rml = usize::from(self.reml);
        let srows = dd.srows;
        let resp = &dc[(dd.zx_cols - 1) * srows..dd.zx_cols * srows];
        let np = (n - rml * p) as f64;
        let sigma = resp[srows - 1].abs() / np.sqrt();
        let two_pi = 2.0 * std::f64::consts::PI;
        let loglik = (np * (np.ln() - (1.0 + two_pi.ln()))) / 2.0 + value;
        // R's 1-based `dimE[1] - (p:1)`: rows srows − p − 1 to srows − 2.
        let beta: Vec<f64> = resp[srows - 1 - p..srows - 1].to_vec();
        // varFix: σ²·R⁻¹R⁻ᵀ, R the fixed block's factor, inverted by dtrsl.
        let rc = (dd.zx_cols - 1 - p) * srows + (srows - 1 - p);
        let mut rinv = vec![0.0f64; p * p];
        for i in 0..p {
            let mut b = vec![0.0f64; p];
            b[i] = 1.0;
            if qr::dtrsl_upper(dc, rc, srows, p, &mut b) != 0 {
                return Err(Refusal::Singular.error(w));
            }
            for (r, v) in b.iter().enumerate() {
                rinv[r + i * p] = *v;
            }
        }
        // attr(fixDF, "varFixFact") = σ·t(R⁻¹); varFix its crossprod.
        let fact = |a: usize, k: usize| sigma * rinv[a + k * p];
        let mut vcov = vec![0.0f64; p * p];
        for a in 0..p {
            for b in 0..p {
                let mut s = 0.0;
                for k in 0..p {
                    s += fact(a, k) * fact(b, k);
                }
                vcov[a + b * p] = s;
            }
        }
        let scale = if self.reml {
            1.0
        } else {
            (n as f64 / (n - p) as f64).sqrt()
        };
        let se: Vec<f64> = (0..p).map(|j| vcov[j + j * p].sqrt() * scale).collect();
        let t: Vec<f64> = beta.iter().zip(&se).map(|(b, s)| b / s).collect();
        let pv: Vec<f64> = t
            .iter()
            .zip(df)
            .map(|(t, d)| t_p(w, *t, *d))
            .collect::<Result<_, _>>()?;
        finite(w, "the fixed effects", &beta)?;
        finite(w, "the standard errors", &se)?;
        finite(w, "the t statistics", &t)?;
        finite(w, "sigma", &[sigma, loglik])?;
        // The random effects per level, dims' order innermost first.
        let mut effects: Vec<Vec<Vec<f64>>> = Vec::with_capacity(ql);
        let mut start = 0usize;
        for l in 0..ql {
            let col = srows * start;
            let rowsb: Vec<Vec<f64>> = dd.st_off[l]
                .iter()
                .map(|&s| {
                    let r = s - col;
                    resp[r..r + q].to_vec()
                })
                .collect();
            effects.push(rowsb);
            start += dd.ncol[l];
        }
        // Ψ = σ²(ΔᵀΔ)⁻¹ per level.
        let mut random = Vec::with_capacity(ql);
        for lo in 0..ql {
            // Outermost first: dims' level ql − 1 − lo.
            let l = ql - 1 - lo;
            let mut d = vec![0.0f64; q * q];
            d.copy_from_slice(&dm[dd.dm_off[l]..dd.dm_off[l] + q * q]);
            if nlme::invert_upper(&mut d, 0, q, q) != 0 {
                return Err(Refusal::Singular.error(w));
            }
            let mut psi = vec![0.0f64; q * q];
            for a in 0..q {
                for b in 0..q {
                    let mut s = 0.0;
                    for k in 0..q {
                        if k >= a && k >= b {
                            s += d[a + k * q] * d[b + k * q];
                        }
                    }
                    psi[a + b * q] = s * sigma * sigma;
                }
            }
            let sd: Vec<f64> = (0..q).map(|a| psi[a + a * q].sqrt()).collect();
            finite(w, "the random effects' standard deviations", &sd)?;
            let inv: Vec<f64> = sd.iter().map(|s| 1.0 / s).collect();
            let corr = matrix(q, q, |a, b| {
                if a == b {
                    1.0
                } else {
                    inv[a] * psi[a + b * q] * inv[b]
                }
            });
            let ef = &effects[l];
            for row in ef {
                finite(w, "the random effects", row)?;
            }
            let mut m = BTreeMap::new();
            m.insert(
                "group".to_string(),
                BundValue::str(group_names[..=lo].join("/")),
            );
            m.insert("names".to_string(), strings(&self.znames));
            m.insert("sd".to_string(), floats(&sd));
            m.insert("corr".to_string(), corr);
            m.insert(
                "levels".to_string(),
                BundValue::list(self.grp.labels[lo].clone()),
            );
            m.insert("effects".to_string(), matrix(ef.len(), q, |r, c| ef[r][c]));
            random.push(BundValue::map(m));
        }
        // Fitted values, level 0 to Q, on the sorted rows, then put back.
        let mut fitted = vec![vec![0.0f64; ql + 1]; n];
        for (s, &r) in self.order.iter().enumerate() {
            let mut f0 = 0.0;
            for (xk, bk) in self.x[r].iter().zip(&beta).take(p) {
                f0 += xk * bk;
            }
            fitted[r][0] = f0;
            for lo in 0..ql {
                let l = ql - 1 - lo;
                let g = self.grp.of_row[lo][s];
                let b = &effects[l][g];
                let mut add = 0.0;
                for (zk, bk) in self.z[r].iter().zip(b).take(q) {
                    add += zk * bk;
                }
                fitted[r][lo + 1] = fitted[r][lo] + add;
            }
        }
        for row in &fitted {
            finite(w, "the fitted values", row)?;
        }
        let npar = ql * q * (q + 1) / 2;
        let dfl = (p + npar + 1) as f64;
        let nobs = (n - rml * p) as f64;
        let aic = -2.0 * loglik + 2.0 * dfl;
        let bic = -2.0 * loglik + nobs.ln() * dfl;
        finite(w, "the AIC", &[aic, bic])?;
        let mut m = BTreeMap::new();
        m.insert(
            "method".to_string(),
            BundValue::str(if self.reml { "REML" } else { "ML" }),
        );
        m.insert("coef".to_string(), floats(&beta));
        m.insert("names".to_string(), strings(&self.xnames));
        m.insert("se".to_string(), floats(&se));
        m.insert("df".to_string(), floats(df));
        m.insert("t".to_string(), floats(&t));
        m.insert("p".to_string(), floats(&pv));
        m.insert("vcov".to_string(), matrix(p, p, |a, b| vcov[a + b * p]));
        m.insert("sigma".to_string(), BundValue::float(sigma));
        m.insert("random".to_string(), BundValue::list(random));
        m.insert("loglik".to_string(), BundValue::float(loglik));
        m.insert("aic".to_string(), BundValue::float(aic));
        m.insert("bic".to_string(), BundValue::float(bic));
        m.insert("df.loglik".to_string(), BundValue::float(dfl));
        m.insert("n".to_string(), int(n));
        m.insert(
            "ngroups".to_string(),
            BundValue::list(self.grp.labels.iter().map(|l| int(l.len())).collect()),
        );
        m.insert("fitted".to_string(), matrix(n, ql + 1, |r, c| fitted[r][c]));
        m.insert(
            "residuals".to_string(),
            matrix(n, ql + 1, |r, c| self.y[r] - fitted[r][c]),
        );
        m.insert("iterations".to_string(), count_of(min.iterations));
        m.insert("evaluations".to_string(), count_of(evaluations));
        Ok(Answer { map: m, fitted })
    }
}

#[cfg(test)]
mod tests;
