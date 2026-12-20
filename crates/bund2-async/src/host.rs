//! **RFC-0007 §C8's VM host: a thread per VM, and one shared map.**
//!
//! §C8 names what this is for: the two things the research rated "do it" —
//! "many independent VMs concurrently", and an `async` façade over one. This
//! module is both: the host, and **the façade, which is [`Vm`]'s `Future`
//! impl** — a hand-rolled waker rather than an executor dependency, as D92
//! decided for criterion 13.
//!
//! **A thread per VM, because `Interp` is not `Send`.** It holds
//! `Box<dyn Reporter>` and, through every value, `Rc<HeapValue>` — the claim
//! RFC-0007 criterion 9's doctest holds. So a future owning one is not `Send`
//! either, and the shapes available are a `LocalSet` or one thread per VM,
//! which is what the research names.
//!
//! **The VM never crosses the boundary; a closure and its answer do.** `spawn`
//! takes work to do and gives back a handle to the answer. The `Runtime` is
//! built *inside* the thread and dropped there, so nothing about it needs to be
//! `Send` — only the closure that describes the work and the value it returns.
//! That is the same seam the bus uses for values (D86) and the debugger uses
//! for text (RFC-0008 §D1): what crosses is never a VM.
//!
//! **Why the host exists at all rather than a bare `thread::spawn`.** Two
//! reasons, each one of §C8's criteria:
//!
//! - **Every thread must declare its own Tier 1 share** (criterion 10). A
//!   thread that declares none puts the Tier 1 floor above its own stack top,
//!   so every compiled body declines at entry *while every figure still reports
//!   success*. `Runtime::declare_region` is called here, once, where a caller
//!   cannot forget it.
//! - **The count is bounded, and the bound is the owner's** (criterion 14,
//!   D85). D85 measured ~75 KiB of word table per VM and chose "tens" — 64 VMs
//!   is ~5 MB and irrelevant, thousands is ~300 MB before any program data. A
//!   host that spawned on demand with no ceiling would turn that measurement
//!   into a comment.

use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use bund2_runtime::Runtime;

/// **D85's ceiling, as a number.** 64 is the figure D85 reasons about: "at
/// tens — 64 VMs — that is ~5 MB and irrelevant".
///
/// It is a default and not a law: [`Host::with_limit`] takes the owner's, which
/// is what D85 means by the bound being theirs. What is not available is *no*
/// ceiling.
pub const DEFAULT_LIMIT: usize = 64;

/// A set of VM threads, bounded.
pub struct Host {
    limit: usize,
    /// **Live VMs, not VMs ever spawned.** D85's bound is about memory — ~75
    /// KiB of word table per VM — so what must be capped is how many exist at
    /// once. A lifetime cap would retire a host after its 64th request, which
    /// is not what D85 measured and would be found in use rather than here.
    ///
    /// Shared with every `Vm` this host spawns: the thread decrements it on
    /// the way out, including when it unwinds.
    live: Arc<AtomicUsize>,
    spawned: usize,
    threshold: Option<u32>,
    /// **The restrictions every VM this host builds runs under** — D165.
    /// The defaults restrict nothing, as before; an embedder that runs its
    /// own VM under `--noeval` says so here, once, for every VM it spawns.
    options: bund2_runtime::HostOptions,
}

/// What a VM thread and its handle share: the answer, and who to wake.
///
/// **One mutex over both, which is what closes the lost-wakeup window.** The
/// thread writes `answer` and takes `waker` under this lock; [`Vm::poll`]
/// reads `answer` and stores `waker` under the same one. So either the poll
/// stored a waker before the thread locked — and the thread wakes it — or the
/// thread finished first and the poll finds the answer immediately. There is
/// no ordering in which a waker is stored and never called.
struct Shared<T> {
    answer: Option<T>,
    waker: Option<Waker>,
    /// Set on the way out **however the thread leaves**, including an unwind.
    /// Without it a panicking VM would leave a future pending for ever.
    done: bool,
}

/// Marks the VM finished and wakes its waiter — **on the way out, however the
/// thread leaves**.
///
/// A `Drop` guard rather than a statement at the end of the closure, for the
/// reason F57 gives for `Frame`'s exit action: a statement after the work is
/// skipped when the work fails, and a VM whose native panicked must still
/// release its host slot and wake whoever is awaiting it.
struct Finish<T> {
    state: Arc<Mutex<Shared<T>>>,
    live: Arc<AtomicUsize>,
}

impl<T> Drop for Finish<T> {
    fn drop(&mut self) {
        // The slot is given back first: it is owed to the host whether or not
        // anything is listening for the answer.
        self.live.fetch_sub(1, Ordering::Release);
        // **Take the waker, release the lock, then wake.** Waking under the
        // lock invites a deadlock, because an executor may poll synchronously
        // inside `wake` and that poll takes this same lock.
        let woken = match self.state.lock() {
            Ok(mut g) => {
                g.done = true;
                g.waker.take()
            }
            // A poisoned lock means the answer is already lost; there is
            // nothing to wake with and nothing to say here that the awaiting
            // side will not say better (see `poll`).
            Err(_) => None,
        };
        if let Some(w) = woken {
            w.wake();
        }
    }
}

/// A running VM, and the answer it will give.
///
/// **Either wait for it or await it.** [`Vm::join`] blocks; the `Future` impl
/// does not, which is RFC-0007 §C8 criterion 13. Both take the answer from the
/// same slot, and ownership keeps them exclusive: `join` consumes the handle
/// and `.await` moves it.
///
/// **No executor is named here, deliberately** (D92). The adapter is between
/// `std::future::Future` and a thread, so this awaits under tokio, smol,
/// async-std or a bare `block_on` without linking any of them — and an
/// embedder already running one is not asked to link a second.
///
/// Dropping it detaches the thread rather than waiting, which is
/// `std::thread`'s behaviour and the honest one here: a host that blocked in
/// `Drop` would make an error path hang.
pub struct Vm<T> {
    inner: std::thread::JoinHandle<()>,
    state: Arc<Mutex<Shared<T>>>,
}

