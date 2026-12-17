//! **Pipes, a LIST at a time** — RFC-0025 §S5, D301 Q3 A and Q4 C.
//!
//! A *stage* takes one LIST and leaves one. `filter` is a new stage-shaped
//! word; `pipe` runs a LIST of stages over a LIST; `pipe.bound` sets how long
//! a LIST any stage may leave, a count of values kept in the VM's context so
//! a `vm.spawn` child inherits it (R11).
//!
//! Each word is Bund2's own (D72), has no `.` form (R1), reports a failure as
//! `<NAME> returns: <reason>` (R2), and checks a shallow stack before it
//! pulls (§S1). None is gated: `--noio` and `--noexec` leave all three
//! running (§S4, D303). `fold`, `*loop`, `|` and
//! `ensure_stack_with_capacity` are untouched (Z0).
//!
//! Measured on macOS; CI runs the same tests on Linux (Q9).

use bund2_api::{Error, Registry, StackEffect, Vm, WordKind};
use bund2_value::{BundValue, LAMBDA, LIST, STRING};

use crate::os::{fail, shallow};
use crate::pull::operand;

/// A failure inside a body a word ran, prefixed with what ran it — unless it
/// is an exit the body asked for or an internal error, whose texts are how
/// the interpreter recognises them and so must reach it unchanged.
fn inside(e: Error, prefix: impl std::fmt::Display) -> Error {
    if e.is_exited() || e.is_internal() {
        e
    } else {
        e.context(prefix)
    }
}

/// A value's type in capitals, as the refusals name it.
fn kind(v: &BundValue) -> String {
    v.type_name().to_uppercase()
}

/// `filter` — `[ … ] { pred } filter`: the elements for which the lambda
/// leaves `true`, in order (§S5). The operands are `map`'s: the lambda on
/// top, the LIST beneath (`map_word` in `seq.rs`), and like `map` it pushes
/// each element, runs the body, and pulls one value back.
///
/// Refusals: `FILTER returns: the lambda is <TYPE>, not a LAMBDA`, `the list
/// is <TYPE>, not a LIST`, `the lambda left nothing`, and §S5's `the lambda
/// left <TYPE>, not a BOOL`. A failure inside the body is reported behind
/// `FILTER returns: `.
fn filter_word(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "FILTER";
    shallow(vm, W, 2)?;
    let body = operand(vm, W, 1)?;
    let list = operand(vm, W, 2)?;
    if body.dt() != LAMBDA {
        return Err(fail(
            W,
            format!("the lambda is {}, not a LAMBDA", kind(&body)),
        ));
    }
    if list.dt() != LIST {
        return Err(fail(W, format!("the list is {}, not a LIST", kind(&list))));
    }
    let items = list
        .as_list()
        .ok_or_else(|| Error::internal("a LIST value carried no items"))?
        .to_vec();
    let mut kept = Vec::new();
    for v in items {
        vm.push(v.clone());
        vm.eval_lambda(&body)
            .map_err(|e| inside(e, format!("{W} returns: ")))?;
        match vm.pull() {
            Some(BundValue::Bool(true, _)) => kept.push(v),
            Some(BundValue::Bool(false, _)) => {}
            Some(other) => {
                return Err(fail(
                    W,
                    format!("the lambda left {}, not a BOOL", kind(&other)),
                ));
            }
            None => return Err(fail(W, "the lambda left nothing")),
        }
    }
    vm.push(BundValue::list(kept));
    Ok(())
}

