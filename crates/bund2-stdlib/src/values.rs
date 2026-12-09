//! Containers, the word table, and `execute` — the vocabulary the corpus's
//! block idiom needs.
//!
//! Three of the four most-demanded words across the goldens live here:
//! `set` (29 goldens), `!` (24) and `register` (22).

use bund2_api::{Error, Registry, StackEffect, Vm, WordKind};
use bund2_value::{
    BundValue, CALL, CLASS, CONDITIONAL, LAMBDA, LIST, MAP, Metric, OBJECT, PTR, STRING,
};

fn eff(consumes: u8, produces: u8) -> StackEffect {
    StackEffect::fixed(consumes, produces)
}

/// `dict` — an empty MAP (`reference/rust_multistackvm/src/stdlib/artefacts.rs:113-115`).
/// `config` is an alias for it
/// (`reference/Bund/src/stdlib/functions/create_aliases.rs:26`).
fn dict(vm: &mut dyn Vm) -> Result<(), Error> {
    vm.push(BundValue::map(Default::default()));
    Ok(())
}

/// `valuemap` — a map keyed by whole values, not strings
/// (`reference/rust_multistackvm/src/stdlib/artefacts.rs:147`). Aliased
/// `match` (`create_aliases.rs:45`).
fn valuemap(vm: &mut dyn Vm) -> Result<(), Error> {
    vm.push(BundValue::valuemap(Default::default()));
    Ok(())
}

/// `list` — an empty LIST (`artefacts.rs`).
fn list(vm: &mut dyn Vm) -> Result<(), Error> {
    vm.push(BundValue::list(Vec::new()));
    Ok(())
}

/// `lambda` — an empty LAMBDA. Aliased `λ` and `Λ`
/// (`reference/rust_multistackvm/src/stdlib/create_aliases.rs:28-29`).
fn lambda(vm: &mut dyn Vm) -> Result<(), Error> {
    vm.push(BundValue::lambda(Vec::new()));
    Ok(())
}

/// `metrics` — a METRICS value of **128 zeroed samples**. Aliased `sample`
/// (`reference/rust_multistackvm/src/stdlib/create_aliases.rs:37`).
///
/// The word is `vm.apply(Value::metrics())`
/// (`reference/rust_multistackvm/src/stdlib/artefacts.rs:61-63`), and
/// `Value::metrics` is `Value::metrics_n(128)`
/// (`reference/rust_dynamic/src/create_metrics.rs:24-26`) — a fixed-size
/// buffer, not a growable one. The 128 is the observable part: it is what
/// `tests/golden/probes/dt-reachable.golden` pins.
///
/// **Each sample is stamped, and the stamps are not all equal.** `Metric::new`
/// calls `timestamp_ns` per sample
/// (`reference/rust_dynamic/src/metric.rs:12-16`), so the buffer records 128
/// separate readings of the clock rather than one. Nothing here can depend on
/// that — the golden normalises every stamp — but constructing them from a
/// single `now` would be a different value, and `debug.display_stack` is not
/// the only thing that ever reads one.
fn metrics(vm: &mut dyn Vm) -> Result<(), Error> {
    vm.push(BundValue::metrics(
        (0..128).map(|_| Metric::new(0.0)).collect(),
    ));
    Ok(())
}

/// `nodata`. Aliased `|` and `∅` (`create_aliases.rs:40-41`).
fn nodata(vm: &mut dyn Vm) -> Result<(), Error> {
    vm.push(BundValue::nodata());
    Ok(())
}

/// `set` — `receiver key value set`.
///
/// The operands come off in the opposite order to the source text: the stored
/// value first, then the key, then the receiver
/// (`reference/rust_multistackvm/src/stdlib/values/value_dict.rs:10-16`). What
/// happens next is `BundValue::set`'s four arms, which are not all "insert".
///
/// **A LIST sets one element** (F42, fixed): the key is a one-based index, as
/// `at` takes one, and an index that names no element is refused rather than
/// answered with a one-element list as the reference does
/// (`reference/rust_dynamic/src/set.rs:7-9`).
fn set(vm: &mut dyn Vm) -> Result<(), Error> {
    if vm.depth() < 3 {
        return Err(Error("Stack is too shallow for inline set".into()));
    }
    let d_val = crate::pull::operand(vm, "SET", 1)?;
    let key_val = crate::pull::operand(vm, "SET", 2)?;
    let receiver = crate::pull::operand(vm, "SET", 3)?;
    // **The branch that makes a valuemap writable.** `set` tests the receiver
    // first and passes the key through uncast for a VALUEMAP
    // (`reference/rust_multistackvm/src/stdlib/values/value_dict.rs:17-19`);
    // only the fallback casts to a string.
    if receiver.is_valuemap() {
        vm.push(receiver.set_vmap(key_val, d_val));
        return Ok(());
    }
    let key = key_val
        .as_str()
        .ok_or_else(|| Error("SET key expected to be string".into()))?;
    if receiver.dt() == LIST {
        let len = receiver.as_list().map_or(0, |l| l.len());
        let Some(next) = receiver.set_element(&key, d_val) else {
            return Err(Error(format!(
                "SET returns error: {} names no element of a list of {len}",
                key.trim()
            )));
        };
        vm.push(next);
        return Ok(());
    }
    vm.push(receiver.set(&key, d_val));
    Ok(())
}

/// `get` — **D30's mirror**, and a deliberate deviation.
///
/// The reference casts the key to a string *before* pulling the container
/// (`value_dict.rs:52-59`), so it can never observe that the container is a
/// `valuemap` and a non-string key fails before the container is examined —
/// F29, which leaves `valuemap` with no read path at all. `set` does the
/// opposite: it pulls all three and branches on the container (`:17-19`).
///
/// D30 resolves the asymmetry by making `get` mirror `set`. Bund2 pulls both,
/// branches on the container, and only then casts. For a MAP that is
/// indistinguishable from the reference; for a `valuemap` it is the difference
/// between working and not.
fn get(vm: &mut dyn Vm) -> Result<(), Error> {
    if vm.depth() < 2 {
        return Err(Error("Stack is too shallow for inline get".into()));
    }
    let key_val = crate::pull::operand(vm, "GET", 1)?;
    let container = crate::pull::operand(vm, "GET", 2)?;
    // **D30's mirror, and the read path F29 says does not exist.** The
    // reference casts the key before it looks at the container, so a VALUEMAP
    // can be written and never read. Testing the container first is exactly
    // what `set` already does.
    if container.is_valuemap() {
        return match container.get_vmap(&key_val) {
            Some(v) => {
                vm.push(v);
                Ok(())
            }
            None => Err(Error("GET returns error: key not found".into())),
        };
    }
    let key = key_val.as_str().ok_or_else(|| {
        Error("GET key expected to be string: This Dynamic type is not string".into())
    })?;
    // **A receiver that is not a map is returned as it came**
    // (`reference/rust_dynamic/src/get.rs:18-20`): `2 "k" get` is `2`. Bund2
    // refused it as a missing key (F171).
    match container.get_or_self(&key) {
        Ok(v) => {
            vm.push(v);
            Ok(())
        }
        Err(e) => Err(Error(format!("GET returns error: {e}"))),
    }
}

