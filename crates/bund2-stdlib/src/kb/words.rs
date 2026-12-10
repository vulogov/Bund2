//! The `kb.` natives (RFC-0013 §S9).
//!
//! The building words (M2): `kb.new`, `kb!`, `kb.consult*`, `kb.assert`,
//! `kb.asserta`, `kb.retract`, `kb.merge`, `kb.clauses` and `kb.inferences`,
//! with the `.` forms of the six that take a KB; M8's `kb.askable` and M10's
//! `kb.table`, and their forms. Each reads and writes the KB
//! through `store.rs`, so what is here is operands and texts.
//!
//! The asking words (M3): `kb.query`, `kb.once` and `kb.holds`, each a
//! `solve.rs` activation, M11's `kb.saturate`, `chain.rs`'s rounds, and
//! [`VmBridge`], the one implementation of `Bridge`. They are opaque: a
//! bridge re-enters evaluation (`promotable.rs`).
//!
//! - **E00 is the house text, unprefixed** (`singles.rs`, `var`). Every
//!   other refusal begins `<W>: `, the word's name in capitals (§S12).
//! - **A `.` form takes the KB from the workbench and leaves the answer
//!   there** (D111's container family), through `bench_form`, so it refuses
//!   as its plain word does.

use bund2_api::{Error, Leaves, Registry, StackEffect, Vm, WordKind};
use bund2_value::{BundValue, INTEGER, LIST, MAP, NODATA};

use super::solve::{Bridge, Solver, Stop};
use super::store::{Kb, Refused};

fn refused(word: &str, r: &Refused) -> Error {
    Error(format!("{}: {}", word.to_uppercase(), r.text()))
}

/// E00, and the `n` operands it guards, `#1` first.
fn operands(vm: &mut dyn Vm, word: &str, n: usize) -> Result<Vec<BundValue>, Error> {
    if vm.depth() < n {
        return Err(Error(format!("Stack is too shallow for inline {word}")));
    }
    (0..n)
        .map(|_| {
            vm.pull().ok_or_else(|| {
                Error::internal(format!(
                    "{word}: the stack was deep enough and gave nothing"
                ))
            })
        })
        .collect()
}

/// E00, and the one operand it guards.
fn operand(vm: &mut dyn Vm, word: &str) -> Result<BundValue, Error> {
    operands(vm, word, 1)?
        .pop()
        .ok_or_else(|| Error::internal(format!("{word}: one operand was guarded and none pulled")))
}

fn answer(vm: &mut dyn Vm, word: &str, kb: Result<Kb, Refused>) -> Result<(), Error> {
    let kb = kb.map_err(|r| refused(word, &r))?;
    vm.push(kb.into_value());
    Ok(())
}

/// `kb.new` — a KB with no clauses.
fn kb_new(vm: &mut dyn Vm) -> Result<(), Error> {
    vm.push(Kb::new().into_value());
    Ok(())
}

/// `[ clause… ] kb!` — a KB of the LIST's clauses, in order.
fn kb_bang(vm: &mut dyn Vm) -> Result<(), Error> {
    let list = operand(vm, "kb!")?;
    let kb = match list.as_list().filter(|_| list.dt() == LIST) {
        Some(items) => Kb::build(items),
        None => Err(Refused::NotClauses),
    };
    answer(vm, "kb!", kb)
}

/// `c₁ … cₙ kb.consult*` — a KB of the clauses down to the first NODATA,
/// which it consumes, or to the bottom of the stack, oldest first (D12,
/// D182). Each turn takes a value off the stack, so the scan ends.
fn kb_consult(vm: &mut dyn Vm) -> Result<(), Error> {
    let mut items = Vec::new();
    while let Some(v) = vm.pull() {
        if v.dt() == NODATA {
            break;
        }
        items.push(v);
    }
    items.reverse();
    answer(vm, "kb.consult*", Kb::build(&items))
}

/// The two operands of a word that takes `kb x`: `x` is `#1`, the KB `#2`.
fn kb_and(vm: &mut dyn Vm, word: &str) -> Result<(Kb, BundValue), Error> {
    let mut ops = operands(vm, word, 2)?.into_iter();
    let (Some(x), Some(kb)) = (ops.next(), ops.next()) else {
        return Err(Error::internal(format!(
            "{word}: two operands were guarded and not two pulled"
        )));
    };
    let kb = Kb::read(&kb, 2).map_err(|r| refused(word, &r))?;
    Ok((kb, x))
}

/// `kb clause kb.assert` — the clause after its predicate's others.
fn kb_assert(vm: &mut dyn Vm) -> Result<(), Error> {
    let (kb, c) = kb_and(vm, "kb.assert")?;
    answer(vm, "kb.assert", kb.assert(&c, false))
}

/// `kb clause kb.asserta` — the clause before its predicate's others.
fn kb_asserta(vm: &mut dyn Vm) -> Result<(), Error> {
    let (kb, c) = kb_and(vm, "kb.asserta")?;
    answer(vm, "kb.asserta", kb.assert(&c, true))
}

/// `kb clause kb.retract` — without the first clause that unifies with the
/// operand, renamed; the KB unchanged when none does.
fn kb_retract(vm: &mut dyn Vm) -> Result<(), Error> {
    let (kb, c) = kb_and(vm, "kb.retract")?;
    answer(vm, "kb.retract", kb.retract(&c))
}

/// `kb₁ kb₂ kb.merge` — kb₂'s clauses after kb₁'s, per predicate.
fn kb_merge(vm: &mut dyn Vm) -> Result<(), Error> {
    let (first, second) = kb_and(vm, "kb.merge")?;
    let second = Kb::read(&second, 1).map_err(|r| refused("kb.merge", &r))?;
    answer(vm, "kb.merge", first.merge(&second))
}

/// `kb kb.clauses` — every clause, in `preds` key order, then clause order.
fn kb_clauses(vm: &mut dyn Vm) -> Result<(), Error> {
    let kb = operand(vm, "kb.clauses")?;
    let all = Kb::read(&kb, 1)
        .and_then(|kb| kb.clauses())
        .map_err(|r| refused("kb.clauses", &r))?;
    vm.push(BundValue::list(all));
    Ok(())
}

/// `kb n kb.inferences` — the KB with its inference cap; ≤ 0 means none.
fn kb_inferences(vm: &mut dyn Vm) -> Result<(), Error> {
    let (kb, n) = kb_and(vm, "kb.inferences")?;
    let Some(n) = n.as_int().filter(|_| n.dt() == INTEGER) else {
        return Err(Error(format!(
            "KB.INFERENCES: #1 parameter must be INT, found {}",
            n.type_name()
        )));
    };
    vm.push(kb.with_inferences(n).into_value());
    Ok(())
}

/// `kb functor n kb.askable` — the KB with `functor/n` named in `askable`
/// (§S16): a call on it asks once its clauses are tried. Refuses E09, E03
/// for a reserved pair, and E59 for one already tabled.
fn kb_askable(vm: &mut dyn Vm) -> Result<(), Error> {
    name_in(vm, "kb.askable", "askable")
}

/// `kb functor n kb.table` — the KB with `functor/n` named in `tabled`
/// (§S18): its calls are answered from tables. Refuses E09, E03 for a
/// reserved pair, and E59 for one already askable.
fn kb_table(vm: &mut dyn Vm) -> Result<(), Error> {
    name_in(vm, "kb.table", "tabled")
}

/// `kb ring kb.ring` (RFC-0024 §S2) — the KB with its ring in
/// `_provenance`: a built-in's name or a custom ring's MAP (E70 otherwise).
/// `"boolean"` removes the entry, and `_provenance` once it is empty.
fn kb_ring(vm: &mut dyn Vm) -> Result<(), Error> {
    let (kb, r) = kb_and(vm, "kb.ring")?;
    let ring = super::ring::read(&r).map_err(|e| Error(format!("KB.RING: {e}")))?;
    let mut p = kb.provenance().map_err(|e| refused("kb.ring", &e))?;
    p.ring = ring.map(|_| r);
    vm.push(kb.with_provenance(p).into_value());
    Ok(())
}

