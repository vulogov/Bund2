//! **§D1's safepoint: the debuggee stops on its own thread.**
//!
//! A debugger needs a program to *stop*, not to suspend. Suspension was never
//! available: `eval_lambda` records a floor, pushes a frame and then calls
//! `run_to(floor)` — a nested loop inside the native's own Rust frame — and
//! there are twenty-seven such call sites, several holding Rust state across
//! the body (`map_base` keeps a `Vec` and a loop position). Nothing can unwind
//! out of those and back in.
//!
//! **D84 is what makes stopping enough.** The debuggee runs on its own thread
//! and blocks at a safepoint. A thread blocked inside `map`'s Rust frame has
//! its state intact on its own stack, so step-into works by stopping *inside*
//! the nested loop rather than escaping it.
//!
//! **The debuggee inspects itself.** `Interp` holds `Box<dyn Reporter>` and,
//! through every value, `Rc<HeapValue>`: two independent reasons it is not
//! `Send` and a debugger thread may not touch it. So a safepoint receives a
//! [`Command`], runs it against the debuggee's own `Interp`, and hands back
//! **rendered text**. Only commands and text cross the boundary.
//!
//! That is the `Reporter` seam's shape (D36, D45), and it is what the reference
//! already does — `debug`'s readline loop hands each line to
//! `bund_compile_and_eval` in the same VM
//! (`reference/Bund/src/stdlib/functions/debug_fun/debug_debug.rs`).
//!
//! **No transport appears here**, for the same reason none appears in
//! `Reporter`. [`Console`] is the seam; a CLI implements it over stdin, a host
//! thread over a channel pair, and a test over a script of commands.

use bund2_value::BundValue;

/// Why the debuggee stopped, so a host can say so.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stop {
    /// A stepping command asked for this one.
    Stepping,
    /// A frame for a watched word is about to be pushed — §D3.
    Breakpoint(String),
    /// A value is about to be pushed to a watched stack — §D4.
    Watch(String),
    /// A value is about to be pushed to the workbench — §D4's second hook.
    WatchWorkbench,
    /// A push is about to take this stack past the watched depth — §D4's
    /// `watch depth > N`.
    WatchDepth(String, usize),
    /// A stepping stop before a term of the string `debug.run` evaluates: its
    /// index in that string and the value's summary. Not forced — the
    /// stepping mode decides, as it does for [`Stop::Stepping`].
    Term(usize, String),
    /// **A failure is being raised, and the frames it was raised under are
    /// still there** — `catch`, D191. The text is the failure's. Continuing
    /// lets it go on unwinding, as it would have.
    Error(String),
    /// A name already bound is being registered again — `watch redefine`,
    /// D191. Before the registration, so the old body is still the one bound.
    Redefine(String),
}

/// What the host asks of a stopped debuggee.
///
/// **Two kinds, and the difference is whether the program moves.** The
/// stepping commands set where to stop next and resume; the inspecting
/// commands answer and leave the debuggee stopped, so `bt` followed by
/// `stack` is two answers at one safepoint rather than two steps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// One step, **into** whatever it enters — a word's body, a lambda, a
    /// `bund.eval`'d stream.
    Step,
    /// One step, **over** any body it enters.
    Next,
    /// Run until the frame that is current now has left.
    Finish,
    /// Run on, stopping for nothing this understands yet.
    Continue,
    /// Render the frame stack.
    Backtrace,
    /// Render the current stack.
    Stack,
    /// **Break when a frame for this word is pushed — §D3.** The frame push is
    /// one place, so this is one comparison.
    Break(String),
    /// **Break on that word only when a condition holds — §D3.** The condition
    /// is Bund source for a lambda, evaluated **in a child VM** at the
    /// breakpoint, which is the clause that makes it sound rather than a
    /// refinement: a condition in the program's own VM can push, switch
    /// stacks, rebind a word, and call `bund.exit`, whose cell is
    /// `get_or_insert` and cannot be cleared.
    BreakIf(String, String),
    /// **Break at a line — RFC-0008 §D3's breakpoint by source location.**
    /// The file, if one was named, and the 1-based line: the program stops
    /// before the first value of that line each time a body reaches it.
    BreakLine(Option<String>, usize),
    /// Stop watching a word.
    Delete(String),
    /// **Watch a named stack — §D4.** Stops on a push to that stack and no
    /// other.
    Watch(String),
    /// **Watch the workbench — §D4's second hook.** A separate path: the
    /// workbench writes no stack tag, because it has no stack to name, so a
    /// `@name`-keyed watch cannot see it.
    WatchWorkbench,
    /// **Break on that word at its `n`th hit, once — D191.** A hit is a call
    /// that reaches the breakpoint with its condition, if any, holding; the
    /// condition rides along as for [`Command::BreakIf`].
    BreakAt(String, u64, Option<String>),
    /// **Run on until that word is next called, and stop there once** — a
    /// temporary breakpoint, gdb's `until`/`tbreak`, D191.
    Until(String),
    /// **Stop where any failure is raised, before it unwinds** — D191.
    Catch,
    /// **Watch a named stack, stopping only when a condition holds** — D191.
    /// The condition runs in the child VM `break … if` uses, with the
    /// program's stack and the value about to be pushed on top of it.
    WatchIf(String, String),
    /// **Stop when a name already bound is registered again** — D191.
    WatchRedefine,
    /// Render what is being watched.
    Info,
    /// **Stop when a push takes the current stack past `n` — §D4.** On the
    /// crossing, not on every push above it: a stack that stays deep would
    /// otherwise stop at each push. It fires again once the stack has come
    /// back down to `n`.
    WatchDepth(usize),
    /// Render the slot table — §D5. The argument is as
    /// [`bund2_api::Debugging::Words`]'s.
    Words(Option<String>),
    /// Render the registered classes — §D5.
    Classes,
    /// **A line of Bund, run in the debuggee's own VM — §W2.** What the
    /// reference's `debug` loop does with every line that is not empty
    /// (`reference/Bund/src/stdlib/functions/debug_fun/debug_debug.rs:81-95`).
    /// Source rather than values, because only text crosses this seam.
    /// The debuggee stays stopped, and the line's own values are not stepped.
    Eval(String),
}

/// Where the debuggee stops next. Private: the host says it in [`Command`]s.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// At the very next step, whatever the depth.
    Step,
    /// At the next step no deeper than this — `next` over a body.
    Over(usize),
    /// When the depth has fallen below this — `finish` out of a frame.
    Out(usize),
    /// Nowhere.
    Run,
}

/// **The host side of the safepoint — the seam this RFC adds.**
///
/// `next_command` **blocks**: that is what stops the debuggee, and the reason
/// §D1 needs no suspension. Returning `None` means the host is gone, and the
/// debuggee runs to completion rather than hanging — a debugger that dies must
/// not take the program with it.
pub trait Console {
    /// **Called once per stop, before the first command.**
    ///
    /// A host that could not be told *where* the debuggee stopped would be
    /// unusable: `step` would advance an invisible cursor. The text is
    /// rendered by the debuggee, like every other answer, because `Interp` is
    /// not `Send` and the host may not read a value.
    ///
    /// Default is to ignore it, so a scripted test console says nothing.
    fn stopped(&mut self, _at: &str) {}
    /// Block until the host says what to do. `None` detaches.
    fn next_command(&mut self) -> Option<Command>;

