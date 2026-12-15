//! Stable ABI for external Rust word packages. See RFC-0002.
//!
//! Four things here are easy to get wrong, and each cost RFC-0002 a review
//! before it was written down:
//!
//! - **A slot is a set of bindings, not one binding.** A name can be a lambda
//!   *and* a native simultaneously, told apart only by a `$` prefix. A single
//!   enum makes that unrepresentable, and review 1 rejected the RFC for it.
//! - **The `$` sigil is honoured at dispatch, not stripped when interning.**
//!   D16 makes a call target a string built at run time, so `"$println" !`
//!   must work on a name no parser ever saw. `$println` and `println` share
//!   one `Symbol`; the sigil rides on the call.
//! - **Interning a miss must not retain.** The reference's tables are pure
//!   reads on lookup; a design that adds a slot per lookup grows without
//!   bound on a computed miss, which D16 makes expressible.
//! - **Registration is replayed, never deduped.** F32 depends on the second
//!   of two identical registrations winning; deduping would silently change
//!   which handler runs.

#![forbid(unsafe_code)]
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::unreachable
    )
)]

pub mod diag;
pub mod input;
pub mod memguard;
pub mod os;
pub mod out;

use std::collections::HashMap;

use bund2_value::BundValue;

/// An interned name.
///
/// `u32` because the reference registers 617 names and the open world (D16)
/// adds more at run time; nothing here needs more than four billion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Symbol(u32);

impl Symbol {
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

/// A native word.
///
/// One receiver, where the reference has two — `fn(&mut VM)` for the VM tier
/// and `fn(&mut TS)` for the stack tier, which is *why* the reference needs
/// two tables and a fallthrough. Merging them removes a receiver distinction
/// no Bund program can observe, because dispatch reaches both through
/// `i_direct`. RFC-0002 carries that as a stated deviation, along with the
/// stack tier's distinct error wrapping, which disappears with it.
///
/// This type was named in the Design and defined nowhere until RFC-0002's
/// fourth review; it is one of the types `bund2-api` guarantees.
pub type NativeFn = fn(&mut dyn Vm) -> Result<(), Error>;

/// Run one native, **catching a panic** — D49.
///
/// Bund2's own code does not panic (D37), but a native's dependencies can:
/// `string.distance.jarowinkler` panics inside the `natural` crate on
/// operands of different lengths (F95). Uncaught, that unwinds out of the
/// evaluation thread, and under RFC-0005's tier it would unwind into compiled
/// frames and abort. Every native call goes through this instead, in both
/// tiers, so a panic is one more returned error: `Err` carries the panic's
/// message, and the caller names what it was running (`panicked`).
///
/// The build unwinds on panic (no profile sets `panic = "abort"`), so the
/// catch is real. `AssertUnwindSafe`, because the `Vm` a native mutates may be
/// left half-updated, and the error that follows is `Error::internal`, which
/// says exactly that.
///
/// **A caught panic is reported, not printed.** Rust's panic hook runs before
/// the catch and would write the message and a backtrace to stderr. So the
/// first call installs a hook that, while a catch is active on this thread,
/// prints nothing and keeps the panic's location for the returned message.
/// Any other panic goes to the hook that was there before, unchanged.
pub fn catch_panic(f: impl FnOnce() -> Result<(), Error>) -> Result<Result<(), Error>, String> {
    QUIET_HOOK.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if CATCHING.with(std::cell::Cell::get) > 0 {
                let at = info
                    .location()
                    .map(|l| format!("{}:{}", l.file(), l.line()));
                CAUGHT_AT.with(|c| c.replace(at));
            } else {
                previous(info);
            }
        }));
    });
    // One thread-local access, not two: the increment and the decrement sit
    // in one `with`, and this runs once per native call (`Interp::invoke`).
    let r = CATCHING.with(|c| {
        c.set(c.get() + 1);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
        c.set(c.get().saturating_sub(1));
        r
    });
    r.map_err(|p| {
        let message = p
            .downcast_ref::<&str>()
            .map(|s| (*s).to_string())
            .or_else(|| p.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "a panic with no message".to_string());
        match CAUGHT_AT.with(|c| c.take()) {
            Some(at) => format!("{message} (at {at})"),
            None => message,
        }
    })
}

static QUIET_HOOK: std::sync::Once = std::sync::Once::new();

thread_local! {
    /// How many `catch_panic` calls are active on this thread.
    static CATCHING: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// Where the last caught panic happened, for the message.
    static CAUGHT_AT: std::cell::Cell<Option<String>> = const { std::cell::Cell::new(None) };
}

/// The error a caught panic becomes (D49): `what` names the native, method or
/// conditional runner that was running.
pub fn panicked(what: &str, message: &str) -> Error {
    Error::internal(format!("{what} panicked: {message}"))
}

/// **The cells compiled code reads — RFC-0005 §S6, *Addressing*.**
///
/// §S6's guards cannot read the interpreter's own state: `Vm` exposes no
/// `autoadd` and no current stack epoch, and nothing in `Interp` has an address
/// worth embedding, since its fields move whenever the `Interp` does. So the
/// runtime owns **one allocation** whose address is stable for the `Interp`'s
/// life, and compiled code loads each cell through an address handed to it as
/// an immediate at compile time. A check is then one load and one compare.
///
/// **This adds no `unsafe`.** They are `Cell`s written by safe Rust; the
/// unsafety, when a lowering reads them, is in the lowering.
///
/// **Each cell mirrors something Tier 0 already owns, and a mirror that can
/// drift is worse than no mirror at all** — it would let a guard admit a body
/// whose meaning had changed. So each is written where the truth is written,
/// not beside it:
///
/// - `autoadd` is written by `Interp::set_autoadd`, the only writer, because
///   the field behind it is private;
/// - `epoch` is written by `Stacks`'s own `bump_epoch`, in the statement that
///   moves its counter, inside the type that owns the current stack (F198);
/// - `request` is written in the same four functions that write
///   `pending_tail` (assumption 33), paired with each write.
///
/// Compiled code loads all four: the floor and `autoadd` at entry, and the
/// epoch, `autoadd` and the request after every call. What the lowering
/// cannot check for itself is that each mirror tracks the truth, which is
/// why the writers are held to the list above.
/// **`repr(C)`, because compiled code loads these by address.** §S6 has the
/// JIT embed a cell's address as an immediate and load it directly, which is a
/// base-plus-offset read of this struct's fields from machine code. Rust's
/// default representation may reorder fields between compiler versions, so a
/// layout this code depends on has to be one the language guarantees. The
/// offsets themselves are never written by hand — see [`Cells::request_offset`]
/// and its siblings.
#[repr(C)]
#[derive(Debug, Default)]
pub struct Cells {
    /// `autoadd`, as `0` or `1`. §S5's guard reads it after every call and at
    /// every inlined site.
    pub autoadd: std::cell::Cell<u32>,
    /// **The current stack's epoch**, bumped on every change of *which* stack
    /// is current. Not a depth and not a name: compiled code only needs to know
    /// that the stack it resolved against is still the one in force, so a
    /// counter that never repeats answers it in one compare.
    ///
    /// `u64`, so it cannot wrap back onto a value a guard is holding. At one
    /// bump per nanosecond that is some hundreds of years.
    pub epoch: std::cell::Cell<u64>,
    /// Whether a tail request is pending, as `0` or `1` — §S5's request cell.
    /// Compiled code loads it after every call and drains when it is set.
    pub request: std::cell::Cell<u32>,
    /// **The Tier 1 floor — §S8.** The address below which a compiled body
    /// declines rather than starting: every compiled body's entry compares
    /// CLIF's `get_stack_pointer` against this and returns a declined status
    /// if it is beneath.
    ///
    /// **Not the Tier 0 floor**, which is a different and lower address.
    /// §S8 defines this one as `top − share + STACK_RESERVE`, one reserve above
    /// the bottom of *Tier 1's share*, while Tier 0's sits one reserve above
    /// the stack's end. Mirroring the wrong one would admit compiled frames
    /// into Tier 0's part, which is what D44's "never less" forbids.
    ///
    /// **Written once, at construction, and never again.** The floor is a
    /// property of the thread the `Interp` was built on, so unlike the other
    /// three cells this one needs no writer discipline: there is nothing for it
    /// to drift from.
    ///
    /// **A thread with no share gets a floor above its own top**, because the
    /// share is zero and the reserve is added to the top. Every stack pointer
    /// is then beneath it and every compiled body declines — the tier is inert
    /// on that thread by arithmetic rather than by a special case, which is
    /// what §S8 means by "compiled code does not run there".
    pub floor: std::cell::Cell<u64>,
}

impl Cells {
    /// Set `autoadd`, as a flag.
    pub fn set_autoadd(&self, on: bool) {
        self.autoadd.set(u32::from(on));
    }

    /// Is `autoadd` on, as the mirror has it?
    pub fn autoadd(&self) -> bool {
        self.autoadd.get() != 0
    }

    /// Set whether a tail request is pending.
    pub fn set_request(&self, pending: bool) {
        self.request.set(u32::from(pending));
    }

    /// Is a tail request pending, as the mirror has it?
    pub fn request(&self) -> bool {
        self.request.get() != 0
    }

    /// Publish the current stack's epoch.
    pub fn set_epoch(&self, epoch: u64) {
        self.epoch.set(epoch);
    }

    /// The address of this allocation, as the immediate a lowering embeds.
    ///
    /// §S6: "At compile time the JIT embeds each cell's address as an
    /// immediate. That is safe to do because the cells outlive every compiled
    /// function: both die with the runtime."
    pub fn base(&self) -> usize {
        std::ptr::from_ref(self) as usize
    }

    /// Byte offset of [`Cells::autoadd`] from [`Cells::base`].
    ///
    /// **Computed by the compiler, never by hand.** `offset_of!` asks the same
    /// compiler that laid the struct out, so a lowering cannot disagree with
    /// the layout it is reading — which a hand-written constant eventually
    /// would, silently, inside emitted machine code.
    pub const fn autoadd_offset() -> usize {
        std::mem::offset_of!(Cells, autoadd)
    }

    /// Byte offset of [`Cells::epoch`].
    pub const fn epoch_offset() -> usize {
        std::mem::offset_of!(Cells, epoch)
    }

    /// Byte offset of [`Cells::request`] — the one §S5's drain branch loads.
    pub const fn request_offset() -> usize {
        std::mem::offset_of!(Cells, request)
    }

    /// Byte offset of [`Cells::floor`].
    pub const fn floor_offset() -> usize {
        std::mem::offset_of!(Cells, floor)
    }

    /// Set the Tier 1 floor. Called once, when the `Interp` is built.
    pub fn set_floor(&self, floor: usize) {
        self.floor.set(floor as u64);
    }

    /// The Tier 1 floor, as an address.
    ///
    /// `usize`, because that is what a stack address is in Rust and what
    /// `stack_marker` returns; the cell holds `u64` so a lowering loads the
    /// same width on every target.
    pub fn floor(&self) -> usize {
        // On a 32-bit target the stored address cannot exceed `usize`, because
        // it was a `usize` when it was written. `try_into` rather than `as`
        // says so without a lossy cast, and the saturating fallback is
        // unreachable rather than merely unlikely.
        usize::try_from(self.floor.get()).unwrap_or(usize::MAX)
    }
}

/// **What a lowering needs to know about a name, to inline against it** —
/// RFC-0005 §S6, *Inlining freezes a name*.
///
/// §S6 gives three rules for inlining a fragment at a site, and all three are
/// questions about the *registry* that a compiled body cannot ask at run time:
/// the answer has to be taken once, at compile time, and guarded against
/// afterwards. This is that answer.
///
/// **It names no `Fragment` and no code generator.** D9 as amended keeps
/// Cranelift out of `bund2-api` entirely, and the fragment table lives in
/// `bund2-jit`; what crosses this boundary is an opaque [`RegistrationId`] and
/// two numbers. An external package still gets `Native` with a declared effect
/// and no more.
///
/// **A site that answers `None` is called, not inlined** — which is always
/// correct, merely slower.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InlineSite {
    /// **Which registration the slot holds** — §S6's third rule, "recognise
    /// the registration, not the name, and not the address". A lowering
    /// compares this against the id its fragment was published under: a
    /// different native registered under the same name has a different id, and
    /// a function address could not tell them apart, since Rust guarantees
    /// neither that two functions differ in address nor that one has only one.
    pub registration: RegistrationId,
    /// The slot's generation **as it stands now**. The emitted site compares
    /// the cell against this and takes the generic path when they differ.
    pub generation: u32,
    /// The address of this name's generation cell — a stable address, because
    /// the cells live in fixed-size chunks that never move (D43). The lowering
    /// embeds it as an immediate; §S6, *Addressing*.
    pub cell: usize,
}

/// What the interpreter offers a native word.
///
/// **The tier merge forces this wider than an external word needs, and
/// RFC-0002 did not say so.** The reference splits natives in two: the VM tier
/// takes `&mut VM` and the stack tier takes `&mut TS`
/// (`reference/rust_multistackvm/src/multistackvm.rs:8`,
/// `reference/rust_multistack/src/ts.rs:9`). RFC-0002 merges them into one
/// `NativeFn`, which means a stack word like `rotate_current_left` is the same
/// type as an external package's word — so the receiver has to expose stack
/// rotation, named stacks and the workbench, none of which an external word
/// wants.
///
/// What a word may ask of the debugger — RFC-0008 §W3.
///
/// Three kinds. The views answer text and need nothing attached. The arming
/// requests say where a run should stop, and the moving requests say where it
/// stops next; both attach a debugger if none is, when the embedder has said
/// how (§W5).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Debugging {
    /// The frame stack, innermost first.
    Backtrace,
    /// Every stack: its name, its depth and its top value.
    Stacks,
    /// What is armed: breakpoints and watches.
    Info,
    /// **The slot table as a view — RFC-0008 §D5.** Each word's kind, its
    /// generation and its calls since a debugger attached. `None` shows the
    /// program's own lambdas and whatever was called; `Some("all")` every
    /// bound slot; any other text, the names containing it.
    Words(Option<String>),
    /// The registered classes, with their parents, methods and fields —
    /// RFC-0008 §D5.
    Classes,
    /// **Stop when a push takes the current stack past this depth** —
    /// RFC-0008 §D4's `watch depth > N`. Once per crossing.
    WatchDepth(usize),
    /// Break when a frame for this word is pushed (§D3).
    Break(String),
    /// The same, when this source answers true in a child VM (§D3).
    BreakIf(String, String),
    /// Stop on a push to this named stack (§D4).
    Watch(String),
    /// Stop on a push to the workbench (§D4's second hook).
    WatchWorkbench,
    /// Break on a word at its `n`th hit, once — D191.
    BreakAt(String, u64),
    /// Run on until a word is next called, and stop there once — D191.
    Until(String),
    /// Stop where any failure is raised, before it unwinds — D191.
    Catch,
    /// Watch a named stack, stopping when this source answers true in a
    /// child VM over the stack and the value about to land — D191.
    WatchIf(String, String),
    /// Stop when a bound name is registered again — D191.
    WatchRedefine,
    /// Stop watching this word or stack; `workbench` names the workbench.
    Delete(String),
    /// Stop before the next value, into any body.
    Step,
    /// Stop before the next value no deeper than here.
    Next,
    /// Stop when the frame running now has left.
    Finish,
    /// Stop nowhere until something armed fires.
    Continue,
    /// **A safepoint a word offers**: this value, at this index of a string
    /// the word is evaluating, is about to run. The VM stops if stepping says
    /// to and otherwise does nothing. `debug.run` offers one per term, which
    /// is what makes the terms of its string stops — a string's terms reach
    /// the VM through `apply`, where the VM's own loops have no safepoint.
    Term(usize, BundValue),
    /// **Write the profile of the run so far under this base path** —
    /// `debug.profile`, RFC-0011 §S8. `Ok(None)` is a run that keeps no
    /// profile, or a `Vm` that cannot render one, and the word warns;
    /// `Ok(Some(text))` says what was written, and is empty when nothing
    /// was and the `Vm` has already said why once.
    Profile(String),
}