/// `kb clause tag kb.tag` (RFC-0024 §S3) — the KB with `clause` tagged,
/// added only when no variant of it is held. `kb.assert`'s refusals, and
/// E02; the tag's kind is checked when a query uses the clause.
fn kb_tag(vm: &mut dyn Vm) -> Result<(), Error> {
    let mut ops = operands(vm, "kb.tag", 3)?.into_iter();
    let (Some(tag), Some(clause), Some(kb)) = (ops.next(), ops.next(), ops.next()) else {
        return Err(Error::internal(
            "kb.tag: three operands were guarded and not three pulled",
        ));
    };
    let kb = Kb::read(&kb, 3).map_err(|r| refused("kb.tag", &r))?;
    answer(vm, "kb.tag", kb.tag(&clause, tag))
}

/// `kb kb.tags` (RFC-0024 §S3) — `_provenance`'s `[ clause tag ]` pairs,
/// `[]` if none.
fn kb_tags(vm: &mut dyn Vm) -> Result<(), Error> {
    let kb = operand(vm, "kb.tags")?;
    let tags = Kb::read(&kb, 1)
        .and_then(|kb| kb.provenance())
        .map_err(|r| refused("kb.tags", &r))?
        .tags;
    vm.push(BundValue::list(
        tags.into_iter()
            .map(|(c, t)| BundValue::list(vec![c, t]))
            .collect(),
    ));
    Ok(())
}

/// `kb p q n kb.contrary` (RFC-0024 §S7) — the KB with `p/n` and `q/n`
/// declared contrary, the pair stored once, sorted. `p` and `q` are read as
/// `kb.table`'s functor is (E09); a reserved pair is E03, `p` equal to `q`
/// E75.
fn kb_contrary(vm: &mut dyn Vm) -> Result<(), Error> {
    let word = "kb.contrary";
    let mut ops = operands(vm, word, 4)?.into_iter();
    let (Some(n), Some(q), Some(p), Some(kb)) = (ops.next(), ops.next(), ops.next(), ops.next())
    else {
        return Err(Error::internal(
            "kb.contrary: four operands were guarded and not four pulled",
        ));
    };
    let (p, arity) = functor_arity(word, &p, &n)?;
    let (q, _) = functor_arity(word, &q, &n)?;
    let kb = Kb::read(&kb, 4).map_err(|r| refused(word, &r))?;
    if p == q {
        return Err(Error(format!(
            "KB.CONTRARY: contrary: {p}/{arity} and {q}/{arity} must be two different predicates"
        )));
    }
    answer(vm, word, kb.contrary(&p, &q, arity))
}

/// `kb.askable` and `kb.table`: name `functor/n` in `key`, once.
fn name_in(vm: &mut dyn Vm, word: &str, key: &'static str) -> Result<(), Error> {
    let mut ops = operands(vm, word, 3)?.into_iter();
    let (Some(n), Some(functor), Some(kb)) = (ops.next(), ops.next(), ops.next()) else {
        return Err(Error::internal(format!(
            "{word}: three operands were guarded and not three pulled"
        )));
    };
    let (functor, n) = functor_arity(word, &functor, &n)?;
    let kb = Kb::read(&kb, 3).map_err(|r| refused(word, &r))?;
    answer(vm, word, kb.name_in(key, &functor, n))
}

/// The `Vm` as the engine sees it.
pub struct VmBridge<'a> {
    vm: &'a mut dyn Vm,
    /// The asking word, in capitals, for W1's prefix.
    word: String,
    /// `query`'s `ask` lambda, and the variable its `known` slot names
    /// (§S16). No other asking word has either.
    ask: Option<BundValue>,
    known: Option<String>,
}

impl<'a> VmBridge<'a> {
    /// The bridge for one call of an asking word, `word` in capitals.
    pub fn new(vm: &'a mut dyn Vm, word: &str) -> VmBridge<'a> {
        VmBridge {
            vm,
            word: word.to_string(),
            ask: None,
            known: None,
        }
    }

    /// With `query`'s `ask` lambda and `known` variable, when it has them.
    pub fn asking(mut self, ask: Option<BundValue>, known: Option<String>) -> VmBridge<'a> {
        self.ask = ask;
        self.known = known;
        self
    }
}

impl Bridge for VmBridge<'_> {
    /// W1: a `Warning`, so the query goes on (D36, D39).
    fn warn(&mut self, reason: String) {
        self.vm.report(bund2_api::diag::Diagnostic::warning(format!(
            "{}: {reason}",
            self.word
        )));
    }

    fn run(
        &mut self,
        body: Vec<BundValue>,
        written: &BundValue,
        by: &dyn Fn() -> String,
    ) -> Result<Option<BundValue>, Error> {
        super::bridge::run(self.vm, body, written, by)
    }

    fn ask(&mut self, goal: BundValue) -> Option<Result<Option<BundValue>, Error>> {
        let body = self.ask.as_ref()?.as_lambda().unwrap_or(&[]);
        Some(super::bridge::ask(self.vm, body, goal))
    }

    fn counting(&self) -> bool {
        self.vm.counting_predicates()
    }

    fn counted(&mut self, counts: &[(String, u64, u64)]) {
        self.vm.count_predicates(counts);
    }

    /// Written through with `register_var`, so a reply survives a later
    /// error and a nested `query` naming the variable sees it (§S16).
    fn remember(&mut self, replies: &[BundValue]) {
        if let Some(var) = &self.known {
            self.vm.register_var(var, BundValue::list(replies.to_vec()));
        }
    }
}

/// How many answers an asking word wants, and what it answers with.
#[derive(Clone, Copy)]
enum Asking {
    /// `kb.query`: a LIST of every answer.
    All,
    /// `kb.once`: the first answer, or NODATA.
    Once,
    /// `kb.holds`: whether there is an answer.
    Holds,
    /// `kb.prove`: a LIST of every answer, each `{ answer, proof }` (§S15).
    Prove,
}

/// `kb goal kb.query` and its three siblings.
fn ask(vm: &mut dyn Vm, word: &str, asking: Asking) -> Result<(), Error> {
    let up = word.to_uppercase();
    let stop = |s: Stop| match s {
        Stop::Code(text) => Error(format!("{up}: {text}")),
        Stop::Raw(e) => e,
    };
    let (kb, goal) = kb_and(vm, word)?;
    if goal.dt() == NODATA {
        return Err(Error(format!("{up}: the query has no goal")));
    }
    let mut solver = Solver::new(&kb, &goal).map_err(stop)?;
    if matches!(asking, Asking::Prove) {
        solver = solver.proving();
    }
    let mut bridge = VmBridge::new(vm, &up);
    // RFC-0024 §S4: under a ring, `kb.query` and `kb.once` merge equal
    // answers; `kb.prove` keeps one per derivation.
    let drain = |solver: &mut Solver, bridge: &mut VmBridge| -> Result<Vec<BundValue>, Error> {
        let mut all = Vec::new();
        while let Some(a) = solver.next(bridge).map_err(stop)? {
            all.push(a);
        }
        match solver.ring() {
            Some(ring) if !matches!(asking, Asking::Prove) => ring.merge(all, bridge).map_err(stop),
            _ => Ok(all),
        }
    };
    let answer = match asking {
        Asking::All | Asking::Prove => BundValue::list(drain(&mut solver, &mut bridge)?),
        Asking::Once if solver.ring().is_some() => drain(&mut solver, &mut bridge)?
            .into_iter()
            .next()
            .unwrap_or_else(BundValue::nodata),
        Asking::Once => solver
            .next(&mut bridge)
            .map_err(stop)?
            .unwrap_or_else(BundValue::nodata),
        Asking::Holds => BundValue::boolean(solver.next(&mut bridge).map_err(stop)?.is_some()),
    };
    bridge.vm.push(answer);
    Ok(())
}

