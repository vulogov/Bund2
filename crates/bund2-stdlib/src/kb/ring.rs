//! Rings over clause tags (RFC-0024 §S2, §S4).
//!
//! A ring is how tags combine: `zero`, `one`, `and` (⊗) along a derivation
//! and `or` (⊕) across the derivations of one answer. `boolean`, today's
//! engine, is no ring at all: [`read`] answers `None` for it, and nothing in
//! this module runs.
//!
//! **A tag is computed operationally** (§S2, `prob`): ⊕, over an answer's
//! derivations, of ⊗ along each. The engine keeps a derivation's tagged
//! clauses as its factors and folds them from `one` at the answer boundary
//! (§S4), so a commit is made before any tag is known.

use std::collections::BTreeMap;

use bund2_value::{BundValue, FLOAT, LAMBDA, LIST, MAP, STRING};

use super::solve::{Bridge, Stop};
use super::term::SHOWN;

/// A ring other than `boolean` (§S2's table, and Z3's custom MAP).
pub enum Ring {
    Prob,
    Certainty,
    MinPlus,
    Lineage,
    /// `and` and `or` are LAMBDAs taking two tags, the left on top.
    Custom {
        zero: BundValue,
        one: BundValue,
        and: BundValue,
        or: BundValue,
    },
}

/// E70's text (§S5).
pub fn e70(v: &BundValue) -> String {
    format!(
        "ring must be boolean, prob, certainty, minplus, lineage or a MAP with zero, one, and, \
         or: {}",
        v.summary(SHOWN)
    )
}

/// A ring operand, or a stored `ring` entry: a STRING naming a built-in
/// ring, or a MAP holding `zero`, `one` and the LAMBDAs `and` and `or`.
/// `Ok(None)` is `boolean`. Anything else is E70's text.
pub fn read(v: &BundValue) -> Result<Option<Ring>, String> {
    match v.dt() {
        STRING => match v.as_str().as_deref() {
            Some("boolean") => Ok(None),
            Some("prob") => Ok(Some(Ring::Prob)),
            Some("certainty") => Ok(Some(Ring::Certainty)),
            Some("minplus") => Ok(Some(Ring::MinPlus)),
            Some("lineage") => Ok(Some(Ring::Lineage)),
            _ => Err(e70(v)),
        },
        MAP => {
            let m = v.as_map().ok_or_else(|| e70(v))?;
            let get = |k: &str| m.get(k).cloned().ok_or_else(|| e70(v));
            let (zero, one, and, or) = (get("zero")?, get("one")?, get("and")?, get("or")?);
            if and.dt() != LAMBDA || or.dt() != LAMBDA {
                return Err(e70(v));
            }
            Ok(Some(Ring::Custom { zero, one, and, or }))
        }
        _ => Err(e70(v)),
    }
}

/// A scalar's numeric value: an INT or a FLOAT, boxed or not.
fn num(v: &BundValue) -> Option<f64> {
    match v.unboxed() {
        // An INT tag is compared by value with a FLOAT one (§S2); past
        // 2^53 the comparison is the nearest double's, as Bund's own is.
        #[allow(clippy::cast_precision_loss)]
        BundValue::Int(i, _) => Some(*i as f64),
        BundValue::Float(f, _) => Some(*f),
        _ => None,
    }
}

fn is_float(v: &BundValue) -> bool {
    v.dt() == FLOAT
}