/// The alternative is two receivers, which is the split the merge exists to
/// remove. Carried as a stated consequence: **the stable surface is as wide
/// as the widest native**, and the 31 stack-layer words are the widest.
pub trait Vm {
    // --- the current stack -------------------------------------------------
    fn push(&mut self, v: BundValue);
    fn pull(&mut self) -> Option<BundValue>;
    fn depth(&self) -> usize;
    fn peek(&self) -> Option<BundValue>;

    // --- `autoadd`, the collecting mode -----------------------------------
    /// Is the collecting mode on? `:` sets it and `;` clears it
    /// (`reference/rust_multistackvm/src/stdlib/autoadd.rs:28-29`).
    ///
    /// **Required rather than defaulted.** A default of `false` would let an
    /// embedder's `Vm` silently answer "no" while `:` had been called, and the
    /// collecting branch in `apply` would then push where it should append —
    /// the divergence F84 recorded. An implementor has to say.
    fn autoadd(&self) -> bool;
    /// Set the collecting mode. **The only path a word may use.**
    ///
    /// An implementation must also update RFC-0005 §S6's mirror cell, or
    /// compiled code reads a stale flag after the mode changes.
    fn set_autoadd(&mut self, on: bool);
    /// The value `n` places below the top; `n == 0` is [`Vm::peek`].
    ///
    /// A fragment guard asks about the top few values and nothing else
    /// (RFC-0005 §S5). Written with [`Vm::snapshot`] instead, that question
    /// clones the whole stack to read two of its values — `O(depth)`
    /// allocation on the path whose entire justification is being cheaper than
    /// a call.
    fn peek_at(&self, n: usize) -> Option<BundValue>;
    fn clear(&mut self);
    /// The stack's contents **bottom-first**, without disturbing it.
    ///
    /// The order is the reference's: `debug.display_stack` iterates
    /// `&current_stack.stack` directly
    /// (`reference/Bund/src/stdlib/functions/debug_fun/debug_display_stack.rs:25`),
    /// and pushes append, so the first row of the box is the *bottom* of the
    /// stack. `string_concatenation.golden:9-11` confirms it: the program
    /// leaves `true` then swaps a string over it, and the string prints first.
    ///
    /// This exists so a reader is not a mutator. Pulling everything and
    /// pushing it back reverses that order and, worse, re-runs `push`, which
    /// rewrites the stack tag on every value it touches.
    fn snapshot(&self) -> Vec<BundValue>;
    fn snapshot_workbench(&self) -> Vec<BundValue>;
    /// Circular, which is why a stack is a `VecDeque`.
    fn rotate_left(&mut self);
    fn rotate_right(&mut self);

    // --- named stacks ------------------------------------------------------
    fn current_name(&self) -> String;
    /// Make a stack current, creating it if absent. Rotates the
    /// stack-of-stacks rather than reassigning.
    fn to_stack(&mut self, name: &str);
    fn stack_exists(&self, name: &str) -> bool;
    /// Create a stack with a bound on its depth, if it does not exist.
    fn ensure_stack_with_capacity(&mut self, name: &str, cap: usize);
    fn ensure_stack(&mut self, name: &str);
    fn depth_of(&self, name: &str) -> usize;
    /// **Every stack's name** — the one enumeration the named-stack section
    /// lacked, and `save.stacks` cannot be written without it.
    ///
    /// The reference walks `vm.stack.stacks` directly
    /// (`reference/Bund/src/stdlib/helpers/world/stacks.rs`). A `Vm` has no
    /// registry and no stack map by design (§S6), so what crosses the seam is
    /// a list of names — not the map, and not a borrow of it.
    fn stack_names(&self) -> Vec<String>;
    /// A named stack's contents, bottom first, **without consuming it**.
    ///
    /// `pull_from` would empty the stack it is reading, and `save` must leave
    /// the program exactly as it found it. Ordered as [`Vm::snapshot`] is, and
    /// carrying the same warning: pushing these back reverses them and
    /// re-tags every value.
    fn snapshot_of(&self, name: &str) -> Vec<BundValue>;
    fn push_to(&mut self, name: &str, v: BundValue);
    fn pull_from(&mut self, name: &str) -> Option<BundValue>;
    fn clear_stack(&mut self, name: &str);
    fn drop_stack(&mut self, name: &str);
    /// Rotate the stack **of stacks**, which is what `stacks_left` acts on.
    fn rotate_stacks_left(&mut self);
    fn rotate_stacks_right(&mut self);

    // --- the workbench -----------------------------------------------------
    fn push_workbench(&mut self, v: BundValue);
    fn pull_workbench(&mut self) -> Option<BundValue>;
    /// How deep the workbench is.
    ///
    /// Every `.`-suffixed word guards on this before pulling
    /// (`reference/Bund/src/stdlib/functions/string/prefix_suffix.rs:23-26`),
    /// and `snapshot_workbench().is_empty()` would clone the whole thing to
    /// answer a question about its length.
    fn workbench_depth(&self) -> usize;

    // --- re-entering evaluation --------------------------------------------
    /// Apply one value, as `VM::apply` does
    /// (`reference/rust_multistackvm/src/multistackvm_apply.rs:8-104`).
    ///
    /// `execute` needs this: its PTR/STRING/CALL arm calls by name and its
    /// LAMBDA arm evaluates a body
    /// (`reference/rust_multistackvm/src/stdlib/execute.rs:30,94`), so a native
    /// word has to be able to re-enter evaluation.
    ///
    /// **This is the surface RFC-0003's S4a replaces.** Under the frame loop a
    /// native returns a *request* to push a frame rather than calling back, so
    /// that Rust depth stops tracking Bund depth. Until the loop exists this is
    /// a direct call and the recursion is real.
    fn apply(&mut self, v: BundValue) -> Result<(), Error>;

    /// Evaluate the body a LAMBDA value carries **now**, for a native that
    /// inspects the stack afterwards
    /// (`reference/rust_multistackvm/src/multistackvm_lambda_eval.rs:8-32`).
    ///
    /// **The value, not its items — D42.** RFC-0005's compiled cache and
    /// promotion counter key on the body's `Rc` (D35), and a copied slice has
    /// none: the `eval_body(&[BundValue])` this replaces discarded the key at
    /// every entry, and `times` rebuilt the copy on every call. A LIST value is
    /// accepted as a body too. Anything else is an internal error, since every
    /// caller has already checked the tag.
    ///
    /// Costs one Rust frame per *native*, not per Bund call. Prefer
    /// [`Vm::tail_lambda`] wherever nothing runs after the body.
    ///
    /// Once an exit is recorded ([`Vm::request_exit`]) this returns an error,
    /// including when the body itself recorded it, so the native that called
    /// it runs nothing more of the program (D52, F112). [`Vm::apply`] and
    /// [`Vm::scoped_call`] do the same.
    fn eval_lambda(&mut self, lambda: &BundValue) -> Result<(), Error>;

    /// Run the body `lambda` carries **after this native returns** — RFC-0003
    /// §S4a's request. The value is kept, not copied, for the reason
    /// [`Vm::eval_lambda`] gives (D42).
    ///
    /// For tail positions, which is most of them: a lambda call, `if`'s
    /// branch, `execute` on a LAMBDA. The loop pushes a frame, so nothing
    /// recurses and Bund call depth costs heap rather than Rust stack.
    ///
    /// A native must not touch the stack after calling this expecting the
    /// body's effect — the body has not run yet. That is the distinction from
    /// [`Vm::eval_lambda`], and the reason both exist.
    fn tail_lambda(&mut self, lambda: BundValue);

    /// Discard a tail request that has not run yet — D56.
    ///
    /// The interpreter does this itself when a native fails after filing one
    /// (F96), in the one place it calls a native. RFC-0005's compiled tier
    /// calls a native's [`NativeFn`] directly and never reaches that place, so
    /// it needs the same clearing through the public API. A caller that runs
    /// a native and then answers an error calls this before returning, and
    /// Tier 0's next `take_pending` finds nothing to run.
    ///
    /// Clearing when nothing is filed does nothing.
    fn clear_tail_request(&mut self);

    /// **Run a filed tail request now — RFC-0005 §S5's drain helper.**
    ///
    /// Tier 0 drains after every value it applies, inside `Interp::apply`. A
    /// compiled call gets control back *before* the filed body has run, so
    /// compiled code must drain after every non-tail call or the body would run
    /// after the next value — and since `request_tail` assigns, a later request
    /// would overwrite it and the first would never run at all.
    ///
    /// This does what `Interp::apply` does after `apply_step`: `take_pending`,
    /// then run frames back down to the count it found. A request the drained
    /// body files itself is drained before this returns, because the frame loop
    /// is flat.
    ///
    /// **Only in non-tail position.** A body's last call hands the request back
    /// instead: the compiled function returns with it pending, and whatever
    /// entered the body takes it at once. Draining in tail position would spend
    /// a Rust frame per level and break RFC-0003's criterion 2.
    ///
    /// **It checks the Tier 0 floor first**, as [`Vm::eval_lambda`] does, since
    /// running a body here spends machine stack. Below the floor it clears the
    /// request and answers [`Error::stack_exhausted`] — §S5: "no stale request
    /// outlives an error".
    ///
    /// **It does not consult the exit gate.** RFC-0005 §S5 gives that to the
    /// one status-making function, which turns a recorded exit into the error
    /// status after an `Ok`; doing it here as well would substitute the refusal
    /// twice.
    ///
    /// Draining when nothing is filed does nothing and answers `Ok`.
    fn drain_tail_request(&mut self) -> Result<(), Error>;

    /// **Apply one value and leave what it filed pending** — RFC-0005 §S5's
    /// tail position. A compiled body's last value comes here rather than to
    /// [`Vm::apply`], so a body it calls is handed back to whatever entered
    /// the compiled body instead of run beneath it on the machine stack.
    /// Defaulted to [`Vm::apply`], which drains: correct, and only deeper.
    fn apply_filing(&mut self, v: BundValue) -> Result<(), Error> {
        self.apply(v)
    }

    /// Run `body` on `stack`, returning to the current stack **however the
    /// body leaves** — RFC-0003 §S4's exit action.
    ///
    /// This is F57's fix made structural. The reference restores with a
    /// statement placed after three early returns
    /// (`reference/Bund/src/stdlib/functions/conditional/conditional_ctx.rs:60-74`),
    /// so a failure inside a context strands the interpreter on the context's
    /// stack. A frame that carries its exit action cannot skip it, because the
    /// unwinder runs it on the way past.
    fn scoped_call(&mut self, stack: &str, body: Vec<BundValue>) -> Result<(), Error>;

    /// [`Vm::scoped_call`] for a body made from `written` item for item —
    /// RFC-0013 §S5's substituted λ (D241). Where `written`'s items were
    /// written is where `body`'s were, and so for each lambda inside both at
    /// the same index, so a traceback, a backtrace and a stop inside the body
    /// say a line. `by` says what is running the body, `a bridge solving …`
    /// (D240), and is asked only by a `Vm` that names frames. Defaulted to a
    /// plain `scoped_call`: a `Vm` that keeps no positions and names no
    /// frames has nothing to do with either.
    fn scoped_call_from(
        &mut self,
        stack: &str,
        body: Vec<BundValue>,
        written: &BundValue,
        by: &dyn Fn() -> String,
    ) -> Result<(), Error> {
        let _ = (written, by);
        self.scoped_call(stack, body)
    }

    // --- the word table ----------------------------------------------------
    /// Bind a name to a lambda, as `register` does
    /// (`reference/rust_multistackvm/src/stdlib/lambdas/registry.rs:5-38`).
    fn register_lambda(&mut self, name: &str, body: BundValue);
    /// Unbind a lambda, leaving any native under the same name standing (F32).
    fn unregister_lambda(&mut self, name: &str);
    /// Bind `alias` to `target`, and say whether that closed a cycle.
    fn register_alias(&mut self, alias: &str, target: &str) -> bool;
    /// Unbind an alias.
    fn unregister_alias(&mut self, alias: &str);
    /// Is this name bound to a lambda?
    fn is_lambda(&self, name: &str) -> bool;
    /// Is this name bound to a native?
    fn is_native(&self, name: &str) -> bool;
    /// Is this name bound to an alias?
    fn is_alias(&self, name: &str) -> bool;
    /// The lambda bound to this name, if any.
    fn get_lambda(&self, name: &str) -> Option<BundValue>;
    /// **Every name bound to a lambda and not to a native**, for
    /// `save.lambdas`.
    fn lambda_names(&self) -> Vec<String>;
    /// **Every alias and what it points at**, for `save.aliases`.
    ///
    /// The reference saves `vm.name_mapping` whole
    /// (`reference/Bund/src/stdlib/helpers/world/aliases.rs`), which is the
    /// alias-to-target map. Pairs rather than the map, for the reason
    /// [`Vm::stack_names`] gives: the seam carries data, not the table.
    fn alias_pairs(&self) -> Vec<(String, String)>;
    /// The handler for a conditional `type`, if one is bound (S7).
    fn conditional(&self, ty: &str) -> Option<ConditionalFn>;

    // --- classes and methods (RFC-0009) ------------------------------------
    fn register_class(&mut self, name: &str, class: BundValue);
    fn class(&self, name: &str) -> Option<BundValue>;
    fn is_class(&self, name: &str) -> bool;
    fn unregister_class(&mut self, name: &str);
    fn method(&self, name: &str) -> Option<NativeFn>;
    fn is_method(&self, name: &str) -> bool;
    /// **Call the method native `name` on this VM** — RFC-0011 §S2's second
    /// hook, and the one place a method native is called, so that D49's
    /// catch, the effect audit and a profiler see it there. `None` when no
    /// method of that name is registered; otherwise the call's outcome, with
    /// a panic in it answered as `Error::internal` naming the method.
    fn call_method(&mut self, name: &str) -> Option<Result<(), Error>>;
    /// **Run the conditional runner bound to `ty` with `c`** — the same seam
    /// for the third kind of native D49 names. `None` when no runner is
    /// bound to `ty`.
    fn run_conditional(&mut self, ty: &str, c: BundValue) -> Option<Result<(), Error>>;

    // --- variables, the sixth namespace ------------------------------------
    /// A word's declared effect, or `None` if it has none.
    fn effect_of(&self, name: &str) -> Option<StackEffect>;
    fn register_var(&mut self, name: &str, value: BundValue);
    fn var(&self, name: &str) -> Option<BundValue>;
    fn unregister_var(&mut self, name: &str);

    /// Emit a diagnostic.
    ///
    /// **The hook a word uses to say something without deciding how it looks.**
    /// `?error` reports through this rather than printing, so a TUI receives a
    /// structured [`Diagnostic`] instead of finding text on stdout. The
    /// implementation attaches the current stack name, and a stack snapshot
    /// only if the reporter asks for one.
    fn report(&mut self, d: diag::Diagnostic);

    /// **A string being evaluated failed at `span`** — D173's traceback, for
    /// source that is not the program's file. `label` names the string, as a
    /// location's file would. Called before the failure is wrapped, so `e` is
    /// the word's own text. Defaulted to nothing: a `Vm` that draws no
    /// traceback has nowhere to keep it.
    fn note_source_failure(&mut self, _label: &str, _src: &str, _span: (usize, usize), _e: &Error) {
    }