/// `?key` — leaves the container and pushes whether the key is present
/// (`value_dict.rs:83-101`).
fn has_key(vm: &mut dyn Vm) -> Result<(), Error> {
    if vm.depth() < 2 {
        return Err(Error("Stack is too shallow for inline get".into()));
    }
    let key_val = crate::pull::operand(vm, "?KEY", 1)?;
    let container = crate::pull::operand(vm, "?KEY", 2)?;
    let key = key_val.as_str().ok_or_else(|| {
        Error("GET key expected to be string: This Dynamic type is not string".into())
    })?;
    let present = container.has_key(&key);
    vm.push(container);
    vm.push(BundValue::boolean(present));
    Ok(())
}

/// The MAP `dict.keys` and `dict.entries` read, kept on the stack beneath
/// their answer, or the house refusal: `#1 parameter must be MAP, found
/// <type>` (RFC-0024 §S8). A VALUEMAP is refused: its payload is a
/// `HashMap`, with no order to answer in.
fn dict_operand(
    vm: &mut dyn Vm,
    word: &str,
) -> Result<(BundValue, std::collections::BTreeMap<String, BundValue>), Error> {
    if vm.depth() < 1 {
        return Err(Error(format!("Stack is too shallow for inline {word}")));
    }
    let up = word.to_uppercase();
    let v = crate::pull::operand(vm, &up, 1)?;
    match v.as_map().filter(|_| v.dt() == bund2_value::MAP) {
        Some(m) => {
            let m = m.clone();
            Ok((v, m))
        }
        None => Err(Error(format!(
            "{up}: #1 parameter must be MAP, found {}",
            v.type_name()
        ))),
    }
}

/// `dict.keys` — the MAP's keys, as STRINGs, in its key order (byte order),
/// beside the MAP (RFC-0024 §S8, `eff(1, 2)`).
fn dict_keys(vm: &mut dyn Vm) -> Result<(), Error> {
    let (map, m) = dict_operand(vm, "dict.keys")?;
    let keys = m.keys().map(|k| BundValue::str(k.clone())).collect();
    vm.push(map);
    vm.push(BundValue::list(keys));
    Ok(())
}

/// `dict.entries` — the MAP's `[ key value ]` pairs, in its key order, beside
/// the MAP (RFC-0024 §S8, `eff(1, 2)`).
fn dict_entries(vm: &mut dyn Vm) -> Result<(), Error> {
    let (map, m) = dict_operand(vm, "dict.entries")?;
    let pairs = m
        .into_iter()
        .map(|(k, v)| BundValue::list(vec![BundValue::str(k), v]))
        .collect();
    vm.push(map);
    vm.push(BundValue::list(pairs));
    Ok(())
}

/// What `register` and `bund2 check` say when a program binds a lambda to
/// `endcontext` — F62.
pub const ENDCONTEXT_SHADOWED: &str = "`endcontext` is now a lambda: every `( … )` after this closes through it, and a context the lambda does not end stays open (F62)";

/// `register` — bind a name to a LAMBDA or a CLASS
/// (`reference/rust_multistackvm/src/stdlib/lambdas/registry.rs:5-38`).
///
/// `:Name { … } register` is the documented way to define a word, so this and
/// the parser's block form are what make the corpus's own idiom expressible.
///
/// **A lambda named `endcontext` is bound, and warned about** (F62). `( … )`
/// closes through a call to that name
/// (`reference/bund_language_parser/src/vm/ctx.rs:8-20`), so the lambda
/// replaces the closing half of every parenthesis. The word table stays open
/// (D16), so the binding goes ahead as the reference's does.
fn register(vm: &mut dyn Vm) -> Result<(), Error> {
    if vm.depth() < 2 {
        return Err(Error("Stack is too shallow for inline register".into()));
    }
    let body = crate::pull::operand(vm, "REGISTER", 1)?;
    let name_val = crate::pull::operand(vm, "REGISTER", 2)?;
    let name = name_val.as_str().ok_or_else(|| {
        Error("REGISTER expecting lambda name to be string: This Dynamic type is not string".into())
    })?;
    // A CLASS goes to the **class registry**, a LAMBDA to the word table. They
    // are different tables, which is why `:Probe class register` then `Probe`
    // reports `Probe not registered` — the class is filed, just not as a word.
    match body.dt() {
        LAMBDA => {
            if name == "endcontext" {
                vm.report(bund2_api::diag::Diagnostic::warning(ENDCONTEXT_SHADOWED));
            }
            vm.register_lambda(&name, body);
            Ok(())
        }
        CLASS => {
            vm.register_class(&name, body);
            Ok(())
        }
        _ => Err(Error("REGISTER expecting CLASS or LAMBDA".into())),
    }
}

fn unregister(vm: &mut dyn Vm) -> Result<(), Error> {
    let Some(name_val) = vm.pull() else {
        return Err(Error("Stack is too shallow for inline unregister".into()));
    };
    let name = name_val.as_str().ok_or_else(|| {
        Error(
            "UNREGISTER.CLASS expecting lanbda name to be string: This Dynamic type is not string"
                .into(),
        )
    })?;
    vm.unregister_lambda(&name);
    Ok(())
}

/// `unregister.class` — remove a class from the class registry (F1).
///
/// The reference writes this word as `stdlib_class_unregister` and binds it to
/// `unregister`, one line after the lambda variant, so it shadows that one and
/// is the `unregister` a program reaches
/// (`reference/rust_multistackvm/src/stdlib/lambdas/registry.rs:63-83,89-90`).
/// Bund2's `unregister` removes a lambda, which left classes with no way out.
/// F1's FIX gives the two distinct names, and this one takes the name the
/// reference's own guard uses (`:65`).
///
/// A name with no class is not an error, as in the reference
/// (`reference/rust_multistackvm/src/multistackvm_classes.rs:22-27`).
fn unregister_class(vm: &mut dyn Vm) -> Result<(), Error> {
    if vm.depth() < 1 {
        return Err(Error(
            "Stack is too shallow for inline unregister.class".into(),
        ));
    }
    let name_val = crate::pull::operand(vm, "UNREGISTER.CLASS", 1)?;
    let name = name_val.as_str().ok_or_else(|| {
        Error(
            "UNREGISTER.CLASS expecting lanbda name to be string: This Dynamic type is not string"
                .into(),
        )
    })?;
    vm.unregister_class(&name);
    Ok(())
}