/// Two values equal as RFC-0001 compares them, kind and all, except that a
/// FLOAT NaN equals nothing (§S4: answers binding NaN never merge) and an
/// INT never equals a FLOAT (§S3: INT `0` is not a FLOAT `0.0` `zero`).
pub fn same(a: &BundValue, b: &BundValue) -> bool {
    if a.dt() != b.dt() {
        return false;
    }
    match a.dt() {
        FLOAT => matches!((num(a), num(b)), (Some(x), Some(y)) if x == y),
        LIST => match (a.as_list(), b.as_list()) {
            (Some(x), Some(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
            _ => false,
        },
        MAP => match (a.as_map(), b.as_map()) {
            (Some(x), Some(y)) => {
                x.len() == y.len() && x.iter().zip(y).all(|((k, p), (l, q))| k == l && same(p, q))
            }
            _ => false,
        },
        _ => a == b,
    }
}

/// A `lineage` tag as sets: each inner LIST of STRINGs sorted by byte order
/// and deduplicated, the outer sorted element by element, shorter first on
/// a tie, and deduplicated (§S2). `None` when it is not of that shape.
fn sets(v: &BundValue) -> Option<Vec<Vec<String>>> {
    if v.dt() != LIST {
        return None;
    }
    let mut out = Vec::new();
    for inner in v.as_list()? {
        if inner.dt() != LIST {
            return None;
        }
        let mut ids = Vec::new();
        for id in inner.as_list()? {
            if id.dt() != STRING {
                return None;
            }
            ids.push(id.as_str()?);
        }
        ids.sort();
        ids.dedup();
        out.push(ids);
    }
    out.sort();
    out.dedup();
    Some(out)
}

fn lineage(mut sets: Vec<Vec<String>>) -> BundValue {
    sets.iter_mut().for_each(|s| {
        s.sort();
        s.dedup();
    });
    sets.sort();
    sets.dedup();
    BundValue::list(
        sets.into_iter()
            .map(|s| BundValue::list(s.into_iter().map(BundValue::str).collect()))
            .collect(),
    )
}

impl Ring {
    /// The ring's name, as E71 gives it.
    pub fn name(&self) -> &'static str {
        match self {
            Ring::Prob => "prob",
            Ring::Certainty => "certainty",
            Ring::MinPlus => "minplus",
            Ring::Lineage => "lineage",
            Ring::Custom { .. } => "custom",
        }
    }

    pub fn zero(&self) -> BundValue {
        match self {
            Ring::Prob => BundValue::float(0.0),
            Ring::Certainty => BundValue::float(f64::NEG_INFINITY),
            Ring::MinPlus => BundValue::float(f64::INFINITY),
            Ring::Lineage => BundValue::list(Vec::new()),
            Ring::Custom { zero, .. } => zero.clone(),
        }
    }

    pub fn one(&self) -> BundValue {
        match self {
            Ring::Prob => BundValue::float(1.0),
            Ring::Certainty => BundValue::float(f64::INFINITY),
            Ring::MinPlus => BundValue::int(0),
            Ring::Lineage => BundValue::list(vec![BundValue::list(Vec::new())]),
            Ring::Custom { one, .. } => one.clone(),
        }
    }

    /// Whether `t` is of this ring's kind (§S2's "Tags" column); a custom
    /// ring takes any value. A tag that is not is E71 when a query uses it.
    pub fn admits(&self, t: &BundValue) -> bool {
        match self {
            Ring::Prob => is_float(t) && num(t).is_some_and(|x| (0.0..=1.0).contains(&x)),
            Ring::Certainty | Ring::MinPlus => num(t).is_some_and(|x| !x.is_nan()),
            Ring::Lineage => sets(t).is_some(),
            Ring::Custom { .. } => true,
        }
    }

    /// Whether `t` is this ring's `zero` (§S3): numerically for the numeric
    /// rings, so `-0.0` is `prob`'s and only a FLOAT infinity the others';
    /// the empty LIST for `lineage`; RFC-0001's equality for a custom ring.
    pub fn is_zero(&self, t: &BundValue) -> bool {
        match self {
            Ring::Prob => num(t) == Some(0.0),
            Ring::Certainty => is_float(t) && num(t) == Some(f64::NEG_INFINITY),
            Ring::MinPlus => is_float(t) && num(t) == Some(f64::INFINITY),
            Ring::Lineage => t.dt() == LIST && t.as_list().is_some_and(<[BundValue]>::is_empty),
            Ring::Custom { zero, .. } => same(t, zero),
        }
    }

    /// ⊗, along a derivation.
    pub fn and(
        &self,
        a: BundValue,
        b: BundValue,
        bridge: &mut dyn Bridge,
    ) -> Result<BundValue, Stop> {
        Ok(match self {
            Ring::Prob => BundValue::float(num(&a).unwrap_or(0.0) * num(&b).unwrap_or(0.0)),
            Ring::Certainty => least(a, b),
            Ring::MinPlus => match (
                a.as_int().filter(|_| !is_float(&a)),
                b.as_int().filter(|_| !is_float(&b)),
            ) {
                (Some(x), Some(y)) => match x.checked_add(y) {
                    Some(s) => BundValue::int(s),
                    // §S2: INT + is checked, and on overflow the FLOAT sum.
                    #[allow(clippy::cast_precision_loss)]
                    None => BundValue::float(x as f64 + y as f64),
                },
                _ => BundValue::float(num(&a).unwrap_or(f64::NAN) + num(&b).unwrap_or(f64::NAN)),
            },
            Ring::Lineage => {
                let (x, y) = (sets(&a).unwrap_or_default(), sets(&b).unwrap_or_default());
                let mut out = Vec::new();
                for p in &x {
                    for q in &y {
                        out.push(p.iter().chain(q).cloned().collect());
                    }
                }
                lineage(out)
            }
            Ring::Custom { and, .. } => apply("and", and, a, b, bridge)?,
        })
    }

    /// ⊕, across the derivations of one answer.
    pub fn or(
        &self,
        a: BundValue,
        b: BundValue,
        bridge: &mut dyn Bridge,
    ) -> Result<BundValue, Stop> {
        Ok(match self {
            Ring::Prob => {
                let (x, y) = (num(&a).unwrap_or(0.0), num(&b).unwrap_or(0.0));
                BundValue::float(1.0 - (1.0 - x) * (1.0 - y))
            }
            Ring::Certainty => greatest(a, b),
            Ring::MinPlus => least(a, b),
            Ring::Lineage => {
                let mut all = sets(&a).unwrap_or_default();
                all.extend(sets(&b).unwrap_or_default());
                lineage(all)
            }
            Ring::Custom { or, .. } => apply("or", or, a, b, bridge)?,
        })
    }

    /// §S2's "preferred tag" column, as S7 decides by it: `Greater` when
    /// `a` is preferred to `b`, `Less` when `b` is, `Equal` on a tie.
    /// `None` for `lineage` and a custom ring, which have no direction, and
    /// for tags that are not numbers.
    pub fn prefer(&self, a: &BundValue, b: &BundValue) -> Option<std::cmp::Ordering> {
        let (x, y) = (num(a)?, num(b)?);
        match self {
            Ring::Prob | Ring::Certainty => x.partial_cmp(&y),
            Ring::MinPlus => y.partial_cmp(&x),
            Ring::Lineage | Ring::Custom { .. } => None,
        }
    }

    /// A derivation's tag: `one` ⊗ each factor in turn.
    pub fn product(
        &self,
        factors: &[BundValue],
        bridge: &mut dyn Bridge,
    ) -> Result<BundValue, Stop> {
        let mut acc = self.one();
        for f in factors {
            acc = self.and(acc, f.clone(), bridge)?;
        }
        Ok(acc)
    }

    /// Answers merged at an asking word's boundary (§S4, Z6): two merge iff
    /// their MAPs are equal but for `_tag`, the merged one standing at the
    /// first's place with ⊕ of their tags.
    pub fn merge(
        &self,
        answers: Vec<BundValue>,
        bridge: &mut dyn Bridge,
    ) -> Result<Vec<BundValue>, Stop> {
        let mut out: Vec<(BTreeMap<String, BundValue>, Option<BundValue>)> = Vec::new();
        for a in answers {
            let Some(mut m) = a.as_map().filter(|_| a.dt() == MAP).cloned() else {
                out.push((BTreeMap::new(), Some(a)));
                continue;
            };
            let tag = m.remove("_tag");
            let found = out.iter().position(|(k, whole)| {
                let mut held = k.iter().filter(|(x, _)| x.as_str() != "_tag");
                whole.is_none()
                    && held.clone().count() == m.len()
                    && held.all(|(x, p)| m.get(x).is_some_and(|q| same(p, q)))
            });
            match (found, tag) {
                (Some(i), Some(t)) => {
                    if let Some((k, _)) = out.get_mut(i) {
                        let held = k.remove("_tag").unwrap_or_else(|| self.zero());
                        let merged = self.or(held, t, bridge)?;
                        k.insert("_tag".into(), merged);
                    }
                }
                (_, tag) => {
                    let mut k = m;
                    if let Some(t) = tag {
                        k.insert("_tag".into(), t);
                    }
                    out.push((k, None));
                }
            }
        }
        Ok(out
            .into_iter()
            .map(|(k, whole)| whole.unwrap_or_else(|| BundValue::map(k)))
            .collect())
    }
}

/// The lesser by numeric value, the operand itself; the left on a tie.
fn least(a: BundValue, b: BundValue) -> BundValue {
    match (num(&a), num(&b)) {
        (Some(x), Some(y)) if y < x => b,
        _ => a,
    }
}

/// The greater by numeric value, the operand itself; the left on a tie.
fn greatest(a: BundValue, b: BundValue) -> BundValue {
    match (num(&a), num(&b)) {
        (Some(x), Some(y)) if y > x => b,
        _ => a,
    }
}

/// A custom ring's `and` or `or` on a scratch stack, as a bridge runs (Z3):
/// the right tag pushed, then the left, so the left is on top. An error is
/// E72 and an empty stack E73.
fn apply(
    which: &str,
    lambda: &BundValue,
    left: BundValue,
    right: BundValue,
    bridge: &mut dyn Bridge,
) -> Result<BundValue, Stop> {
    let mut body = vec![right, left];
    body.extend(lambda.as_lambda().unwrap_or(&[]).iter().cloned());
    let by = || format!("a ring's {which}");
    match bridge.run(body, lambda, &by) {
        Err(e) => Err(Stop::Code(format!("ring {which} lambda returns: {}", e.0))),
        Ok(None) => Err(Stop::Code(format!("ring {which} lambda left nothing"))),
        Ok(Some(v)) => Ok(v),
    }
}