    /// **Where each item of these literal bodies was written** — RFC-0003
    /// §S5. `label` names the source as a location's file does, and `src` is
    /// its text; each body comes with one byte span per item. A `Vm` keeps
    /// them beside the bodies, never in them, so a traceback, a backtrace and
    /// a stop can say where a lambda's value was written. Defaulted to
    /// nothing.
    fn note_positions(
        &mut self,
        _label: &str,
        _src: &str,
        _bodies: &[(BundValue, Vec<(usize, usize)>)],
    ) {
    }

    /// **Whether a profile is being kept**, so a knowledge base's solver
    /// counts its predicates for [`Vm::count_predicates`] (D240). Defaulted
    /// to `false`: nothing is counted for a `Vm` with nowhere to put it.
    fn counting_predicates(&self) -> bool {
        false
    }

    /// **Add these to the profile's per-predicate counts** — D240. Each is
    /// `(functor/arity, calls, retries)`; see the profile's `predicates`.
    /// Defaulted to nothing.
    fn count_predicates(&mut self, _counts: &[(String, u64, u64)]) {}

    /// **A string's own top level, placed** — RFC-0003 §S5 for the stream
    /// `use` and `bund.eval-file` run, beside [`Vm::note_positions`]'s bodies.
    /// `spans` holds one byte span per top-level value; the answer is a key
    /// for [`Vm::apply_placed`]. Defaulted to `None`: a `Vm` that keeps no
    /// positions has nothing to place.
    fn place_top(&mut self, _label: &str, _src: &str, _spans: &[(usize, usize)]) -> Option<usize> {
        None
    }

    /// [`Vm::apply`] for value `i` of a stream [`Vm::place_top`] placed, so a
    /// line breakpoint, a stop and a profile's site can say where the value
    /// was written. `None` is a plain `apply`, which is the default.
    fn apply_placed(
        &mut self,
        _stream: Option<usize>,
        _i: usize,
        v: BundValue,
    ) -> Result<(), Error> {
        self.apply(v)
    }

    /// **`e` was caught, and will not reach a fatal report** — so the
    /// traceback taken for it is kept for the report a handler makes of it,
    /// rather than pinned on a later failure. Defaulted to nothing.
    fn failure_caught(&mut self, _e: &Error) {}

    /// **Does the reporter want a stack snapshot for this severity?** —
    /// RFC-0005 §S5's reporter rule, D71, F137.
    ///
    /// §S5: "while the reporter wants a snapshot for a severity natives report
    /// mid-body, `Warning` or `Notice`, no value stays promoted across a call",
    /// and "the reporter is read at each compiled body's entry". A compiled
    /// body that crosses a call holds values in registers; a native reporting
    /// mid-body would snapshot a stack without them. This is how a tier asks,
    /// because [`Vm::report`] takes the diagnostic rather than answering about
    /// one, and nothing else on this trait reaches the reporter.
    ///
    /// **Defaulted to `false`, unlike [`Vm::cells`].** `cells` is required
    /// precisely so an implementor cannot forget it, and the same argument
    /// would apply here were this the only gate. It is not: D71 excludes every
    /// native that reports mid-body from the crossable table outright, so a
    /// `Vm` that never writes this method is still correct — it has simply
    /// declined the second of two locks. The default also matches
    /// [`diag::Reporter::wants_stack`]'s own, which keeps "nobody asked" saying
    /// the same thing on both sides of the seam.
    fn wants_stack(&self, _severity: diag::Severity) -> bool {
        false
    }

    // --- the tier's frame (D139) --------------------------------------------
    /// **Compiled code is about to run `body`** — D139. Tier 0 answers by
    /// recording a frame for it, so a word that reads the frame list while the
    /// body runs (`debug.backtrace`) sees the body it was called from, as it
    /// would with no tier.
    ///
    /// A tier calls this once, immediately before it starts a body, and only
    /// from inside [`Tier::enter`]; the `Vm` that offered the body removes the
    /// frame when `enter` returns, whatever it answers. **Defaulted to
    /// nothing**: a `Vm` that keeps no frame list has no backtrace to keep
    /// true.
    fn tier_frame(&mut self, _body: &BundValue) {}

    /// **Where the running compiled body is** — the index of the value after
    /// the one about to be applied, which is what Tier 0's frame holds while
    /// that value runs. Called before each value a compiled body hands to
    /// [`Vm::apply`]. An inlined site does not call it: nothing inlined can
    /// read a frame.
    fn tier_at(&mut self, _ip: usize) {}

    /// **The tier will decline `body` at every later entry** — D146. A `Vm`
    /// that offers bodies to a tier may stop offering this one.
    ///
    /// Called from inside [`Tier::enter`], before it answers `None`. It is a
    /// permission and never a requirement: a tier offered the body again
    /// declines it again, so a `Vm` that forgets, or never listens — which is
    /// the default — is correct and only slower (F201). What is promised is
    /// about this tier: a `Vm` forgets it all when its tier changes.
    fn tier_never(&mut self, _body: &BundValue) {}

    /// **Whether this `Vm` still offers bodies to its tier** — F203. A `Vm`
    /// may stop for good, as Tier 0 does at the first word that arms a
    /// breakpoint (D113.6). A tier holding bodies it has yet to compile asks
    /// before compiling them: one compiled after this answers `false` would
    /// never be entered.
    ///
    /// **Defaulted to `true`**, which is correct for a `Vm` that never stops
    /// offering, and costs one that does only the compilations it could have
    /// been spared.
    fn tier_offered(&self) -> bool {
        true
    }

    // --- input (D112) -------------------------------------------------------
    /// Read one line — **the hook a word listens through**, as [`Vm::report`]
    /// is the one it speaks through. The implementation asks whatever
    /// [`input::Input`] its embedder installed.
    ///
    /// **Defaulted to "there is no input"**, which is [`input::NoInput`]'s
    /// answer: a `Vm` that does not write this never waits on a terminal.
    fn read_line(&mut self, _ask: &input::Ask<'_>) -> Result<input::Read, String> {
        Ok(input::Read::End)
    }

    /// Make the input ready for a read in the named history, without
    /// reading. See [`input::Input::open`]. **Defaulted to ready**, as a `Vm`
    /// with no input has nothing to open.
    fn open_input(&mut self, _history: Option<&str>) -> Result<(), String> {
        Ok(())
    }

    /// Add a line to a named history. See [`input::Input::remember`].
    fn remember_line(&mut self, _history: &str, _line: &str) {}

    /// Read one line that is not echoed.
    fn read_secret(&mut self, _prompt: &str) -> Result<String, String> {
        Err("there is no terminal to read a secret from".to_string())
    }

    /// Queue a line for the next read — `debug.feed`, RFC-0008 §W4.
    ///
    /// The queue is the VM's and not the input's: [`Vm::read_line`] and
    /// [`Vm::read_secret`] answer from it before they ask anything, so a fed
    /// line reaches a word whatever input the embedder installed.
    ///
    /// **Defaulted to refusing**, and saying so: a `Vm` that keeps no queue
    /// must not let a word believe its line was kept.
    fn feed_line(&mut self, _line: String) -> bool {
        false
    }

    // --- the debugger's views (RFC-0008 §W3) --------------------------------
    /// Render one of the debugger's views, as text.
    ///
    /// A word asks the VM, as it does for a line or to report, so the same
    /// view is one piece of code whether a script, `debug.shell` or a console
    /// stop asked for it. `Ok(None)` is a `Vm` with no such view.
    ///
    /// An arming or moving request answers no text. `Err` is a request that
    /// could not be honoured — no debugger attached and none attachable.
    fn debugging(&mut self, _what: Debugging) -> Result<Option<String>, Error> {
        Ok(None)
    }

    // --- contexts ----------------------------------------------------------
    /// How many contexts `( … )` has opened and not yet closed.
    ///
    /// The reference cannot ask this: `stacks_stack` conflates the base stack
    /// with stacks opened by `(`, which is why `endcontext`'s own guard can
    /// never fire (F60). Tracking the depth separately is what lets it.
    fn context_depth(&self) -> usize;
    fn push_context(&mut self, name: &str);
    /// Pop one context, returning the stack to restore to. `None` when no
    /// context is open.
    fn pop_context(&mut self) -> Option<String>;

    // --- ending the program (D52) -------------------------------------------
    /// Ask the embedder to end the program with `code`, as `bund.exit` does.
    ///
    /// The reference calls `process::exit`
    /// (`reference/Bund/src/stdlib/functions/bund/bund_exit.rs:10-31`), which
    /// shipped Bund2 code may not do. So this is a request. The interpreter
    /// runs nothing more of the program once it is made, and the embedder
    /// decides what ending means: the CLI returns the code from the process,
    /// and a TUI might close a session. The first request stands.
    fn request_exit(&mut self, code: i32);
    /// The code a word asked to exit with, if one has.
    fn exit_requested(&self) -> Option<i32>;

    // --- the seeded generator (RFC-0015 §S8, D250 B4) ----------------------
    /// **This VM's own random generator**, for RFC-0015's drawing words and
    /// `rng.seed`.
    ///
    /// One per VM rather than one per thread: an embedder may build several
    /// `Interp`s on one thread, and a generator they shared would let
    /// `rng.seed` in one change the other's draws, so a seeded run would not
    /// repeat. `rng.seed` replaces the generator, which is why this answers
    /// the concrete `StdRng` and not a `dyn RngCore`, which cannot be
    /// reseeded.
    ///
    /// **Defaulted to `None`**, so a test double owes nothing. A `Vm` that
    /// answers `None` is given a generator per thread by the words instead,
    /// which is correct for one VM on its thread and shared by several.
    fn rng(&mut self) -> Option<&mut rand::rngs::StdRng> {
        None
    }

    // --- the compiled tier's cells (RFC-0005 §S6) ----------------------------
    /// **The cells compiled code reads**, if this `Vm` keeps any.
    ///
    /// A tier needs each cell's *address* at compile time, to embed it as an
    /// immediate — which is why this hands back the allocation rather than the
    /// values in it. §S6 observes that `Vm` exposes no `autoadd` and no epoch;
    /// this does not change that, because a [`Cells`] is not the interpreter's
    /// state but a mirror of it, and a native that read one would learn nothing
    /// it could act on.
    ///
    /// `None` says this `Vm` keeps no cells — a test double, an embedder's own
    /// — and a tier that finds `None` compiles no guard and may not hold state
    /// across a call.
    ///
    /// **Required rather than defaulted, deliberately.** A `None` default made
    /// this free to forget: an implementor with cells that did not write this
    /// method would compile clean and answer `None`, and a tier would silently
    /// decline to guard against state it could in fact see. That is a wrong
    /// answer behind a green build, which is the failure this whole section
    /// exists to prevent. The cost is one line in each test double, which is
    /// the right side to pay on.
    fn cells(&self) -> Option<&Cells>;

    // --- the VM's directory and environment (RFC-0025 §S2) --------------------
    /// **This VM's working directory, environment, pipe bound and
    /// `--nocolor`** — [`os::Context`]. Every word that opens a relative path
    /// resolves it with [`os::Context::resolve`], and every child process
    /// starts in it.
    ///
    /// **Required, as [`Vm::cells`] is.** A default could not exist for
    /// [`Vm::context_mut`], which must hand out a `&mut` the implementor
    /// owns; and a `Vm` whose `context` answered a shared inherited value
    /// while `fs.cd` moved nothing would be a wrong answer behind a green
    /// build.
    fn context(&self) -> &os::Context;

    /// The same, for `fs.cd`, `env.set` and `env.unset` to edit.
    fn context_mut(&mut self) -> &mut os::Context;

    /// **May a lowering inline against `name`, and against what?** — RFC-0005
    /// §S6, *Inlining freezes a name*.
    ///
    /// `None` means "call it, do not inline it", which is always correct. The
    /// three rules §S6 gives are all reasons to answer `None`:
    ///
    /// - **not a direct resolution** — an alias on the path, or a lambda or
    ///   command binding in the slot. A name reached through an alias resolves
    ///   through a *second* slot, whose rewrite would not touch the first, so
    ///   there would be two generations to guard rather than one;
    /// - **a saturated slot** — `Slot::bump` saturates at `u32::MAX` so a stale
    ///   inline cache cannot match a wrapped counter, and a slot pinned there
    ///   keeps that value through every later rewrite, so a fragment inlined
    ///   against it would never see one;
    /// - **no registration id** — a command carries none, and nothing without
    ///   one can be recognised as the registration a fragment was published
    ///   for.
    ///
    /// **`&mut self` because taking the cell's address may allocate a chunk.**
    /// The generation cells grow in fixed-size blocks so that an address handed
    /// out here survives every later registration (D43).
    fn inline_site(&mut self, name: &str) -> Option<InlineSite>;
}

/// **Where Tier 1 attaches — RFC-0005's seam.**
///
/// `Interp` holds one of these as an `Option`, so Tier 0 costs a single branch
/// per body entry when none is installed. `bund2-runtime` installs the
/// implementation, which is what keeps `bund2-interp` free of `bund2-jit` and
/// Tier 1 optional by *structure* rather than by feature flag alone — the
/// reason RFC-0000's second boundary rule exists.
///
/// It follows the pattern `entry_log` set, which criterion 20 calls "Tier 0's
/// seam": an `Option` field, consulted where a body starts.
///
/// # Where it is asked
///
/// At **`push_frame`**, which D42 calls "the one place a body starts running,
/// so the one place its key is observed". §S8 names three entry points — the
/// frame loop, `Vm::eval_lambda` and §S5's drain helper — and all three reach
/// `push_frame`, so hooking it covers them by construction rather than by
/// keeping a list in step.
///
/// # The contract
///
/// - `None` means the tier declined: Tier 0 pushes the frame and interprets,
///   exactly as it would with no tier installed.
/// - `Some(Ok(()))` means compiled code **ran the body to completion**. No
///   frame is pushed, and the caller's `run_to` therefore finds nothing to do.
/// - `Some(Err(e))` means compiled code ran it and it failed. The error is the
///   caller's, as an interpreted failure would have been.
///
/// **A tier that will decline a body at every later entry says so** — D146 —
/// by calling [`Vm::tier_never`] before it answers `None`. The `Vm` may then
/// stop offering that body. It is said through the `Vm`, as the tier's frame
/// is (D139), and not in the answer: a third answer was built and measured
/// first, and it cost every compiled entry two or three instructions more
/// than this does, for something only a refused body has to say. D146 has
/// the figures.
///
/// **A body with no key is never offered**, which is not a special case but the
/// same rule the cache keys on: `Vm::scoped_call` wraps a freshly built `Vec`
/// as a LIST per call (§S3), so it has no stable key and never reaches the
/// tier. That matters beyond caching — such a frame carries an exit action that
/// restores the stack, and a tier that ran the body would bypass it.
pub trait Tier {
    /// A body is about to start running. See the trait docs for the contract.
    ///
    /// **`&self`, since D145.** A body entered beneath a compiled body is
    /// offered too, so `enter` is called again while an earlier call of it is
    /// still on the stack, and a tier that keeps state keeps it behind
    /// interior mutability. It took `&mut self` while the `Vm` took the tier
    /// out of itself for the length of the call, which is what kept a nested
    /// body from ever being offered (F194).
    fn enter(&self, body: &BundValue, vm: &mut dyn Vm) -> Option<Result<(), Error>>;