    /// The same, for a host that reads its commands **through the debuggee**
    /// — §W5. A console attached by a word has no stream of its own: its
    /// lines come from the VM's input, the one the program already has. The
    /// debuggee is stopped, so handing it over is safe, and a host with a
    /// stream of its own ignores it.
    fn next_command_with(&mut self, _vm: &mut dyn bund2_api::Vm) -> Option<Command> {
        self.next_command()
    }

    /// **Evaluate a breakpoint condition in a child VM — §D3.**
    ///
    /// `bund2-interp` cannot build one: a usable child needs the standard
    /// vocabulary, and `bund2-stdlib` depends on this crate rather than the
    /// reverse. So the host builds it, exactly as the host supplies the
    /// transport and the `Reporter`. `operands` is a snapshot of the stack the
    /// debuggee is stopped on, pushed into the child so a condition can read
    /// the program's state without being able to change it.
    ///
    /// **The default declines, and declining is "do not stop".** §D3 says a
    /// condition that errors, exits, or leaves no value is reported and
    /// treated as not stopping — so a host with no child VM gets a breakpoint
    /// that never fires rather than one that always does, and the program it
    /// is watching is unchanged either way.
    fn evaluate_condition(
        &mut self,
        _source: &str,
        _operands: &[BundValue],
    ) -> Result<bool, String> {
        Err("this host cannot build a child VM, so the condition is not evaluated".to_string())
    }
    /// **[`Console::evaluate_condition`], in the debuggee's directory and
    /// environment** — RFC-0025 §S2, R3.
    ///
    /// `ctx` is the context of the VM the condition is about, so a child
    /// built in it sees the `fs.cwd` and `env.get` that `fs.cd` and `env.set`
    /// gave the program. **Defaulted to [`Console::evaluate_condition`]**, so
    /// every existing console keeps compiling; one that keeps the default
    /// evaluates conditions in the process's directory and environment after
    /// `fs.cd` (RFC-0025 A14). The CLI's consoles override it.
    fn evaluate_condition_in(
        &mut self,
        source: &str,
        operands: &[BundValue],
        _ctx: &bund2_api::os::Context,
    ) -> Result<bool, String> {
        self.evaluate_condition(source, operands)
    }
    /// Rendered text for an inspecting command.
    fn answer(&mut self, text: &str);
}

/// What an attached debugger holds. One allocation, reached only when
/// something is attached.
pub struct Debug {
    console: Box<dyn Console>,
    mode: Mode,
    /// Words to break on — §D3 — with their conditions, counts and
    /// targets (D191). A `BTreeMap` so `info` lists them in one order.
    breaks: std::collections::BTreeMap<String, Break>,
    /// Named stacks to watch — §D4's first hook — and the condition each
    /// carries if any (D191).
    watches: std::collections::BTreeMap<String, Option<String>>,
    /// Stop where a failure is raised — `catch`, D191.
    catching: bool,
    /// The failure being raised has been stopped at already. One failure is
    /// seen by every `run_to` it unwinds through, and each would stop; the
    /// next step the program takes clears it, and only a step taken after
    /// the failure was dealt with — a `?try`'s handler, say — can be one.
    pub(crate) caught: bool,
    /// Stop when a bound name is registered again — D191.
    watch_redefine: bool,
    /// The current stack's name, its depth, its top values and the
    /// workbench's depth when the debuggee last left a stop — what the next
    /// stop says has changed (D191).
    seen: Option<Seen>,
    /// The condition failures already reported, so each is said once.
    said: std::collections::HashSet<String>,
    /// Whether the workbench is watched — §D4's *second* hook, separate
    /// because the workbench path writes no stack tag.
    watch_workbench: bool,
    /// `watch depth > N` on whichever stack is current — §D4.
    watch_depth: Option<usize>,
    /// Lines to break at — §D3 by source location: an optional file and a
    /// line.
    line_breaks: std::collections::BTreeSet<(Option<String>, usize)>,
    /// **Calls per word since this debugger attached** — what §D5's `words`
    /// shows. Counted where a breakpoint is asked about, which every call
    /// already reaches when something is attached, so a run with no
    /// debugger counts nothing and pays nothing.
    calls: std::collections::HashMap<bund2_api::Symbol, u64>,
    /// How many safepoints this run stopped at. The differential in
    /// `the_stepped_run_and_the_plain_run_agree` reads it to show the stepping
    /// happened rather than silently detaching.
    pub stops: usize,
    /// **A typed line is running — §W2.** The line's values are not stepped
    /// and nothing armed fires inside it: the host is waiting on the stop
    /// that line was typed at, and a second stop nested in the first would be
    /// answered by the same console with no way to say which it is at.
    pub(crate) busy: bool,
    /// **A moving word was typed at a stop — §W5.** `debug.continue` typed as
    /// a line has to do what `c` does, and the line is run from inside the
    /// stop's own loop: the word sets where to stop next and raises this, and
    /// the loop leaves once the line has finished.
    pub(crate) resume: bool,
    /// **The host has gone, for good.** Nothing stops and nothing armed
    /// fires: a stop would say where it is to nobody and be told nothing,
    /// once per hit, for the rest of the run.
    gone: bool,
}

impl Debug {
    pub fn new(console: Box<dyn Console>) -> Self {
        // **`Mode::Step`, so an attached debugger stops before the first
        // value.** Attaching and then missing the program's start would make
        // every breakpoint a race with the host's first command.
        Self {
            console,
            mode: Mode::Step,
            breaks: std::collections::BTreeMap::new(),
            watches: std::collections::BTreeMap::new(),
            catching: false,
            caught: false,
            watch_redefine: false,
            seen: None,
            said: std::collections::HashSet::new(),
            watch_workbench: false,
            watch_depth: None,
            line_breaks: std::collections::BTreeSet::new(),
            calls: std::collections::HashMap::new(),
            stops: 0,
            busy: false,
            resume: false,
            gone: false,
        }
    }

    /// **Attached by a word, in the middle of a run — §W5.** `Mode::Run`,
    /// where [`Debug::new`] starts stopped: the program asked for a debugger
    /// in order to say where to stop, and stopping at once would be answering
    /// before the question.
    pub fn quiet(console: Box<dyn Console>) -> Self {
        Self {
            mode: Mode::Run,
            ..Self::new(console)
        }
    }

    /// Whether this depth is where the host asked to stop.
    ///
    /// **`step`, `next` and `finish` are three comparisons of frame depth**,
    /// which is gdb's model: step stops anywhere, next stops no deeper than it
    /// started, finish stops only once the frame is gone.
    pub(crate) fn should_stop(&self, depth: usize) -> bool {
        match self.mode {
            Mode::Step => true,
            Mode::Over(at) => depth <= at,
            Mode::Out(at) => depth < at,
            Mode::Run => false,
        }
    }

    pub(crate) fn next_command(&mut self, vm: &mut dyn bund2_api::Vm) -> Option<Command> {
        self.console.next_command_with(vm)
    }

    pub(crate) fn answer(&mut self, text: &str) {
        self.console.answer(text);
    }