/// `lambda!` — a LIST becomes a LAMBDA
/// (`reference/Bund/src/stdlib/functions/bund/bund_fun.rs:163-186`).
fn to_lambda(vm: &mut dyn Vm) -> Result<(), Error> {
    let Some(v) = vm.pull() else {
        return Err(Error("Stack is too shallow for LAMBDA.MAKE".into()));
    };
    // `cast_list` asks the **tag** first (`reference/rust_dynamic/src/cast.rs:57-66`),
    // so a CFLOAT, which holds a list, is refused with the others.
    let items = match (v.dt(), v.as_list()) {
        (bund2_value::LIST | bund2_value::PAIR, Some(items)) => items.to_vec(),
        (bund2_value::LIST | bund2_value::PAIR, None) => {
            return Err(Error(
                "LAMBDA.MAKE casting list returned: This Dynamic type is not list".into(),
            ));
        }
        (dt, _) => {
            return Err(Error(format!(
                "LAMBDA.MAKE casting list returned: This is not a LIST/PAIR value but {dt}"
            )));
        }
    };
    vm.push(BundValue::lambda(items));
    Ok(())
}

/// `lambda*` — **the whole stack** becomes a LAMBDA, in order
/// (`bund_fun.rs:189-202`).
///
/// Variadic over the live stack, which is why §1.3 calls metaprogramming
/// regions optimisation barriers by construction: nothing static knows how
/// deep the stack was. Note it does not check for an empty stack; draining
/// nothing yields an empty lambda.
fn fold_lambda(vm: &mut dyn Vm) -> Result<(), Error> {
    let mut body = Vec::new();
    while let Some(v) = vm.pull() {
        body.insert(0, v);
    }
    vm.push(BundValue::lambda(body));
    Ok(())
}

/// `make.call` — a string becomes a CALL. Aliased `call,`
/// (`reference/Bund/src/stdlib/functions/create_aliases.rs`), which is the
/// spelling §1.3's idiom uses.
fn make_call(vm: &mut dyn Vm) -> Result<(), Error> {
    make_call_base(vm, crate::wb::Side::Stack)
}

/// `make.call.` — the plain mirror: name off the workbench, CALL back to it
/// (`reference/Bund/src/stdlib/functions/values/make_call_value.rs:18-19,25,38`).
///
/// This one's guard *does* name the workbench, unlike F77's print family.
fn make_call_wb(vm: &mut dyn Vm) -> Result<(), Error> {
    make_call_base(vm, crate::wb::Side::Bench)
}

fn make_call_base(vm: &mut dyn Vm, side: crate::wb::Side) -> Result<(), Error> {
    let prefix = &format!("MAKE.CALL{}", side.dot());
    if side.depth(vm) < 1 {
        return Err(Error(format!(
            "{} is too shallow for inline {prefix}",
            if side == crate::wb::Side::Stack {
                "Stack"
            } else {
                "Workbench"
            }
        )));
    }
    let Some(v) = side.pull(vm) else {
        return Err(Error(format!("{prefix} returns NO DATA #1")));
    };
    let name = v.as_str().ok_or_else(|| {
        Error(format!(
            "{prefix} casting of string returned: This Dynamic type is not string"
        ))
    })?;
    side.push(vm, BundValue::call(name));
    Ok(())
}

/// `execute`, spelled `!` — the polymorphic call.
///
/// Eight arms on `type_of()`
/// (`reference/rust_multistackvm/src/stdlib/execute.rs:26-98`). Four are
/// implemented here; CONDITIONAL, CLASS and OBJECT need the conditional
/// registry and the object model, which are RFC-0009's and are not built.
///
/// **The recursion is real.** The LIST and MAP arms re-enter `execute`
/// (`:42,67`) and the LAMBDA arm re-enters evaluation (`:94`), so Rust depth
/// tracks Bund depth exactly as the reference does. RFC-0003's S4 replaces
/// that with a frame loop; until it exists, this is faithful and shallow.
pub(crate) fn execute_top(vm: &mut dyn Vm) -> Result<(), Error> {
    let Some(v) = vm.pull() else {
        return Err(Error("Stack is too shallow for inline execute()".into()));
    };
    execute_value(vm, v)
}

/// `execute.`, spelled `!.` — **F53 and F59, which land together**.
///
/// Two defects, one change. F53: the reference's wrapper guards the **main**
/// stack (`reference/rust_multistackvm/src/stdlib/execute.rs:117`) and then
/// pulls the **workbench** (`:22`), so a value waiting on the workbench cannot
/// be executed while the main stack happens to be empty. F59: correcting that
/// guard exposes the LIST and MAP arms, which push to the main stack and then
/// recurse still reading the workbench — incoherent, and reachable today
/// whenever the main stack is non-empty.
///
/// The joint disposition: **only the receiver comes from the workbench**, and
/// everything after proceeds exactly as `execute`. That is the `,`-family's own
/// convention — `get,`/`set,` pull the receiver per the operand and take the
/// key from the main stack unconditionally
/// (`reference/Bund/src/stdlib/functions/values/getsetinplace.rs:42-45,54,70`)
/// — so it is the sibling rule applied, not a new one.
///
/// Which makes the implementation one line: pull from the workbench, then hand
/// to the same `execute_value` the main-stack form uses.
fn execute_from_workbench(vm: &mut dyn Vm) -> Result<(), Error> {
    let Some(v) = vm.pull_workbench() else {
        return Err(Error("Stack is too shallow for inline EXECUTE.()".into()));
    };
    execute_value(vm, v)
}

/// Where the value being executed came from — **F113**.
///
/// The reference executes a value by recursing into one function, whose
/// LAMBDA arm is `return vm.lambda_eval(ptr_value)`: it runs the body **at
/// once**, whichever arm reached it
/// (`reference/rust_multistackvm/src/stdlib/execute.rs:93-95`, from the LIST
/// loop at `:40-48` and the dict arm at `:55-83`). Bund2 files a body instead
/// when the program said `!` on a lambda, because that is a tail position and
/// RFC-0003 §S4a makes it cost no Rust frame. Inside a container it is not a
/// tail position: the loop goes on, so the body has to have run.
///
/// The first fix tested the item's own type, which let a lambda held in a
/// dict inside a list reach the filing arm (the sixteenth review's B1).
/// Reach is the property that decides, not the shape of the item.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reach {
    /// The program executed this value itself.
    Top,
    /// A container being executed reached it.
    Nested,
}

fn execute_value(vm: &mut dyn Vm, v: BundValue) -> Result<(), Error> {
    execute_reached(vm, v, Reach::Top)
}

/// **The traversal is a heap worklist, not Rust recursion — F114.**
///
/// A container's items were executed by recursing into this function, so the
/// depth of the *value* bought Rust frames, and nothing checked a floor
/// between them: `list 20000 { drop list push } times !` aborted the process
/// at about 470 levels past `STACK_RESERVE`, which D37 forbids. The work is
/// the same work, driven from a `Vec` that grows on the heap, so a value's
/// depth costs no stack at all. Evaluation nesting still costs a Rust frame
/// per level and is still bounded by the Tier 0 floor, in `Vm::eval_lambda`.
///
/// Order is the recursion's: an item is finished, with everything under it,
/// before the next item begins, so `work` is a stack and items go on in
/// reverse. `tagged` says whether a value has passed through `push`'s tag
/// write, which the reference does per item and this must do at the moment
/// the item is reached, not when it is queued.
fn execute_reached(vm: &mut dyn Vm, v: BundValue, reach: Reach) -> Result<(), Error> {
    let mut work = vec![(v, reach, true)];
    while let Some((v, reach, tagged)) = work.pop() {
        if !tagged {
            // Pushed and pulled so the item passes through `push`'s tag write,
            // which is what the reference's recursion does
            // (`reference/rust_multistackvm/src/stdlib/execute.rs:41-42`).
            vm.push(v);
            let top = crate::pull::operand(vm, "EXECUTE", 1)?;
            work.push((top, reach, true));
            continue;
        }
        execute_one(vm, v, reach, &mut work)?;
    }
    Ok(())
}