    /// **How many bodies this tier has compiled** — RFC-0005 criterion 2's
    /// statistics, reported by `bund2 --stats`.
    ///
    /// The criterion asks for it by name, and for a reason worth keeping in
    /// view: without it the only evidence a tier ran is timing, which cannot
    /// distinguish a compiled body from a fast interpreted one. F124 is what
    /// that gap allowed — `--features jit` enabled a feature on code the CLI
    /// never reached, and every measurement compared Tier 0 with itself while
    /// looking like it had two configurations.
    ///
    /// **Defaulted to `None`**, so a tier that counts nothing owes nothing: a
    /// test double stays two lines. This is the narrowest way to reach the
    /// figure, because a `Box<dyn Tier>` cannot be narrowed back to its
    /// concrete type — the alternative was `Any`, which is a larger surface for
    /// the same answer.
    fn compiled_bodies(&self) -> Option<usize> {
        None
    }

    /// **How many sites this tier inlined**, across every body it compiled.
    ///
    /// Reported beside [`Tier::compiled_bodies`], and the figure that makes a
    /// timing mean something: a body that compiled but inlined nothing still
    /// routes every value through `Vm::apply`, so measuring it answers a
    /// different question from the one RFC-0005 criterion 10 asks. `None` when
    /// the tier does not inline at all.
    fn inlined_sites(&self) -> Option<usize> {
        None
    }

    /// **How many values this tier promoted**, across every body it compiled —
    /// RFC-0005 §S5, D66.
    ///
    /// The third figure for the same reason as the second. A body that compiled
    /// *and* inlined may still have promoted nothing, in which case every
    /// literal went through `Vm::apply` and a timing of it answers a different
    /// question from the one criterion 10 asks. Without this, a re-measurement
    /// after promotion could not tell "promotion does not pay" from "promotion
    /// did not happen" — which is the confusion `inlined_sites` was added to
    /// prevent one stage earlier.
    fn promoted_values(&self) -> Option<usize> {
        None
    }

    /// **How many values this tier compiled**, across every body — the
    /// denominator for the other three (F136).
    ///
    /// The fourth figure, and the first that reports a *cost* rather than a
    /// gain. A value that is neither an inlined site nor a promoted literal
    /// takes the generic path and is dearer compiled than interpreted, so
    /// `compiled_values` minus the other two is what a body pays. Reported
    /// because F133's rule currently asks whether a body gains anything and
    /// cannot ask whether it gains enough; that question needs this number.
    fn compiled_values(&self) -> Option<usize> {
        None
    }

    /// **How many calls promotion may cross** — D68, across every compiled
    /// body.
    ///
    /// The fifth figure, added for the reason each of the four before it was:
    /// a measurement that cannot see a mechanism cannot tell "it did not pay"
    /// from "it did not happen". `inlined_sites` was added when a timing could
    /// not distinguish a body that inlined nothing; `promoted_values` when one
    /// could not distinguish a body that promoted nothing; this one because a
    /// corpus sweep of `compiled_values` is blind to whether any call was
    /// crossed at all.
    ///
    /// **A permission that the emitter acts on.** Unlike the earlier figures
    /// this counts a *decision*: the calls whose four gates held. The emitter
    /// holds values across exactly these, so a body reporting zero here syncs
    /// before every call, as it did before D68.
    fn crossed_calls(&self) -> Option<usize> {
        None
    }

    /// **`(bodies refused at the function cap, the cap)`** — D221, Q27's
    /// answer. Compiled code is never freed, so a tier compiles a bounded
    /// number of functions over its life; a body that becomes hot after that
    /// stays interpreted, and without this nothing said so. `None` for a tier
    /// with no such cap.
    fn capped_bodies(&self) -> Option<(usize, usize)> {
        None
    }

    /// **Machine-code bytes this tier has emitted** — D221. Never freed, so
    /// this is the memory the function cap bounds. `None` for a tier that
    /// does not measure it.
    fn code_bytes(&self) -> Option<usize> {
        None
    }

    /// **How many entries compiled code actually ran** — not how many bodies
    /// were compiled.
    ///
    /// Every other figure on this trait reports what the *compiler* did.
    /// `compiled_bodies` counts bodies it produced; `inlined_sites`,
    /// `promoted_values` and `crossed_calls` count decisions it made. **None of
    /// them can tell a compiled body that ran from one that did not**, and a
    /// body can be compiled and then never execute: §S7's threshold compiles on
    /// an entry and runs *that* entry interpreted, §S8's floor makes a compiled
    /// body decline when the stack pointer is beneath it, and a tier installed
    /// on a thread with no declared share declines every body it ever compiles.
    ///
    /// **That gap has cost real work.** Three fixtures were found measuring
    /// nothing while reporting success in the week this was added: the
    /// benchmark harness after §S8's floor check landed, where
    /// `gain_size/v4/compiled` read *slower* than interpreted because the
    /// "compiled" arm was interpreting and paying the tier's probe; the
    /// runtime differentials, which went on passing with compiled code never
    /// running; and two fixtures of a crossing benchmark. Each printed
    /// "compiled bodies 1" throughout.
    ///
    /// So this counts **executions**: incremented where compiled code returns,
    /// never where it is produced, and never where it declines. `None` from a
    /// tier that does not count them.
    fn compiled_entries(&self) -> Option<usize> {
        None
    }

    /// **Entries the Tier 1 floor turned away, and how deep compiled code was
    /// at the first** — RFC-0005 criterion 11 as D147 leaves it.
    ///
    /// The first figure counts entries of a compiled body that found the
    /// stack pointer beneath §S8's floor and ran interpreted instead. The
    /// second is how many compiled bodies were running, one beneath another,
    /// when that first happened: the depth at which compiled bodies begin
    /// declining. `None` for the second while nothing has been declined, and
    /// `None` for both from a tier that does not count.
    ///
    /// It exists because the floor's working is otherwise invisible: F142
    /// records a fortnight in which no emitted code read the floor at all,
    /// and nothing a run printed could have said so.
    fn floor_declines(&self) -> Option<(usize, Option<usize>)> {
        None
    }

    /// **How many bodies the promotion counter is tracking** — §S7's counter,
    /// criterion 20.
    ///
    /// The fifth figure, and the first about the counter rather than the cache.
    /// Criterion 20 asks that "a body run by a loop word reaches the counter
    /// under one key": a hundred iterations of one lambda must leave **one**
    /// entry, not a hundred. That is a property of D35's payload keying seen
    /// from outside, and `Interp` owns the tier, so without a method here the
    /// only way to look is to take the tier out and downcast it — which would
    /// mean adding `Any` to this trait to observe something the four figures
    /// above are already precedent for reporting.
    fn counted_bodies(&self) -> Option<usize> {
        None
    }

    /// **The promotion threshold this tier is using** — §S7's knob, F125.
    ///
    /// How many evaluations of one body earn it compilation. Reported so a
    /// measurement can name it: the same number at two thresholds says
    /// something quite different from the same number twice, and a threshold
    /// that arrived from an environment variable is otherwise invisible.
    fn threshold(&self) -> Option<u32> {
        None
    }
}

/// A word's failure. RFC-0003 replaces this with a spanned error value.
#[derive(Debug, Clone, PartialEq)]
pub struct Error(pub String);

impl Error {
    /// **An invariant this code relies on did not hold.**
    ///
    /// Bund2 does not abort on an internal inconsistency. An interpreter that
    /// panics takes the user's program state with it, explains nothing, and
    /// leaves a stack trace through Rust internals that names no Bund word. So
    /// an impossible state becomes an ordinary error, routed through the same
    /// diagnostic path as any other — with a reason that says plainly which
    /// invariant broke, that it is a defect in Bund2 rather than in the
    /// program, and where to report it.
    ///
    /// Reach for this only where the condition genuinely cannot arise from any
    /// input. Anything a program can cause is a normal error and deserves a
    /// message about the program, not about Bund2.
    pub fn internal(what: impl std::fmt::Display) -> Self {
        Error(format!(
            "internal error: {what}. This is a defect in Bund2, not in the              program being run — the interpreter reached a state it believes              impossible and stopped rather than continue with values it cannot              trust. Please report it with the program that produced it."
        ))
    }

    /// Whether this reports a broken invariant rather than a bad program.
    pub fn is_internal(&self) -> bool {
        self.0.starts_with("internal error: ")
    }

    /// **The machine stack is nearly exhausted** — RFC-0005 §S8's Tier 0
    /// floor, and F85's fix.
    ///
    /// A native that runs a body synchronously spends a Rust frame per level,
    /// so recursion through one is bounded by the machine stack rather than by
    /// the heap RFC-0003's frame loop gives direct recursion. Below the floor
    /// evaluation is refused with this, instead of nesting until the process
    /// aborts. It is a Bund-level error: reported like any other, and
    /// catchable by `?try`.
    pub fn stack_exhausted() -> Self {
        Error(format!(
            "{STACK_EXHAUSTED}recursion through a word that runs a lambda, evaluates \
             source or calls a word by name — such as `times`, `loop`, `map`, `while`, \
             `for`, `*loop`, a conditional, `?try`, a method, `!` or `execute` handed a \
             name, `apply`, `bund.eval` or `use` — spends machine stack at every level, and \
             this recursion ran out of it. A word that calls itself directly runs on the \
             heap instead and has no such limit."
        ))
    }

    /// Whether this is [`Error::stack_exhausted`].
    pub fn is_stack_exhausted(&self) -> bool {
        self.0.starts_with(STACK_EXHAUSTED)
    }

    /// **The program asked to end, and something tried to run anyway** — D52,
    /// and RFC-0005 §S5's *A call may end the program*.
    ///
    /// `bund.exit` records a code and returns `Ok`; nothing ends at that
    /// moment. Tier 0 refuses at its next step and this is the refusal, made by
    /// `Interp::exit_gate`. The compiled tier has no next step, so §S5 has
    /// every helper that returns to compiled code make its status through one
    /// function, which substitutes this after an `Ok`.
    ///
    /// **One constructor because the text is compared, not just shown.**
    /// Criterion 30 compares `?try`'s `error` CONDITIONAL `context` slot **as
    /// text** across the two tiers, and `crates/bund2-stdlib/src/host.rs` pins
    /// the wording with `ends_with`. Spelling it in `Interp` and again in
    /// `bund2-jit` would put two literals a crate apart that must agree
    /// forever; this makes them one by construction, as `Registry::touch` does
    /// for the generation mirror.
    pub fn exited(code: i32) -> Self {
        Error(format!("{EXITED}{code}"))
    }

    /// Whether this is [`Error::exited`].
    pub fn is_exited(&self) -> bool {
        self.0.starts_with(EXITED)
    }

    /// Prefix this error with the word that ran the failing body, as a native
    /// reporting a failure inside its lambda does — **except a stack
    /// exhaustion, which passes through unchanged.**
    ///
    /// That exception is not cosmetic. The exhaustion is raised thousands of
    /// levels deep and returns through every one of them; if each level
    /// prefixed it, the message would grow by a line per level and be copied
    /// in full at each, which is quadratic in the depth — megabytes of text and
    /// seconds of copying to report that the stack ran out.
    pub fn context(self, prefix: impl std::fmt::Display) -> Self {
        if self.is_stack_exhausted() {
            self
        } else {
            Error(format!("{prefix}{}", self.0))
        }
    }
}

/// The prefix that identifies [`Error::stack_exhausted`], as `internal error: `
/// identifies [`Error::internal`].
const STACK_EXHAUSTED: &str = "machine stack exhausted: ";

/// The prefix that identifies [`Error::exited`].
///
/// The whole message is this plus the code, so the text ends with the number —
/// which is what `crates/bund2-stdlib/src/host.rs` asserts with `ends_with`,
/// and what criterion 30 compares between the tiers.
const EXITED: &str = "the program asked to exit with code ";

/// How a native word may block — **a label with no defined meaning yet**
/// (D164).
///
/// Nothing reads it: every word runs the same way whichever variant it
/// declares, and every registration in the standard library says `Sync`,
/// including words that wait on a person or a clock. The RFC that gives
/// `kind` a reader defines what each variant means; until then an embedder
/// may pick any, and none changes what happens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordKind {
    Sync,
    Blocking,
    Async,
}

/// A native word's declared arity.
///
/// **The probed arity, not the guard's** — F18's disposition is FIX. Fourteen
/// words guard on a smaller depth than they consume, so the guard passes and
/// the second pull fails with a different message; declaring the guard's
/// number would put a static arity that lies into RFC-0004's inference and
/// RFC-0005's guard ordering.
/// What a word leaves on top of what it produces, when that is known at the
/// registration site — D181, the third thing `bund2 check` reads beside the
/// pair and the `Opaque` flag.
///
/// Most words leave a value whose tag depends on their operands, and say
/// nothing. A constructor of a CONDITIONAL leaves one of a `type` the word
/// itself wrote (`reference/Bund/src/stdlib/functions/conditional/conditional_ifthenelse.rs:8-10`),
/// and that type is what `!` dispatches on
/// (`reference/rust_multistackvm/src/stdlib/execute_types/execute_conditionals.rs:9-25`),
/// so declaring it is what lets the walk follow `? :run { … } set !`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Leaves {
    /// Nothing is said.
    #[default]
    Unknown,
    /// A value of this tag.
    Tag(u16),
    /// A CONDITIONAL whose `type` slot holds this string.
    Conditional(&'static str),
}

/// **What a word does to the workbench — RFC-0004 §S1's second axis.**
///
/// `consumes` and `produces` are the main stack's; this is the auxiliary
/// stack's, said apart because D24's `.` contract takes the primary operand
/// from the workbench and the secondary from the main stack, and a number on
/// the wrong axis is worse than none: putting `take`'s requirement on the main
/// stack made `bund2 check` report a program that runs. F73 is why it is
/// declared per word rather than derived from the `.`: the family does not
/// agree with itself about where the answer goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Bench {
    /// The word does not touch the workbench.
    #[default]
    Untouched,
    /// It takes `consumes` from the workbench and leaves `produces` there.
    Fixed { consumes: u8, produces: u8 },
    /// It touches the workbench in a way no pair says, or nobody has
    /// measured it yet. `bund2 check` stops counting the workbench here.
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StackEffect {
    pub consumes: u8,
    pub produces: u8,
    /// The workbench's half — RFC-0004 §S1. `Bench::Untouched` unless the
    /// word is declared to reach it.
    pub bench: Bench,
    /// What the top of `produces` is — D181. `Leaves::Unknown` unless the
    /// registration site says.
    pub leaves: Leaves,
    /// **The word's effect is not this pair.** RFC-0004 §S1's `Opaque` arm,
    /// carried as a flag rather than a third variant so the 30-odd existing
    /// `eff(a, b)` sites keep compiling.
    ///
    /// Set for a word whose effect depends on what it is handed rather than on
    /// how many operands it takes: `!` dispatches on eight tags, `apply` runs
    /// whatever it is given, the `*` folds consume the whole stack (D12), and
    /// `graph!` pushes back what is not a LIST. `bund2 check` stops tracking
    /// depth at one of these rather than guessing, and **says how many it
    /// stopped at** — criterion 5, because a checker that reports "no problems"
    /// without saying it skipped every `!` is worse than none.
    pub opaque: bool,
}

impl StackEffect {
    /// A word that takes `consumes` and leaves `produces`.
    pub const fn fixed(consumes: u8, produces: u8) -> Self {
        Self {
            consumes,
            produces,
            bench: Bench::Untouched,
            opaque: false,
            leaves: Leaves::Unknown,
        }
    }

    /// The same main-stack pair, with the workbench's half said.
    pub const fn on_bench(self, bench: Bench) -> Self {
        Self { bench, ..self }
    }

    /// The same pair, with what it leaves on top said — D181.
    pub const fn leaving(self, leaves: Leaves) -> Self {
        Self { leaves, ..self }
    }