/// `kb goal kb.explain` (RFC-0024 §S6): `kb.prove`'s LIST when the goal has
/// answers; otherwise one `{ status: "unfounded", goal, missing }`, from a
/// second solve that records the calls no clause head unified. Every
/// refusal stops it as it stops `kb.prove`, and `kb.inferences` caps each
/// solve on its own.
fn kb_explain(vm: &mut dyn Vm) -> Result<(), Error> {
    let up = "KB.EXPLAIN";
    let stop = |s: Stop| match s {
        Stop::Code(text) => Error(format!("{up}: {text}")),
        Stop::Raw(e) => e,
    };
    let (kb, goal) = kb_and(vm, "kb.explain")?;
    if goal.dt() == NODATA {
        return Err(Error(format!("{up}: the query has no goal")));
    }
    let mut solver = Solver::new(&kb, &goal).map_err(stop)?.proving();
    let mut proved = Vec::new();
    {
        let mut bridge = VmBridge::new(vm, up);
        while let Some(a) = solver.next(&mut bridge).map_err(stop)? {
            proved.push(a);
        }
    }
    if !proved.is_empty() {
        vm.push(BundValue::list(proved));
        return Ok(());
    }
    let mut recording = Solver::new(&kb, &goal).map_err(stop)?.explaining();
    {
        let mut bridge = VmBridge::new(vm, up);
        while recording.next(&mut bridge).map_err(stop)?.is_some() {}
    }
    let unfounded = BundValue::map(
        [
            ("status".to_string(), BundValue::str("unfounded")),
            ("goal".to_string(), goal),
            ("missing".to_string(), BundValue::list(recording.missing())),
        ]
        .into_iter()
        .collect(),
    );
    vm.push(BundValue::list(vec![unfounded]));
    Ok(())
}

/// Every answer of `solver`, merged under its ring as `kb.query`'s are
/// (RFC-0024 §S4).
fn merged(
    solver: &mut Solver,
    bridge: &mut VmBridge,
    stop: &dyn Fn(Stop) -> Error,
) -> Result<Vec<BundValue>, Error> {
    let mut all = Vec::new();
    while let Some(a) = solver.next(bridge).map_err(stop)? {
        all.push(a);
    }
    match solver.ring() {
        Some(ring) => ring.merge(all, bridge).map_err(stop),
        None => Ok(all),
    }
}

/// How one contrary, or one answer's contraries, came out (RFC-0024 §S7),
/// worst last.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Outcome {
    Supported,
    Contention,
    Defeated,
}

impl Outcome {
    fn text(self) -> &'static str {
        match self {
            Outcome::Supported => "supported",
            Outcome::Contention => "contention",
            Outcome::Defeated => "defeated",
        }
    }
}