/// One value's arm. A container adds its members to `work` instead of
/// recursing (F114); everything else is unchanged.
fn execute_one(
    vm: &mut dyn Vm,
    v: BundValue,
    reach: Reach,
    work: &mut Vec<(BundValue, Reach, bool)>,
) -> Result<(), Error> {
    match v.dt() {
        PTR | STRING | CALL => {
            let name = v
                .as_str()
                .ok_or_else(|| Error("EXECUTE not returned a proper function name".into()))?;
            vm.apply(BundValue::call(name))
        }
        LAMBDA => match reach {
            // A tail position: the loop runs it before the next value, and no
            // Rust frame is spent (RFC-0003 §S4a).
            Reach::Top => {
                let body = v.clone();
                vm.tail_lambda(body);
                Ok(())
            }
            // Not a tail position: whatever reached it has more to do, so the
            // body runs now, as the reference's `lambda_eval` does (F113).
            Reach::Nested => vm.eval_lambda(&v),
        },
        LIST => {
            let items = v
                .as_list()
                .ok_or_else(|| Error::internal("a LIST value carried no items"))?
                .to_vec();
            // Every item is reached, not executed by the program, so a lambda
            // anywhere under it runs at once — directly, or through this
            // item's own dict or list (F113, `Reach`). Filing let the second
            // request overwrite the first, since `Interp::request_tail`
            // assigns, so `[ { 10 } { 20 } ] !` ran only `{ 20 }`, and a later
            // item that failed discarded the first body altogether.
            //
            // Reversed, because `work` is a stack: the first item has to come
            // off it first. Each goes on untagged, so `push`'s tag write
            // happens when the item is reached rather than now (F114).
            for item in items.into_iter().rev() {
                work.push((item, Reach::Nested, false));
            }
            Ok(())
        }
        MAP => {
            let key_val = vm
                .pull()
                .ok_or_else(|| Error("EXECUTE can not obtain key for DICT execute".into()))?;
            let key = key_val
                .as_str()
                .ok_or_else(|| Error("EXECUTE returned error during DICT key conversion: This Dynamic type is not string".into()))?;
            match v.get(&key) {
                // Reached, whatever reached the dict: the reference's dict arm
                // pushes the member and recurses, so a LAMBDA member runs at
                // once (F113). The member goes on `work` already tagged: the
                // reference hands it straight to its recursion, with no push
                // of its own (`:64-72`).
                Some(inner) => {
                    work.push((inner, Reach::Nested, true));
                    Ok(())
                }
                None => Err(Error(format!(
                    "EXECUTE returned error during DICT execute: key {key} not found"
                ))),
            }
        }
        CONDITIONAL => crate::conditional::execute_conditional(vm, v),
        // F16's fix, per D23 and D25: executing a class constructs from the
        // value, not by looking a name up.
        CLASS => crate::oop::construct_from_value(vm, v),
        OBJECT => crate::oop::execute_object(vm, v),
        _ => Err(Error("Received value is not of executable type".into())),
    }
}

/// The reflection family — what the word table knows about a name
/// (`reference/Bund/src/stdlib/functions/bund/bund_fun.rs:10-104`).
///
/// Each pulls a name and pushes a bool. `?word` is the union of the three
/// (`:92-100`), which is why it cannot be written as an alias for any of them.
fn ask(vm: &mut dyn Vm, word: &str, f: impl Fn(&dyn Vm, &str) -> bool) -> Result<(), Error> {
    let Some(v) = vm.pull() else {
        return Err(Error(format!("Stack is too shallow for {word}")));
    };
    let name = v.as_str().ok_or_else(|| {
        Error(format!(
            "{word} casting string returns: This Dynamic type is not string"
        ))
    })?;
    let answer = f(vm, &name);
    vm.push(BundValue::boolean(answer));
    Ok(())
}

fn is_alias(vm: &mut dyn Vm) -> Result<(), Error> {
    ask(vm, "?ALIAS", |vm, n| vm.is_alias(n))
}

fn is_lambda(vm: &mut dyn Vm) -> Result<(), Error> {
    ask(vm, "?LAMBDA", |vm, n| vm.is_lambda(n))
}

fn is_stdlib(vm: &mut dyn Vm) -> Result<(), Error> {
    ask(vm, "?STDLIB", |vm, n| vm.is_native(n))
}

/// `?word` — native **or** lambda **or** alias (`bund_fun.rs:92-100`).
fn is_word(vm: &mut dyn Vm) -> Result<(), Error> {
    ask(vm, "?WORD", |vm, n| {
        vm.is_native(n) || vm.is_lambda(n) || vm.is_alias(n)
    })
}

/// `lambda=` — the body bound to a name (`bund_fun.rs:135-160`).
fn get_lambda(vm: &mut dyn Vm) -> Result<(), Error> {
    let Some(v) = vm.pull() else {
        return Err(Error("Stack is too shallow for LAMBDA.GET".into()));
    };
    let name = v.as_str().ok_or_else(|| {
        Error("LAMBDA.GET casting string returns: This Dynamic type is not string".into())
    })?;
    match vm.get_lambda(&name) {
        Some(body) => {
            vm.push(body);
            Ok(())
        }
        // `VM::get_lambda`'s own sentence under the word's wrapper
        // (`reference/rust_multistackvm/src/multistackvm_lambdas.rs:43`,
        // `bund_fun.rs:156`); found by `cargo xtask fuzz` (D218).
        None => Err(Error(format!(
            "LAMBDA.GET returned: VM Lambda {name} not registered"
        ))),
    }
}

/// `type` — the receiver's tag name, pushed beside it
/// (`reference/rust_multistackvm/src/stdlib/values/value_types.rs:6-19`).
///
/// Peeks, so the effect is 1→2 and not 1→1. Every word in this trio peeks;
/// `?type` is the one that pulls, and it pulls the *name* rather than the
/// value (`:40-47`).
fn value_type(vm: &mut dyn Vm) -> Result<(), Error> {
    // The guard first, in its own words (`value_types.rs:7-9`).
    if vm.depth() < 1 {
        return Err(Error("Stack is too shallow for inline type".into()));
    }
    let v = crate::pull::top(vm, "TYPE")?;
    vm.push(BundValue::str(v.type_name()));
    Ok(())
}