    /// A word whose effect cannot be stated as a pair. `consumes` is still a
    /// floor — the depth it needs before it can run at all.
    pub const fn opaque(floor: u8) -> Self {
        Self {
            consumes: floor,
            produces: 0,
            bench: Bench::Untouched,
            opaque: true,
            leaves: Leaves::Unknown,
        }
    }
}

/// What a method native does to the stack, said at its registration site —
/// D179, RFC-0004 §S2's rule applied to the fifth table.
///
/// A method runs with its receiver on top: `m` peeks rather than pulls
/// (`reference/rust_multistackvm/src/multistackvm_object.rs:45-49`), and what
/// the method then does *to the receiver* is the part a plain pair cannot say.
/// `bund2 check` needs it twice over — construction tests whether the object
/// is still on top after `.init` (`bund_object.rs:163-174`), and a method call
/// followed by another needs the receiver's tag to survive the first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MethodEffect {
    /// The receiver stays; `produces` values are pushed above it.
    Peek { produces: u8 },
    /// The receiver and `below` values beneath it are taken, and the receiver,
    /// possibly rebuilt, is pushed back alone.
    Rebuild { below: u8 },
    /// The receiver and `below` values beneath it are taken; `produces`
    /// values are pushed, none of them the receiver.
    Consume { below: u8, produces: u8 },
    /// What it takes depends on what it finds — `.format` pulls one value per
    /// template key the object does not carry.
    Opaque,
}

impl MethodEffect {
    /// The pair, for a reader that only counts.
    pub const fn as_effect(self) -> StackEffect {
        match self {
            Self::Peek { produces } => StackEffect::fixed(1, produces.saturating_add(1)),
            Self::Rebuild { below } => StackEffect::fixed(below.saturating_add(1), 1),
            Self::Consume { below, produces } => {
                StackEffect::fixed(below.saturating_add(1), produces)
            }
            Self::Opaque => StackEffect::opaque(1),
        }
    }
}

/// A native binding.
#[derive(Clone, Copy)]
pub struct Native {
    pub f: NativeFn,
    pub effect: StackEffect,
    pub kind: WordKind,
    /// **Which registration this is — D43, RFC-0005 §S6.**
    ///
    /// `None` for a command. RFC-0005 is explicit that "a command carries no
    /// D43 id, so no command is ever crossed", and `bund2-stdlib` registers
    /// none, so the absence is the rule rather than an omission.
    pub id: Option<RegistrationId>,
}

impl std::fmt::Debug for Native {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Native")
            .field("effect", &self.effect)
            .field("kind", &self.kind)
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

/// A registration's identity — **D43, and RFC-0005 §S6's first addition**.
///
/// A name cannot show that a slot holds `bund2-stdlib`'s *own* `+` rather than
/// another native registered under the same name, and a function address
/// cannot either: Rust guarantees neither that two distinct functions have
/// distinct addresses nor that one function has only one
/// (`std::ptr::fn_addr_eq`'s documentation). So a `Native` carries an identity
/// of its own, and `bund2-stdlib` publishes its fragments keyed by the ids of
/// the registrations it made.
///
/// **Opaque, and deliberately so.** It names no code generator and no IR, so
/// `bund2-api` still carries no `Fragment` type and an external package still
/// gets `Native` with a declared effect and no more (D9 as amended).
///
/// **Per `Registry`, never static.** A fresh `Interp` mints new ones, and
/// F32's replay gives a re-registration a *fresh* id rather than reusing the
/// old — which is what makes "the registration the JIT compiled against" a
/// different thing from "the name it had".
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RegistrationId(u64);

impl RegistrationId {
    /// The underlying counter value, for a consumer that needs to key a table.
    pub fn get(self) -> u64 {
        self.0
    }
}

/// One name's bindings.
///
/// **Four `Option`s, not one enum.** The namespaces are independent in the
/// reference — `register_lambda` writes `vm.lambdas` and never touches
/// `inline_fun` — so writing a lambda must not disturb the native that `$name`
/// reaches.
///
/// **It was six until F121 was fixed, 2026-09-30.** `class` and `method` were
/// declared and **never written**: `register_class` writes `self.classes` and
/// bumps `class_generation`, `register_method` writes `self.methods` and bumps
/// `method_generation`, and `oop_generation` hands out that pair. So class and
/// method resolution does not pass through a `Slot` at all.
///
/// **They are deleted rather than wired up, and the reason is the generation
/// field above.** RFC-0005 §S6 builds its meaning guard on every writer of a
/// binding bumping *that slot's* generation, which is true and tight for the
/// four that remain. Had `class` or `method` later become real here, the slot's
/// generation would have covered them **by accident** while `class_generation`
/// and `method_generation` kept counting separately — two uncoordinated
/// counters for one binding, which is the shape assumption 37 exists to
/// prevent. A field that is wrong to use is worse than no field.
#[derive(Debug, Default, Clone)]
pub struct Slot {
    /// Bumped whenever any binding is rewritten, so an inline cache can be
    /// invalidated without a scan.
    generation: u32,
    pub command: Option<Native>,
    pub alias: Option<Symbol>,
    pub lambda: Option<BundValue>,
    pub native: Option<Native>,
    /// **RFC-0003 §S8's inline cache**, kept on the name rather than the call
    /// site: what [`Registry::resolve_to`] answered for a plain call, and the
    /// [`Registry`]'s binding epoch it answered at. A resolution depends on
    /// the symbol alone, so one entry per name is a monomorphic cache for
    /// every site that calls it, and a `CALL` value's memo — 64 bits, 33 of
    /// them the interner's — has no room for a target besides.
    resolved: std::cell::Cell<Option<(u64, Resolved, Symbol)>>,
}

impl Slot {
    pub fn generation(&self) -> u32 {
        self.generation
    }

    /// **Saturating, deliberately.** `register` is a word, so a program can
    /// rewrite a name in a loop; at `u32::MAX` a wrapping counter would let a
    /// stale inline cache match a generation it should not. A saturated slot
    /// stops caching instead, trading a fast path for correctness on a path
    /// no program is likely to reach.
    fn bump(&mut self) {
        self.generation = self.generation.saturating_add(1);
    }

    /// Pin the generation where `bump` would leave it after 2^32 rewrites.
    /// For [`Registry::saturate_generation`] alone.
    fn saturate(&mut self) {
        self.generation = u32::MAX;
    }

    /// Is every binding absent?
    ///
    /// **Exhaustive over the four that exist**, and deliberately written out
    /// rather than derived: a binding added later without a line here would
    /// make an occupied slot read as empty. The `class` and `method` clauses
    /// this once carried tested fields nothing ever wrote (F121).
    fn is_empty(&self) -> bool {
        self.command.is_none()
            && self.alias.is_none()
            && self.lambda.is_none()
            && self.native.is_none()
    }
}

/// What a name resolved to, and by which binding.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Resolved {
    Command,
    Lambda,
    Native,
    /// The name resolved nowhere. Distinct from "the name is unknown": an
    /// interned name with an empty slot is a name that was looked up.
    Unbound,
}

/// Names to symbols, and back.
///
/// Back matters as much as forward: `Symbol` is internal and a **name** is
/// what crosses every boundary — the `Debug` rendering the goldens capture,
/// and the world file, where `save.lambdas` bincodes whole values and a
/// per-run index would be meaningless on reload.
#[derive(Debug)]
pub struct Interner {
    names: Vec<String>,
    index: HashMap<String, Symbol>,
    /// **This interner's key in a CALL value's memo.** Process-unique, so a
    /// memo another interpreter left on a shared value — a body crossing
    /// between two `Interp`s on one thread — reads as a miss here rather than
    /// as someone else's symbol. Zero when the keys ran out, and then nothing
    /// is memoised.
    memo_key: u64,
}

/// The next interner's memo key. Keys fit 31 bits: the memo packs a key, the
/// sigil and a 32-bit symbol into one `u64`.
fn next_memo_key() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let k = NEXT.fetch_add(1, Ordering::Relaxed);
    if k < (1 << 31) { k } else { 0 }
}

impl Default for Interner {
    fn default() -> Self {
        Self {
            names: Vec::new(),
            index: HashMap::new(),
            memo_key: next_memo_key(),
        }
    }
}

/// **A clone takes a fresh key.** The two interners agree on every name
/// interned so far and diverge on the next: each would give a new name the
/// same index. A shared key would let one read the other's memo for a name
/// it had interned differently.
impl Clone for Interner {
    fn clone(&self) -> Self {
        Self {
            names: self.names.clone(),
            index: self.index.clone(),
            memo_key: next_memo_key(),
        }
    }
}

impl Interner {
    pub fn new() -> Self {
        Self::default()
    }

    /// The memo to leave on a CALL value that resolved to `(s, sigil)` here.
    ///
    /// Sound because a name, once interned, keeps its symbol for the
    /// interner's life: nothing removes or renumbers one. What the symbol is
    /// *bound to* is not memoised — `dispatch` resolves the slot every time —
    /// so `register` rebinding a word is seen at the next call.
    pub fn memo_for(&self, s: Symbol, sigil: bool) -> u64 {
        if self.memo_key == 0 {
            return 0;
        }
        (self.memo_key << 33) | (u64::from(sigil) << 32) | u64::from(s.0)
    }

    /// What a memo says, if this interner wrote it.
    pub fn from_memo(&self, memo: u64) -> Option<(Symbol, bool)> {
        if memo == 0 || memo >> 33 != self.memo_key {
            return None;
        }
        // The low 32 bits are the symbol `memo_for` packed; the truncation is
        // the unpacking.
        Some((Symbol(memo as u32), (memo >> 32) & 1 == 1))
    }

    /// Every interned name, in symbol order.
    pub fn names(&self) -> &[String] {
        &self.names
    }

    /// Intern a name, creating a symbol if it is new.
    ///
    /// The `$` sigil is **not** stripped here. `$println` and `println` are
    /// different strings and would intern to different symbols, which is
    /// exactly what a caller must not do — see [`Interner::intern_call`].
    pub fn intern(&mut self, name: &str) -> Symbol {
        if let Some(s) = self.index.get(name) {
            return *s;
        }
        let s = Symbol(self.names.len() as u32);
        self.names.push(name.to_string());
        self.index.insert(name.to_string(), s);
        s
    }

    /// Intern a name *as a call*: strip a leading `$` into a flag, and intern
    /// the remainder.
    ///
    /// This is where the sigil is separated, and it is deliberately not the
    /// parser's job. The grammar admits `$` inside `element`
    /// (`reference/bund_language_parser/bund.pest:36`), so `$println` lexes as
    /// one name; and D16 means a call target can be a run-time string that no
    /// parser sees. Both spellings therefore reach the **same slot**, and the
    /// flag decides whether the `lambda` binding is consulted.
    pub fn intern_call(&mut self, name: &str) -> (Symbol, bool) {
        match name.strip_prefix('$') {
            Some(rest) => (self.intern(rest), true),
            None => (self.intern(name), false),
        }
    }

    /// Look a name up **without** interning it.
    ///
    /// The reference's tables are pure reads on lookup: a miss returns an
    /// error and allocates nothing. A design that interned on every lookup
    /// would grow without bound on a program that repeatedly dispatches a
    /// computed miss, which D16 makes expressible. So a miss is answered from
    /// this, and only a successful *bind* creates a slot.
    pub fn lookup_call(&self, name: &str) -> Option<(Symbol, bool)> {
        let (bare, sigil) = match name.strip_prefix('$') {
            Some(rest) => (rest, true),
            None => (name, false),
        };
        self.index.get(bare).map(|s| (*s, sigil))
    }

    /// The name a symbol stands for.
    pub fn name(&self, s: Symbol) -> &str {
        &self.names[s.index()]
    }

    pub fn len(&self) -> usize {
        self.names.len()
    }

    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }
}

/// How many generation cells share one chunk — **D43**.
///
/// Chunks are boxed, so growing the `Vec` that holds them never moves a cell
/// that has already been handed out. The size trades a little slack at the end
/// of the last chunk against how often a chunk is allocated; 256 covers the
/// stdlib's several hundred names in a handful of allocations.
const CELLS_PER_CHUNK: usize = 256;

/// The word table.
#[derive(Debug, Default, Clone)]
pub struct Registry {
    pub interner: Interner,
    slots: Vec<Slot>,
    /// **The conditional table — RFC-0003 §S7.**
    ///
    /// The reference keeps this in a `lazy_static` `Mutex<BTreeMap<…>>` called
    /// `CF` (`reference/rust_multistackvm/src/stdlib/execute_types/mod.rs:11-16`),
    /// a fourth live dispatch table alongside the three word tables. It is
    /// keyed by a conditional's `type` **string**, not by a word name, so it
    /// cannot fold into the slot table: `!` on a CONDITIONAL reads `type` and
    /// looks it up (`execute_conditionals.rs:9-25`).
    ///
    /// Here it is registry state, populated at construction. Same lookup, same
    /// failure message, no global mutable state — the `BUND` mutex went the
    /// same way in RFC-0002.
    ///
    /// A `BTreeMap`, as the reference's is, so iteration order is stable.
    conditionals: std::collections::BTreeMap<String, ConditionalFn>,
    /// **The class registry — RFC-0009.** Separate from the word table, as the
    /// reference's is (`reference/rust_multistackvm/src/multistackvm.rs:28`):
    /// `register` files a class here, not among the words, which is why
    /// `:Probe register` then `Probe` reports `Inline Probe not registered`.
    classes: std::collections::BTreeMap<String, BundValue>,
    /// **The variable table** — a sixth namespace
    /// (`reference/rust_multistackvm/src/multistackvm_vars.rs:14-70`).
    ///
    /// Separate from the word table, and **not consulted by name resolution**:
    /// the only reader is the `var?` word
    /// (`reference/rust_multistackvm/src/stdlib/vars/resolve.rs:12`). So
    /// registering a var called `dup` does not shadow `dup`, and a bare `x`
    /// after `:x 1 var` is still an unregistered word.
    vars: std::collections::BTreeMap<String, BundValue>,
    /// **The method table** — the fifth name-keyed table
    /// (`reference/rust_multistackvm/src/multistackvm_methods.rs:8`). A method
    /// is reachable only through a class slot; nothing dispatches it by name.
    methods: std::collections::BTreeMap<String, (NativeFn, MethodEffect)>,
    /// Bumped by `register_class` and `register_method`. RFC-0002's generation
    /// is **per word-table slot** and never sees either of these tables, so a
    /// dispatch cache keyed on a class needs its own.
    class_generation: u32,
    method_generation: u32,
    /// **The binding epoch** — advanced by [`Registry::touch`], the one
    /// place a binding changes, so every [`Slot`]'s cached resolution is
    /// stale at once. Registry-wide rather than per slot because an alias
    /// resolves through other slots: rebinding `dup_one` changes what `dup`
    /// resolves to without touching `dup`.
    bindings: u64,
    /// **The generation mirror — D43, RFC-0005 §S6.** One `Cell` per symbol,
    /// in fixed-size chunks so an address survives later registrations. See
    /// [`Registry::generation_cell`].
    cells: Vec<Box<[std::cell::Cell<u32>]>>,
    /// **The registration counter — D43.** Minted by
    /// [`Registry::register_native`], per `Registry`, never reused.
    next_registration: u64,
    /// Which registry this is. See [`RegistryIdentity`].
    identity: RegistryIdentity,
}