/// `kb goal kb.verdict` (RFC-0024 §S7): `{ status, solutions,
/// contradictions, missing }`. The goal is one call to a predicate that is
/// not reserved (E76). Each answer's goal is rewritten with each declared
/// contrary's functor and solved on its own; a contrary that holds is
/// judged by the ring's preferred tag, or is `contention` with no order.
/// `missing` is `kb.explain`'s when there are no answers.
fn kb_verdict(vm: &mut dyn Vm) -> Result<(), Error> {
    use std::cmp::Ordering;
    let up = "KB.VERDICT";
    let stop = |s: Stop| match s {
        Stop::Code(text) => Error(format!("{up}: {text}")),
        Stop::Raw(e) => e,
    };
    let (kb, goal) = kb_and(vm, "kb.verdict")?;
    if goal.dt() == NODATA {
        return Err(Error(format!("{up}: the query has no goal")));
    }
    let mut solver = Solver::new(&kb, &goal).map_err(stop)?;
    let Some((functor, args)) =
        super::term::one_call(&goal).filter(|(f, a)| super::store::reserved(f, a.len()).is_none())
    else {
        return Err(Error(format!(
            "{up}: verdict: the goal must be one call to a predicate, found {}",
            goal.summary(super::term::SHOWN)
        )));
    };
    let key = format!("{functor}/{}", args.len());
    let provenance = kb.provenance().map_err(|r| refused("kb.verdict", &r))?;
    let contraries: Vec<String> = provenance
        .contrary
        .iter()
        .filter_map(|(a, b)| {
            let (a, b) = (a.str_ref()?, b.str_ref()?);
            let other = if a == key {
                b
            } else if b == key {
                a
            } else {
                return None;
            };
            other.rsplit_once('/').map(|(f, _)| f.to_string())
        })
        .collect();
    let mut bridge = VmBridge::new(vm, up);
    let solutions = merged(&mut solver, &mut bridge, &stop)?;
    let map = |pairs: Vec<(&str, BundValue)>| {
        BundValue::map(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
    };
    if solutions.is_empty() {
        let mut recording = Solver::new(&kb, &goal).map_err(stop)?.explaining();
        while recording.next(&mut bridge).map_err(stop)?.is_some() {}
        let verdict = map(vec![
            ("status", BundValue::str("unfounded")),
            ("solutions", BundValue::list(Vec::new())),
            ("contradictions", BundValue::list(Vec::new())),
            ("missing", BundValue::list(recording.missing())),
        ]);
        bridge.vm.push(verdict);
        return Ok(());
    }
    let ring = solver.ring();
    let mut contradictions = Vec::new();
    let mut best = Outcome::Defeated;
    for answer in &solutions {
        let m = answer.as_map().cloned().unwrap_or_default();
        // Bound variables are replaced; an unbound or `_`-named one stays a
        // variable in the contrary's goal, and reads as NODATA when shown.
        let bound = |n: &str| {
            m.get(n)
                .filter(|v| !n.starts_with('_') && v.dt() != NODATA)
                .cloned()
        };
        let shown = |n: &str| Some(bound(n).unwrap_or_else(BundValue::nodata));
        let held: Vec<BundValue> = args
            .iter()
            .map(|a| super::term::instantiate(a, &bound))
            .collect();
        let tag = m.get("_tag").cloned();
        let mut worst = Outcome::Supported;
        for q in &contraries {
            let mut c = Solver::of_call(&kb, q, &held).map_err(stop)?;
            let found = merged(&mut c, &mut bridge, &stop)?;
            let Some(first) = found.first() else {
                continue;
            };
            let tag_of = |a: &BundValue| a.as_map().and_then(|m| m.get("_tag").cloned());
            let contrary_tag = ring.map(|r| {
                found
                    .iter()
                    .filter_map(tag_of)
                    .reduce(|a, b| match r.prefer(&b, &a) {
                        Some(Ordering::Greater) => b,
                        _ => a,
                    })
                    .or_else(|| tag_of(first))
                    .unwrap_or_else(BundValue::nodata)
            });
            let outcome = match (ring, &tag, &contrary_tag) {
                (Some(r), Some(t), Some(ct)) => match r.prefer(t, ct) {
                    Some(Ordering::Greater) => Outcome::Supported,
                    Some(Ordering::Less) => Outcome::Defeated,
                    _ => Outcome::Contention,
                },
                _ => Outcome::Contention,
            };
            worst = worst.max(outcome);
            let mut entry = vec![
                ("goal", super::term::instantiate(&goal, &shown)),
                ("contrary", {
                    let mut items = vec![BundValue::call(q.as_str())];
                    items.extend(args.iter().map(|a| super::term::instantiate(a, &shown)));
                    BundValue::list(items)
                }),
                ("verdict", BundValue::str(outcome.text())),
            ];
            if let (Some(t), Some(ct)) = (&tag, contrary_tag) {
                entry.push(("tag", t.clone()));
                entry.push(("contrary_tag", ct));
            }
            contradictions.push(map(entry));
        }
        best = best.min(worst);
    }
    let verdict = map(vec![
        ("status", BundValue::str(best.text())),
        ("solutions", BundValue::list(solutions)),
        ("contradictions", BundValue::list(contradictions)),
        ("missing", BundValue::list(Vec::new())),
    ]);
    bridge.vm.push(verdict);
    Ok(())
}

/// The functor and arity of `kb.call` and `kb.word`, `#2` and `#1`: a STRING
/// (or PTR, as `:name` lowers) and a non-negative INT, or E09.
fn functor_arity(word: &str, functor: &BundValue, n: &BundValue) -> Result<(String, usize), Error> {
    let name = functor
        .as_str()
        .filter(|_| matches!(functor.dt(), bund2_value::STRING | bund2_value::PTR));
    let arity = n
        .as_int()
        .filter(|_| n.dt() == INTEGER)
        .and_then(|n| usize::try_from(n).ok());
    match (name, arity) {
        (Some(f), Some(n)) => Ok((f, n)),
        _ => Err(Error(format!(
            "{}: the functor must be a STRING and the arity a non-negative INT",
            word.to_uppercase()
        ))),
    }
}

/// `a₁ … aₙ kb functor n kb.call` — every answer of `functor(a₁, …, aₙ)`,
/// each the arguments as instantiated, a LIST (L5). NODATA among them is an
/// unbound argument.
fn kb_call(vm: &mut dyn Vm) -> Result<(), Error> {
    let up = "KB.CALL";
    let stop = |s: Stop| match s {
        Stop::Code(text) => Error(format!("{up}: {text}")),
        Stop::Raw(e) => e,
    };
    let mut ops = operands(vm, "kb.call", 3)?.into_iter();
    let (Some(n), Some(functor), Some(kb)) = (ops.next(), ops.next(), ops.next()) else {
        return Err(Error::internal(
            "kb.call: three operands were guarded and not three pulled",
        ));
    };
    let (functor, n) = functor_arity("kb.call", &functor, &n)?;
    let kb = Kb::read(&kb, 3).map_err(|r| refused("kb.call", &r))?;
    let mut args = operands(vm, "kb.call", n)?;
    args.reverse();
    let mut solver = Solver::for_call(&kb, &functor, &args).map_err(stop)?;
    let mut bridge = VmBridge::new(vm, up);
    let mut all = Vec::new();
    while let Some(a) = solver.next(&mut bridge).map_err(stop)? {
        all.push(a);
    }
    bridge.vm.push(BundValue::list(all));
    Ok(())
}

/// `var functor n kb.word` — register `functor` as a word whose body is
/// `"var" var? "functor" n kb.call` (§S10). The KB is read when the word
/// runs. It behaves as `register` does, and warns as it does on binding
/// `endcontext` (F62).
fn kb_word(vm: &mut dyn Vm) -> Result<(), Error> {
    let mut ops = operands(vm, "kb.word", 3)?.into_iter();
    let (Some(n), Some(functor), Some(var)) = (ops.next(), ops.next(), ops.next()) else {
        return Err(Error::internal(
            "kb.word: three operands were guarded and not three pulled",
        ));
    };
    let (functor, n) = functor_arity("kb.word", &functor, &n)?;
    let Some(var) = var
        .as_str()
        .filter(|_| matches!(var.dt(), bund2_value::STRING | bund2_value::PTR))
    else {
        return Err(Error(format!(
            "KB.WORD: #3 parameter must be STRING, found {}",
            var.type_name()
        )));
    };
    if super::store::reserved(&functor, n).is_some() {
        return Err(refused(
            "kb.word",
            &Refused::Reserved(format!("{functor}/{n}")),
        ));
    }
    let body = BundValue::lambda(vec![
        BundValue::str(var),
        BundValue::call("var?"),
        BundValue::str(functor.as_str()),
        BundValue::int(i64::try_from(n).unwrap_or(i64::MAX)),
        BundValue::call("kb.call"),
    ]);
    if functor == "endcontext" {
        vm.report(bund2_api::diag::Diagnostic::warning(
            crate::values::ENDCONTEXT_SHADOWED,
        ));
    }
    if let Some(was) = vm
        .get_lambda(&functor)
        .and_then(|b| word_arity(&b, &functor))
        .filter(|m| *m != n)
    {
        vm.report(bund2_api::diag::Diagnostic::warning(format!(
            "kb.word: {functor}/{n} replaces {functor}/{was}, which kb.word registered; \
             a word has one arity, so a call written for {functor}/{was} now asks {functor}/{n} (D239)"
        )));
    }
    vm.register_lambda(&functor, body);
    Ok(())
}

/// The arity of `body` if it is the body `kb.word` registers for `functor`,
/// `"var" var? "functor" n kb.call` (§S10); `None` for any other body, so a
/// word the program registered itself is replaced without a warning, as
/// `register` replaces it (D239).
fn word_arity(body: &BundValue, functor: &str) -> Option<usize> {
    match body.as_lambda()? {
        [var, get, f, n, call]
            if var.dt() == bund2_value::STRING
                && get.dt() == bund2_value::CALL
                && get.str_ref() == Some("var?")
                && f.dt() == bund2_value::STRING
                && f.str_ref() == Some(functor)
                && call.dt() == bund2_value::CALL
                && call.str_ref() == Some("kb.call") =>
        {
            n.as_int().and_then(|n| usize::try_from(n).ok())
        }
        _ => None,
    }
}

fn kb_query(vm: &mut dyn Vm) -> Result<(), Error> {
    ask(vm, "kb.query", Asking::All)
}

fn kb_once(vm: &mut dyn Vm) -> Result<(), Error> {
    ask(vm, "kb.once", Asking::Once)
}

fn kb_holds(vm: &mut dyn Vm) -> Result<(), Error> {
    ask(vm, "kb.holds", Asking::Holds)
}

fn kb_prove(vm: &mut dyn Vm) -> Result<(), Error> {
    ask(vm, "kb.prove", Asking::Prove)
}

/// `kb kb.saturate` — the KB's clauses, and every fact its rules derive
/// appended to its predicate (§S19).
fn kb_saturate(vm: &mut dyn Vm) -> Result<(), Error> {
    let up = "KB.SATURATE";
    let stop = |s: Stop| match s {
        Stop::Code(text) => Error(format!("{up}: {text}")),
        Stop::Raw(e) => e,
    };
    let kb = operand(vm, "kb.saturate")?;
    let kb = Kb::read(&kb, 1).map_err(|r| refused("kb.saturate", &r))?;
    // RFC-0024 §S3, §S4: E74 under a ring, or while any tag is recorded.
    let p = kb.provenance().map_err(|r| refused("kb.saturate", &r))?;
    if p.ring.is_some() || !p.tags.is_empty() {
        return Err(Error(format!("{up}: saturate: a ring or tags are set")));
    }
    let mut bridge = VmBridge::new(vm, up);
    let saturated = super::chain::saturate(&kb, &mut bridge).map_err(stop)?;
    bridge.vm.push(saturated.into_value());
    Ok(())
}

fn eff(consumes: u8, produces: u8) -> StackEffect {
    StackEffect::fixed(consumes, produces)
}

pub fn register(r: &mut Registry) {
    let map = |c| eff(c, 1).leaving(Leaves::Tag(MAP));
    r.register_native("kb.new", kb_new, map(0), WordKind::Sync);
    r.register_native("kb!", kb_bang, map(1), WordKind::Sync);
    // Down to a NODATA or the bottom, so no pair says it (D12).
    r.register_native(
        "kb.consult*",
        kb_consult,
        StackEffect::opaque(0),
        WordKind::Sync,
    );
    // The KB is beneath the other operand; a `.` form holds the KB, D111's
    // container family, so its slot is 1.
    r.register_native("kb.assert", kb_assert, eff(2, 1), WordKind::Sync);
    crate::wb::bench!(r, "kb.assert", kb_assert, 2, 1);
    r.register_native("kb.asserta", kb_asserta, eff(2, 1), WordKind::Sync);
    crate::wb::bench!(r, "kb.asserta", kb_asserta, 2, 1);
    r.register_native("kb.retract", kb_retract, eff(2, 1), WordKind::Sync);
    crate::wb::bench!(r, "kb.retract", kb_retract, 2, 1);
    r.register_native("kb.merge", kb_merge, eff(2, 1), WordKind::Sync);
    crate::wb::bench!(r, "kb.merge", kb_merge, 2, 1);
    r.register_native(
        "kb.clauses",
        kb_clauses,
        eff(1, 1).leaving(Leaves::Tag(LIST)),
        WordKind::Sync,
    );
    crate::wb::bench!(r, "kb.clauses", kb_clauses);
    r.register_native("kb.inferences", kb_inferences, eff(2, 1), WordKind::Sync);
    crate::wb::bench!(r, "kb.inferences", kb_inferences, 2, 1);
    r.register_native("kb.askable", kb_askable, eff(3, 1), WordKind::Sync);
    crate::wb::bench!(r, "kb.askable", kb_askable, 3, 2);
    r.register_native("kb.table", kb_table, eff(3, 1), WordKind::Sync);
    crate::wb::bench!(r, "kb.table", kb_table, 3, 2);
    // RFC-0024 §S1: the ring and the tags, sync, each with its `.` form.
    r.register_native("kb.ring", kb_ring, map(2), WordKind::Sync);
    crate::wb::bench!(r, "kb.ring", kb_ring, 2, 1);
    r.register_native("kb.tag", kb_tag, map(3), WordKind::Sync);
    crate::wb::bench!(r, "kb.tag", kb_tag, 3, 2);
    r.register_native(
        "kb.tags",
        kb_tags,
        eff(1, 1).leaving(Leaves::Tag(LIST)),
        WordKind::Sync,
    );
    crate::wb::bench!(r, "kb.tags", kb_tags);
    // RFC-0024 §S7: the KB is beneath `p q n`, so its form's slot is 3.
    r.register_native("kb.contrary", kb_contrary, map(4), WordKind::Sync);
    crate::wb::bench!(r, "kb.contrary", kb_contrary, 4, 3);
    // Opaque: a bridge may re-enter evaluation, and no `.` form (D111).
    for (name, f) in [
        ("kb.query", kb_query as bund2_api::NativeFn),
        ("kb.once", kb_once),
        ("kb.holds", kb_holds),
        ("kb.prove", kb_prove),
        // RFC-0024 §S6.
        ("kb.explain", kb_explain),
        // RFC-0024 §S7.
        ("kb.verdict", kb_verdict),
    ] {
        r.register_native(name, f, StackEffect::opaque(2), WordKind::Sync);
    }
    r.register_native(
        "kb.saturate",
        kb_saturate,
        StackEffect::opaque(1),
        WordKind::Sync,
    );
    // Its depth is the arity it is handed.
    r.register_native("kb.call", kb_call, StackEffect::opaque(3), WordKind::Sync);
    // `register`'s shape: three operands in, a word bound, nothing left.
    r.register_native("kb.word", kb_word, eff(3, 0), WordKind::Sync);
}

/// **Criterion 1a**: each building word's answer, each `.` form's, and each
/// code the building words raise, by its text.
#[cfg(test)]
mod tests {
    use bund2_api::Vm as _;
    use bund2_interp::Interp;
    use bund2_value::BundValue;

    use crate::kb::store::Kb;

    /// Push `before`, then run `src`.
    fn run_on(before: Vec<BundValue>, src: &str) -> Result<Interp, String> {
        let mut i = Interp::new();
        crate::register_all(&mut i.registry);
        for v in before {
            i.push(v);
        }
        let stream = bund2_syntax::compile(src).map_err(|e| e.render(src))?;
        i.eval(&stream).map_err(|e| {
            e.0.rsplit_once(" returned error: ")
                .map_or(e.0.clone(), |(_, m)| m.to_string())
        })?;
        Ok(i)
    }

    fn run(src: &str) -> Interp {
        run_on(Vec::new(), src).unwrap_or_else(|e| panic!("{src} failed: {e}"))
    }

    fn top(src: &str) -> BundValue {
        run(src).peek().unwrap_or_else(|| panic!("{src}: empty"))
    }

    fn err_on(before: Vec<BundValue>, src: &str) -> String {
        match run_on(before, src) {
            Ok(_) => panic!("{src} was expected to fail"),
            Err(e) => e,
        }
    }

    fn err(src: &str) -> String {
        err_on(Vec::new(), src)
    }

    /// The clauses of the KB on top of `src`'s stack, as one LIST's display.
    fn clauses(src: &str) -> String {
        let kb = Kb::read(&top(src), 1).unwrap_or_else(|r| panic!("{src}: {}", r.text()));
        BundValue::list(kb.clauses().unwrap()).display()
    }

    /// How `src`, a LIST literal, displays: what `clauses` should equal.
    fn shown(src: &str) -> String {
        top(src).display()
    }

    const FAMILY: &str = "[ [ parent tom bob ] [ parent bob ann ] \
                          [ [ grandparent X Z ] ← [ parent X Y ] [ parent Y Z ] ] ]";

    #[test]
    fn kb_new_has_no_clauses() {
        let kb = top("kb.new");
        let m = kb.as_map().unwrap();
        assert_eq!(
            m.get("type").and_then(BundValue::as_str).as_deref(),
            Some("kb")
        );
        assert_eq!(clauses("kb.new"), BundValue::list(Vec::new()).display());
    }

    /// `kb!` keys each clause by its head and drops a rule's `←`;
    /// `kb.clauses` answers in `preds` key order, then clause order.
    #[test]
    fn kb_bang_builds_and_clauses_reads_back() {
        assert_eq!(
            clauses(&format!("{FAMILY} kb!")),
            shown(
                "[ [ [ grandparent X Z ] [ parent X Y ] [ parent Y Z ] ] \
                   [ parent tom bob ] [ parent bob ann ] ]"
            )
        );
        let kb = top(&format!("{FAMILY} kb!"));
        let preds = kb.as_map().unwrap().get("preds").unwrap().as_map().unwrap();
        assert_eq!(
            preds.keys().collect::<Vec<_>>(),
            ["grandparent/2", "parent/2"]
        );
        // `<-` is the other spelling; `[ ready ← … ]` is a fact of arity 2.
        let kb = top("[ [ [ ready ] <- [ p ] ] [ go ← now ] ] kb!");
        let preds = kb.as_map().unwrap().get("preds").unwrap().as_map().unwrap();
        assert_eq!(preds.keys().collect::<Vec<_>>(), ["go/2", "ready/0"]);
        // `p/10` before `p/2`: `preds` is a BTreeMap.
        assert_eq!(
            clauses("[ [ p a b ] [ p a b c d e f g h i j ] ] kb!"),
            shown("[ [ p a b c d e f g h i j ] [ p a b ] ]")
        );
        // Atoms are heads whatever they were written as.
        let kb = top("[ ready :go ] kb!");
        let preds = kb.as_map().unwrap().get("preds").unwrap().as_map().unwrap();
        assert_eq!(preds.keys().collect::<Vec<_>>(), ["go/0", "ready/0"]);
        let stack = run(&format!("{FAMILY} kb! kb.clauses")).snapshot();
        assert_eq!(stack.len(), 1);
    }

    /// Down to a NODATA, which it consumes, oldest first; or to the bottom.
    #[test]
    fn kb_consult_takes_down_to_nodata_or_the_bottom() {
        let i = run("7 ∅ [ p a ] [ p b ] kb.consult*");
        let stack = i.snapshot();
        assert_eq!(stack.len(), 2, "{stack:?}");
        assert_eq!(stack[0].display(), "7");
        assert_eq!(
            clauses("7 ∅ [ p a ] [ p b ] kb.consult*"),
            shown("[ [ p a ] [ p b ] ]")
        );
        assert_eq!(run("[ p a ] [ p b ] kb.consult*").snapshot().len(), 1);
        assert_eq!(
            clauses("kb.consult*"),
            BundValue::list(Vec::new()).display()
        );
    }

    #[test]
    fn assert_appends_and_asserta_prepends() {
        assert_eq!(
            clauses("[ [ p a ] ] kb! [ p b ] kb.assert"),
            shown("[ [ p a ] [ p b ] ]")
        );
        assert_eq!(
            clauses("[ [ p a ] ] kb! [ p b ] kb.asserta"),
            shown("[ [ p b ] [ p a ] ]")
        );
        assert_eq!(
            clauses("kb.new [ [ q X ] ← [ p X ] ] kb.assert"),
            shown("[ [ [ q X ] [ p X ] ] ]")
        );
    }

    /// The first clause whose renamed head and body unify; none, unchanged.
    #[test]
    fn retract_removes_the_first_clause_that_unifies() {
        let kb = "[ [ p a ] [ p b ] [ p a ] [ [ q X ] ← [ p X ] ] ] kb!";
        assert_eq!(
            clauses(&format!("{kb} [ p a ] kb.retract")),
            shown("[ [ p b ] [ p a ] [ [ q X ] [ p X ] ] ]")
        );
        assert_eq!(
            clauses(&format!("{kb} [ p Y ] kb.retract")),
            shown("[ [ p b ] [ p a ] [ [ q X ] [ p X ] ] ]")
        );
        // A rule matches by head and body; a variable renames.
        assert_eq!(
            clauses(&format!("{kb} [ [ q Z ] ← [ p Z ] ] kb.retract")),
            shown("[ [ p a ] [ p b ] [ p a ] ]")
        );
        // The body must unify too: `q(a)` the fact is not `q(X) :- p(X)`.
        assert_eq!(clauses(&format!("{kb} [ q a ] kb.retract")), clauses(kb));
        assert_eq!(clauses(&format!("{kb} [ p c ] kb.retract")), clauses(kb));
        // Retracting the last clause of a predicate removes its key.
        let kb = top("[ [ p a ] ] kb! [ p a ] kb.retract");
        let preds = kb.as_map().unwrap().get("preds").unwrap().as_map().unwrap();
        assert!(preds.is_empty(), "{preds:?}");
    }

    #[test]
    fn merge_puts_the_second_after_the_first_per_predicate() {
        let src = "[ [ p a ] [ q a ] ] kb! 5 kb.inferences \
                   [ [ p b ] [ r b ] ] kb! 9 kb.inferences kb.merge";
        assert_eq!(clauses(src), shown("[ [ p a ] [ p b ] [ q a ] [ r b ] ]"));
        let kb = top(src);
        assert_eq!(
            kb.as_map()
                .unwrap()
                .get("inferences")
                .and_then(BundValue::as_int),
            Some(5)
        );
        let kb =
            top("kb.new :tabled [ \"p/1\" ] set kb.new :tabled [ \"p/1\" \"q/1\" ] set kb.merge");
        let tabled = kb.as_map().unwrap().get("tabled").unwrap().display();
        assert_eq!(tabled, shown("[ \"p/1\" \"q/1\" ]"));
    }

    #[test]
    fn inferences_sets_the_cap() {
        let kb = top("kb.new 1000 kb.inferences");
        assert_eq!(
            kb.as_map()
                .unwrap()
                .get("inferences")
                .and_then(BundValue::as_int),
            Some(1000)
        );
        let kb = top("kb.new -1 kb.inferences");
        assert_eq!(
            kb.as_map()
                .unwrap()
                .get("inferences")
                .and_then(BundValue::as_int),
            Some(-1)
        );
    }

    /// Every form: the KB from the workbench, the answer back there, and the
    /// same answer as the plain word.
    #[test]
    fn each_form_holds_the_kb_on_the_workbench() {
        const KB: &str = "[ [ p a ] [ q a ] ] kb!";
        let forms: [(&str, &str); 8] = [
            ("kb.assert", "[ p b ]"),
            ("kb.asserta", "[ p b ]"),
            ("kb.retract", "[ p a ]"),
            ("kb.merge", "[ [ p c ] ] kb!"),
            ("kb.clauses", ""),
            ("kb.inferences", "10"),
            ("kb.askable", ":p 1"),
            ("kb.table", ":p 1"),
        ];
        for (word, rest) in forms {
            let plain = run(&format!("7 {KB} {rest} {word}"));
            let mut bench = run(&format!("7 {KB} . {rest} {word}."));
            let stack = plain.snapshot();
            assert_eq!(stack.len(), 2, "{word}: {stack:?}");
            assert_eq!(
                bench
                    .snapshot()
                    .iter()
                    .map(BundValue::display)
                    .collect::<Vec<_>>(),
                ["7"],
                "{word}."
            );
            let answer = bench.pull_workbench().unwrap();
            assert_eq!(bench.workbench_depth(), 0, "{word}.");
            assert_eq!(answer.display(), stack[1].display(), "{word}.");
        }
    }

    // The codes, by text (§S12).

    #[test]
    fn e00_is_the_house_text_unprefixed() {
        for (word, n) in [
            ("kb!", 0),
            ("kb.assert", 1),
            ("kb.asserta", 1),
            ("kb.retract", 1),
            ("kb.merge", 1),
            ("kb.clauses", 0),
            ("kb.inferences", 1),
            ("kb.askable", 2),
            ("kb.table", 2),
        ] {
            let pad = "kb.new ".repeat(n);
            assert_eq!(
                err(&format!("{pad}{word}")),
                format!("Stack is too shallow for inline {word}"),
                "{word}"
            );
        }
    }

    #[test]
    fn e01_names_the_operand() {
        assert_eq!(
            err("dict [ p a ] kb.assert"),
            "KB.ASSERT: #2 parameter must be a knowledge base"
        );
        assert_eq!(
            err("dict :type :graph set [ p a ] kb.retract"),
            "KB.RETRACT: #2 parameter must be a knowledge base"
        );
        assert_eq!(
            err("kb.new dict kb.merge"),
            "KB.MERGE: #1 parameter must be a knowledge base"
        );
        assert_eq!(
            err("dict kb.new kb.merge"),
            "KB.MERGE: #2 parameter must be a knowledge base"
        );
        assert_eq!(
            err("[ 1 ] kb.clauses"),
            "KB.CLAUSES: #1 parameter must be a knowledge base"
        );
        assert_eq!(
            err("42 5 kb.inferences"),
            "KB.INFERENCES: #2 parameter must be a knowledge base"
        );
    }

    #[test]
    fn e02_names_the_key_read() {
        assert_eq!(
            err("kb.new :preds 42 set [ p a ] kb.assert"),
            "KB.ASSERT: malformed knowledge base: preds is not a MAP"
        );
        assert_eq!(
            err("kb.new :preds 42 set kb.clauses"),
            "KB.CLAUSES: malformed knowledge base: preds is not a MAP"
        );
        let mut preds = std::collections::BTreeMap::new();
        preds.insert("p/1".to_string(), BundValue::int(3));
        let kb = Kb::new().into_value().set("preds", BundValue::map(preds));
        assert_eq!(
            err_on(vec![kb.clone()], "[ p a ] kb.assert"),
            "KB.ASSERT: malformed knowledge base: preds p/1 is not a LIST"
        );
        // Only what is read is checked: `q/1` is not `p/1`.
        assert!(run_on(vec![kb], "[ q a ] kb.assert").is_ok());
        assert_eq!(
            err("kb.new :tabled 3 set kb.new kb.merge"),
            "KB.MERGE: malformed knowledge base: tabled is not a LIST"
        );
        assert_eq!(
            err("kb.new kb.new :askable [ 3 ] set kb.merge"),
            "KB.MERGE: malformed knowledge base: askable is not a LIST of STRING"
        );
    }

    #[test]
    fn e03_refuses_a_reserved_head() {
        assert_eq!(
            err("[ [ = a b ] ] kb!"),
            "KB!: =/2 is reserved and cannot be defined"
        );
        assert_eq!(
            err("kb.new [ [ not x y z ] ← [ p ] ] kb.assert"),
            "KB.ASSERT: not/3 is reserved and cannot be defined"
        );
        // Every phase's pairs are reserved now; `true` the BOOL is `true/0`.
        assert_eq!(
            err("[ [ dif a b ] ] kb!"),
            "KB!: dif/2 is reserved and cannot be defined"
        );
        assert_eq!(
            err("kb.new [ label X ] kb.asserta"),
            "KB.ASSERTA: label/1 is reserved and cannot be defined"
        );
        assert_eq!(
            err("[ true ] kb!"),
            "KB!: true/0 is reserved and cannot be defined"
        );
        // `in/1` is not reserved, and `kb.retract` does not refuse one.
        assert!(run_on(Vec::new(), "[ [ in a ] ] kb!").is_ok());
        assert!(run_on(Vec::new(), "kb.new [ = a b ] kb.retract").is_ok());
    }

    #[test]
    fn e04_e05_e26_refuse_a_value_that_is_not_a_term() {
        let bad_var = BundValue::list(vec![BundValue::call("p"), BundValue::call("X|Y")]);
        assert_eq!(
            err_on(vec![BundValue::list(vec![bad_var.clone()])], "kb!"),
            "KB!: X|Y is not a variable name: it contains '|'"
        );
        assert_eq!(
            err_on(vec![bad_var], "kb.new swap kb.retract"),
            "KB.RETRACT: X|Y is not a variable name: it contains '|'"
        );
        let e = err("[ [ [ p [ :a | ] ] ] ] kb!");
        assert!(
            e.starts_with("KB!: '|' must stand between a head and a tail in "),
            "{e}"
        );
        let ctx = BundValue::list(vec![
            BundValue::list(vec![BundValue::call("p")]),
            BundValue::context(),
        ]);
        let e = err_on(vec![ctx], "kb.new swap kb.assert");
        assert!(
            e.starts_with("KB.ASSERT: a CONTEXT cannot be a term: "),
            "{e}"
        );
    }

    #[test]
    fn e06_refuses_a_head_that_is_not_an_atom_or_a_compound() {
        assert_eq!(
            err("[ 42 ] kb!"),
            "KB!: a clause head must be an atom or a compound: 42"
        );
        let e = err("kb.new [ :tom :bob ] kb.assert");
        assert!(
            e.starts_with("KB.ASSERT: a clause head must be an atom or a compound: "),
            "{e}"
        );
        let e = err("kb.new [ [ X ] ← [ p ] ] kb.retract");
        assert!(
            e.starts_with("KB.RETRACT: a clause head must be an atom or a compound: "),
            "{e}"
        );
        assert!(err("[ nil ] kb!").starts_with("KB!: a clause head must be"));
        assert!(err("∅ [ [ 1 2 ] ← [ p ] ] kb.consult*").starts_with("KB.CONSULT*: a clause head"));
    }

    #[test]
    fn e07_refuses_kb_bang_without_a_list() {
        assert_eq!(err("42 kb!"), "KB!: #1 parameter must be a list of clauses");
    }

    #[test]
    fn e08_refuses_a_cap_that_is_not_an_int() {
        assert_eq!(
            err("kb.new \"x\" kb.inferences"),
            "KB.INFERENCES: #1 parameter must be INT, found String"
        );
        assert_eq!(
            err("kb.new 1.5 kb.inferences"),
            "KB.INFERENCES: #1 parameter must be INT, found Float"
        );
    }

    #[test]
    fn e59_refuses_a_merge_both_tabled_and_askable() {
        assert_eq!(
            err("kb.new :tabled [ \"p/1\" ] set kb.new :askable [ \"p/1\" ] set kb.merge"),
            "KB.MERGE: p/1 cannot be both tabled and askable"
        );
    }

    /// `kb.askable` names `functor/n` in `askable`, once, keeping the names
    /// already there (M8).
    #[test]
    fn kb_askable_names_the_predicate_once() {
        let kb = top("kb.new :has 1 kb.askable :says 1 kb.askable :has 1 kb.askable");
        let askable = kb.as_map().unwrap().get("askable").unwrap().display();
        assert_eq!(askable, shown("[ \"has/1\" \"says/1\" ]"));
        // A predicate with clauses can be askable too.
        let kb = top("[ [ has fur ] ] kb! \"has\" 1 kb.askable");
        assert_eq!(
            kb.as_map().unwrap().get("askable").unwrap().display(),
            shown("[ \"has/1\" ]")
        );
    }

    #[test]
    fn kb_askable_refuses_as_section_s9_says() {
        assert_eq!(
            err("1 :p 1 kb.askable"),
            "KB.ASKABLE: #3 parameter must be a knowledge base"
        );
        assert_eq!(
            err("kb.new :p -1 kb.askable"),
            "KB.ASKABLE: the functor must be a STRING and the arity a non-negative INT"
        );
        assert_eq!(
            err("kb.new 1 1 kb.askable"),
            "KB.ASKABLE: the functor must be a STRING and the arity a non-negative INT"
        );
        assert_eq!(
            err("kb.new :not 1 kb.askable"),
            "KB.ASKABLE: not/1 is reserved and cannot be defined"
        );
        assert_eq!(
            err("kb.new :tabled [ \"p/1\" ] set :p 1 kb.askable"),
            "KB.ASKABLE: p/1 cannot be both tabled and askable"
        );
        assert_eq!(
            err("kb.new :askable 3 set :p 1 kb.askable"),
            "KB.ASKABLE: malformed knowledge base: askable is not a LIST"
        );
    }

    /// `kb.table` names `functor/n` in `tabled`, once, and refuses as
    /// `kb.askable` does (M10).
    #[test]
    fn kb_table_names_the_predicate_once() {
        let kb = top("kb.new :path 2 kb.table :edge 2 kb.table :path 2 kb.table");
        let tabled = kb.as_map().unwrap().get("tabled").unwrap().display();
        assert_eq!(tabled, shown("[ \"path/2\" \"edge/2\" ]"));
        assert_eq!(
            err("1 :p 1 kb.table"),
            "KB.TABLE: #3 parameter must be a knowledge base"
        );
        assert_eq!(
            err("kb.new :p -1 kb.table"),
            "KB.TABLE: the functor must be a STRING and the arity a non-negative INT"
        );
        assert_eq!(
            err("kb.new :dif 2 kb.table"),
            "KB.TABLE: dif/2 is reserved and cannot be defined"
        );
        assert_eq!(
            err("kb.new :p 1 kb.askable :p 1 kb.table"),
            "KB.TABLE: p/1 cannot be both tabled and askable"
        );
        assert_eq!(
            err("kb.new :tabled 3 set :p 1 kb.table"),
            "KB.TABLE: malformed knowledge base: tabled is not a LIST"
        );
    }

    /// A term as a reader writes it: a LIST in brackets, a name (CALL,
    /// STRING or PTR) bare, NODATA `∅`; so the engine's read-back, whose
    /// atoms are STRINGs, compares with a literal, whose atoms are CALLs.
    fn plain(v: &BundValue) -> String {
        match v.dt() {
            bund2_value::LIST => {
                let items: Vec<String> = v.as_list().unwrap_or(&[]).iter().map(plain).collect();
                format!("[ {} ]", items.join(" ")).replace("[  ]", "[]")
            }
            bund2_value::CALL | bund2_value::STRING | bund2_value::PTR => v.as_str().unwrap(),
            bund2_value::NODATA => "∅".into(),
            _ => v.display(),
        }
    }

    /// The draft's §5 ledger (RFC-0024 §S6): the heron's wool has no rate.
    const LEDGER: &str = "[ [ ship marta salt 40 ] [ ship gull wax 12 ] \
        [ ship osprey herring 25 ] [ ship heron wool 8 ] \
        [ rate salt 3 ] [ rate wax 5 ] [ rate herring 2 ] [ mooring 20 ] \
        [ [ due S D ] ← [ ship S C U ] [ rate C R ] [ mooring M ] \
          [ is D { U R * M + } ] ] ] kb!";

    /// `kb.explain`'s one `unfounded` MAP: its `goal` and `missing`, as
    /// displayed, after checking the shape.
    fn unfounded(src: &str) -> (String, String) {
        let list = top(src);
        let items = list
            .as_list()
            .unwrap_or_else(|| panic!("{src}: not a LIST"));
        assert_eq!(items.len(), 1, "{src}: {}", list.display());
        let m = items[0].as_map().unwrap();
        assert_eq!(m.len(), 3, "{src}: {}", list.display());
        assert_eq!(m["status"].as_str().as_deref(), Some("unfounded"));
        (plain(&m["goal"]), plain(&m["missing"]))
    }

    fn missing(src: &str) -> String {
        unfounded(src).1
    }

    /// **RFC-0024 criterion 7**: the heron's missing premise, read back with
    /// NODATA for R, and the goal as it was given.
    #[test]
    fn explain_names_the_herons_missing_rate() {
        let (goal, miss) = unfounded(&format!("{LEDGER} [ due heron D ] kb.explain"));
        assert_eq!(goal, "[ due heron D ]");
        assert_eq!(miss, "[ [ rate wool ∅ ] ]");
    }

    /// Criterion 7: a goal with answers answers `kb.prove`'s LIST exactly.
    #[test]
    fn explain_of_a_goal_with_answers_is_kb_proves_list() {
        for goal in ["[ due marta D ]", "[ due S D ]", "[ mooring M ]"] {
            assert_eq!(
                top(&format!("{LEDGER} {goal} kb.explain")).display(),
                top(&format!("{LEDGER} {goal} kb.prove")).display(),
                "{goal}"
            );
        }
    }

    /// Criterion 7: failure under `not`, a `findall` goal and an `if`
    /// condition is no gap, transitively; outside them the same call is.
    #[test]
    fn explain_does_not_count_what_not_findall_and_if_test() {
        let kb = "[ [ x 1 ] [ y 1 ] [ [ via ] ← [ y 2 ] ] ] kb!";
        let none = "[]";
        for goal in [
            "[ [ not [ x 2 ] ] [ fail ] ]",
            "[ [ not [ via ] ] [ fail ] ]",
            "[ [ findall Z [ via ] L ] [ fail ] ]",
            "[ [ findall Z [ x 2 ] L ] [ fail ] ]",
            "[ if [ via ] [ true ] [ fail ] ]",
            "[ if [ [ x 2 ] ] [ true ] [ fail ] ]",
        ] {
            assert_eq!(missing(&format!("{kb} {goal} kb.explain")), none, "{goal}");
        }
        assert_eq!(missing(&format!("{kb} [ via ] kb.explain")), "[ [ y 2 ] ]");
        // An `if`'s branches are outside its condition.
        assert_eq!(
            missing(&format!("{kb} [ if [ x 1 ] [ x 3 ] [ fail ] ] kb.explain")),
            "[ [ x 3 ] ]"
        );
        // In the order first met, one per variant.
        assert_eq!(
            missing(&format!(
                "{kb} [ or [ [ x 4 ] ] [ [ y 5 ] ] [ [ x 4 ] ] [ [ x A ] [ y 9 ] ] ] kb.explain"
            )),
            "[ [ x 4 ] [ y 5 ] [ y 9 ] ]"
        );
    }

    /// Criterion 7: a goal failing only on a `test` has no missing premise.
    #[test]
    fn explain_of_a_failing_test_lists_nothing() {
        assert_eq!(
            missing(&format!(
                "{LEDGER} [ [ ship S C U ] [ test {{ false }} ] ] kb.explain"
            )),
            "[]"
        );
    }

    /// Criterion 7: an undefined predicate is E12, and an askable goal no
    /// clause answers E50, as under `kb.prove`.
    #[test]
    fn explain_stops_on_e12_and_e50() {
        let e = err(&format!(
            "{LEDGER} [ [ ship heron C U ] [ tariff C R ] ] kb.explain"
        ));
        assert!(
            e.starts_with("KB.EXPLAIN: existence error: unknown predicate tariff/2"),
            "{e}"
        );
        let e = err("[ [ x 1 ] ] kb! :w 1 kb.askable [ w 3 ] kb.explain");
        assert!(
            e.starts_with("KB.EXPLAIN: ")
                && e.contains("is askable, and this query has no ask lambda"),
            "{e}"
        );
    }

    /// Criterion 7: a tabled call is missing iff its variant is headless and
    /// the call is counted, leader or consumer.
    #[test]
    fn explain_lists_a_headless_tabled_call_once_when_counted() {
        let kb = "[ [ t b ] ] kb! :t 1 kb.table";
        let ta = "[ [ t a ] ]";
        assert_eq!(
            missing(&format!(
                "{kb} [ or [ [ t a ] [ fail ] ] [ [ t a ] ] ] kb.explain"
            )),
            ta
        );
        assert_eq!(
            missing(&format!("{kb} [ [ not [ t a ] ] [ t a ] ] kb.explain")),
            ta
        );
        assert_eq!(
            missing(&format!(
                "{kb} [ [ not [ t a ] ] [ test {{ false }} ] ] kb.explain"
            )),
            "[]"
        );
        // Empty because its body failed: not headless.
        assert_eq!(
            missing("[ [ [ s X ] ← [ = X 1 ] ] ] kb! :s 1 kb.table [ s 2 ] kb.explain"),
            "[]"
        );
    }

    /// **RFC-0024 criterion 11**: `bund2 check` tracks `kb.explain` as an
    /// asking word, 2 → LIST, and reports it short of an operand.
    #[test]
    fn check_tracks_explain_as_an_asking_word() {
        let i = run("1");
        let check = |src: &str| {
            let stream = bund2_syntax::compile(src).unwrap();
            crate::check::check(&stream, &i.registry, 0)
        };
        let r = check("kb.new [ p ] kb.explain len 1 +");
        assert!(r.findings.is_empty() && r.abandoned == 0, "{r:?}");
        let r = check("[ p ] kb.explain");
        assert_eq!(r.findings.len(), 1, "{r:?}");
        assert_eq!(r.findings[0].word, "kb.explain");
    }

    /// RFC-0024 §S1: opaque, two operands, no `.` form.
    #[test]
    fn explain_is_opaque_over_two_and_has_no_form() {
        let i = run("1");
        let e = i.registry.effect_of("kb.explain").unwrap();
        assert_eq!(
            format!("{e:?}"),
            format!("{:?}", bund2_api::StackEffect::opaque(2))
        );
        assert!(i.registry.effect_of("kb.explain.").is_none());
    }
}