/// What a VM answers once: its value, or why there is none.
type Answer<T> = Result<T, String>;

impl<T> Vm<T> {
    /// Wait for this VM and take its answer.
    ///
    /// **A panicking thread is an error, not a panic here** (D37). Bund2 does
    /// not panic, so this is the path for a panic in an embedder's native or in
    /// a dependency — it names what happened instead of propagating.
    pub fn join(self) -> Answer<T> {
        let ended = self.inner.join();
        let taken = match self.state.lock() {
            Ok(mut g) => g.answer.take(),
            Err(_) => None,
        };
        match (taken, ended) {
            (Some(v), _) => Ok(v),
            (None, Err(_)) => Err("a VM thread ended by panicking; its answer is lost".to_string()),
            // Joined cleanly with no answer: either this VM was already
            // awaited, or the lock was poisoned by a panic inside it.
            (None, Ok(())) => Err(
                "a VM thread left no answer, which means it was already taken or a panic \
                 poisoned the slot it was in"
                    .to_string(),
            ),
        }
    }

    /// Whether this VM has finished, without waiting for it.
    pub fn finished(&self) -> bool {
        match self.state.lock() {
            Ok(g) => g.done,
            // A poisoned lock is only possible after a panic, and a panicked
            // thread has finished.
            Err(_) => true,
        }
    }
}

/// **Criterion 13: the façade does not block the executor.**
///
/// The VM runs on its own thread and this only *watches* it, so an executor
/// driving several of these makes progress on all of them. What would fail is
/// an implementation that ran `eval` inside `poll`.
impl<T> Future for Vm<T> {
    type Output = Answer<T>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let Ok(mut g) = self.state.lock() else {
            // D37: a poisoned lock is a broken invariant with no sensible
            // continuation, and it names itself rather than hanging.
            return Poll::Ready(Err(
                "a VM's answer slot is poisoned, so its answer cannot be read".to_string(),
            ));
        };
        if let Some(v) = g.answer.take() {
            return Poll::Ready(Ok(v));
        }
        if g.done {
            return Poll::Ready(Err(
                "a VM thread ended by panicking; its answer is lost".to_string()
            ));
        }
        // **Stored under the same lock the thread will take**, which is what
        // makes the wakeup impossible to lose. Replaced rather than kept: an
        // executor may poll a future with a different waker than last time,
        // and the old one would then be woken instead of the current task.
        g.waker = Some(cx.waker().clone());
        Poll::Pending
    }
}

impl Default for Host {
    fn default() -> Self {
        Self {
            limit: DEFAULT_LIMIT,
            live: Arc::new(AtomicUsize::new(0)),
            spawned: 0,
            threshold: None,
            options: bund2_runtime::HostOptions::default(),
        }
    }
}

impl Host {
    /// A host at D85's default ceiling.
    pub fn new() -> Self {
        Self::default()
    }

    /// A host at the owner's ceiling — **criterion 14**.
    ///
    /// Refuses zero, because a host that can hold no VM is a configuration
    /// error rather than an empty one, and refuses above
    /// [`DEFAULT_LIMIT`]`* 16` as a backstop: D85 found thousands prohibitive,
    /// and a four-digit limit set by accident should be refused where it is
    /// written rather than discovered as ~300 MB of word tables.
    pub fn with_limit(limit: usize) -> Result<Self, String> {
        if limit == 0 {
            return Err("a VM host needs room for at least one VM".to_string());
        }
        let ceiling = DEFAULT_LIMIT * 16;
        if limit > ceiling {
            return Err(format!(
                "a limit of {limit} VMs is beyond what D85 scoped: it measured ~75 KiB of word \
                 table per VM and chose tens, and scale is meant to come from processes rather \
                 than from VMs in one process. {ceiling} is the most this host will take."
            ));
        }
        Ok(Self {
            limit,
            live: Arc::new(AtomicUsize::new(0)),
            spawned: 0,
            threshold: None,
            options: bund2_runtime::HostOptions::default(),
        })
    }

    /// **The §S7 promotion threshold every VM this host spawns will use.**
    ///
    /// `None` is D74's shipped 1024, under which a short program compiles
    /// nothing (F139) — so a host meant to exercise the tier has to say so.
    /// It is a host-wide setting rather than a per-`spawn` argument because
    /// VMs that tiered at different thresholds would not be comparable, and
    /// comparing them is what criterion 10 does.
    pub fn with_jit_threshold(mut self, threshold: Option<u32>) -> Self {
        self.threshold = threshold;
        self
    }

    /// **The host options every VM this host spawns is built with** — D165.
    ///
    /// Code crosses the bus: a LAMBDA one VM sends runs wherever it is
    /// received, so a restriction the embedder put on one VM means nothing
    /// unless the VMs it spawns carry it too. Host-wide rather than per
    /// spawn, as the threshold is; D165 leaves a per-spawn form for when one
    /// is needed.
    ///
    /// **A clock set in `options` reaches every VM this host builds**
    /// (RFC-0026 §S8), as the restrictions do: an async host's VMs share its
    /// time.
    pub fn with_options(mut self, options: bund2_runtime::HostOptions) -> Self {
        self.options = options;
        self
    }

    /// How many VMs this host may hold, and how many it has spawned.
    pub fn limit(&self) -> usize {
        self.limit
    }