/// `pipe` — `<LIST> [ stage₁ stage₂ … ] pipe`: each stage run in order with
/// the current LIST on top of the current stack (§S5).
///
/// **The stage check.** A stage must leave exactly one value more than it
/// found beneath the LIST, and that value must be a LIST; anything else is
/// `PIPE returns: stage <n> left no LIST`, `n` counted from 1. Only the
/// current stack is counted, not other stacks or the workbench. A LIST
/// longer than the VM's bound is `PIPE returns: stage <n> left <len> values,
/// over the bound of <bound>` (Q4 C); the input is checked against it before
/// stage 1, as `the input has <len> values, over the bound of <bound>`.
///
/// **A stage is a LAMBDA or a STRING** (R10). A STRING is dispatched exactly
/// as a CALL of that name is, through [`Vm::apply`], in RFC-0002's order:
/// command, `autoadd`, `$`, alias, lambda, native (D305). An unknown name is
/// `PIPE returns: stage <n>: <name> not registered`, asked before the CALL
/// is applied through [`Vm::effect_of`], which answers for a command or a
/// native by that same order, and [`Vm::is_lambda`] for a lambda a `$` does
/// not skip. The same question is asked under `autoadd`, where dispatch
/// appends the CALL of a known name to the LIST (its `autoadd` arm), which
/// passes the stage check; a name the interpreter has never seen is refused
/// there by dispatch too, so the refusal is §S5's text in both modes.
///
/// Other refusals: `the input is <TYPE>, not a LIST`, `the stages are
/// <TYPE>, not a LIST`, `stage <n> is <TYPE>, not a LAMBDA or a STRING`. A
/// failure inside a stage is reported behind `PIPE returns: stage <n>: `.
fn pipe_word(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "PIPE";
    shallow(vm, W, 2)?;
    let stages = operand(vm, W, 1)?;
    let input = operand(vm, W, 2)?;
    if input.dt() != LIST {
        return Err(fail(
            W,
            format!("the input is {}, not a LIST", kind(&input)),
        ));
    }
    if stages.dt() != LIST {
        return Err(fail(
            W,
            format!("the stages are {}, not a LIST", kind(&stages)),
        ));
    }
    let stages = stages
        .as_list()
        .ok_or_else(|| Error::internal("a LIST value carried no items"))?
        .to_vec();
    let bound = vm.context().pipe_bound;
    let len = input.as_list().map_or(0, |l| l.len());
    if len > bound {
        return Err(fail(
            W,
            format!("the input has {len} values, over the bound of {bound}"),
        ));
    }
    let beneath = vm.depth();
    let mut current = input;
    for (i, stage) in stages.iter().enumerate() {
        let n = i + 1;
        let call = match stage.dt() {
            LAMBDA => None,
            STRING => {
                let name = stage
                    .as_str()
                    .ok_or_else(|| Error::internal("a STRING value carried no text"))?;
                if vm.effect_of(&name).is_none() && (name.starts_with('$') || !vm.is_lambda(&name))
                {
                    return Err(fail(W, format!("stage {n}: {name} not registered")));
                }
                Some(name)
            }
            _ => {
                return Err(fail(
                    W,
                    format!("stage {n} is {}, not a LAMBDA or a STRING", kind(stage)),
                ));
            }
        };
        vm.push(current);
        let ran = match call {
            None => vm.eval_lambda(stage),
            Some(name) => vm.apply(BundValue::call(name)),
        };
        ran.map_err(|e| inside(e, format!("{W} returns: stage {n}: ")))?;
        if vm.depth() != beneath + 1 || vm.peek().is_none_or(|v| v.dt() != LIST) {
            return Err(fail(W, format!("stage {n} left no LIST")));
        }
        current = vm
            .pull()
            .ok_or_else(|| Error::internal("the stage's LIST went between peek and pull"))?;
        let len = current.as_list().map_or(0, |l| l.len());
        if len > bound {
            return Err(fail(
                W,
                format!("stage {n} left {len} values, over the bound of {bound}"),
            ));
        }
    }
    vm.push(current);
    Ok(())
}

/// `pipe.bound` — `n pipe.bound`: the most values a LIST in `pipe` may hold,
/// in this VM and the children it spawns from now on (R11; the default is
/// [`bund2_api::os::DEFAULT_PIPE_BOUND`]). Anything but a positive INTEGER is
/// `PIPE.BOUND returns: the bound must be a positive INTEGER`.
fn pipe_bound(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "PIPE.BOUND";
    shallow(vm, W, 1)?;
    let v = operand(vm, W, 1)?;
    let n = v
        .as_int()
        .filter(|_| v.dt() == bund2_value::INTEGER)
        .and_then(|n| usize::try_from(n).ok())
        .filter(|n| *n > 0)
        .ok_or_else(|| fail(W, "the bound must be a positive INTEGER"))?;
    vm.context_mut().pipe_bound = n;
    Ok(())
}