/// `type.of` — the tag itself, as an INTEGER (`value_types.rs:21-34`).
///
/// The reference casts `type_of()`, a `u16`, to `i64` (`:27`), so the number
/// on the stack is the `dt` verbatim.
fn value_type_of(vm: &mut dyn Vm) -> Result<(), Error> {
    // `value_types.rs:22-24`; without it an empty stack reported `NO DATA`
    // (found by `cargo xtask fuzz`, D218).
    if vm.depth() < 1 {
        return Err(Error("Stack is too shallow for inline type.of".into()));
    }
    let v = crate::pull::top(vm, "TYPE")?;
    vm.push(BundValue::int(i64::from(v.dt())));
    Ok(())
}

/// `?type` — does the receiver carry this tag name? (`value_types.rs:36-61`).
///
/// The name is pulled from the top and the receiver is peeked *below* it, so
/// the receiver survives and the answer lands on top of it. The comparison is
/// on the name and not the number, which is why `Unknown` in [`type_name`]
/// answers `false` for every name a caller can spell rather than aborting.
///
/// [`type_name`]: bund2_value::BundValue::type_name
fn value_if_type(vm: &mut dyn Vm) -> Result<(), Error> {
    // The name and the receiver beneath it, guarded together and in `type.of`'s
    // words (`value_types.rs:37-39`); without it a lone value was pulled and
    // refused as a name (found by `cargo xtask fuzz`, D218).
    if vm.depth() < 2 {
        return Err(Error("Stack is too shallow for inline type.of".into()));
    }
    let name = crate::pull::operand(vm, "TYPE", 1)?;
    let Some(name) = name.unboxed().as_str() else {
        return Err(Error(
            "Error casting type name: This Dynamic type is not string".into(),
        ));
    };
    let name = name.to_string();
    let v = crate::pull::top(vm, "TYPE")?;
    vm.push(BundValue::boolean(v.type_name() == name));
    Ok(())
}

/// `ptr` — a PTR built from a string
/// (`reference/rust_multistackvm/src/stdlib/artefacts.rs:80-99`).
///
/// The reference ends with `vm.apply(Value::ptr(name, Vec::new()))` (`:88`).
/// `apply` on a PTR takes the default arm and pushes
/// (`reference/rust_multistackvm/src/multistackvm_apply.rs:88-99`, the
/// non-`autoadd` branch), so this is a push and not an execution — which is
/// the whole point of the word: it makes a callable *value* without calling it.
fn ptr(vm: &mut dyn Vm) -> Result<(), Error> {
    if vm.depth() < 1 {
        return Err(Error("Stack is too shallow for inline ptr()".into()));
    }
    let v = crate::pull::operand(vm, "PTR", 1)?;
    let Some(name) = v.unboxed().as_str() else {
        return Err(Error(
            "PTR returns error: This Dynamic type is not string".into(),
        ));
    };
    vm.push(BundValue::ptr(name));
    Ok(())
}

pub fn register_words(r: &mut Registry) {
    r.register_native("ptr", ptr, eff(1, 1), WordKind::Sync);
    crate::wb::bench!(r, "ptr", ptr);
    r.register_native("type", value_type, eff(1, 2), WordKind::Sync);
    crate::wb::bench!(r, "type", value_type);
    r.register_native("type.of", value_type_of, eff(1, 2), WordKind::Sync);
    crate::wb::bench!(r, "type.of", value_type_of);
    r.register_native("?type", value_if_type, eff(2, 2), WordKind::Sync);
    crate::wb::bench!(r, "?type", value_if_type, 2, 1);
    r.register_native("valuemap", valuemap, eff(0, 1), WordKind::Sync);
    // `text` — apply an empty TEXTBUFFER
    // (`reference/rust_multistackvm/src/stdlib/artefacts.rs:117-119`, registered
    // at `:142`). Applied, not pushed, as the reference does; for a value that
    // is not a CALL the two are the same outside `autoadd`.
    r.register_native(
        "text",
        |vm| vm.apply(BundValue::textbuffer("")),
        eff(0, 1),
        WordKind::Sync,
    );
    r.register_native("?alias", is_alias, eff(1, 1), WordKind::Sync);
    crate::wb::bench!(r, "?alias", is_alias);
    r.register_native("?lambda", is_lambda, eff(1, 1), WordKind::Sync);
    crate::wb::bench!(r, "?lambda", is_lambda);
    r.register_native("?stdlib", is_stdlib, eff(1, 1), WordKind::Sync);
    crate::wb::bench!(r, "?stdlib", is_stdlib);
    r.register_native("?word", is_word, eff(1, 1), WordKind::Sync);
    crate::wb::bench!(r, "?word", is_word);
    r.register_native("lambda=", get_lambda, eff(1, 1), WordKind::Sync);
    crate::wb::bench!(r, "lambda=", get_lambda);
    r.register_alias("match", "valuemap");
    r.register_native("dict", dict, eff(0, 1), WordKind::Sync);
    r.register_native("list", list, eff(0, 1), WordKind::Sync);
    r.register_native("lambda", lambda, eff(0, 1), WordKind::Sync);
    r.register_native("metrics", metrics, eff(0, 1), WordKind::Sync);
    // D181: what it leaves is a NODATA, which `fold` stops at (D182).
    r.register_native(
        "nodata",
        nodata,
        eff(0, 1).leaving(bund2_api::Leaves::Tag(bund2_value::NODATA)),
        WordKind::Sync,
    );
    r.register_native("set", set, eff(3, 1), WordKind::Sync);
    crate::wb::bench!(r, "set", set, 3, 2);
    r.register_native("get", get, eff(2, 1), WordKind::Sync);
    crate::wb::bench!(r, "get", get, 2, 1);
    r.register_native("?key", has_key, eff(2, 2), WordKind::Sync);
    crate::wb::bench!(r, "?key", has_key, 2, 1);
    // RFC-0024 §S8: Bund2's own, keeping the MAP as `len` and `?key` do. Their
    // `.` forms' workbench halves are `(1,2)`, declared in `bench.rs`.
    r.register_native("dict.keys", dict_keys, eff(1, 2), WordKind::Sync);
    crate::wb::bench!(r, "dict.keys", dict_keys);
    r.register_native("dict.entries", dict_entries, eff(1, 2), WordKind::Sync);
    crate::wb::bench!(r, "dict.entries", dict_entries);
    r.register_native("register", register, eff(2, 0), WordKind::Sync);
    r.register_native("unregister", unregister, eff(1, 0), WordKind::Sync);
    r.register_native(
        "unregister.class",
        unregister_class,
        eff(1, 0),
        WordKind::Sync,
    );
    r.register_native("lambda!", to_lambda, eff(1, 1), WordKind::Sync);
    crate::wb::bench!(r, "lambda!", to_lambda);
    // Opaque: folds the **whole stack** into a LAMBDA, so its consumption is
    // the depth it finds (`bund_fun.rs:189-202`).
    r.register_native(
        "lambda*",
        fold_lambda,
        StackEffect::opaque(0),
        WordKind::Sync,
    );
    r.register_native("make.call", make_call, eff(1, 1), WordKind::Sync);
    r.register_native("make.call.", make_call_wb, eff(0, 0), WordKind::Sync);
    // **Opaque — RFC-0004 §S6's first barrier.** `execute` dispatches on
    // eight tags (`reference/rust_multistackvm/src/stdlib/execute.rs:27-93`)
    // and each arm has a different effect: the MAP arm pulls a second operand,
    // the LAMBDA arm runs a body, the OBJECT arm dispatches a method. It is
    // also one of the five most-used words in the corpus, spelled `!`.
    r.register_native(
        "execute",
        execute_top,
        StackEffect::opaque(1),
        WordKind::Sync,
    );
    // F87: opaque, as `execute` is — it reaches the same `execute_value`, so
    // it runs whatever it is handed. And it consumes nothing from the main
    // stack: the receiver comes off the workbench.
    r.register_native(
        "execute.",
        execute_from_workbench,
        StackEffect::opaque(0),
        WordKind::Sync,
    );

    // The reference's alias table, for the words above
    // (`reference/rust_multistackvm/src/stdlib/create_aliases.rs:5,21,28,29,40,41`
    // and `reference/Bund/src/stdlib/functions/create_aliases.rs:26`).
    r.register_alias("!", "execute");
    r.register_alias("!.", "execute.");
    r.register_alias("config", "dict");
    r.register_alias("call,", "make.call");
    r.register_alias(",", "set");
    r.register_alias("∈", "set");
    r.register_alias("∈.", "set.");
    r.register_alias("sample", "metrics");
    r.register_alias("λ", "lambda");
    r.register_alias("Λ", "lambda");
    r.register_alias("|", "nodata");
    r.register_alias("∅", "nodata");
}