    /// How many VMs are **live** — spawned and not yet finished.
    ///
    /// This is what [`Host::with_limit`] caps, because it is what costs
    /// memory. A VM that has finished has given its word table back, so the
    /// slot is free whether or not anyone has joined it.
    pub fn live(&self) -> usize {
        self.live.load(Ordering::Acquire)
    }

    /// How many VMs this host has ever spawned. Reported for a diagnostic, not
    /// capped.
    pub fn spawned(&self) -> usize {
        self.spawned
    }

    /// **Spawn a VM and give it work.**
    ///
    /// The closure receives a `Runtime` built on the new thread, with the full
    /// vocabulary and — unless this build has no tier — a tier installed. It
    /// runs on a stack of [`bund2_runtime::EVAL_STACK`] bytes whose region and
    /// Tier 1 share are declared before the closure is called.
    ///
    /// `F: Send` and `T: Send` describe exactly what crosses: the work and the
    /// answer. The `Runtime` is neither.
    pub fn spawn<T, F>(&mut self, f: F) -> Result<Vm<T>, String>
    where
        F: FnOnce(&mut Runtime) -> T + Send + 'static,
        T: Send + 'static,
    {
        let live_now = self.live.load(Ordering::Acquire);
        if live_now >= self.limit {
            return Err(format!(
                "this host already has {live_now} live VMs, which is its limit of {}; D85 bounds \
                 the count deliberately, and the bound is on how many exist at once",
                self.limit
            ));
        }
        let threshold = self.threshold;
        let options = self.options;
        let state = Arc::new(Mutex::new(Shared {
            answer: None,
            waker: None,
            done: false,
        }));
        // **Counted before the thread starts, not inside it.** Incrementing on
        // the thread would let N spawns all pass the check above before any of
        // them had counted, which is the limit not holding.
        self.live.fetch_add(1, Ordering::AcqRel);
        let thread_state = Arc::clone(&state);
        let thread_live = Arc::clone(&self.live);
        let handle = bund2_runtime::vm_thread(format!("bund2-vm-{}", self.spawned))
            .spawn(move || {
                // Armed before the work, so it fires however the work ends.
                let finish = Finish {
                    state: Arc::clone(&thread_state),
                    live: thread_live,
                };
                // **First thing on the thread, before any `Interp` exists.**
                // Every `Interp` built here takes its floor from this region,
                // and a share declared after a floor was taken would not move
                // it.
                let mut rt = bund2_runtime::vm_on_this_thread(&options, threshold);
                let out = f(&mut rt);
                if let Ok(mut g) = thread_state.lock() {
                    g.answer = Some(out);
                }
                // Explicit, so the order — answer stored, word table freed,
                // then the slot given back and the waiter woken — is in the
                // code rather than in the scope's end. The `Runtime` goes
                // first: `live()` counts what exists, and a woken waiter may
                // spawn into the slot at once.
                drop(rt);
                drop(finish);
            })
            .map_err(|e| {
                // The slot was taken before the spawn; give it back.
                self.live.fetch_sub(1, Ordering::Release);
                format!("could not start a VM thread: {e}")
            })?;
        self.spawned += 1;
        Ok(Vm {
            inner: handle,
            state,
        })
    }
}

/// **A blocking executor, twenty lines, for the tests alone.**
///
/// Criterion 13 needs *an* executor to drive two façades, and D92 chose not to
/// link one. `std::task::Wake` makes a real `Waker` from an `Arc` with no
/// `unsafe`, which this crate forbids, so the test harness is a condvar and a
/// flag.
///
/// **It waits with a timeout on purpose.** A no-op waker would let these tests
/// pass by busy-polling even if `wake` were never called — which is exactly
/// the lost-wakeup bug the mutex in [`Shared`] exists to prevent. Waiting for
/// a real wake, and failing when none arrives, is what makes these tests
/// capable of catching it.
#[cfg(test)]
mod exec {
    use std::future::Future;
    use std::sync::{Arc, Condvar, Mutex};
    use std::task::{Context, Poll, Wake, Waker};
    use std::time::Duration;

    /// How long a test waits for a wake before calling it lost. Generous: this
    /// is a failure threshold, not a measurement.
    const PATIENCE: Duration = Duration::from_secs(10);

    pub struct Signal {
        woken: Mutex<bool>,
        cv: Condvar,
    }

    impl Signal {
        pub fn new() -> Arc<Self> {
            Arc::new(Self {
                woken: Mutex::new(false),
                cv: Condvar::new(),
            })
        }

        /// Block until woken, or report that nothing woke us.
        fn wait(&self) -> Result<(), String> {
            let Ok(mut g) = self.woken.lock() else {
                return Err("the signal is poisoned".to_string());
            };
            while !*g {
                let Ok((next, timed_out)) = self.cv.wait_timeout(g, PATIENCE) else {
                    return Err("the signal is poisoned".to_string());
                };
                if timed_out.timed_out() && !*next {
                    return Err(format!(
                        "no wake arrived in {PATIENCE:?}: a wakeup was lost, which is the \
                         window the answer slot's mutex exists to close"
                    ));
                }
                g = next;
            }
            *g = false;
            Ok(())
        }
    }

    impl Wake for Signal {
        fn wake(self: Arc<Self>) {
            self.wake_by_ref();
        }
        fn wake_by_ref(self: &Arc<Self>) {
            if let Ok(mut g) = self.woken.lock() {
                *g = true;
            }
            self.cv.notify_all();
        }
    }