/// **Which `Registry` this is** — RFC-0005 §S6, the twenty-third review's S6.
///
/// A tier is built for one registry: its fragment table is keyed by that
/// registry's registration ids, which are a per-registry counter, and its
/// compiled code embeds the addresses of that registry's generation cells.
/// `Registry` is `Clone` and an `Interp`'s registry can be assigned, so "the
/// registry the tier was built for" and "the registry in the `Interp` now"
/// are two things, and this is what tells them apart.
///
/// **A clone is a different registry**, as its cells are different cells, so
/// `Clone` here mints a new identity rather than copying one. To *hold* an
/// identity for comparison, use [`Registry::identity`], which shares it.
///
/// An allocation and not a counter, so no global is needed; whoever holds one
/// keeps the allocation alive, so a registry dropped and another built in its
/// place cannot be given the same address while the first is being asked
/// about.
#[derive(Debug, Default)]
pub struct RegistryIdentity(std::rc::Rc<()>);

impl Clone for RegistryIdentity {
    fn clone(&self) -> Self {
        Self(std::rc::Rc::new(()))
    }
}

/// A conditional handler: it receives the CONDITIONAL value itself, because
/// every branch it might run is in one of that value's slots
/// (`reference/rust_multistackvm/src/stdlib/execute_types/mod.rs:8`).
pub type ConditionalFn = fn(&mut dyn Vm, BundValue) -> Result<(), Error>;

impl Registry {
    pub fn new() -> Self {
        Self::default()
    }

    /// This registry's identity, shared: the value answers
    /// [`Registry::is`] for this registry and for no other, clones included.
    pub fn identity(&self) -> RegistryIdentity {
        RegistryIdentity(std::rc::Rc::clone(&self.identity.0))
    }

    /// Whether `held` was taken from this registry.
    pub fn is(&self, held: &RegistryIdentity) -> bool {
        std::rc::Rc::ptr_eq(&self.identity.0, &held.0)
    }

    /// Bind a conditional `type` string to its handler.
    ///
    /// The reference populates this from two crates — eight types from `Bund`
    /// (`reference/Bund/src/stdlib/functions/conditional/mod.rs:20-27`) and
    /// `through` from `rust_multistackvm`
    /// (`reference/rust_multistackvm/src/stdlib/execute_types/mod.rs:36`) —
    /// which is what makes the global mutex load-bearing there and merely
    /// convenient here.
    pub fn register_conditional(&mut self, ty: &str, f: ConditionalFn) {
        self.conditionals.insert(ty.to_string(), f);
    }

    /// The handler for a conditional `type`, if one is bound.
    pub fn conditional(&self, ty: &str) -> Option<ConditionalFn> {
        self.conditionals.get(ty).copied()
    }

    /// File a class under a name.
    ///
    /// The reference validates only the CLASS tag and inserts
    /// (`reference/rust_multistackvm/src/multistackvm_classes.rs:7-20`) — it
    /// does **not** check that `.super` names registered parents, so a class
    /// may be registered whose parents are not. RFC-0009 §S1 flattens at
    /// construction rather than here for exactly that reason.
    pub fn register_class(&mut self, name: &str, class: BundValue) {
        self.classes.insert(name.to_string(), class);
        self.class_generation = self.class_generation.saturating_add(1);
    }

    pub fn class(&self, name: &str) -> Option<BundValue> {
        self.classes.get(name).cloned()
    }

    /// Every registered class's name, in order. For a check that a written
    /// hierarchy names all of them (RFC-0010 criterion 4).
    pub fn class_names(&self) -> Vec<String> {
        self.classes.keys().cloned().collect()
    }

    /// Every name bound to a lambda, for `bund2 infer`.
    pub fn lambda_names(&self) -> Vec<String> {
        self.interner
            .names()
            .iter()
            .enumerate()
            .filter(|(i, _)| {
                self.slots
                    .get(*i)
                    .is_some_and(|s| s.lambda.is_some() && s.native.is_none())
            })
            .map(|(_, n)| n.clone())
            .collect()
    }

    /// The body a name is bound to, following aliases.
    ///
    /// What `bund2 check` needs to infer a Bund word's effect rather than
    /// abandon at it (RFC-0004 §S3).
    /// The LAMBDA value bound to `name`, following aliases — the value itself,
    /// so its `Rc` survives to wherever it is run (D42). [`Registry::lambda_body`]
    /// copies the items, which suits a reader but not an evaluator.
    pub fn lambda_value(&self, name: &str) -> Option<BundValue> {
        let &s = self.interner.index.get(name)?;
        let t = self.follow(s);
        self.slots
            .get(t.index())
            .and_then(|slot| slot.lambda.clone())
    }

    pub fn lambda_body(&self, name: &str) -> Option<Vec<BundValue>> {
        let &s = self.interner.index.get(name)?;
        let t = self.follow(s);
        self.slots
            .get(t.index())
            .and_then(|slot| slot.lambda.as_ref())
            .and_then(|v| v.as_lambda().map(<[BundValue]>::to_vec))
    }

    /// The declared effect of what a call to `name` reaches, in
    /// [`Registry::resolve`]'s order: the command on the name's own slot, then
    /// aliases to a fixed point, then the lambda unless the name carries `$`,
    /// then the native.
    ///
    /// `None` when that is nothing, or something with no declared effect — a
    /// lambda, a class, a method. `bund2 check` treats that as "cannot tell"
    /// rather than "takes nothing", because D16 lets a name be bound at run
    /// time.
    ///
    /// **F93: a lambda that shadows a native answers `None`.** This used to
    /// read the slot's native binding whatever else the slot held, so after
    /// `:drop { 1 } register` it answered `drop`'s native effect while
    /// dispatch ran the lambda. RFC-0005 §S5 decides what compiled code may
    /// keep in registers across a call from this answer.
    pub fn effect_of(&self, name: &str) -> Option<StackEffect> {
        let (s, sigil) = self.interner.lookup_call(name)?;
        match self.resolve(s, sigil) {
            Resolved::Command => self.slots.get(s.index()).and_then(|sl| sl.command),
            Resolved::Native => self
                .slots
                .get(self.follow(s).index())
                .and_then(|sl| sl.native),
            Resolved::Lambda | Resolved::Unbound => None,
        }
        .map(|n| n.effect)
    }

    /// Every native's declared effect, by name, sorted.
    ///
    /// Only slots carrying a `native`: an alias has no effect of its own and a
    /// lambda's is inferred rather than declared, so neither has a number to
    /// cross-check. This is the left-hand side of `cargo xtask effects`.
    pub fn declared_effects(&self) -> Vec<(String, StackEffect)> {
        let mut out: Vec<(String, StackEffect)> = self
            .interner
            .names()
            .iter()
            .enumerate()
            .filter_map(|(i, n)| {
                self.slots
                    .get(i)
                    .and_then(|s| s.native.as_ref())
                    .map(|nat| (n.clone(), nat.effect))
            })
            .collect();
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }

    /// Every name that resolves to something callable, sorted.
    ///
    /// **What "callable" means here decides a health number**, so it is
    /// spelled out: a name counts if its slot carries a `native`, a `command`,
    /// a `lambda` or an `alias`. A slot carrying only a `class` or a `method`
    /// does not — `register` files a class in its own table and a method is
    /// reachable only through a class slot, so neither is a word a program can
    /// call by name.
    ///
    /// This is what `cargo xtask coverage` joins against the reference's
    /// registry to answer how much of the language exists, so it must mean
    /// "a program can call this", not "the interner has seen this string".
    pub fn word_names(&self) -> Vec<String> {
        let mut out: Vec<String> = self
            .interner
            .names()
            .iter()
            .enumerate()
            .filter(|(i, _)| {
                self.slots.get(*i).is_some_and(|s| {
                    s.native.is_some()
                        || s.command.is_some()
                        || s.lambda.is_some()
                        || s.alias.is_some()
                })
            })
            .map(|(_, n)| n.clone())
            .collect();
        out.sort();
        out.dedup();
        out
    }

    pub fn register_var(&mut self, name: &str, value: BundValue) {
        self.vars.insert(name.to_string(), value);
    }

    pub fn var(&self, name: &str) -> Option<BundValue> {
        self.vars.get(name).cloned()
    }

    pub fn unregister_var(&mut self, name: &str) {
        self.vars.remove(name);
    }

    pub fn is_class(&self, name: &str) -> bool {
        self.classes.contains_key(name)
    }

    pub fn unregister_class(&mut self, name: &str) {
        if self.classes.remove(name).is_some() {
            self.class_generation = self.class_generation.saturating_add(1);
        }
    }

    /// Bind a method name to a native, with what it does to the stack.
    /// Methods are reached through a class slot holding a PTR, never by word
    /// dispatch.
    pub fn register_method(&mut self, name: &str, f: NativeFn, effect: MethodEffect) {
        self.methods.insert(name.to_string(), (f, effect));
        self.method_generation = self.method_generation.saturating_add(1);
    }

    pub fn method(&self, name: &str) -> Option<NativeFn> {
        self.methods.get(name).map(|(f, _)| *f)
    }

    /// The declared effect of a method native, for `bund2 check` — D179.
    pub fn method_effect(&self, name: &str) -> Option<MethodEffect> {
        self.methods.get(name).map(|(_, e)| *e)
    }

    pub fn is_method(&self, name: &str) -> bool {
        self.methods.contains_key(name)
    }

    /// The two generations a dispatch cache keys on (§S5).
    pub fn oop_generation(&self) -> (u32, u32) {
        (self.class_generation, self.method_generation)
    }

    fn slot_mut(&mut self, s: Symbol) -> &mut Slot {
        if self.slots.len() <= s.index() {
            self.slots.resize_with(s.index() + 1, Slot::default);
        }
        &mut self.slots[s.index()]
    }

    /// **Declare the workbench half of a native's effect** — RFC-0004 §S1.
    /// Its own slot's native only, not an alias's target: an alias reads the
    /// target's effect already. `false` when `name` binds no native.
    pub fn set_bench(&mut self, name: &str, bench: Bench) -> bool {
        let Some((s, _)) = self.interner.lookup_call(name) else {
            return false;
        };
        match self.slot_mut(s).native.as_mut() {
            Some(n) => {
                n.effect.bench = bench;
                true
            }
            None => false,
        }
    }

    pub fn slot(&self, s: Symbol) -> Option<&Slot> {
        self.slots.get(s.index())
    }

    /// Register a native.
    ///
    /// **Last write wins, and registrations are replayed rather than deduped.**
    /// F32 depends on it: the lambda registry binds `unregister` twice in
    /// consecutive statements
    /// (`reference/rust_multistackvm/src/stdlib/lambdas/registry.rs:89,90`) and
    /// the second wins, which is why no lambda can be unregistered. A builder
    /// that deduped would silently change which handler runs.
    pub fn register_native(
        &mut self,
        name: &str,
        f: NativeFn,
        effect: StackEffect,
        kind: WordKind,
    ) -> Symbol {
        let s = self.interner.intern(name);
        let id = Some(self.mint_registration());
        self.slot_mut(s).native = Some(Native {
            f,
            effect,
            kind,
            id,
        });
        self.touch(s);
        s
    }

    /// Mint the next registration id — **D43**.
    ///
    /// **Saturating, for the reason `Slot::bump` is.** At `u64::MAX` two
    /// registrations would share an id, and a fragment inlined against one
    /// would match the other. The counter is per `Registry` and moves once per
    /// registration, so reaching that takes 2^64 registrations; saturating
    /// rather than wrapping means the failure, if it were ever reached, is a
    /// stuck id rather than a recycled one.
    fn mint_registration(&mut self) -> RegistrationId {
        let id = RegistrationId(self.next_registration);
        self.next_registration = self.next_registration.saturating_add(1);
        id
    }

    /// This name's generation cell — **D43, and RFC-0005 §S6's second
    /// addition**.
    ///
    /// §S6's meaning guard needs a generation at a **stable address**, and a
    /// registry `Slot` has none: `slots` is a `Vec<Slot>` that `slot_mut`
    /// grows with `resize_with`, so a pointer into it dangles after the next
    /// `register`. The cells therefore live in **fixed-size chunks that never
    /// move** — pushing a chunk grows the `Vec` of boxes, and the boxed
    /// contents stay where they are — so an address handed out here survives
    /// every later registration.
    ///
    /// **Takes `&mut self` because it may allocate a chunk**, and returns a
    /// `Cell` so a later holder can write through a shared reference.
    ///
    /// **A clone gets its own cells.** `Registry` is `Clone` and three callers
    /// use it — the CLI's per-word observer, `check`'s `prebind`, and the
    /// palette's template — each wanting an independent registry with the same
    /// vocabulary. Cells deep-copy with it, so two registries never share one
    /// cell; a guard reading this one can never observe another registry's
    /// rewrites. It also means an address does not outlive the registry it
    /// came from: `vm.registry = other.clone()` replaces the cells wholesale.
    pub fn generation_cell(&mut self, s: Symbol) -> &std::cell::Cell<u32> {
        let chunk = s.index() / CELLS_PER_CHUNK;
        let within = s.index() % CELLS_PER_CHUNK;
        while self.cells.len() <= chunk {
            self.cells
                .push(vec![std::cell::Cell::new(0); CELLS_PER_CHUNK].into_boxed_slice());
        }
        // The loop above establishes the chunk, and `within` is a remainder of
        // `CELLS_PER_CHUNK`, so both indices are in range by construction.
        &self.cells[chunk][within]
    }

    /// Bump a name's generation — **the one place it moves**.
    ///
    /// RFC-0005 §S6 gives compiled code a generation cell per name, mirrored
    /// from this counter, and a write that reaches the `Slot` without reaching
    /// the mirror leaves an inlined fragment running a meaning the name no
    /// longer has. The twentieth review's B2 found the RFC promising that
    /// "the same `touch()`" writes both, which `Slot::touch` could not do: it
    /// had no `Symbol` and no `Registry`, so it could not find the cell.
    ///
    /// Taking the name here is what makes that promise buildable, and makes
    /// the invariant structural rather than enumerated (CLAUDE.md's first
    /// preference): the mirror write belongs in this function, beside the
    /// bump, and nothing else may bump. `every_writer_of_a_slot_generation_is_named`
    /// holds the set to this one function.
    fn touch(&mut self, s: Symbol) {
        self.slot_mut(s).bump();
        // Every cached resolution, stale. 2^64 rebindings cannot be reached,
        // so the counter is not guarded against wrapping.
        self.bindings = self.bindings.wrapping_add(1);
        // The mirror, written here and nowhere else — D43, built 2026-09-12.
        // One function, both writes, which is what makes the invariant
        // structural rather than a list to keep in step.
        let g = self.slot(s).map_or(0, Slot::generation);
        self.generation_cell(s).set(g);
    }

    /// **A test seam: put a name's generation where 2^32 rewrites would.**
    ///
    /// RFC-0005 §S6's saturation rule is about a slot pinned at `u32::MAX`,
    /// and criterion 22 asks for a callee in that state. A program reaches it
    /// only by registering one name four billion times, so nothing outside
    /// this crate could build the case, and the rule's one branch in
    /// `Vm::inline_site` ran in no test (the twenty-third review's S10).
    ///
    /// It writes the slot and the mirror together, as `touch` does, and it
    /// can only move a generation *forward* to the value that stops caching —
    /// so calling it can make a tier slower and cannot make it wrong.
    #[doc(hidden)]
    pub fn saturate_generation(&mut self, s: Symbol) {
        self.slot_mut(s).saturate();
        self.generation_cell(s).set(u32::MAX);
    }

    /// Register a lambda. **Does not disturb the native binding**, matching
    /// `register_lambda`, which writes `vm.lambdas` alone
    /// (`reference/rust_multistackvm/src/multistackvm_lambdas.rs:8,13`).
    pub fn register_lambda(&mut self, name: &str, body: BundValue) -> Symbol {
        let s = self.interner.intern(name);
        self.slot_mut(s).lambda = Some(body);
        self.touch(s);
        s
    }