    pub(crate) fn stopped(&mut self, at: &str) {
        self.console.stopped(at);
    }

    /// **The host went away.** Run on rather than block forever.
    pub(crate) fn detach(&mut self) {
        self.mode = Mode::Run;
        self.gone = true;
    }

    /// Apply one command.
    ///
    /// A stepping command says *where to stop next* and resumes; an inspecting
    /// command names a renderer and leaves the debuggee stopped. The caller
    /// owes the rendering, because only it can reach the `Interp`.
    pub(crate) fn apply(&mut self, cmd: Command, depth: usize) -> Next {
        match cmd {
            Command::Step => {
                self.mode = Mode::Step;
                Next::Resume
            }
            Command::Next => {
                self.mode = Mode::Over(depth);
                Next::Resume
            }
            Command::Finish => {
                // **`Out(0)` cannot fire**, because no depth is below zero, so
                // `finish` at the top level is `continue` — which is what gdb
                // does in the outermost frame and the honest reading of "run
                // until this frame has left" when there is no frame.
                self.mode = Mode::Out(depth);
                Next::Resume
            }
            Command::Continue => {
                self.mode = Mode::Run;
                Next::Resume
            }
            Command::Backtrace => Next::Render(Render::Backtrace),
            Command::Stack => Next::Render(Render::Stack),
            Command::Break(w) => {
                self.breaks.insert(w, Break::new(None, None, false));
                Next::Render(Render::Info)
            }
            Command::BreakIf(w, cond) => {
                self.breaks.insert(w, Break::new(Some(cond), None, false));
                Next::Render(Render::Info)
            }
            Command::BreakAt(w, n, cond) => {
                self.breaks.insert(w, Break::new(cond, Some(n), false));
                Next::Render(Render::Info)
            }
            Command::Until(w) => {
                // Armed and run on: `continue` with one stop more.
                self.breaks.insert(w, Break::new(None, None, true));
                self.mode = Mode::Run;
                Next::Resume
            }
            Command::Catch => {
                self.catching = true;
                Next::Render(Render::Info)
            }
            Command::WatchRedefine => {
                self.watch_redefine = true;
                Next::Render(Render::Info)
            }
            Command::BreakLine(file, line) => {
                self.line_breaks.insert((file, line));
                Next::Render(Render::Info)
            }
            Command::Delete(w) => {
                if let Some(at) = line_spec(&w) {
                    self.line_breaks.remove(&at);
                }
                self.breaks.remove(&w);
                self.watches.remove(&w);
                match w.as_str() {
                    "workbench" => self.watch_workbench = false,
                    "catch" => self.catching = false,
                    "redefine" => self.watch_redefine = false,
                    "depth" => self.watch_depth = None,
                    _ => {}
                }
                Next::Render(Render::Info)
            }
            Command::Watch(s) => {
                self.watches.insert(s, None);
                Next::Render(Render::Info)
            }
            Command::WatchIf(s, cond) => {
                self.watches.insert(s, Some(cond));
                Next::Render(Render::Info)
            }
            Command::WatchWorkbench => {
                self.watch_workbench = true;
                Next::Render(Render::Info)
            }
            Command::Info => Next::Render(Render::Info),
            Command::WatchDepth(n) => {
                self.watch_depth = Some(n);
                Next::Render(Render::Info)
            }
            Command::Words(filter) => Next::Render(Render::Words(filter)),
            Command::Classes => Next::Render(Render::Classes),
            Command::Eval(source) => Next::Eval(source),
        }
    }

    /// Whether anything is being watched. **Read on the hot paths** — a frame
    /// push and a stack push — so it is a pair of emptiness checks rather than
    /// a lookup.
    pub(crate) fn watching_words(&self) -> bool {
        !self.busy && !self.gone && !self.breaks.is_empty()
    }

    pub(crate) fn watching_stacks(&self) -> bool {
        !self.busy
            && !self.gone
            && (!self.watches.is_empty() || self.watch_workbench || self.watch_depth.is_some())
    }

    /// Whether a line breakpoint is armed. **Read at every step** while
    /// attached, so an emptiness check and nothing more.
    pub(crate) fn watching_lines(&self) -> bool {
        !self.busy && !self.gone && !self.line_breaks.is_empty()
    }

    /// Whether `line` of `file` is a line breakpoint: one naming that line
    /// and no file, or a file that is `file` or its tail after a `/`.
    pub(crate) fn breaks_at(&self, file: &str, line: usize) -> Option<String> {
        self.line_breaks.iter().find_map(|(f, l)| {
            let matches = *l == line
                && f.as_deref()
                    .is_none_or(|f| file == f || file.ends_with(&format!("/{f}")));
            matches.then(|| format!("{file}:{line}"))
        })
    }

    /// The depth `watch depth > N` names, if one is set.
    pub(crate) fn watched_depth(&self) -> Option<usize> {
        self.watch_depth
    }

    /// A call to `word` reached the debugger. Not while a typed line runs,
    /// whose calls are the session's and not the program's.
    pub(crate) fn count_call(&mut self, word: bund2_api::Symbol) {
        if !self.busy && !self.gone {
            *self.calls.entry(word).or_insert(0) += 1;
        }
    }

    /// The calls counted for `word` since attaching.
    pub(crate) fn calls_to(&self, word: bund2_api::Symbol) -> u64 {
        self.calls.get(&word).copied().unwrap_or(0)
    }

    /// The condition on a word, if that word is watched at all.
    ///
    /// `None` means not watched; `Some(None)` means watched unconditionally.
    pub(crate) fn condition_for(&self, word: &str) -> Option<Option<&str>> {
        self.breaks.get(word).map(|b| b.cond.as_deref())
    }

    /// **A call reached a breakpoint and its condition held: count it, and
    /// say whether to stop** — D191. `Some(hit)` stops, with which hit it
    /// is; a breakpoint with a target stops on that hit alone, and a
    /// temporary one is gone once it has stopped.
    pub(crate) fn count_hit(&mut self, word: &str) -> Option<u64> {
        let b = self.breaks.get_mut(word)?;
        b.hits += 1;
        let hit = b.hits;
        if b.nth.is_some_and(|n| n != hit) {
            return None;
        }
        if b.temporary {
            self.breaks.remove(word);
        }
        Some(hit)
    }

    /// The condition on a stack, if that stack is watched at all — as
    /// [`Debug::condition_for`].
    pub(crate) fn watch_condition(&self, name: &str) -> Option<Option<&str>> {
        self.watches.get(name).map(|c| c.as_deref())
    }

    /// Whether a failure being raised should stop: `catch` is on, nothing
    /// typed is running, and this failure has not stopped already.
    pub(crate) fn catches(&self) -> bool {
        self.catching && !self.caught && !self.busy && !self.gone
    }

    pub(crate) fn watches_redefinition(&self) -> bool {
        self.watch_redefine && !self.busy && !self.gone
    }

    /// What changed since the debuggee last left a stop, as one line, or
    /// nothing when nothing did or there was no stop before — D191.
    pub(crate) fn changes(&self, now: &Seen) -> Option<String> {
        self.seen.as_ref().and_then(|was| was.changes_to(now))
    }

    /// Remember the state the debuggee leaves this stop in.
    pub(crate) fn leave(&mut self, now: Seen) {
        self.seen = Some(now);
    }