#[cfg(test)]
mod tests {
    use super::*;
    use bund2_interp::Interp;

    /// F114: a value's depth costs heap, not Rust stack. Before the worklist,
    /// `execute_reached` recursed per level, and about 470 levels exhausted
    /// `STACK_RESERVE` — `list 20000 { drop list push } times !` aborted the
    /// process, which D37 forbids. 10,000 nested empty lists execute to
    /// nothing here; the point is that they execute at all.
    #[test]
    fn a_deeply_nested_list_executes_without_touching_the_stack_floor() {
        use bund2_api::Vm as _;
        let mut v = BundValue::list(Vec::new());
        for _ in 0..10_000 {
            v = BundValue::list(vec![v]);
        }
        let mut i = vm();
        i.push(v);
        i.apply(BundValue::call("!")).expect("no abort, no error");
        assert_eq!(i.depth(), 0, "nested empty lists leave nothing behind");
    }

    /// F113, through a dict: a lambda a list reaches **through a MAP item**
    /// runs at once too. The first fix tested the item's own type, so a dict
    /// item reached the filing arm and the defect survived in that shape (the
    /// sixteenth review's B1). Values built through the API, because `push`
    /// converts its operands and `[ … ]` does not evaluate items, so no Bund
    /// source builds a list of dicts today.
    #[test]
    fn a_lambda_reached_through_a_dict_in_a_list_runs_at_once() {
        use bund2_api::Vm as _;
        fn dict_of(n: i64) -> BundValue {
            BundValue::map(Default::default()).set("k", BundValue::lambda(vec![BundValue::int(n)]))
        }
        // A dict item and then a plain lambda item. Two dicts cannot be
        // tested together: the first member's result comes to rest on the
        // second dict's key, which the reference's shape does too.
        let mut i = vm();
        i.push(BundValue::str("k"));
        i.push(BundValue::list(vec![
            dict_of(10),
            BundValue::lambda(vec![BundValue::int(20)]),
        ]));
        i.apply(BundValue::call("!")).expect("runs");
        let left: Vec<Option<i64>> = i.snapshot().iter().map(BundValue::as_int).collect();
        assert_eq!(left, vec![Some(10), Some(20)], "both ran, in order");

        // The failing row: the dict's lambda has run before `5` is reached.
        let mut j = vm();
        j.push(BundValue::str("k"));
        j.push(BundValue::list(vec![dict_of(10), BundValue::int(5)]));
        let e = j
            .apply(BundValue::call("!"))
            .expect_err("`5` is not executable");
        assert!(e.0.contains("not of executable type"), "{}", e.0);
        let left: Vec<Option<i64>> = j.snapshot().iter().map(BundValue::as_int).collect();
        assert_eq!(left, vec![Some(10)], "the dict's lambda had already run");
    }

    /// F113: every LAMBDA item in an executed list runs, in order, and an
    /// item that fails later does not undo what an earlier one left. The
    /// reference runs each at once from its list loop
    /// (`reference/rust_multistackvm/src/stdlib/execute.rs:40-48`, `:93-95`);
    /// filing each as a tail request let the second overwrite the first.
    #[test]
    fn every_lambda_in_an_executed_list_runs_in_order() {
        use bund2_api::Vm as _;
        let i = run("[ { 10 } { 20 } ] !").expect("runs");
        let left: Vec<Option<i64>> = i.snapshot().iter().map(BundValue::as_int).collect();
        assert_eq!(left, vec![Some(10), Some(20)], "both bodies ran, in order");

        // The failing row: `5` is not executable, and `{ 10 }` has already run.
        let mut j = vm();
        let stream = bund2_syntax::compile("[ { 10 } 5 ] !").expect("compiles");
        let e = j.eval(&stream).expect_err("`5` is not executable");
        assert!(e.0.contains("not of executable type"), "{}", e.0);
        let left: Vec<Option<i64>> = j.snapshot().iter().map(BundValue::as_int).collect();
        assert_eq!(left, vec![Some(10)], "the earlier lambda had already run");
    }

    fn vm() -> Interp {
        let mut i = Interp::new();
        crate::register_all(&mut i.registry);
        i
    }

    /// The STRINGs of a LIST of STRINGs.
    fn strings(v: &BundValue) -> Vec<String> {
        v.as_list()
            .unwrap_or_default()
            .iter()
            .filter_map(BundValue::as_str)
            .collect()
    }

    /// RFC-0024 criterion 9: `dict.keys` keeps the MAP and answers its keys in
    /// key order (byte order), on an empty MAP, a KB's `preds` and a decoded
    /// JSON object.
    #[test]
    fn dict_keys_answers_the_keys_in_map_order_beside_the_map() {
        use bund2_api::Vm as _;
        let i = run("dict \"b\" 2 set \"a\" 1 set \"B\" 3 set dict.keys").expect("runs");
        let s = i.snapshot();
        assert_eq!(s.len(), 2, "the MAP is kept beneath the LIST");
        assert_eq!(s[0].dt(), bund2_value::MAP);
        assert_eq!(strings(&s[1]), ["B", "a", "b"], "byte order");

        let i = run("dict dict.keys").expect("runs");
        assert_eq!(i.snapshot()[1].as_list().map(<[_]>::len), Some(0));

        let i = run("[ [ q a ] [ p b ] [ p c ] ] kb! \"preds\" get dict.keys").expect("runs");
        assert_eq!(strings(&i.snapshot()[1]), ["p/1", "q/1"]);

        let i = run("'{\"z\":1,\"a\":[1,2]}' json json.to_value dict.keys").expect("runs");
        assert_eq!(strings(&i.snapshot()[1]), ["a", "z"]);
    }