    /// Drive one future to completion.
    pub fn block_on<F: Future>(f: F) -> Result<F::Output, String> {
        let signal = Signal::new();
        let waker = Waker::from(Arc::clone(&signal));
        let mut cx = Context::from_waker(&waker);
        let mut f = Box::pin(f);
        loop {
            if let Poll::Ready(v) = f.as_mut().poll(&mut cx) {
                return Ok(v);
            }
            signal.wait()?;
        }
    }

    /// **Drive two futures on one thread, round-robin** — criterion 13's
    /// actual shape. Returns the answers in the order the futures were given,
    /// and records which finished first, because "makes progress on both"
    /// means neither waited for the other.
    pub fn block_on_both<A, B>(
        a: impl Future<Output = A>,
        b: impl Future<Output = B>,
    ) -> Result<(A, B), String> {
        let signal = Signal::new();
        let waker = Waker::from(Arc::clone(&signal));
        let mut cx = Context::from_waker(&waker);
        let mut a = Box::pin(a);
        let mut b = Box::pin(b);
        let mut got_a = None;
        let mut got_b = None;
        while got_a.is_none() || got_b.is_none() {
            if got_a.is_none()
                && let Poll::Ready(v) = a.as_mut().poll(&mut cx)
            {
                got_a = Some(v);
                continue;
            }
            if got_b.is_none()
                && let Poll::Ready(v) = b.as_mut().poll(&mut cx)
            {
                got_b = Some(v);
                continue;
            }
            if got_a.is_none() && got_b.is_none() {
                signal.wait()?;
            }
        }
        match (got_a, got_b) {
            (Some(x), Some(y)) => Ok((x, y)),
            _ => Err("the loop left without both answers".to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every channel name here is unique to its test: `PIPES` is
    /// process-global, which is the property under test, so two tests sharing
    /// a name would share a queue.
    fn eval(rt: &mut Runtime, src: &str) -> Result<(), String> {
        rt.eval_str(src).map_err(|e| e.0)
    }

    /// **D91's missing magnitude: what one compiled body costs in memory.**
    ///
    /// D91 kept the per-`Interp` module on the measurement that N VMs compile
    /// one hot word N times. What that measurement does **not** give is whether
    /// N× matters: `JITModule` exposes no size, so a multiple without a unit is
    /// all the entry has.
    ///
    /// This takes the unit the only way available without a size accounting
    /// RFC-0005 §S4 does not have — **resident set size across a batch of
    /// distinct compiled bodies**, divided by the batch. JIT code is mapped and
    /// written, so it is resident; the figure includes the allocator's slack
    /// and Cranelift's own per-body bookkeeping, which is the right scope,
    /// because what D91 wants to know is what a VM costs rather than what the
    /// machine code weighs.
    ///
    /// **Ignored by default.** It is a measurement rather than an assertion:
    /// RSS is page-granular and this would be a flaky test. Run it on a quiet
    /// host with
    ///
    /// ```text
    /// BUND2_MEASURE_CODE_MEMORY=1 cargo test -p bund2-async \
    ///   --features bund2-runtime/jit code_memory -- --nocapture --ignored
    /// ```
    ///
    /// and record the figures in D91. A busy host does not bias RSS the way it
    /// biases a timing, but a concurrent compile moves the whole process's
    /// footprint, so F135's quiet-host rule is kept rather than argued about.
    #[test]
    #[ignore = "a measurement, not an assertion: run it on a quiet host, see D91"]
    fn one_compiled_bodys_code_memory() {
        if std::env::var_os("BUND2_MEASURE_CODE_MEMORY").is_none() {
            println!("set BUND2_MEASURE_CODE_MEMORY=1 to take this measurement");
            return;
        }
        /// Resident set size in KiB, from `ps`. macOS has no `/proc`, and a
        /// dependency for one number would be the wrong trade.
        fn rss_kib() -> Option<u64> {
            let out = std::process::Command::new("ps")
                .args(["-o", "rss=", "-p"])
                .arg(std::process::id().to_string())
                .output()
                .ok()?;
            String::from_utf8_lossy(&out.stdout).trim().parse().ok()
        }

        // **Distinct bodies, not one body N times.** The cache is keyed by the
        // body's `payload_key` (D42), so repeating one body would compile once
        // and measure nothing.
        const BATCH: usize = 200;
        // **Body size is a knob, because it is what distinguishes the two
        // explanations.** If the per-body figure is emitted machine code it
        // rises with the body; if it is per-module page granularity it does
        // not. `BUND2_MEASURE_BODY_OPS` repeats the inner work.
        let ops: usize = std::env::var("BUND2_MEASURE_BODY_OPS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1);
        let program: String = (0..BATCH)
            .map(|i| {
                let work = "1 2 + drop ".repeat(ops);
                format!(":hot{i} {{ {i} 2 + noop drop {work} }} register\n")
            })
            .collect();
        let calls: String = (0..BATCH).map(|i| format!("hot{i}\n")).collect();

        let mut host = Host::new().with_jit_threshold(Some(1));
        let vm = host
            .spawn(move |rt| {
                rt.eval_str(&program).map_err(|e| e.0)?;
                let before = rss_kib();
                // Twice, so each body is compiled and then entered.
                rt.eval_str(&calls).map_err(|e| e.0)?;
                rt.eval_str(&calls).map_err(|e| e.0)?;
                let after = rss_kib();
                Ok::<_, String>((before, after, rt.compiled_bodies(), rt.compiled_entries()))
            })
            .expect("spawns");

        let (before, after, bodies, entries) = vm.join().expect("join").expect("ran");
        let compiled = bodies.unwrap_or(0);
        println!(
            "D91 magnitude: ops={ops} compiled {compiled} bodies, entered {entries:?}; \
             RSS {before:?} KiB -> {after:?} KiB"
        );
        if let (Some(a), Some(b)) = (before, after) {
            let delta = b.saturating_sub(a);
            println!(
                "D91 magnitude: delta {delta} KiB over {compiled} bodies = {:.2} KiB per body",
                if compiled == 0 {
                    0.0
                } else {
                    delta as f64 / compiled as f64
                }
            );
            println!(
                "D91 magnitude: at D85's 64 VMs that is ~{:.1} MiB if every VM compiles all {compiled}",
                (delta as f64 * 64.0) / 1024.0
            );
        }
        // The one thing worth asserting: the batch really did compile, or the
        // figures above are measuring an interpreter.
        assert!(
            compiled >= BATCH / 2,
            "only {compiled} of {BATCH} bodies compiled, so the RSS delta is not code memory"
        );
    }

    /// **D91's cost, measured and then pinned.**
    ///
    /// Research §2.6 says the per-VM `JITModule` is "Bad" under concurrency —
    /// "every thread recompiles the same hot words… N threads means N× the
    /// unbounded growth" — and D91 carries the decision about whether to share
    /// a compile service instead. **Until now that was an argument; the host
    /// makes it a number.**
    ///
    /// Measured 2026-10-03 at threshold 1, one hot word, 64 evaluations each:
    ///
    /// | VMs | bodies compiled | compiled entries |
    /// |---|---|---|
    /// | 1 | 1 | 63 |
    /// | 2 | 2 | 126 |
    /// | 4 | 4 | 252 |
    /// | 8 | 8 | 504 |
    ///
    /// **Exactly linear, exactly as the research predicted.** Each VM compiles
    /// the one body once and then enters it 63 times, so the duplicated work
    /// is the compilation and not the running.
    ///
    /// This test asserts that rather than printing it, so the N× is **pinned**:
    /// if a future change shares compiled code across VMs this fails, and D91
    /// is then a decision being taken rather than a behaviour that drifted.
    #[test]
    fn n_vms_each_compile_the_same_hot_word_which_is_d91s_cost() {
        const BODY: &str = ":hot { 1 2 + noop drop } register\n";
        for n in [1usize, 2, 4, 8] {
            let mut host = Host::with_limit(n)
                .expect("limit")
                .with_jit_threshold(Some(1));
            let vms: Vec<_> = (0..n)
                .map(|_| {
                    host.spawn(|rt| {
                        rt.eval_str(BODY).map_err(|e| e.0)?;
                        for _ in 0..64 {
                            rt.eval_str("hot").map_err(|e| e.0)?;
                        }
                        Ok::<_, String>((rt.compiled_bodies(), rt.compiled_entries()))
                    })
                    .expect("spawns")
                })
                .collect();
            let got: Vec<_> = vms
                .into_iter()
                .map(|v| v.join().expect("join").expect("ran"))
                .collect();

            // Without a tier there is nothing to count, and the claim is
            // vacuous rather than false — so the assertion is made only in a
            // build that has one.
            if got.iter().all(|(b, _)| b.is_none()) {
                continue;
            }
            let bodies: usize = got.iter().filter_map(|(b, _)| *b).sum();
            assert_eq!(
                bodies, n,
                "N VMs must compile the one hot body N times — D91's cost. If this \
                 now reads 1, compiled code is being shared across VMs and D91 \
                 needs to have been decided: {got:?}"
            );
            for (i, (b, e)) in got.iter().enumerate() {
                assert_eq!(*b, Some(1), "VM {i} compiled {b:?} bodies, not one");
                assert!(
                    e.unwrap_or(0) > 0,
                    "VM {i} compiled a body and entered none, so its share was not \
                     declared"
                );
            }
        }
    }

    /// **§C8 criterion 14: the count is bounded.**
    ///
    /// A host that spawned on demand with no ceiling would turn D85's
    /// measurement into a comment, so the refusals are the subject.
    #[test]
    fn the_vm_count_is_bounded_and_the_bound_is_the_owners() {
        assert_eq!(Host::new().limit(), DEFAULT_LIMIT, "D85's tens");

        // **The two VMs are held live, which is what makes the refusal
        // deterministic.** The cap is on VMs that exist *at once*, so two
        // trivial closures would very likely have finished and freed their
        // slots before the third spawn was attempted — and the test would
        // pass or fail depending on scheduling. The barrier is three-way:
        // neither VM can finish until this thread has also arrived, which is
        // after the refusal below.
        let gate = Arc::new(std::sync::Barrier::new(3));
        let mut two = Host::with_limit(2).expect("two is a limit");
        let g1 = Arc::clone(&gate);
        let a = two.spawn(move |_| {
            g1.wait();
            1u8
        });
        let g2 = Arc::clone(&gate);
        let b = two.spawn(move |_| {
            g2.wait();
            2u8
        });
        let a = a.expect("first");
        let b = b.expect("second");
        assert_eq!(two.live(), 2, "both are live, because both are waiting");

        let refused = two.spawn(|_| 3u8).err().expect("the third is refused");
        assert!(refused.contains("limit of 2"), "{refused}");

        gate.wait();
        assert_eq!(a.join().expect("a"), 1);
        assert_eq!(b.join().expect("b"), 2);

        // **And the slots come back**, which the lifetime cap this replaced
        // would not have done: a host that retired after its Nth VM would die
        // under any long-running embedder.
        let third = two.spawn(|_| 3u8).expect("a slot was freed");
        assert_eq!(third.join().expect("c"), 3);
        assert_eq!(
            two.spawned(),
            3,
            "three over the host's life, two at a time"
        );

        assert!(
            Host::with_limit(0).is_err(),
            "a host with room for no VM is a configuration error"
        );
        let far = Host::with_limit(DEFAULT_LIMIT * 16 + 1)
            .err()
            .expect("beyond D85's scope");
        assert!(far.contains("D85"), "the refusal must say why: {far}");
    }

    /// **§C8 criterion 10: every thread declares its own Tier 1 share.**
    ///
    /// Asserted **per thread, not in aggregate**. A sum over threads would be
    /// satisfied by one thread compiling and the rest declining at entry,
    /// which is the exact failure criterion 18 and `compiled_entries` exist to
    /// catch: a thread with no share puts the Tier 1 floor above its own stack
    /// top, so every compiled body declines while every figure reports
    /// success.
    ///
    /// **Without the `jit` feature there is no tier and `compiled_entries`
    /// answers `None` on every thread** — the shape §D6 relies on too. So the
    /// region is checked a second way, in every build: a thread nobody
    /// declared assumes `ASSUMED_BUDGET` below its construction point, a
    /// declared one has the whole region, and the difference is a depth. The
    /// test first finds a depth of native recursion that an undeclared thread
    /// of the same size refuses, then requires every VM to complete it.
    /// (RFC-0007's review of 2026-10-14, B4: until then this comment promised
    /// the check and the test did not make it.)
    #[test]
    fn every_vm_thread_declares_its_own_region_and_share() {
        const BODY: &str = ":w { 1 2 + noop drop } register\n";
        // A word that calls itself through `times`, which spends Rust stack
        // at every level: `xtask depth`'s `loop` axis, F85's shape.
        const DOWN: &str = ":Down { 1 swap - dup 0 != { 1 { drop Down } times } ?true } register\n";
        let refused = std::thread::Builder::new()
            .stack_size(bund2_runtime::EVAL_STACK)
            .spawn(|| {
                // No `declare_region`: the floor is the assumed budget.
                let mut depth = 16usize;
                while depth <= 1 << 16 {
                    let mut rt = Runtime::with_threshold(None);
                    if eval(&mut rt, DOWN).is_err() {
                        return None;
                    }
                    if eval(&mut rt, &format!("{depth} Down")).is_err() {
                        return Some(depth);
                    }
                    depth *= 2;
                }
                None
            })
            .expect("the probe thread starts")
            .join()
            .expect("the probe thread joins")
            .expect("an undeclared thread refuses some depth below 65536");
        // **Threshold 1, so the tier actually acts.** At D74's shipped 1024 a
        // four-iteration body compiles nothing and `compiled_entries` reads
        // `Some(0)` on every thread — which is what this test first did, and
        // it would have passed for the wrong reason had the assertion been
        // written as "not an error" rather than "> 0".
        let mut host = Host::with_limit(4)
            .expect("four")
            .with_jit_threshold(Some(1));
        let vms: Vec<_> = (0..4)
            .map(|_| {
                host.spawn(move |rt| {
                    if eval(rt, BODY).is_err() {
                        return Err("the setup body did not register".to_string());
                    }
                    for _ in 0..4 {
                        eval(rt, "w")?;
                    }
                    // The depth the undeclared thread refused, which only a
                    // declared region has room for.
                    eval(rt, DOWN)?;
                    let deep = eval(rt, &format!("{refused} Down"));
                    Ok((rt.compiled_entries(), rt.jit_threshold(), deep))
                })
                .expect("spawns")
            })
            .collect();

        let answers: Vec<_> = vms
            .into_iter()
            .map(|v| v.join().expect("joins").expect("ran"))
            .collect();
        assert_eq!(answers.len(), 4);
        for (i, (entries, threshold, deep)) in answers.iter().enumerate() {
            assert!(
                deep.is_ok(),
                "VM {i} refused a depth of {refused}, which an undeclared thread \
                 refuses, so its region was not declared: {deep:?}"
            );
            match threshold {
                // A build with a tier: every thread must have *entered*
                // compiled code, not merely compiled it — and every one, which
                // is what makes this per-thread rather than a sum.
                Some(_) => assert!(
                    entries.unwrap_or(0) > 0,
                    "VM {i} entered no compiled body, so its share was not declared: {entries:?}"
                ),
                // No tier in this build: `None` everywhere, uniformly.
                None => assert_eq!(
                    *entries, None,
                    "VM {i} reported a tier in a build that has none"
                ),
            }
        }
    }

    /// **D165: a spawned VM runs under the host's options.** A host built
    /// with `noeval` gives every VM the stub `bund.eval` the flag gives the
    /// CLI; a host built without gives the real word.
    #[test]
    fn a_spawned_vm_runs_under_the_hosts_options() {
        let mut plain = Host::with_limit(1).expect("one");
        let ran = plain
            .spawn(|rt| eval(rt, r#""1 2 +" bund.eval"#))
            .expect("spawns")
            .join()
            .expect("joins");
        assert!(ran.is_ok(), "no restriction by default: {ran:?}");

        let mut restricted =
            Host::with_limit(1)
                .expect("one")
                .with_options(bund2_runtime::HostOptions {
                    noeval: true,
                    ..bund2_runtime::HostOptions::default()
                });
        let refused = restricted
            .spawn(|rt| eval(rt, r#""1 2 +" bund.eval"#))
            .expect("spawns")
            .join()
            .expect("joins");
        assert!(
            refused
                .as_ref()
                .is_err_and(|e| e.contains("bund EVAL functions disabled with --noeval")),
            "the host's noeval reached the VM: {refused:?}"
        );
    }

    /// **§C8 criterion 11: a value sent on one VM is received on another.**
    ///
    /// This is the first test the bus has had of being a bus. Criteria 1 and 2
    /// exercise `send`/`recv` inside one VM — the reference's own shape, "a
    /// queue from a VM to itself" — so neither could fail if `PIPES` were
    /// per-VM. This one can.
    #[test]
    fn a_value_crosses_from_one_vm_to_another() {
        let mut host = Host::with_limit(2).expect("two");

        let sender = host
            .spawn(|rt| eval(rt, r#""x_cross" 4242 send.quick"#))
            .expect("sender spawns");
        sender.join().expect("joins").expect("sends");

        // A separate VM, on a separate thread, with its own word table and its
        // own `Rc`s — and the value arrives all the same, because what crossed
        // was bytes.
        let receiver = host
            .spawn(|rt| {
                eval(rt, r#""x_cross" recv"#)?;
                use bund2_api::Vm as _;
                Ok::<_, String>(rt.interp.snapshot().first().and_then(|v| v.as_int()))
            })
            .expect("receiver spawns");

        assert_eq!(
            receiver.join().expect("joins").expect("receives"),
            Some(4242),
            "the value did not cross, so PIPES is not shared"
        );
    }

    /// **§C8 criterion 12: `bus.data` is advisory across threads, and the race
    /// is asserted rather than fixed.**
    ///
    /// `ensure_bus` releases the lock before the caller acts, so under several
    /// VMs a `true` answer may be followed by `NODATA`. Two VMs race for one
    /// value: both are allowed to see `true`, exactly one gets the value, and
    /// the other gets `NODATA` **without erroring** — because `bus.data`
    /// created the channel, so the absent-channel arm cannot fire.
    ///
    /// Preventing this would mean a `bus.data`/`recv` pair the reference does
    /// not have, which is new behaviour and a deviation. The corpus's own
    /// `internal_bus_demo.bund` is a `bus.data`-guarded drain loop that is
    /// correct only because it has one VM.
    ///
    /// **The interleaving is forced, not hoped for** — RFC-0007's review of
    /// 2026-10-14, B4. Without it the asserted outcome is also that of two
    /// racers running one after the other. A barrier holds both between
    /// `bus.data` and `recv`, so both have asked before either takes, and
    /// both answers are asserted `true`.
    #[test]
    fn bus_data_is_advisory_once_there_is_more_than_one_vm() {
        let mut host = Host::with_limit(3).expect("three");
        host.spawn(|rt| eval(rt, r#""x_race" 7 send.quick"#))
            .expect("priming spawns")
            .join()
            .expect("joins")
            .expect("primes");

        let both_asked = std::sync::Arc::new(std::sync::Barrier::new(2));
        let racers: Vec<_> = (0..2)
            .map(|_| {
                let both_asked = std::sync::Arc::clone(&both_asked);
                host.spawn(move |rt| {
                    eval(rt, r#""x_race" bus.data"#)?;
                    both_asked.wait();
                    eval(rt, r#""x_race" recv"#)?;
                    use bund2_api::Vm as _;
                    let s = rt.interp.snapshot();
                    Ok::<_, String>((
                        s.first().and_then(|v| match v.unboxed() {
                            bund2_value::BundValue::Bool(b, _) => Some(*b),
                            _ => None,
                        }),
                        s.last()
                            .map(|v| v.dt() == bund2_value::NODATA)
                            .unwrap_or(false),
                    ))
                })
                .expect("racer spawns")
            })
            .collect();

        let answers: Vec<(Option<bool>, bool)> = racers
            .into_iter()
            .map(|v| v.join().expect("joins").expect("no error, whichever lost"))
            .collect();
        // Both asked before either took, so both were told there was data.
        assert!(
            answers.iter().all(|(asked, _)| *asked == Some(true)),
            "both racers saw `true` before either received: {answers:?}"
        );
        let nodata: Vec<bool> = answers.iter().map(|(_, n)| *n).collect();

        // Exactly one value existed, so exactly one racer got it. Neither
        // errored: that is what makes the race tolerable rather than a bug.
        assert_eq!(
            nodata.iter().filter(|got_nodata| **got_nodata).count(),
            1,
            "one racer must take the value and the other must get NODATA: {nodata:?}"
        );
    }
}

#[cfg(test)]
mod facade_tests {
    use super::exec::{block_on, block_on_both};
    use super::*;

    /// **§C8 criterion 13: the façade does not block the executor.**
    ///
    /// Two VMs, driven round-robin on one thread. Each sends a value and
    /// receives the other's, so **neither can finish until both have run** —
    /// which is what makes this a test of concurrency rather than of two
    /// sequential awaits. An implementation that ran `eval` inside `poll`
    /// would deadlock here: the first poll would block forever waiting for a
    /// value the second VM had not been polled to send.
    ///
    /// **Each VM creates its own inbox before reading it, with `bus.data`.**
    /// The first version of this test did not, and failed intermittently with
    /// `RECV returns error bus::internal::pipe no pipe: x_pong` — the
    /// absent-channel arm, reached because a VM got to its `recv` before the
    /// other VM's `send` had created the channel. Under one VM the program
    /// order settles that; under several there is no order to rely on.
    ///
    /// So `bus.data`'s side effect — it creates the channel it reports on — is
    /// **what makes a cross-VM rendezvous expressible at all**, and it is the
    /// only word that creates a channel without sending to it. The reference's
    /// own drain loop opens with `bus.data` for its own reasons; this is a
    /// second, sharper reason to.
    #[test]
    fn an_executor_driving_two_vms_makes_progress_on_both() {
        let mut host = Host::with_limit(2).expect("two");

        let ping = host
            .spawn(|rt| {
                // Create my own inbox first: a `recv` on a channel nothing
                // has created is an error, not NODATA.
                rt.eval_str(r#""x_ping" bus.data drop"#).map_err(|e| e.0)?;
                rt.eval_str(r#""x_pong" 1 send.quick"#).map_err(|e| e.0)?;
                // Spin until the other VM's value arrives. A VM that was only
                // reached after the first had completed would never see it.
                for _ in 0..10_000 {
                    rt.eval_str(r#""x_ping" recv"#).map_err(|e| e.0)?;
                    use bund2_api::Vm as _;
                    if let Some(v) = rt.interp.snapshot().last()
                        && v.dt() != bund2_value::NODATA
                    {
                        return Ok::<_, String>(v.as_int());
                    }
                    std::thread::yield_now();
                }
                Err("the other VM never sent".to_string())
            })
            .expect("ping spawns");

        let pong = host
            .spawn(|rt| {
                rt.eval_str(r#""x_pong" bus.data drop"#).map_err(|e| e.0)?;
                rt.eval_str(r#""x_ping" 2 send.quick"#).map_err(|e| e.0)?;
                for _ in 0..10_000 {
                    rt.eval_str(r#""x_pong" recv"#).map_err(|e| e.0)?;
                    use bund2_api::Vm as _;
                    if let Some(v) = rt.interp.snapshot().last()
                        && v.dt() != bund2_value::NODATA
                    {
                        return Ok::<_, String>(v.as_int());
                    }
                    std::thread::yield_now();
                }
                Err("the other VM never sent".to_string())
            })
            .expect("pong spawns");

        let (a, b) = block_on_both(ping, pong).expect("the executor was driven");
        assert_eq!(a.expect("ping joined").expect("ping ran"), Some(2));
        assert_eq!(b.expect("pong joined").expect("pong ran"), Some(1));
    }

    /// **The answer arrives through the future, not only through `join`.**
    #[test]
    fn a_vm_can_be_awaited_for_its_answer() {
        let mut host = Host::new();
        let vm = host.spawn(|_| 99u32).expect("spawns");
        assert_eq!(block_on(vm).expect("driven").expect("answered"), 99);
    }

    /// **The lost-wakeup race, run from the other side.**
    ///
    /// The VM is given no work at all, so it finishes at once — almost
    /// certainly *before* the first poll. That is the half of the window where
    /// the poll must find the answer already present rather than storing a
    /// waker nobody will ever call. Repeated, because it is a race and one
    /// pass proves little.
    #[test]
    fn a_vm_that_finishes_before_the_first_poll_is_still_answered() {
        let mut host = Host::with_limit(8).expect("eight");
        for i in 0..32u32 {
            let vm = host.spawn(move |_| i).expect("spawns");
            // No sleep and no yield: whichever order this lands in, the answer
            // must arrive. The executor's wait has a timeout, so a lost wakeup
            // fails the test instead of hanging it.
            assert_eq!(block_on(vm).expect("driven").expect("answered"), i);
        }
    }

    /// **The other half of the window**: the VM is held until after the first
    /// poll has stored its waker, so the answer can only arrive by `wake`.
    /// With a no-op waker and a busy-poll loop this test would pass even if
    /// `wake` were never called; with the condvar executor it cannot.
    #[test]
    fn a_vm_that_finishes_after_the_first_poll_wakes_its_waiter() {
        let gate = Arc::new(std::sync::Barrier::new(2));
        let mut host = Host::new();
        let theirs = Arc::clone(&gate);
        let vm = host
            .spawn(move |_| {
                theirs.wait();
                55u32
            })
            .expect("spawns");

        // Release the VM from another thread, after a delay long enough that
        // the poll below has certainly run and parked.
        let opener = Arc::clone(&gate);
        let _ = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(50));
            opener.wait();
        });

        assert_eq!(block_on(vm).expect("driven").expect("answered"), 55);
    }

    /// **A panicking VM resolves rather than hanging.** The `Drop` guard marks
    /// it done and wakes the waiter on the unwind, so the future completes
    /// with an error — D37's reasoning applied to a thread boundary.
    ///
    /// **The unwind is started with `resume_unwind`, which runs no panic
    /// hook.** A `panic!` runs the process's hook before unwinding, and with
    /// `RUST_BACKTRACE=1` the default hook resolves a backtrace of the whole
    /// test binary, cold for many seconds, while holding the hook's lock. The
    /// first native call on any other thread installs `catch_panic`'s quiet
    /// hook (`bund2_api::catch_panic`) and so waits on that lock: the
    /// ping-pong test beside this one stalled past the executor's patience,
    /// and this one did too, its guard not reached until the hook returned.
    /// What is under test is the guard on the unwind, which is the same
    /// either way.
    #[test]
    fn a_panicking_vm_resolves_as_an_error_rather_than_hanging() {
        let mut host = Host::new();
        let vm: Vm<u32> = host
            .spawn(|_| std::panic::resume_unwind(Box::new("a dependency gave up")))
            .expect("spawns");
        let e = block_on(vm)
            .expect("the executor was driven")
            .expect_err("a panic is not an answer");
        assert!(e.contains("panicking"), "{e}");
    }

    /// **The host slot is returned even when the VM panics.** Otherwise a
    /// crash would permanently shrink the host, which D85's bound would then
    /// be measuring the wrong thing.
    #[test]
    fn a_panicking_vm_gives_its_slot_back() {
        let mut host = Host::with_limit(1).expect("one");
        let vm: Vm<u32> = host
            // No hook, as above.
            .spawn(|_| std::panic::resume_unwind(Box::new("again")))
            .expect("spawns");
        let _ = vm.join();
        // The slot is free, so a one-VM host can spawn again.
        let ok = host.spawn(|_| 1u32).expect("the slot came back");
        assert_eq!(ok.join().expect("joined"), 1);
        assert_eq!(host.spawned(), 2, "two were spawned over the host's life");
    }
}