    pub(crate) fn watches_workbench(&self) -> bool {
        self.watch_workbench
    }

    /// Run a condition in the host's child VM, turning every failure into
    /// "do not stop" — §D3's rule, with the reason reported rather than
    /// swallowed.
    ///
    /// `ctx` is the debuggee's context, so the child starts where it is
    /// (RFC-0025 §S2, R3).
    pub(crate) fn condition_holds(
        &mut self,
        source: &str,
        operands: &[BundValue],
        ctx: &bund2_api::os::Context,
    ) -> bool {
        match self.console.evaluate_condition_in(source, operands, ctx) {
            Ok(v) => v,
            // Reported once per distinct reason (D191): a watch condition
            // runs on every push to its stack, and one that cannot read a
            // lambda would otherwise say so at every lambda.
            Err(why) => {
                if self.said.insert(why.clone()) {
                    self.console.answer(&format!(
                        "bund2: the condition did not stop: {why} (said once)\n"
                    ));
                }
                false
            }
        }
    }

    /// What `info` renders. A breakpoint's count is shown once it has one,
    /// so a fresh `break w` still reads `break w`.
    pub(crate) fn render_watched(&self) -> String {
        if self.breaks.is_empty()
            && self.line_breaks.is_empty()
            && self.watches.is_empty()
            && !self.watch_workbench
            && self.watch_depth.is_none()
            && !self.catching
            && !self.watch_redefine
        {
            return "nothing is watched\n".to_string();
        }
        let mut out = String::new();
        for (w, b) in &self.breaks {
            let verb = if b.temporary { "until" } else { "break" };
            out.push_str(&format!("{verb} {w}"));
            if let Some(n) = b.nth {
                out.push_str(&format!(" {n}"));
            }
            if let Some(c) = &b.cond {
                out.push_str(&format!(" if {c}"));
            }
            match b.hits {
                0 => {}
                1 => out.push_str("  (hit once)"),
                n => out.push_str(&format!("  (hit {n} times)")),
            }
            out.push('\n');
        }
        for (f, l) in &self.line_breaks {
            match f {
                Some(f) => out.push_str(&format!("break {f}:{l}\n")),
                None => out.push_str(&format!("break {l}\n")),
            }
        }
        for (s, cond) in &self.watches {
            match cond {
                Some(c) => out.push_str(&format!("watch @{s} if {c}\n")),
                None => out.push_str(&format!("watch @{s}\n")),
            }
        }
        if self.watch_workbench {
            out.push_str("watch workbench\n");
        }
        if let Some(n) = self.watch_depth {
            out.push_str(&format!("watch depth > {n}\n"));
        }
        if self.watch_redefine {
            out.push_str("watch redefine\n");
        }
        if self.catching {
            out.push_str("catch\n");
        }
        out
    }
}

/// One breakpoint — §D3, with D191's count, target and lifetime.
struct Break {
    cond: Option<String>,
    /// Calls that reached it with the condition holding.
    hits: u64,
    /// Stop on this hit alone; `None` stops on every one.
    nth: Option<u64>,
    /// Gone once it has stopped — `until`.
    temporary: bool,
}

impl Break {
    fn new(cond: Option<String>, nth: Option<u64>, temporary: bool) -> Self {
        Self {
            cond,
            hits: 0,
            nth,
            temporary,
        }
    }
}

/// How many of a stack's top values a stop compares with the last one. A
/// bound, so a stop on a stack of a million values costs what one on a
/// stack of thirty does.
const SEEN_TOP: usize = 32;

/// What a stop compares with the last one — D191. Summaries, not values:
/// what the reader is shown is what is compared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    pub stack: String,
    pub depth: usize,
    /// The top values, at most [`SEEN_TOP`], bottom first.
    pub top: Vec<String>,
    pub workbench: usize,
}

impl Seen {
    /// The state to compare: the current stack's name, depth and top.
    pub fn of(stack: &str, values: &[BundValue], workbench: usize) -> Self {
        let from = values.len().saturating_sub(SEEN_TOP);
        Self {
            stack: stack.to_string(),
            depth: values.len(),
            top: values[from..].iter().map(|v| v.summary(32)).collect(),
            workbench,
        }
    }

    /// One line saying what moved from `self` to `now`, or `None`.
    ///
    /// The values both states share at the bottom of the compared window
    /// are the ones nothing touched; above them, what `self` had is popped
    /// and what `now` has is pushed. A change below the window reads as the
    /// whole window popped and pushed — bounded, and never wrong about the
    /// depth.
    fn changes_to(&self, now: &Seen) -> Option<String> {
        let mut parts = Vec::new();
        if self.stack != now.stack {
            parts.push(format!("now on @{} ({} deep)", now.stack, now.depth));
        } else {
            let base_was = self.depth - self.top.len();
            let base_now = now.depth - now.top.len();
            // Compared only where both windows reach; below that, taken as
            // untouched, which a change deeper than the window makes wrong
            // in where it is seen and never in the depths.
            let start = base_was.max(base_now);
            let mut same = start.min(self.depth).min(now.depth);
            while same >= start
                && same < self.depth
                && same < now.depth
                && self.top[same - base_was] == now.top[same - base_now]
            {
                same += 1;
            }
            let popped = self.depth - same;
            let pushed = now.depth - same;
            if popped > 0 || pushed > 0 {
                let mut line = format!("@{} {} → {}", now.stack, self.depth, now.depth);
                if popped > 0 {
                    line.push_str(&format!(", popped {popped}"));
                }
                if pushed > 0 {
                    const SHOWN: usize = 4;
                    let k = pushed.min(SHOWN).min(now.top.len());
                    let mut shown: Vec<&str> = now.top[now.top.len() - k..]
                        .iter()
                        .map(String::as_str)
                        .collect();
                    if pushed > k {
                        shown.insert(0, "…");
                    }
                    line.push_str(&format!(", pushed {}", shown.join(" ")));
                }
                parts.push(line);
            }
        }
        if self.workbench != now.workbench {
            parts.push(format!("workbench {} → {}", self.workbench, now.workbench));
        }
        (!parts.is_empty()).then(|| format!("changed: {}", parts.join("; ")))
    }
}

/// What the caller does after [`Debug::apply`].
pub(crate) enum Next {
    /// Leave the safepoint and run.
    Resume,
    /// Render this, answer with it, and stay stopped.
    Render(Render),
    /// Run this line in the debuggee's VM, and stay stopped.
    Eval(String),
}

/// Which renderer an inspecting command wants. The debuggee owns both,
/// because rendering reads values.
pub(crate) enum Render {
    Backtrace,
    Stack,
    Info,
    Words(Option<String>),
    Classes,
}

/// **A source location to break at** — RFC-0008 §D3: `12` is line 12 of any
/// file, `p.bund:12` line 12 of `p.bund`. A word cannot be all digits — a
/// run of digits lexes as a number — and no word ends in `:` and digits, so
/// neither form shadows a word.
pub fn line_spec(s: &str) -> Option<(Option<String>, usize)> {
    let s = s.trim();
    if let Ok(n) = s.parse::<usize>() {
        return (n > 0).then_some((None, n));
    }
    let (file, line) = s.rsplit_once(':')?;
    let n: usize = line.parse().ok().filter(|n| *n > 0)?;
    (!file.is_empty()).then(|| (Some(file.to_string()), n))
}