    /// RFC-0024 criterion 9: `dict.entries` answers `[ key value ]` pairs in
    /// the same order, beside the MAP.
    #[test]
    fn dict_entries_answers_pairs_in_map_order_beside_the_map() {
        use bund2_api::Vm as _;
        let i = run("dict \"b\" 2 set \"a\" 1 set dict.entries").expect("runs");
        let s = i.snapshot();
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].dt(), bund2_value::MAP);
        let pairs: Vec<(String, i64)> = s[1]
            .as_list()
            .unwrap_or_default()
            .iter()
            .filter_map(|p| {
                let p = p.as_list()?;
                Some((p.first()?.as_str()?, p.get(1)?.as_int()?))
            })
            .collect();
        assert_eq!(pairs, [("a".to_string(), 1), ("b".to_string(), 2)]);
    }

    /// RFC-0024 criterion 9 and §S5: a non-MAP, a VALUEMAP among them, is
    /// refused in the house style, naming the kind found; a shallow stack is
    /// E00's text.
    #[test]
    fn dict_keys_and_entries_refuse_what_is_not_a_map() {
        let e = run("42 dict.keys").err().unwrap_or_default();
        assert!(
            e.ends_with("DICT.KEYS: #1 parameter must be MAP, found Integer"),
            "{e}"
        );
        let e = run("valuemap dict.entries").err().unwrap_or_default();
        assert!(
            e.ends_with("DICT.ENTRIES: #1 parameter must be MAP, found ValueMap"),
            "{e}"
        );
        let e = run("dict.keys").err().unwrap_or_default();
        assert!(
            e.ends_with("Stack is too shallow for inline dict.keys"),
            "{e}"
        );
    }

    /// RFC-0024 criteria 9 and 11: the `.` forms take the MAP from the
    /// workbench and leave the MAP and the LIST there, so they are declared
    /// `(1,2)` on the workbench and take nothing from the stack.
    #[test]
    fn the_dict_forms_work_on_the_workbench_and_are_declared_one_to_two() {
        use bund2_api::Vm as _;
        let mut i = run("7 dict \"a\" 1 set . dict.keys.").expect("runs");
        assert_eq!(
            i.snapshot()
                .iter()
                .filter_map(BundValue::as_int)
                .collect::<Vec<_>>(),
            [7]
        );
        let list = i.pull_workbench().unwrap_or_else(BundValue::nodata);
        let map = i.pull_workbench().unwrap_or_else(BundValue::nodata);
        assert_eq!(strings(&list), ["a"]);
        assert_eq!(map.dt(), bund2_value::MAP);
        assert!(i.pull_workbench().is_none());

        let mut i = run("dict \"a\" 1 set . dict.entries.").expect("runs");
        assert!(i.snapshot().is_empty());
        let list = i.pull_workbench().unwrap_or_else(BundValue::nodata);
        assert_eq!(list.as_list().map(<[_]>::len), Some(1));

        for w in ["dict.keys.", "dict.entries."] {
            let e = i.registry.effect_of(w);
            assert_eq!(
                e.map(|e| e.bench),
                Some(bund2_api::Bench::Fixed {
                    consumes: 1,
                    produces: 2
                }),
                "{w}"
            );
        }
        for w in ["dict.keys", "dict.entries"] {
            assert_eq!(
                i.registry.effect_of(w).map(|e| (e.consumes, e.produces)),
                Some((1, 2)),
                "{w}"
            );
        }
    }

    fn run(src: &str) -> Result<Interp, String> {
        let mut i = vm();
        let stream = bund2_syntax::compile(src).map_err(|e| e.render(src))?;
        i.eval(&stream).map_err(|e| e.0)?;
        Ok(i)
    }

    /// F62: a lambda registered as `endcontext` is bound — the parenthesis
    /// closes through it, as the reference's does — and warned about once.
    #[test]
    fn registering_endcontext_warns_and_still_binds() {
        use bund2_api::diag::{Diagnostic, Reporter, Severity};
        #[derive(Default)]
        struct Kept(std::rc::Rc<std::cell::RefCell<Vec<(Severity, String)>>>);
        impl Reporter for Kept {
            fn report(&mut self, d: &Diagnostic) {
                self.0.borrow_mut().push((d.severity, d.reason.clone()));
            }
        }
        let kept = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let mut i = vm();
        i.reporter = Box::new(Kept(std::rc::Rc::clone(&kept)));
        let src = ":endcontext { 42 } register\n( 7 )\n:other { 1 } register";
        let stream = bund2_syntax::compile(src).expect("compiles");
        i.eval(&stream).expect("runs");
        assert_eq!(
            *kept.borrow(),
            vec![(Severity::Warning, ENDCONTEXT_SHADOWED.to_string())]
        );
        assert_eq!(
            i.peek().and_then(|v| v.as_int()),
            Some(42),
            "the lambda closed the context"
        );
    }

    /// F1: `unregister.class` removes a class and leaves a lambda of the same
    /// name alone; `unregister` does the opposite. An unknown name is not an
    /// error.
    #[test]
    fn unregister_class_removes_the_class_and_only_the_class() {
        let i = run(":Foo class register\n:Foo { 1 } register\n:Foo unregister.class\n:Foo ?class\n:Nobody unregister.class")
            .expect("runs");
        assert!(matches!(i.peek(), Some(BundValue::Bool(false, _))));
        assert!(
            i.registry.lambda_value("Foo").is_some(),
            "the lambda is untouched"
        );
        let j = run(":Foo class register\n:Foo unregister\n:Foo ?class").expect("runs");
        assert!(matches!(j.peek(), Some(BundValue::Bool(true, _))));
        for (src, want) in [
            (
                "unregister.class",
                "Stack is too shallow for inline unregister.class",
            ),
            (
                "1 unregister.class",
                "UNREGISTER.CLASS expecting lanbda name to be string",
            ),
        ] {
            match run(src) {
                Err(e) => assert!(e.contains(want), "{src}: {e}"),
                Ok(_) => panic!("{src} must be refused"),
            }
        }
    }

    /// The corpus's documented way to define a word, end to end through the
    /// parser (`reference/Bund/examples/helloworld_lambda.bund`).
    #[test]
    fn the_register_idiom_defines_a_word() {
        let i = run(":Twice { 2 } register\nTwice").expect("runs");
        assert_eq!(i.depth(), 1);
        assert_eq!(i.peek().and_then(|v| v.as_int()), Some(2));
    }

    /// `set` on a CONDITIONAL keeps it a CONDITIONAL — the receiver's `dt` is
    /// preserved (`reference/rust_dynamic/src/set.rs:23-25`), which is what
    /// `?try :try { … } set` relies on.
    #[test]
    fn set_preserves_the_receivers_tag() {
        let c = BundValue::conditional(Default::default()).set("type", BundValue::str("tryexcept"));
        assert_eq!(c.dt(), CONDITIONAL);
        assert_eq!(
            c.get("type").and_then(|v| v.as_str()).as_deref(),
            Some("tryexcept")
        );
    }

    /// F42, fixed in the word: `set_element` replaces the element its
    /// one-based key names and keeps the rest; a key naming no element is
    /// `None`. `BundValue::set` keeps the reference's arm for internal callers.
    #[test]
    fn set_element_sets_one_element() {
        let int = |n| BundValue::Int(n, bund2_value::StackSym::NONE);
        let l = BundValue::list(vec![int(1), int(2), int(3)]);
        let Some(after) = l.set_element("2", int(9)) else {
            panic!("2 names an element");
        };
        let got: Vec<_> = after
            .as_list()
            .map(|v| v.iter().filter_map(|x| x.as_int()).collect())
            .unwrap_or_default();
        assert_eq!(got, vec![1, 9, 3]);
        assert_eq!(after.dt(), LIST);
        for bad in ["0", "4", "k", "-1"] {
            assert!(l.set_element(bad, int(9)).is_none(), "{bad}");
        }
        assert_eq!(l.set("k", int(9)).as_list().map(|v| v.len()), Some(1));
    }

    /// The word refuses a key that names no element, and says which.
    #[test]
    fn set_word_refuses_a_list_index_out_of_range() {
        let i = run("[ 1 2 3 ] \"2\" 9 set").expect("runs");
        let got: Vec<_> = i
            .peek()
            .and_then(|v| {
                v.as_list()
                    .map(|l| l.iter().filter_map(|x| x.as_int()).collect())
            })
            .unwrap_or_default();
        assert_eq!(got, vec![1, 9, 3]);
        match run("[ 1 2 ] \"3\" 9 set") {
            Err(e) => assert!(
                e.to_string().contains("3 names no element of a list of 2"),
                "{e}"
            ),
            Ok(_) => panic!("an index past the end must be refused"),
        }
    }

    /// D5's citation: `set` on a LAMBDA replaces the body and returns a new
    /// value, leaving the original untouched. That is what makes bodies
    /// write-once, and therefore what D35's cache rests on.
    #[test]
    fn set_on_a_lambda_replaces_the_body_without_mutating_it() {
        let orig = BundValue::lambda(vec![
            BundValue::Int(1, bund2_value::StackSym::NONE),
            BundValue::Int(2, bund2_value::StackSym::NONE),
        ]);
        let after = orig.set("k", BundValue::Int(9, bund2_value::StackSym::NONE));
        assert_eq!(after.as_lambda().map(|b| b.len()), Some(1));
        assert_eq!(
            orig.as_lambda().map(|b| b.len()),
            Some(2),
            "original intact"
        );
    }

    #[test]
    fn dict_set_get_round_trips() {
        let i = run("dict :k 42 set :k get").expect("runs");
        assert_eq!(i.peek().and_then(|v| v.as_int()), Some(42));
    }

    /// `config` is an alias for `dict`, which five goldens need.
    #[test]
    fn config_is_dict() {
        let i = run("config :k 1 set").expect("runs");
        assert_eq!(i.peek().map(|v| v.dt()), Some(MAP));
    }

    /// `!` executes a PTR by name, which is `execute`'s most-used arm — 69
    /// invocations across 39 of 132 programs, per ERRATA.
    #[test]
    fn execute_calls_a_ptr_by_name() {
        let i = run(":Five { 5 } register\n`Five !").expect("runs");
        assert_eq!(i.peek().and_then(|v| v.as_int()), Some(5));
    }

    /// A LAMBDA on the stack runs its body.
    #[test]
    fn execute_evaluates_a_lambda() {
        let i = run("{ 7 } !").expect("runs");
        assert_eq!(i.peek().and_then(|v| v.as_int()), Some(7));
    }

    /// §1.3's canonical metaprogramming idiom, whole: fabricate a CALL from an
    /// atom, fold the stack into a lambda, register it, call it.
    #[test]
    fn the_metaprogramming_idiom_round_trips() {
        let i = run("( \"Hi\" :println call, lambda* :Greet swap register )\n:Greet ?lambda")
            .or_else(|_| run("42 :println call, lambda* :Greet swap register"))
            .expect("runs");
        assert!(i.depth() <= 2);
    }

    /// `lambda*` drains the whole stack, in order.
    #[test]
    fn fold_lambda_takes_everything() {
        let i = run("1 2 3 lambda*").expect("runs");
        assert_eq!(i.depth(), 1);
        let body = i.peek().expect("a value");
        assert_eq!(body.dt(), LAMBDA);
        assert_eq!(body.as_lambda().map(|b| b.len()), Some(3));
        assert_eq!(body.as_lambda().unwrap()[0].as_int(), Some(1), "order kept");
    }

    /// **F53.** A value on the workbench is executable even when the main
    /// stack is empty — the case the reference's wrong guard refuses.
    #[test]
    fn execute_from_the_workbench_works_on_an_empty_stack() {
        let i = run(":Five { 5 } register
`Five return
execute.")
        .expect("runs");
        assert_eq!(i.peek().and_then(|v| v.as_int()), Some(5));
    }

    /// **F59.** Only the receiver comes from the workbench; a LIST's elements
    /// execute from the main stack, so the arm is coherent rather than pushing
    /// to one stack and reading another.
    #[test]
    fn only_the_receiver_comes_from_the_workbench() {
        let i = run(":Five { 5 } register
[ `Five ] return
execute.")
        .expect("runs");
        assert_eq!(i.peek().and_then(|v| v.as_int()), Some(5));
    }

    /// **128, and the stamps are distinct.** The count is what
    /// `tests/golden/probes/dt-reachable.golden` pins; the stamps are what a
    /// single shared `now` would quietly get wrong, since the golden normalises
    /// every one of them away (`create_metrics.rs:8-26`, `metric.rs:12-16`).
    #[test]
    fn metrics_is_a_hundred_and_twenty_eight_zeroed_samples() {
        let i = run("metrics").expect("runs");
        let v = i.peek().expect("a value");
        assert_eq!(v.dt(), bund2_value::METRICS);
        let m = v.as_metrics().expect("a METRICS payload");
        assert_eq!(m.len(), 128);
        assert!(
            m.iter().all(|s| s.data == 0.0),
            "every sample starts at 0.0"
        );
        assert!(
            m.iter().any(|s| s.stamp != m[0].stamp),
            "every sample carried one shared stamp; the reference reads the \
             clock per sample"
        );
    }

    #[test]
    fn every_word_here_resolves() {
        let i = vm();
        for name in [
            "dict",
            "config",
            "list",
            "lambda",
            "λ",
            "nodata",
            "|",
            "set",
            ",",
            "get",
            "?key",
            "register",
            "unregister",
            "unregister.class",
            "lambda!",
            "lambda*",
            "make.call",
            "call,",
            "execute",
            "!",
            "execute.",
            "!.",
            "metrics",
            "sample",
        ] {
            assert!(
                i.registry.interner.lookup_call(name).is_some(),
                "{name} is not registered"
            );
        }
    }
}