    pub fn register_alias(&mut self, alias: &str, target: &str) -> Symbol {
        let t = self.interner.intern(target);
        let a = self.interner.intern(alias);
        self.slot_mut(a).alias = Some(t);
        self.touch(a);
        a
    }

    /// Unbind an alias, leaving whatever else the slot holds.
    pub fn unregister_alias(&mut self, alias: &str) {
        let Some(&a) = self.interner.index.get(alias) else {
            return;
        };
        self.slot_mut(a).alias = None;
        self.touch(a);
    }

    /// **Every alias and its target**, for RFC-0008's world words.
    ///
    /// Only slots carrying an `alias`; the pair is `(alias, target)`, which is
    /// the direction `name_mapping` holds and the direction `alias=` reads.
    pub fn alias_pairs(&self) -> Vec<(String, String)> {
        self.interner
            .names()
            .iter()
            .enumerate()
            .filter_map(|(i, n)| {
                let target = self.slots.get(i).and_then(|s| s.alias)?;
                Some((n.clone(), self.interner.name(target).to_string()))
            })
            .collect()
    }

    /// Would resolving this name walk in a circle?
    ///
    /// **Asked after registering, not before**, because the answer is about
    /// the table as it now stands and the caller wants to warn about what it
    /// just did. The reference has no such check — `register_alias` inserts
    /// and returns (`reference/rust_multistackvm/src/multistackvm_alias.rs:5-15`)
    /// — so `:a :b alias :b :a alias` builds a loop there and resolution spins
    /// until [`follow`]'s guard stops it.
    ///
    /// Bund2 resolves to a fixed point with a 64-link guard, so a cycle does
    /// not hang; it silently resolves to whatever link the guard stopped on.
    /// That is the wrong kind of quiet, and this is what lets the `alias` word
    /// say so.
    ///
    /// [`follow`]: Registry::follow
    pub fn alias_cycles(&self, name: &str) -> bool {
        let Some(&start) = self.interner.index.get(name) else {
            return false;
        };
        let mut slow = start;
        let mut fast = start;
        loop {
            let Some(f1) = self.slots.get(fast.index()).and_then(|s| s.alias) else {
                return false;
            };
            let Some(f2) = self.slots.get(f1.index()).and_then(|s| s.alias) else {
                return false;
            };
            let Some(s1) = self.slots.get(slow.index()).and_then(|s| s.alias) else {
                return false;
            };
            slow = s1;
            fast = f2;
            if slow == fast {
                return true;
            }
        }
    }

    pub fn register_command(
        &mut self,
        name: &str,
        f: NativeFn,
        effect: StackEffect,
        kind: WordKind,
    ) -> Symbol {
        let s = self.interner.intern(name);
        // **No D43 id.** RFC-0005 §S5: "A command carries no D43 id, so no
        // command is ever crossed." Promotion syncs before one, as before an
        // embedder's native.
        self.slot_mut(s).command = Some(Native {
            f,
            effect,
            kind,
            id: None,
        });
        self.touch(s);
        s
    }

    /// Remove a lambda binding, leaving the rest of the slot alone.
    ///
    /// This is F32's fix: the reference has no reachable way to do it, because
    /// `unregister` is bound twice and the class variant wins.
    pub fn unregister_lambda(&mut self, s: Symbol) {
        if self.slots.len() > s.index() {
            self.slots[s.index()].lambda = None;
            self.touch(s);
        }
    }

    /// Follow alias links to a fixed point.
    ///
    /// **A deviation, and it starts at two links.** `apply` resolves one link
    /// and `i` resolves another, so a plain name follows two; `$name` enters
    /// at `i` and follows **one**. On the oracle, with `a2 → b2 → println`,
    /// `a2` succeeds and `$a2` fails with `Inline b2 not registered`. Resolving
    /// to a fixed point makes both succeed. No such chain exists in the
    /// reference's 70 registrations, but D16 lets a program build one.
    fn follow(&self, mut s: Symbol) -> Symbol {
        let mut guard = 0;
        while let Some(slot) = self.slots.get(s.index())
            && let Some(next) = slot.alias
        {
            s = next;
            guard += 1;
            // A cycle is constructible through `alias` at run time. Stopping
            // is better than looping; the caller sees the last link.
            if guard > 64 {
                break;
            }
        }
        s
    }

    /// Resolve a call, in the reference's order.
    ///
    /// Command first — `is_command` fires at
    /// `reference/rust_multistackvm/src/multistackvm_apply.rs:16` and returns
    /// at `:17`, *before* the `autoadd` test at `:19`, which is why `autoadd`
    /// does not precede everything. Then the sigil decides whether `lambda` is
    /// consulted, then `native`.
    pub fn resolve(&self, s: Symbol, sigil: bool) -> Resolved {
        self.resolve_to(s, sigil).0
    }

    /// [`Registry::resolve`] together with where the alias chain landed —
    /// the slot the verdict was read from. For a `Command` that is `s`
    /// itself, since a command answers before any alias is followed.
    ///
    /// One walk of the chain, where `resolve` followed by `resolve_target`
    /// made two; `dispatch` reaches `dup_one` through `dup` on every `dup`,
    /// and walked it twice per call.
    pub fn resolve_to(&self, s: Symbol, sigil: bool) -> (Resolved, Symbol) {
        // **RFC-0003 §S8.** A plain call's answer, cached on the name until a
        // binding changes anywhere; `$name` is rare and resolves afresh.
        let slot = self.slots.get(s.index());
        if !sigil
            && let Some((at, r, t)) = slot.and_then(|sl| sl.resolved.get())
            && at == self.bindings
        {
            return (r, t);
        }
        let answer = self.resolve_uncached(s, sigil);
        if !sigil && let Some(sl) = slot {
            sl.resolved.set(Some((self.bindings, answer.0, answer.1)));
        }
        answer
    }

    fn resolve_uncached(&self, s: Symbol, sigil: bool) -> (Resolved, Symbol) {
        if let Some(slot) = self.slots.get(s.index())
            && slot.command.is_some()
        {
            return (Resolved::Command, s);
        }
        let target = self.follow(s);
        let Some(slot) = self.slots.get(target.index()) else {
            return (Resolved::Unbound, target);
        };
        if !sigil && slot.lambda.is_some() {
            return (Resolved::Lambda, target);
        }
        if slot.native.is_some() {
            return (Resolved::Native, target);
        }
        (Resolved::Unbound, target)
    }

    /// Where an alias chain lands, for a caller that needs the target slot
    /// rather than the verdict — dispatch does, because the handler lives on
    /// the target and not on the alias.
    pub fn resolve_target(&self, s: Symbol) -> Symbol {
        self.follow(s)
    }