/// One line of a backtrace: what a frame is running and how far through.
///
/// **§D2's field is what makes this a name.** A `Frame` carries a body, an
/// `ip` and an exit action — enough to *resume* a body and not enough to *say
/// what it is* — so before the symbol landed every line read `a lambda at 3`.
/// With it, a frame pushed for a word reads `#1  w at 3`.
///
/// **A body no word names still reads the old way, and that is not a
/// shortfall.** A `( … )` scratch context, a LIST assembled at run time and a
/// lambda a native handed to `eval_lambda` belong to no symbol — D16's
/// consequence — so the line says what the body *is* rather than inventing a
/// caller for it. **What it can say is what started it** (D173, 2026-10-19):
/// the word, conditional or method that handed the lambda to `eval_lambda` is
/// `by`, and the line reads `#2  a lambda at 8, run by input*`. That is a
/// fact about the run, not an invented name: the body still has none.
///
/// **The source position is not this line's**: the interpreter appends it
/// where the body was written (RFC-0003 §S5, the places `lower_with_spans`
/// records beside each literal body), since only it holds the table. A body
/// built at run time has none, and its line ends at the index.
pub fn frame_line(
    body: &BundValue,
    ip: usize,
    depth: usize,
    who: Option<&str>,
    by: Option<&str>,
) -> String {
    match who {
        Some(name) => format!("#{depth}  {name} at {ip}"),
        None => {
            let what = match body.dt() {
                bund2_value::LAMBDA => "a lambda",
                bund2_value::LIST => "a body assembled at run time",
                _ => "a body",
            };
            match by {
                Some(runner) => format!("#{depth}  {what} at {ip}, run by {runner}"),
                None => format!("#{depth}  {what} at {ip}"),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RFC-0008 §D3 by source location: the two forms, and what is a word.
    #[test]
    fn a_line_spec_is_a_line_or_a_file_and_a_line() {
        assert_eq!(line_spec("12"), Some((None, 12)));
        assert_eq!(line_spec("p.bund:12"), Some((Some("p.bund".into()), 12)));
        assert_eq!(
            line_spec("/a/b/p.bund:3"),
            Some((Some("/a/b/p.bund".into()), 3))
        );
        for word in ["dup", "0", ":12", "p.bund:", "p.bund:x", "a:0"] {
            assert_eq!(line_spec(word), None, "{word}");
        }
    }

    /// D191: what a stop says changed, over the cases that matter.
    #[test]
    fn a_stop_reads_what_changed() {
        let v = |n: i64| BundValue::int(n);
        let a = Seen::of("main", &[v(1), v(2)], 0);
        assert_eq!(a.changes_to(&a), None, "nothing moved");
        let b = Seen::of("main", &[v(1), v(2), v(3)], 0);
        assert_eq!(
            a.changes_to(&b).as_deref(),
            Some("changed: @main 2 → 3, pushed 3")
        );
        let c = Seen::of("main", &[v(1), v(9)], 1);
        assert_eq!(
            a.changes_to(&c).as_deref(),
            Some("changed: @main 2 → 2, popped 1, pushed 9; workbench 0 → 1")
        );
        let d = Seen::of("other", &[], 0);
        assert_eq!(
            a.changes_to(&d).as_deref(),
            Some("changed: now on @other (0 deep)")
        );
        // Past the compared window: the depths are right, and five pushed
        // values are shown as the last four.
        let many: Vec<BundValue> = (0..40).map(v).collect();
        let e = Seen::of("main", &many[..2], 0);
        let f = Seen::of("main", &many, 0);
        assert_eq!(
            e.changes_to(&f).as_deref(),
            Some("changed: @main 2 → 40, pushed … 36 37 38 39")
        );
        let g = Seen::of("main", &many, 0);
        let h = Seen::of("main", &many[..1], 0);
        assert_eq!(
            g.changes_to(&h).as_deref(),
            Some("changed: @main 40 → 1, popped 39")
        );
    }
    use crate::Interp;
    use bund2_api::{StackEffect, Symbol, Vm, WordKind};

    /// A host that reads from a script and records what it was told.
    ///
    /// Running out of commands returns `None`, which is the detach path — so a
    /// test that under-supplies commands finishes the program instead of
    /// hanging, and a test that means to check detaching says so by name.
    struct Scripted {
        script: Vec<Command>,
        at: usize,
        answers: Vec<String>,
    }

    impl Scripted {
        fn new(script: Vec<Command>) -> Self {
            Self {
                script,
                at: 0,
                answers: Vec::new(),
            }
        }
    }

    impl Console for Scripted {
        fn next_command(&mut self) -> Option<Command> {
            let c = self.script.get(self.at).cloned();
            self.at += 1;
            c
        }
        fn answer(&mut self, text: &str) {
            self.answers.push(text.to_string());
        }
    }

    /// A host that answers one command forever, counting how often it is
    /// asked. Shared so the test can read the count after the run.
    struct Always(Command, std::rc::Rc<std::cell::Cell<usize>>);

    impl Console for Always {
        fn next_command(&mut self) -> Option<Command> {
            self.1.set(self.1.get() + 1);
            Some(self.0.clone())
        }
        fn answer(&mut self, _: &str) {}
    }

    /// A native that runs a lambda **through the loop**, so the body gets a
    /// frame and the program has a depth for `next` and `finish` to compare
    /// against. This crate has no stdlib and no parser, so the programs below
    /// are hand-built streams, as every other test here is.
    fn runs_a_body(vm: &mut dyn Vm) -> Result<(), bund2_api::Error> {
        let body = BundValue::lambda(vec![BundValue::int(8), BundValue::int(9)]);
        vm.tail_lambda(body);
        Ok(())
    }

    fn with_body_word() -> (Interp, Symbol) {
        let mut i = Interp::new();
        let s = i.registry.register_native(
            "runbody",
            runs_a_body,
            StackEffect::opaque(0),
            WordKind::Sync,
        );
        (i, s)
    }

    /// `1 2 runbody` — two top-level literals, then a word whose body pushes
    /// two more from inside a frame.
    fn program(_s: Symbol) -> Vec<BundValue> {
        vec![
            BundValue::int(1),
            BundValue::int(2),
            BundValue::call("runbody"),
        ]
    }

    fn final_state(i: &Interp) -> Vec<String> {
        i.snapshot().iter().map(|v| v.summary(72)).collect()
    }

    /// **Criterion 6, in the small.** A run stepped to completion leaves the
    /// same final state as a run that was never stopped — and the stop count
    /// proves the stepping happened, because a run that silently detached
    /// would agree for the wrong reason.
    #[test]
    fn a_stepped_run_and_a_plain_run_agree() {
        let (mut plain_vm, s) = with_body_word();
        plain_vm.eval(&program(s)).expect("runs");
        let want = final_state(&plain_vm);
        assert_eq!(want.len(), 4, "two literals and two from the body");

        let count = std::rc::Rc::new(std::cell::Cell::new(0));
        let (mut i, s) = with_body_word();
        i.attach_debugger(Box::new(Always(Command::Step, count.clone())));
        i.eval(&program(s)).expect("runs");

        assert_eq!(final_state(&i), want, "stepping changed the program");
        let stops = i.debugger_stops().expect("still attached");
        assert!(stops > 3, "the body's steps were not stopped at: {stops}");
        assert_eq!(
            stops,
            count.get(),
            "every stop asked for exactly one command"
        );
    }

    /// **`next` steps over a body and `step` steps into it**, which is the
    /// only observable difference between them — and it is a stop count, since
    /// neither changes the program.
    #[test]
    fn next_steps_over_the_body_that_step_steps_into() {
        let into = std::rc::Rc::new(std::cell::Cell::new(0));
        let (mut i, s) = with_body_word();
        i.attach_debugger(Box::new(Always(Command::Step, into.clone())));
        i.eval(&program(s)).expect("runs");
        let stepped = i.debugger_stops().expect("attached");

        let over = std::rc::Rc::new(std::cell::Cell::new(0));
        let (mut j, s) = with_body_word();
        j.attach_debugger(Box::new(Always(Command::Next, over.clone())));
        j.eval(&program(s)).expect("runs");
        let nexted = j.debugger_stops().expect("attached");

        assert_eq!(
            final_state(&i),
            final_state(&j),
            "neither changes the program"
        );
        assert!(
            nexted < stepped,
            "next stopped as often as step: {nexted} vs {stepped}"
        );
    }

    /// **`continue` stops once and then never again.** The control for the
    /// counts above: whatever `step` costs, `continue` costs one.
    #[test]
    fn continue_stops_once() {
        let count = std::rc::Rc::new(std::cell::Cell::new(0));
        let (mut i, s) = with_body_word();
        i.attach_debugger(Box::new(Always(Command::Continue, count.clone())));
        i.eval(&program(s)).expect("runs");
        assert_eq!(i.debugger_stops(), Some(1));
    }

    /// **An inspecting command answers and does not advance.** So `bt` then
    /// `stack` then `continue` is two answers at one safepoint — the property
    /// that makes a debugger usable, and the reason `apply` distinguishes the
    /// two kinds of command rather than resuming after every one.
    #[test]
    fn inspecting_does_not_step() {
        let (mut i, s) = with_body_word();
        i.attach_debugger(Box::new(Scripted::new(vec![
            Command::Backtrace,
            Command::Stack,
            Command::Continue,
        ])));
        i.eval(&program(s)).expect("runs");
        assert_eq!(i.debugger_stops(), Some(1), "one safepoint, three commands");
    }

    /// A native that files a body to run when it returns and *then* pushes —
    /// so a watch on the stack stops inside it with the request outstanding.
    fn files_then_pushes(vm: &mut dyn Vm) -> Result<(), bund2_api::Error> {
        vm.tail_lambda(BundValue::lambda(vec![
            BundValue::int(8),
            BundValue::int(9),
        ]));
        vm.push(BundValue::int(5));
        Ok(())
    }

    fn boom(_vm: &mut dyn Vm) -> Result<(), bund2_api::Error> {
        Err(bund2_api::Error("boom".into()))
    }

    /// Stands in for a parser: the line is the name of one word to call.
    fn call_the_line(vm: &mut dyn Vm, line: &str) -> Result<(), bund2_api::Error> {
        vm.apply(BundValue::call(line))
    }

    /// **RFC-0008 §W2: a line typed inside a native cannot take or discard
    /// the body that native filed.** The watch stops in `filer`'s push with
    /// its tail request outstanding. The line calls a native that fails, and
    /// a failing native clears the request (F96) — which, without the request
    /// being set aside for the line, would silently drop `filer`'s body.
    #[test]
    fn a_typed_line_leaves_a_stopped_native_its_tail_request() {
        let mut i = Interp::new();
        for (name, f) in [
            ("filer", files_then_pushes as bund2_api::NativeFn),
            ("boom", boom),
        ] {
            i.registry
                .register_native(name, f, StackEffect::opaque(0), WordKind::Sync);
        }
        i.evaluator = Some(call_the_line);
        let script = Scripted::new(vec![
            Command::Watch(i.current_name()),
            Command::Continue,
            // At the watch stop, inside `filer`.
            Command::Eval("boom".to_string()),
            Command::Continue,
        ]);
        i.attach_debugger(Box::new(script));
        i.eval(&[BundValue::call("filer")]).expect("runs");
        assert_eq!(final_state(&i), ["5", "8", "9"], "the filed body ran");
    }

    /// A line typed at a host that installed no evaluator is refused in
    /// words, and the program is where it was.
    #[test]
    fn a_line_with_no_evaluator_is_refused_and_moves_nothing() {
        let (mut i, s) = with_body_word();
        i.attach_debugger(Box::new(Scripted::new(vec![
            Command::Eval("anything".to_string()),
            Command::Continue,
        ])));
        i.eval(&program(s)).expect("runs");
        assert_eq!(i.debugger_stops(), Some(1), "one stop, two commands");
        assert_eq!(final_state(&i).len(), 4, "the program ran whole");
    }

    /// **The host going away does not take the program with it.** A console
    /// that returns `None` detaches, and the program finishes — the
    /// alternative at that line is a block that never returns.
    #[test]
    fn a_host_that_leaves_lets_the_program_finish() {
        let (mut plain_vm, s) = with_body_word();
        plain_vm.eval(&program(s)).expect("runs");
        let want = final_state(&plain_vm);

        let (mut i, s) = with_body_word();
        i.attach_debugger(Box::new(Scripted::new(Vec::new())));
        i.eval(&program(s)).expect("runs");
        assert_eq!(final_state(&i), want);
        assert_eq!(i.debugger_stops(), Some(1), "stopped once, then detached");
    }

    /// **The three modes are three depth comparisons**, asserted directly
    /// rather than through a program, because that is the whole of `step`,
    /// `next` and `finish`.
    #[test]
    fn the_modes_are_depth_comparisons() {
        let mut d = Debug::new(Box::new(Scripted::new(Vec::new())));
        assert!(d.should_stop(0), "step stops anywhere");
        assert!(d.should_stop(9));

        // `next` at depth 2: not deeper, so depth 3 runs through and 2 stops.
        assert!(matches!(d.apply(Command::Next, 2), Next::Resume));
        assert!(!d.should_stop(3), "next does not stop inside a body");
        assert!(d.should_stop(2), "next stops where it started");
        assert!(d.should_stop(1), "and on the way out");

        // `finish` at depth 2: only once the frame is gone.
        assert!(matches!(d.apply(Command::Finish, 2), Next::Resume));
        assert!(
            !d.should_stop(2),
            "finish does not stop in the frame it left"
        );
        assert!(d.should_stop(1), "it stops once the frame has gone");

        assert!(matches!(d.apply(Command::Continue, 0), Next::Resume));
        assert!(!d.should_stop(0), "continue stops nowhere");
    }

    /// **`finish` at the top level is `continue`**, because no depth is below
    /// zero. Stated as a test so the reading is not left to a reader of
    /// `Mode::Out(0)`.
    #[test]
    fn finish_at_the_top_level_runs_on() {
        let mut d = Debug::new(Box::new(Scripted::new(Vec::new())));
        assert!(matches!(d.apply(Command::Finish, 0), Next::Resume));
        for depth in 0..4 {
            assert!(!d.should_stop(depth), "nothing is below zero");
        }
    }

    /// **§D2's field, from the rendering side.** A frame pushed for a word
    /// names it; one pushed for a body no word owns says what the body is
    /// rather than inventing a caller.
    ///
    /// This test is the one §D1 pinned deliberately so that this commit had to
    /// change it.
    #[test]
    fn a_frame_line_names_the_word_when_a_word_named_it() {
        let lam = BundValue::lambda(vec![]);
        assert_eq!(frame_line(&lam, 3, 0, Some("w"), None), "#0  w at 3");
        assert_eq!(frame_line(&lam, 3, 0, None, None), "#0  a lambda at 3");
        assert_eq!(
            frame_line(&lam, 8, 2, None, Some("input*")),
            "#2  a lambda at 8, run by input*"
        );
        assert_eq!(
            frame_line(&lam, 3, 0, Some("w"), Some("map")),
            "#0  w at 3",
            "a word's own name wins"
        );
        let list = BundValue::list(vec![]);
        assert_eq!(
            frame_line(&list, 0, 2, None, None),
            "#2  a body assembled at run time at 0"
        );
    }

    /// **A backtrace over a real frame stack names the word that was called.**
    /// The rendering test above cannot show that the symbol *arrives*; this
    /// runs a word whose body stops at a safepoint and reads the answer.
    #[test]
    fn a_backtrace_taken_inside_a_word_names_it() {
        /// Asks for a backtrace at every safepoint, keeping the answers.
        struct Nosy(std::rc::Rc<std::cell::RefCell<Vec<String>>>, bool);

        impl Console for Nosy {
            fn next_command(&mut self) -> Option<Command> {
                // One backtrace, then move on — otherwise this never resumes.
                if self.1 {
                    self.1 = false;
                    Some(Command::Backtrace)
                } else {
                    self.1 = true;
                    Some(Command::Step)
                }
            }
            fn answer(&mut self, text: &str) {
                self.0.borrow_mut().push(text.to_string());
            }
        }

        // **A word registered as a lambda**, which is the path that carries a
        // symbol: `dispatch`'s `Resolved::Lambda` arm resolves the name and
        // files the request *for* it. The native in `with_body_word` goes
        // through `tail_lambda`, where there is no symbol to carry — a native
        // building a body is not a word calling one, and the `None` arm of
        // `frame_line` is for exactly that.
        let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let mut i = Interp::new();
        i.registry.register_lambda(
            "named",
            BundValue::lambda(vec![BundValue::int(8), BundValue::int(9)]),
        );
        i.attach_debugger(Box::new(Nosy(seen.clone(), true)));
        i.eval(&[BundValue::int(1), BundValue::call("named")])
            .expect("runs");

        let all = seen.borrow().join("");
        assert!(
            all.contains("#0  named at"),
            "no frame named the word that was called:\n{all}"
        );
        assert!(
            all.contains("#0  the top-level stream"),
            "the top level must say what it is:\n{all}"
        );
    }

    /// **A body no word named still says what it is.** The native path files a
    /// request with no symbol, which is correct rather than a gap: a lambda a
    /// native built belongs to nobody, and a backtrace that guessed a caller
    /// would be worse than one that declines.
    #[test]
    fn a_body_no_word_named_is_not_given_one() {
        struct Nosy(std::rc::Rc<std::cell::RefCell<Vec<String>>>, bool);
        impl Console for Nosy {
            fn next_command(&mut self) -> Option<Command> {
                self.1 = !self.1;
                if self.1 {
                    Some(Command::Backtrace)
                } else {
                    Some(Command::Step)
                }
            }
            fn answer(&mut self, text: &str) {
                self.0.borrow_mut().push(text.to_string());
            }
        }

        let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let (mut i, s) = with_body_word();
        i.attach_debugger(Box::new(Nosy(seen.clone(), false)));
        i.eval(&program(s)).expect("runs");

        let all = seen.borrow().join("");
        assert!(all.contains("#0  a lambda at"), "{all}");
        assert!(
            !all.contains("runbody"),
            "the native's own name is not the body's: {all}"
        );
    }
}

#[cfg(test)]
mod watch_tests {
    use super::*;
    use crate::Interp;
    use bund2_api::{StackEffect, Vm, WordKind};

    /// A console that answers a fixed script, records the reasons it was
    /// stopped for, and can be told what a condition should answer.
    struct Watcher {
        script: Vec<Command>,
        at: usize,
        stops: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
        /// What `evaluate_condition` returns, and what it was asked.
        verdict: Result<bool, String>,
        asked: std::rc::Rc<std::cell::RefCell<Vec<(String, usize)>>>,
    }

    impl Console for Watcher {
        fn stopped(&mut self, at: &str) {
            self.stops.borrow_mut().push(at.to_string());
        }
        fn next_command(&mut self) -> Option<Command> {
            let c = self.script.get(self.at).cloned();
            self.at += 1;
            c
        }
        fn answer(&mut self, _: &str) {}
        fn evaluate_condition(
            &mut self,
            source: &str,
            operands: &[BundValue],
        ) -> Result<bool, String> {
            self.asked
                .borrow_mut()
                .push((source.to_string(), operands.len()));
            self.verdict.clone()
        }
    }

    fn runs_a_body(vm: &mut dyn Vm) -> Result<(), bund2_api::Error> {
        vm.tail_lambda(BundValue::lambda(vec![BundValue::int(8)]));
        Ok(())
    }

    fn nop(_: &mut dyn Vm) -> Result<(), bund2_api::Error> {
        Ok(())
    }

    /// **A watchpoint is set *at* a safepoint, so one has to happen first.**
    /// These tests then push by hand, which is the only way to aim a push at a
    /// chosen stack without a vocabulary. `nop` is the program: it reaches a
    /// safepoint — where the script's `Watch` is applied — and pushes nothing,
    /// so the setup cannot trip the watch it is setting.
    fn arm(i: &mut Interp) {
        i.registry
            .register_native("nop", nop, StackEffect::fixed(0, 0), WordKind::Sync);
        i.eval(&[BundValue::call("nop")]).expect("arms");
    }

    /// `1 2 named` where `named` is a word registered as a lambda — the path
    /// that carries a symbol into the frame.
    fn with_named_word() -> Interp {
        let mut i = Interp::new();
        i.registry.register_lambda(
            "named",
            BundValue::lambda(vec![BundValue::int(7), BundValue::int(9)]),
        );
        i.registry.register_native(
            "opaque",
            runs_a_body,
            StackEffect::opaque(0),
            WordKind::Sync,
        );
        i
    }

    fn program() -> Vec<BundValue> {
        vec![
            BundValue::int(1),
            BundValue::int(2),
            BundValue::call("named"),
        ]
    }

    /// **Criterion 7: a breakpoint on a word stops before its body runs**,
    /// checked by frame depth and by the stack being what it was at the call.
    #[test]
    fn a_breakpoint_stops_before_the_body_runs() {
        let stops = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let mut i = with_named_word();
        i.attach_debugger(Box::new(Watcher {
            // Set the breakpoint, run on, and the breakpoint stops anyway —
            // which is the point: `continue` must not suppress it.
            script: vec![
                Command::Break("named".into()),
                Command::Continue,
                Command::Stack,
                Command::Continue,
            ],
            at: 0,
            stops: std::rc::Rc::clone(&stops),
            verdict: Ok(true),
            asked: std::rc::Rc::new(std::cell::RefCell::new(Vec::new())),
        }));
        i.eval(&program()).expect("runs");

        let seen = stops.borrow().join("\n");
        assert!(
            seen.contains("breakpoint: named"),
            "the breakpoint did not stop:\n{seen}"
        );
        // **Before the body ran.** The position line at the breakpoint is the
        // caller's — no frame for `named` yet — and the stack holds the two
        // values pushed before the call and nothing the body pushes.
        let at_break = stops
            .borrow()
            .iter()
            .find(|s| s.contains("breakpoint: named"))
            .cloned()
            .expect("the line");
        assert!(
            at_break.contains("the top-level stream"),
            "stopped inside the body rather than at the call:\n{at_break}"
        );
        assert_eq!(
            i.depth(),
            4,
            "1, 2 and the body's 7 and 9 all ran in the end"
        );
    }

    /// **Criterion 8: a conditional breakpoint cannot change the program it
    /// watches**, and a condition that does not hold is not a stop.
    #[test]
    fn a_condition_that_does_not_hold_is_not_a_stop() {
        let stops = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let asked = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let mut i = with_named_word();
        i.attach_debugger(Box::new(Watcher {
            script: vec![
                Command::BreakIf("named".into(), "{ false }".into()),
                Command::Continue,
            ],
            at: 0,
            stops: std::rc::Rc::clone(&stops),
            verdict: Ok(false),
            asked: std::rc::Rc::clone(&asked),
        }));
        i.eval(&program()).expect("runs");

        assert!(
            !stops.borrow().iter().any(|s| s.contains("breakpoint:")),
            "a condition answering false still stopped: {:?}",
            stops.borrow()
        );
        // **It was asked, in a child VM, with the program's stack as
        // operands** — the clause §D3 says makes the feature sound.
        let asked = asked.borrow();
        assert_eq!(asked.len(), 1, "the condition ran once: {asked:?}");
        assert_eq!(asked[0].0, "{ false }");
        assert_eq!(asked[0].1, 2, "it saw the two values on the stack");
    }

    /// **A condition that fails is reported and does not stop** — §D3's rule,
    /// and the default `evaluate_condition` is exactly that case: a host with
    /// no child VM gets a breakpoint that never fires rather than one that
    /// always does.
    #[test]
    fn a_condition_that_errors_does_not_stop() {
        let stops = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let mut i = with_named_word();
        i.attach_debugger(Box::new(Watcher {
            script: vec![
                Command::BreakIf("named".into(), "{ bund.exit }".into()),
                Command::Continue,
            ],
            at: 0,
            stops: std::rc::Rc::clone(&stops),
            verdict: Err("the child VM exited".into()),
            asked: std::rc::Rc::new(std::cell::RefCell::new(Vec::new())),
        }));
        i.eval(&program()).expect("the program is unaffected");

        assert!(
            !stops.borrow().iter().any(|s| s.contains("breakpoint:")),
            "a failing condition stopped the program"
        );
        // **The debugged program did not exit**, which is the half the child
        // VM exists for: `request_exit` is `get_or_insert` and could not have
        // been cleared had the condition run in this VM.
        assert_eq!(i.exit_requested(), None, "the condition ended the program");
        assert_eq!(i.depth(), 4, "and it ran to completion");
    }

    /// **Criterion 9, first hook: a watchpoint on `@name` stops on a push to
    /// that stack and on no other.**
    #[test]
    fn a_stack_watchpoint_stops_only_on_its_own_stack() {
        let stops = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let mut i = Interp::new();
        i.attach_debugger(Box::new(Watcher {
            script: vec![Command::Watch("other".into()), Command::Continue],
            at: 0,
            stops: std::rc::Rc::clone(&stops),
            verdict: Ok(true),
            asked: std::rc::Rc::new(std::cell::RefCell::new(Vec::new())),
        }));
        arm(&mut i);
        // Push on `main`, then on `other`, then on `main` again.
        i.push(BundValue::int(1));
        i.to_stack("other");
        i.push(BundValue::int(2));
        i.to_stack("main");
        i.push(BundValue::int(3));

        let hits: Vec<String> = stops
            .borrow()
            .iter()
            .filter(|s| s.contains("watchpoint:"))
            .cloned()
            .collect();
        assert_eq!(hits.len(), 1, "stopped on the wrong pushes: {hits:?}");
        assert!(hits[0].contains("watchpoint: @other"), "{:?}", hits[0]);
    }

    /// **Criterion 9, second hook, checked separately**: the workbench writes
    /// no stack tag, so a `@name` watch cannot see it and `watch workbench` is
    /// a different hook. Both halves asserted in one test, because the claim
    /// is that they are *not* the same place.
    #[test]
    fn the_workbench_is_a_second_hook_a_named_watch_cannot_see() {
        // A `@name` watch on every plausible name does not see a workbench push.
        let stops = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let mut i = Interp::new();
        i.attach_debugger(Box::new(Watcher {
            script: vec![
                Command::Watch("main".into()),
                Command::Watch("workbench".into()),
                Command::Continue,
            ],
            at: 0,
            stops: std::rc::Rc::clone(&stops),
            verdict: Ok(true),
            asked: std::rc::Rc::new(std::cell::RefCell::new(Vec::new())),
        }));
        arm(&mut i);
        i.push_workbench(BundValue::int(1));
        assert!(
            !stops.borrow().iter().any(|s| s.contains("watchpoint:")),
            "a named watch saw a workbench push: {:?}",
            stops.borrow()
        );

        // The workbench hook does.
        let stops2 = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let mut j = Interp::new();
        j.attach_debugger(Box::new(Watcher {
            script: vec![Command::WatchWorkbench, Command::Continue],
            at: 0,
            stops: std::rc::Rc::clone(&stops2),
            verdict: Ok(true),
            asked: std::rc::Rc::new(std::cell::RefCell::new(Vec::new())),
        }));
        arm(&mut j);
        j.push_workbench(BundValue::int(1));
        let hits: Vec<String> = stops2
            .borrow()
            .iter()
            .filter(|s| s.contains("watchpoint:"))
            .cloned()
            .collect();
        assert_eq!(hits.len(), 1, "the workbench hook did not fire: {hits:?}");
        assert!(hits[0].contains("watchpoint: workbench"), "{:?}", hits[0]);
    }

    /// Watching nothing costs one branch and takes no lookup — the property
    /// the two hot-path guards rest on.
    #[test]
    fn watching_nothing_is_two_emptiness_checks() {
        let d = Debug::new(Box::new(Watcher {
            script: Vec::new(),
            at: 0,
            stops: std::rc::Rc::new(std::cell::RefCell::new(Vec::new())),
            verdict: Ok(true),
            asked: std::rc::Rc::new(std::cell::RefCell::new(Vec::new())),
        }));
        assert!(!d.watching_words());
        assert!(!d.watching_stacks());
        assert_eq!(d.condition_for("anything"), None);
    }
}