pub fn register(r: &mut Registry) {
    // Opaque as `map` is: each runs lambdas, so what is left is theirs. The
    // floors are the operands (§S5's table).
    r.register_native(
        "filter",
        filter_word,
        StackEffect::opaque(2),
        WordKind::Sync,
    );
    r.register_native("pipe", pipe_word, StackEffect::opaque(2), WordKind::Sync);
    r.register_native(
        "pipe.bound",
        pipe_bound,
        StackEffect::fixed(1, 0),
        WordKind::Sync,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::HostOptions;
    use bund2_interp::Interp;

    fn interp(opts: HostOptions) -> Interp {
        let mut i = Interp::new();
        crate::register_all_with(&mut i.registry, &opts);
        i
    }

    fn plain() -> Interp {
        interp(HostOptions::default())
    }

    fn run(i: &mut Interp, src: &str) -> Result<(), String> {
        let stream = bund2_syntax::compile(src).map_err(|e| e.render(src))?;
        i.eval(&stream).map_err(|e| e.0)
    }

    /// The innermost reason, without the interpreter's prefix.
    fn reason(e: &str) -> String {
        e.split_once("returned error: ")
            .map_or(e.to_owned(), |(_, t)| t.to_owned())
    }

    /// Run `src` and answer the LIST it left on top, as integers.
    fn ints(src: &str) -> Vec<i64> {
        let mut i = plain();
        run(&mut i, src).unwrap_or_else(|e| panic!("{src}: {e}"));
        let top = Vm::pull(&mut i).unwrap_or_else(|| panic!("{src}: nothing on top"));
        top.as_list()
            .unwrap_or_else(|| panic!("{src}: no LIST on top"))
            .iter()
            .map(|v| v.as_int().unwrap_or_else(|| panic!("{src}: {v:?}")))
            .collect()
    }

    fn refused(src: &str) -> String {
        let mut i = plain();
        match run(&mut i, src) {
            Err(e) => reason(&e),
            Ok(()) => panic!("{src} ran: {:?}", Vm::snapshot(&i)),
        }
    }

    // `| c b a fold` is `[ a b c ]`: `fold` answers top first.
    const ONE_TO_FIVE: &str = "| 5 4 3 2 1 fold";

    /// Criterion 2: the declared effects, §S5's table.
    #[test]
    fn effects_are_section_s5s() {
        let i = plain();
        assert_eq!(Vm::effect_of(&i, "filter"), Some(StackEffect::opaque(2)));
        assert_eq!(Vm::effect_of(&i, "pipe"), Some(StackEffect::opaque(2)));
        assert_eq!(
            Vm::effect_of(&i, "pipe.bound"),
            Some(StackEffect::fixed(1, 0))
        );
    }

    /// Criterion 2: one value short of the floor is refused before anything
    /// is pulled, and the depth is unchanged.
    #[test]
    fn a_shallow_stack_is_refused_and_left_alone() {
        for (word, name, need) in [
            ("filter", "FILTER", 2),
            ("pipe", "PIPE", 2),
            ("pipe.bound", "PIPE.BOUND", 1),
        ] {
            let mut i = plain();
            for k in 1..need {
                Vm::push(&mut i, BundValue::int(k as i64));
            }
            let e = run(&mut i, word).unwrap_err();
            assert_eq!(
                reason(&e),
                format!("Stack is too shallow for inline {name}"),
                "{word}"
            );
            assert_eq!(Vm::depth(&i), need - 1, "{word}");
        }
    }

    /// Criterion 12: none of the three is a stub under either flag.
    #[test]
    fn neither_flag_gates_them() {
        for opts in [
            HostOptions {
                noio: true,
                ..HostOptions::default()
            },
            HostOptions {
                noexec: true,
                ..HostOptions::default()
            },
        ] {
            let mut i = interp(opts);
            let src = format!("3 pipe.bound {ONE_TO_FIVE} {{ 3 < }} filter | {{ sort }} fold pipe");
            run(&mut i, &src).unwrap();
            let top = Vm::pull(&mut i).unwrap();
            assert_eq!(top.as_list().unwrap().len(), 2);
        }
    }

    /// Criterion 13: `filter` keeps order and refuses a non-BOOL.
    #[test]
    fn filter_keeps_order_and_wants_a_bool() {
        // `3 <` asks whether 3 is below the element.
        assert_eq!(ints(&format!("{ONE_TO_FIVE} {{ 3 < }} filter")), [4, 5]);
        assert_eq!(ints(&format!("{ONE_TO_FIVE} {{ 3 > }} filter")), [1, 2]);
        assert_eq!(
            ints(&format!("{ONE_TO_FIVE} {{ drop false }} filter")),
            [0; 0]
        );
        assert_eq!(ints("list { drop 1 } filter"), [0; 0]);
        assert_eq!(
            refused(&format!("{ONE_TO_FIVE} {{ dup drop }} filter")),
            "FILTER returns: the lambda left INTEGER, not a BOOL"
        );
        assert_eq!(
            refused(&format!("{ONE_TO_FIVE} {{ drop }} filter")),
            "FILTER returns: the lambda left nothing"
        );
        assert_eq!(
            refused(&format!("{ONE_TO_FIVE} 1 filter")),
            "FILTER returns: the lambda is INTEGER, not a LAMBDA"
        );
        assert_eq!(
            refused("\"x\" { true } filter"),
            "FILTER returns: the list is STRING, not a LIST"
        );
        let e = refused(&format!("{ONE_TO_FIVE} {{ no.such.word }} filter"));
        assert!(e.starts_with("FILTER returns: "), "{e}");
    }

    /// Criterion 13: stages run in order, and order is kept end to end.
    #[test]
    fn stages_run_in_order() {
        // Times ten, then plus one: the other order would answer [ 20 30 ].
        assert_eq!(
            ints("| 2 1 fold | { { 1 + } map } { { 10 * } map } fold pipe"),
            [11, 21]
        );
        // Order kept: `filter` then the first two.
        assert_eq!(
            ints(&format!(
                "{ONE_TO_FIVE} | {{ 2 swap head }} {{ {{ 1 < }} filter }} fold pipe"
            )),
            [2, 3]
        );
        // No stages: the input unchanged.
        assert_eq!(ints(&format!("{ONE_TO_FIVE} list pipe")), [1, 2, 3, 4, 5]);
        // Values beneath the input are neither seen as the stage's nor moved.
        let mut i = plain();
        run(&mut i, "7 8 | 2 1 fold | { sort } fold pipe").unwrap();
        let s = Vm::snapshot(&i);
        assert_eq!(s.len(), 3);
        assert_eq!(s[0].as_int(), Some(7));
        assert_eq!(s[1].as_int(), Some(8));
    }

    /// Criterion 13: a stage that leaves no LIST, or more than one value, is
    /// refused, numbered from 1.
    #[test]
    fn a_stage_must_leave_one_list() {
        assert_eq!(
            refused("list | { len } { sort } fold pipe"),
            "PIPE returns: stage 2 left no LIST"
        );
        assert_eq!(
            refused("list | { drop } fold pipe"),
            "PIPE returns: stage 1 left no LIST"
        );
        assert_eq!(
            refused("list | { dup } fold pipe"),
            "PIPE returns: stage 1 left no LIST"
        );
        assert_eq!(
            refused("list | 5 fold pipe"),
            "PIPE returns: stage 1 is INTEGER, not a LAMBDA or a STRING"
        );
        assert_eq!(
            refused("list 5 pipe"),
            "PIPE returns: the stages are INTEGER, not a LIST"
        );
        assert_eq!(
            refused("5 list pipe"),
            "PIPE returns: the input is INTEGER, not a LIST"
        );
        let e = refused("list | { no.such.word } fold pipe");
        assert!(e.starts_with("PIPE returns: stage 1: "), "{e}");
    }

    /// Criterion 13: over the bound fails at the stage that made the LIST,
    /// and an input over it before stage 1.
    #[test]
    fn the_bound_fails_where_it_is_crossed() {
        assert_eq!(
            refused(
                "3 pipe.bound list | { 9 swap push } { 9 swap push } { 9 swap push } { 9 swap push } fold pipe"
            ),
            "PIPE returns: stage 4 left 4 values, over the bound of 3"
        );
        // Stage 1 would empty it, but the input is checked first.
        assert_eq!(
            refused(&format!(
                "3 pipe.bound {ONE_TO_FIVE} | {{ drop list }} fold pipe"
            )),
            "PIPE returns: the input has 5 values, over the bound of 3"
        );
        // At the bound is not over it.
        assert_eq!(
            ints(&format!(
                "5 pipe.bound {ONE_TO_FIVE} | {{ sort }} fold pipe"
            )),
            [1, 2, 3, 4, 5]
        );
        let mut i = plain();
        assert_eq!(
            Vm::context(&i).pipe_bound,
            bund2_api::os::DEFAULT_PIPE_BOUND
        );
        run(&mut i, "7 pipe.bound").unwrap();
        assert_eq!(Vm::context(&i).pipe_bound, 7);
    }

    /// Criterion 13: `pipe.bound` takes a positive INTEGER and nothing else.
    #[test]
    fn the_bound_is_a_positive_integer() {
        for v in ["0", "-1", "1.5", "\"3\"", "true", "list"] {
            assert_eq!(
                refused(&format!("{v} pipe.bound")),
                "PIPE.BOUND returns: the bound must be a positive INTEGER",
                "{v}"
            );
        }
    }

    /// Criterion 13, D305: a STRING stage is dispatched as a CALL. A name
    /// bound as both an alias and a lambda runs the alias's target; a
    /// `$`-name skips the lambda; an unknown name is refused; under
    /// `autoadd` the CALL is appended to the LIST.
    #[test]
    fn a_string_stage_is_a_call() {
        assert_eq!(ints("| 3 1 2 fold | \"sort\" fold pipe"), [1, 2, 3]);

        // `twice` is an alias of `tens` and also a lambda: dispatch follows
        // the alias chain first, so the lambda under the alias's own name
        // never runs.
        let mut i = plain();
        let ten = lambda(&mut i, "{ { 10 * } map }");
        let hundred = lambda(&mut i, "{ { 100 * } map }");
        Vm::register_lambda(&mut i, "tens", ten);
        Vm::register_lambda(&mut i, "twice", hundred);
        // `register_alias` answers whether the alias made a cycle.
        assert!(!Vm::register_alias(&mut i, "twice", "tens"));
        run(&mut i, "| 1 fold | \"twice\" fold pipe").unwrap();
        assert_eq!(top_ints(&mut i), [10], "the alias's target ran");

        // `$sort` skips a lambda named `sort` and reaches the native.
        let mut i = plain();
        let ten = lambda(&mut i, "{ { 10 * } map }");
        Vm::register_lambda(&mut i, "sort", ten);
        run(&mut i, "| 3 1 2 fold | \"sort\" fold pipe").unwrap();
        assert_eq!(top_ints(&mut i), [20, 10, 30], "the lambda ran");
        run(&mut i, "| 3 1 2 fold | \"$sort\" fold pipe").unwrap();
        assert_eq!(top_ints(&mut i), [1, 2, 3], "the native ran");

        // A `$`-name whose only binding is a lambda is unknown to a CALL.
        let mut i = plain();
        let body = lambda(&mut i, "{ dup drop }");
        Vm::register_lambda(&mut i, "only.lambda", body);
        let e = reason(&run(&mut i, "list | \"$only.lambda\" fold pipe").unwrap_err());
        assert_eq!(e, "PIPE returns: stage 1: $only.lambda not registered");

        assert_eq!(
            refused("list | \"no.such.word\" { sort } fold pipe"),
            "PIPE returns: stage 2: no.such.word not registered"
        );

        // `autoadd`: the CALL lands in the LIST, which passes the check; an
        // unknown name is refused with the same text.
        let mut i = plain();
        Vm::set_autoadd(&mut i, true);
        Vm::push(&mut i, BundValue::list(vec![]));
        Vm::push(
            &mut i,
            BundValue::list(vec![BundValue::str("no.such.word")]),
        );
        let e = pipe_word(&mut i).unwrap_err();
        assert_eq!(e.0, "PIPE returns: stage 1: no.such.word not registered");
        Vm::clear(&mut i);
        Vm::push(&mut i, BundValue::list(vec![]));
        Vm::push(
            &mut i,
            BundValue::list(vec![BundValue::str("sort"), BundValue::str("len")]),
        );
        pipe_word(&mut i).unwrap();
        Vm::set_autoadd(&mut i, false);
        let top = Vm::pull(&mut i).unwrap();
        let names: Vec<_> = top
            .as_list()
            .unwrap()
            .iter()
            .map(|v| (v.dt(), v.as_str()))
            .collect();
        assert_eq!(
            names,
            [
                (bund2_value::CALL, Some("sort".into())),
                (bund2_value::CALL, Some("len".into()))
            ]
        );
    }

    fn lambda(i: &mut Interp, src: &str) -> BundValue {
        run(i, src).unwrap();
        Vm::pull(i).unwrap()
    }

    fn top_ints(i: &mut Interp) -> Vec<i64> {
        let top = Vm::pull(i).unwrap();
        top.as_list()
            .unwrap()
            .iter()
            .map(|v| v.as_int().unwrap())
            .collect()
    }
}