    /// Slots that carry at least one binding. A name interned but never bound
    /// is not a word.
    pub fn bound(&self) -> usize {
        self.slots.iter().filter(|s| !s.is_empty()).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noop(_: &mut dyn Vm) -> Result<(), Error> {
        Ok(())
    }

    /// A `Vm` that does nothing, for the tests that only need to *call* a
    /// native and look at what it returned.
    ///
    /// The trait has no default methods on purpose, so this has to spell out
    /// every one — a `Vm` whose stack operations silently succeed while
    /// dropping values is the kind of stub a real word could be tested against
    /// by accident.
    struct NoVm(os::Context);
    impl Vm for NoVm {
        fn autoadd(&self) -> bool {
            false
        }
        fn set_autoadd(&mut self, _on: bool) {}

        fn push(&mut self, _: BundValue) {}
        fn pull(&mut self) -> Option<BundValue> {
            None
        }
        fn depth(&self) -> usize {
            0
        }
        fn peek(&self) -> Option<BundValue> {
            None
        }
        fn peek_at(&self, _: usize) -> Option<BundValue> {
            None
        }
        fn clear(&mut self) {}
        fn snapshot(&self) -> Vec<BundValue> {
            Vec::new()
        }
        fn snapshot_workbench(&self) -> Vec<BundValue> {
            Vec::new()
        }
        fn rotate_left(&mut self) {}
        fn rotate_right(&mut self) {}
        fn current_name(&self) -> String {
            "main".into()
        }
        fn to_stack(&mut self, _: &str) {}
        fn ensure_stack_with_capacity(&mut self, _: &str, _: usize) {}
        fn stack_exists(&self, _: &str) -> bool {
            false
        }
        fn ensure_stack(&mut self, _: &str) {}
        fn stack_names(&self) -> Vec<String> {
            Vec::new()
        }
        fn snapshot_of(&self, _: &str) -> Vec<BundValue> {
            Vec::new()
        }
        fn lambda_names(&self) -> Vec<String> {
            Vec::new()
        }
        fn alias_pairs(&self) -> Vec<(String, String)> {
            Vec::new()
        }
        fn depth_of(&self, _: &str) -> usize {
            0
        }
        fn push_to(&mut self, _: &str, _: BundValue) {}
        fn pull_from(&mut self, _: &str) -> Option<BundValue> {
            None
        }
        fn clear_stack(&mut self, _: &str) {}
        fn drop_stack(&mut self, _: &str) {}
        fn rotate_stacks_left(&mut self) {}
        fn rotate_stacks_right(&mut self) {}
        fn push_workbench(&mut self, _: BundValue) {}
        fn pull_workbench(&mut self) -> Option<BundValue> {
            None
        }
        fn workbench_depth(&self) -> usize {
            0
        }
        fn apply(&mut self, _: BundValue) -> Result<(), Error> {
            Ok(())
        }
        fn eval_lambda(&mut self, _: &BundValue) -> Result<(), Error> {
            Ok(())
        }
        fn tail_lambda(&mut self, _: BundValue) {}
        fn clear_tail_request(&mut self) {}
        fn drain_tail_request(&mut self) -> Result<(), Error> {
            Ok(())
        }
        fn cells(&self) -> Option<&Cells> {
            None
        }
        fn context(&self) -> &os::Context {
            &self.0
        }
        fn context_mut(&mut self) -> &mut os::Context {
            &mut self.0
        }
        fn inline_site(&mut self, _: &str) -> Option<InlineSite> {
            None
        }
        fn scoped_call(&mut self, _: &str, _: Vec<BundValue>) -> Result<(), Error> {
            Ok(())
        }
        fn register_lambda(&mut self, _: &str, _: BundValue) {}
        fn unregister_lambda(&mut self, _: &str) {}
        fn register_alias(&mut self, _: &str, _: &str) -> bool {
            false
        }
        fn unregister_alias(&mut self, _: &str) {}
        fn effect_of(&self, _: &str) -> Option<StackEffect> {
            None
        }
        fn register_var(&mut self, _: &str, _: BundValue) {}
        fn var(&self, _: &str) -> Option<BundValue> {
            None
        }
        fn unregister_var(&mut self, _: &str) {}
        fn is_lambda(&self, _: &str) -> bool {
            false
        }
        fn is_native(&self, _: &str) -> bool {
            false
        }
        fn call_method(&mut self, _: &str) -> Option<Result<(), Error>> {
            None
        }
        fn run_conditional(&mut self, _: &str, _: BundValue) -> Option<Result<(), Error>> {
            None
        }
        fn is_alias(&self, _: &str) -> bool {
            false
        }
        fn get_lambda(&self, _: &str) -> Option<BundValue> {
            None
        }
        fn conditional(&self, _: &str) -> Option<ConditionalFn> {
            None
        }
        fn register_class(&mut self, _: &str, _: BundValue) {}
        fn class(&self, _: &str) -> Option<BundValue> {
            None
        }
        fn is_class(&self, _: &str) -> bool {
            false
        }
        fn unregister_class(&mut self, _: &str) {}
        fn method(&self, _: &str) -> Option<NativeFn> {
            None
        }
        fn is_method(&self, _: &str) -> bool {
            false
        }
        fn report(&mut self, _: diag::Diagnostic) {}
        fn context_depth(&self) -> usize {
            0
        }
        fn push_context(&mut self, _: &str) {}
        fn pop_context(&mut self) -> Option<String> {
            None
        }
        fn request_exit(&mut self, _: i32) {}
        fn exit_requested(&self) -> Option<i32> {
            None
        }
    }
    fn eff() -> StackEffect {
        StackEffect::fixed(0, 0)
    }
    fn native(r: &mut Registry, name: &str) -> Symbol {
        r.register_native(name, noop, eff(), WordKind::Sync)
    }

    /// RFC-0002's central claim, and what its first review rejected the RFC
    /// for getting wrong: a name is a lambda *and* a native at once, and the
    /// `$` tells them apart.
    ///
    /// Confirmed on the oracle: after registering a lambda named `println`,
    /// `println` runs the lambda and `$println` runs the native.
    #[test]
    fn a_name_is_a_lambda_and_a_native_at_once() {
        let mut r = Registry::new();
        native(&mut r, "println");
        r.register_lambda("println", BundValue::int(1));

        let (s, sigil) = r.interner.intern_call("println");
        assert!(!sigil);
        assert_eq!(r.resolve(s, sigil), Resolved::Lambda);

        let (s2, sigil2) = r.interner.intern_call("$println");
        assert!(sigil2);
        assert_eq!(s, s2, "both spellings must reach the same slot");
        assert_eq!(r.resolve(s2, sigil2), Resolved::Native);
    }

    /// Writing a lambda must not destroy the native. A single-enum slot
    /// cannot express this, which is why `Slot` is six `Option`s.
    #[test]
    fn registering_a_lambda_leaves_the_native_alone() {
        let mut r = Registry::new();
        let s = native(&mut r, "w");
        r.register_lambda("w", BundValue::int(1));
        let slot = r.slot(s).expect("slot");
        assert!(slot.native.is_some(), "the native was destroyed");
        assert!(slot.lambda.is_some());
    }

    /// D16 means a call target can be a run-time string. Interning a *miss*
    /// must not create a slot, or a program dispatching a computed miss in a
    /// loop grows memory without bound where the reference does not.
    #[test]
    fn looking_up_a_miss_does_not_retain() {
        let mut r = Registry::new();
        native(&mut r, "known");
        let before = r.interner.len();
        for i in 0..1000 {
            assert!(r.interner.lookup_call(&format!("miss{i}")).is_none());
        }
        assert_eq!(r.interner.len(), before, "a miss must not intern");
        assert_eq!(r.bound(), 1);
    }

    /// The sigil is honoured for a name no parser ever saw — `"$println" !`.
    #[test]
    fn a_runtime_string_carries_its_sigil() {
        let mut r = Registry::new();
        native(&mut r, "println");
        r.register_lambda("println", BundValue::int(1));
        // As `execute` would: a string off the stack, never lexed as a name.
        let (s, sigil) = r
            .interner
            .lookup_call("$println")
            .expect("the bare name is known");
        assert!(sigil);
        assert_eq!(r.resolve(s, sigil), Resolved::Native);
    }

    /// F32: the second of two identical registrations wins, and a builder
    /// that deduped would silently change which handler runs.
    #[test]
    fn registration_is_last_write_wins() {
        fn first(_: &mut dyn Vm) -> Result<(), Error> {
            Err(Error("first".into()))
        }
        fn second(_: &mut dyn Vm) -> Result<(), Error> {
            Err(Error("second".into()))
        }
        let mut r = Registry::new();
        r.register_native("unregister", first, eff(), WordKind::Sync);
        let s = r.register_native("unregister", second, eff(), WordKind::Sync);
        let f = r.slot(s).unwrap().native.unwrap().f;
        assert_eq!(
            f(&mut NoVm(os::Context::inherited())),
            Err(Error("second".into()))
        );
    }

    /// F32's fix: a lambda can be unregistered, and doing so leaves the
    /// native standing.
    #[test]
    fn a_lambda_can_be_unregistered() {
        let mut r = Registry::new();
        let s = native(&mut r, "println");
        r.register_lambda("println", BundValue::int(1));
        assert_eq!(r.resolve(s, false), Resolved::Lambda);
        r.unregister_lambda(s);
        assert_eq!(r.resolve(s, false), Resolved::Native);
    }

    /// The generation is what lets a redefinition invalidate inline caches
    /// without a scan.
    #[test]
    fn rewriting_a_binding_bumps_the_generation() {
        let mut r = Registry::new();
        let s = native(&mut r, "w");
        let g = r.slot(s).unwrap().generation();
        r.register_lambda("w", BundValue::int(1));
        assert!(r.slot(s).unwrap().generation() > g);
    }

    /// Saturating, not wrapping: `register` is a word, so a program can
    /// rewrite in a loop, and a wrapped generation would let a stale cache
    /// match.
    #[test]
    fn the_generation_saturates() {
        let mut slot = Slot {
            generation: u32::MAX,
            ..Slot::default()
        };
        slot.bump();
        assert_eq!(slot.generation, u32::MAX);
    }

    /// **RFC-0005's assumption 37, the twentieth review's B2.** §S6 mirrors
    /// each name's generation into a cell compiled code reads, and a bump that
    /// misses the mirror leaves an inlined fragment running a meaning the name
    /// has lost — a `conform` movement under `--features jit`, where a stale
    /// request cell only ran a body late.
    ///
    /// The request cell got assumption 33 and a scan because an enumerated
    /// writer set went stale within a day. This is the same mirror with a
    /// heavier failure, so it gets the same treatment — except that the set
    /// here is **two by construction**: `Slot::bump` performs the write, and
    /// `Registry::touch` is its only caller, which is what makes the mirror
    /// write structural rather than enumerated. A third name fails this until
    /// it is added, and adding one is the moment to ask whether it should call
    /// `touch` instead.
    ///
    /// **A `Slot`'s generation, not every counter named `generation`.**
    /// `class_generation` and `method_generation` are a separate pair, written
    /// by `register_class`, `unregister_class` and `register_method` and
    /// handed out by `oop_generation`. RFC-0005 mirrors the per-name cell and
    /// says nothing about those two, so they are outside this scan and outside
    /// assumption 37 — and a tier that ever inlines a method dispatch owes
    /// them the same argument.
    ///
    /// Blind spots, as assumption 33 states its own: one file, cut at the
    /// first inline test module, and two spellings.
    #[test]
    fn every_writer_of_a_slot_generation_is_named() {
        // `saturate` is the test seam `Registry::saturate_generation` calls,
        // which writes the mirror beside it as `touch` does.
        const WRITERS: [&str; 3] = ["bump", "saturate", "touch"];
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/lib.rs");
        let text = std::fs::read_to_string(&path).expect("reads");
        let shipped = text.split("#[cfg(test)]\nmod ").next().unwrap_or_default();
        let mut found = std::collections::BTreeSet::new();
        let mut current = String::new();
        for line in shipped.lines() {
            let t = line.trim_start();
            if t.starts_with("//") {
                continue;
            }
            if let Some(at) = t.find("fn ") {
                let head_ok = t[..at].split_whitespace().all(|w| {
                    ["pub", "const", "unsafe", "async", "extern"]
                        .iter()
                        .any(|q| w.starts_with(q))
                });
                if head_ok {
                    current = t[at + 3..]
                        .split(['(', '<'])
                        .next()
                        .unwrap_or_default()
                        .to_string();
                }
            }
            if t.contains(".bump()") || t.contains("self.generation = ") {
                found.insert(current.clone());
            }
        }
        let named: std::collections::BTreeSet<String> =
            WRITERS.iter().map(|s| (*s).to_string()).collect();
        assert_eq!(
            found, named,
            "a slot's generation is written outside `Registry::touch` and `Slot::bump`"
        );
    }

    /// **RFC-0003 §S8: a cached resolution goes stale with any binding it
    /// went through**, not only its own name's. `b` is an alias of `a`;
    /// rebinding `a` changes what `b` resolves to without touching `b`.
    #[test]
    fn a_cached_resolution_follows_every_rebinding() {
        let mut r = Registry::new();
        native(&mut r, "a");
        let b = r.register_alias("b", "a");
        let Some(a) = r.interner.lookup_call("a").map(|(s, _)| s) else {
            panic!("a is interned");
        };
        assert_eq!(r.resolve_to(b, false), (Resolved::Native, a));
        assert_eq!(r.resolve_to(b, false), (Resolved::Native, a), "cached");
        r.register_lambda("a", BundValue::lambda(vec![BundValue::int(1)]));
        assert_eq!(r.resolve_to(b, false), (Resolved::Lambda, a), "a rebound");
        r.unregister_alias("b");
        assert_eq!(r.resolve_to(b, false).0, Resolved::Unbound, "b unbound");
        // `$b` is never cached, and agrees.
        r.register_alias("b", "a");
        assert_eq!(r.resolve_to(b, true), (Resolved::Native, a));
    }

    /// The deviation RFC-0002 records: fixed-point resolution, where the
    /// reference follows two links for a plain name and one for `$name`.
    /// On the oracle `a2` succeeds and `$a2` fails.
    #[test]
    fn an_alias_chain_resolves_to_a_fixed_point() {
        let mut r = Registry::new();
        native(&mut r, "println");
        r.register_alias("b2", "println");
        let a2 = r.register_alias("a2", "b2");
        assert_eq!(r.resolve(a2, false), Resolved::Native);
        assert_eq!(
            r.resolve(a2, true),
            Resolved::Native,
            "$a2 must resolve too — this is the deviation"
        );
    }

    /// A cycle is constructible through `alias` at run time. Stopping beats
    /// looping.
    #[test]
    fn an_alias_cycle_terminates() {
        let mut r = Registry::new();
        r.register_alias("a", "b");
        let a = r.register_alias("b", "a");
        let _ = r.resolve(a, false);
    }

    /// Command fires before the sigil and before the lambda, matching
    /// `apply`'s order: `is_command` returns at `:17`, ahead of everything.
    #[test]
    fn a_command_wins_over_a_lambda_and_a_native() {
        let mut r = Registry::new();
        let s = r.register_command("c", noop, eff(), WordKind::Sync);
        r.register_native("c", noop, eff(), WordKind::Sync);
        r.register_lambda("c", BundValue::int(1));
        assert_eq!(r.resolve(s, false), Resolved::Command);
        assert_eq!(r.resolve(s, true), Resolved::Command);
    }

    /// A name reaches its slot by index — no string hashing, and no
    /// `format!("{}_inline", …)`, which is where F31 lived.
    #[test]
    fn a_symbol_indexes_and_round_trips_to_its_name() {
        let mut r = Registry::new();
        let s = r.interner.intern("dup_one");
        assert_eq!(r.interner.name(s), "dup_one");
        assert_eq!(r.interner.intern("dup_one"), s, "interning is stable");
    }

    /// **F93.** `effect_of` answers for what dispatch reaches. A lambda that
    /// shadows a native has no declared effect, so the answer is `None`, and
    /// `$name`, which skips the lambda, still reaches the native's.
    #[test]
    fn effect_of_answers_for_what_dispatch_reaches() {
        let mut r = Registry::new();
        r.register_native("drop", noop, StackEffect::fixed(1, 0), WordKind::Sync);
        assert_eq!(r.effect_of("drop"), Some(StackEffect::fixed(1, 0)));
        r.register_lambda("drop", BundValue::int(1));
        assert_eq!(r.effect_of("drop"), None, "the lambda shadows the native");
        assert_eq!(
            r.effect_of("$drop"),
            Some(StackEffect::fixed(1, 0)),
            "`$` skips the lambda"
        );
        r.register_alias("d", "drop");
        assert_eq!(r.effect_of("d"), None, "an alias reaches the lambda too");
        assert_eq!(r.effect_of("nothing"), None);
    }

    /// **D43.** Every native registration mints an id, and no two share one.
    ///
    /// **F32's replay is the point.** The reference binds `unregister` twice
    /// in consecutive statements and the second wins, so Bund2 replays rather
    /// than dedupes — and a re-registration under the same name must mint a
    /// *fresh* id, not reuse the old. That is what lets a consumer tell "the
    /// registration I compiled against" from "the name it had".
    #[test]
    fn every_native_registration_mints_a_fresh_id() {
        let mut r = Registry::new();
        let a = r.register_native("dup", noop, StackEffect::fixed(0, 0), WordKind::Sync);
        let first = r.slot(a).and_then(|s| s.native.as_ref()).and_then(|n| n.id);
        assert!(first.is_some(), "a native registration carries an id");

        let b = r.register_native("drop", noop, StackEffect::fixed(1, 0), WordKind::Sync);
        let other = r.slot(b).and_then(|s| s.native.as_ref()).and_then(|n| n.id);
        assert_ne!(first, other, "two registrations never share an id");

        // The replay: same name, same function, new registration.
        r.register_native("dup", noop, StackEffect::fixed(0, 0), WordKind::Sync);
        let again = r.slot(a).and_then(|s| s.native.as_ref()).and_then(|n| n.id);
        assert_ne!(
            first, again,
            "a replayed registration mints a fresh id (F32)"
        );
    }

    /// **D43, and RFC-0005 §S5's rule.** "A command carries no D43 id, so no
    /// command is ever crossed." The absence is the rule, not an oversight.
    #[test]
    fn a_command_carries_no_registration_id() {
        let mut r = Registry::new();
        let s = r.register_command("c", noop, StackEffect::fixed(0, 0), WordKind::Sync);
        let id = r
            .slot(s)
            .and_then(|sl| sl.command.as_ref())
            .and_then(|n| n.id);
        assert_eq!(id, None, "a command is never crossed, so it needs no id");
    }

    /// **D43.** The mirror tracks the slot through every kind of registration.
    ///
    /// `touch` is the one writer, so this is really a test that every
    /// registration path goes through it — a path that wrote a binding without
    /// touching would leave a compiled guard reading a meaning the name no
    /// longer has.
    #[test]
    fn the_generation_cell_mirrors_the_slot_through_every_registration() {
        let mut r = Registry::new();
        let s = r.register_native("w", noop, StackEffect::fixed(0, 0), WordKind::Sync);
        let slot_gen = |r: &Registry| r.slot(s).map_or(0, Slot::generation);

        let expect = slot_gen(&r);
        assert_eq!(r.generation_cell(s).get(), expect, "after register_native");

        r.register_lambda("w", BundValue::int(1));
        let expect = slot_gen(&r);
        assert_eq!(r.generation_cell(s).get(), expect, "after register_lambda");

        r.register_alias("w", "w");
        let expect = slot_gen(&r);
        assert_eq!(r.generation_cell(s).get(), expect, "after register_alias");

        r.unregister_alias("w");
        let expect = slot_gen(&r);
        assert_eq!(r.generation_cell(s).get(), expect, "after unregister_alias");

        r.register_command("w", noop, StackEffect::fixed(0, 0), WordKind::Sync);
        let expect = slot_gen(&r);
        assert_eq!(r.generation_cell(s).get(), expect, "after register_command");
    }

    /// **A clone is another registry** — S6. Its cells are other cells and a
    /// tier built for one must not be entered for the other.
    #[test]
    fn a_registry_is_itself_and_no_clone_is() {
        let mut r = Registry::new();
        let held = r.identity();
        assert!(r.is(&held));
        r.register_alias("a", "b");
        assert!(r.is(&held), "registering does not make it another registry");
        let copy = r.clone();
        assert!(!copy.is(&held), "a clone is not the registry it came from");
        assert!(copy.is(&copy.identity()));
        assert!(!Registry::new().is(&held));
    }

    /// **D43, and the whole reason the cells exist.** A `Slot`'s address is
    /// not stable — `slot_mut` grows `slots` with `resize_with`, so a pointer
    /// into it dangles after the next `register`. A cell's address must
    /// survive exactly that.
    ///
    /// Registers past a chunk boundary (256) so the chunk `Vec` itself grows,
    /// which is the case a single flat `Vec<Cell<u32>>` would fail.
    #[test]
    fn a_generation_cell_keeps_its_address_across_later_registrations() {
        let mut r = Registry::new();
        let s = r.register_native("first", noop, StackEffect::fixed(0, 0), WordKind::Sync);
        let addr = std::ptr::from_ref(r.generation_cell(s));

        for i in 0..(CELLS_PER_CHUNK * 3) {
            r.register_native(
                &format!("filler{i}"),
                noop,
                StackEffect::fixed(0, 0),
                WordKind::Sync,
            );
        }

        assert_eq!(
            std::ptr::from_ref(r.generation_cell(s)),
            addr,
            "a cell handed out must not move when later names are registered"
        );
        let expect = r.slot(s).map_or(0, Slot::generation);
        assert_eq!(r.generation_cell(s).get(), expect, "and still mirrors");
    }

    /// **D43.** A cloned `Registry` gets its own cells.
    ///
    /// Three callers clone a registry — the CLI's per-word observer, `check`'s
    /// `prebind`, and the effect palette's template — and each wants an
    /// **RFC-0005 §S6's cells are laid out for compiled code to load.**
    ///
    /// A lowering embeds [`Cells::base`] as an immediate and reads a field at
    /// its offset, from machine code. Two things make that sound, and this
    /// asserts both: `repr(C)`, so the order is the language's rather than the
    /// compiler's choice of the day; and offsets taken with `offset_of!`, so
    /// the number a lowering uses is produced by the compiler that laid the
    /// struct out. A hand-written offset would be right on one build and wrong
    /// on another, silently, inside emitted code.
    #[test]
    fn the_cells_have_a_layout_compiled_code_can_load() {
        let size = std::mem::size_of::<Cells>();
        let offsets = [
            ("autoadd", Cells::autoadd_offset()),
            ("epoch", Cells::epoch_offset()),
            ("request", Cells::request_offset()),
            ("floor", Cells::floor_offset()),
        ];

        for (name, off) in offsets {
            assert!(
                off < size,
                "{name} at {off} lies outside a {size}-byte Cells"
            );
        }
        for (i, (an, ao)) in offsets.iter().enumerate() {
            for (bn, bo) in offsets.iter().skip(i + 1) {
                assert_ne!(ao, bo, "{an} and {bn} share offset {ao}");
            }
        }

        // The base is the allocation's own address, which is what a lowering
        // embeds. Taking it twice from the same value must answer alike, or the
        // immediate would name something that had moved.
        let cells = Cells::default();
        assert_eq!(cells.base(), cells.base());
        assert_eq!(
            cells.base(),
            std::ptr::from_ref(&cells) as usize,
            "the base is the address of the cells themselves"
        );
    }

    /// independent registry with the same vocabulary. If the cells were shared
    /// behind an `Rc`, a guard reading one registry's cell would observe
    /// another's rewrites.
    #[test]
    fn a_cloned_registry_does_not_share_its_cells() {
        let mut r = Registry::new();
        let s = r.register_native("w", noop, StackEffect::fixed(0, 0), WordKind::Sync);
        let mut copy = r.clone();

        let before = r.generation_cell(s).get();
        assert_eq!(
            copy.generation_cell(s).get(),
            before,
            "the clone starts equal"
        );
        assert_ne!(
            std::ptr::from_ref(r.generation_cell(s)),
            std::ptr::from_ref(copy.generation_cell(s)),
            "and at its own address"
        );

        copy.register_lambda("w", BundValue::int(1));
        assert!(
            copy.generation_cell(s).get() > before,
            "the clone's cell moved"
        );
        assert_eq!(
            r.generation_cell(s).get(),
            before,
            "and the original's did not"
        );
    }
}
