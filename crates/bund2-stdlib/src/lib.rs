//! The standard library: native words, effects, and JIT lowerings.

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

mod pull;
/// What a `.` suffix means — three shapes, none of them the default.
pub(crate) mod wb;

/// Whether this build carries `string.grok` — D40's feature gate.
///
/// A constant here because the feature is this crate's: a crate that depends
/// on this one cannot ask `cfg!(feature = "grok")` and get a true answer.
pub const GROK_BUILT_IN: bool = cfg!(feature = "grok");

/// Whether this build carries the `smysl.` words — RFC-0014's feature gate,
/// asked by `features_built_in` for the reason `GROK_BUILT_IN` is.
pub const SMYSL_BUILT_IN: bool = cfg!(feature = "smysl");

/// Whether this build carries RFC-0014 Phase 2's model words, and which of
/// SMYSL's mappers it drives (§P2), asked by `features_built_in` for the
/// reason `GROK_BUILT_IN` is. A mapper is named by its feature's name.
pub const SMYSL_MODEL_BUILT_IN: bool = cfg!(feature = "smysl-model");
pub const SMYSL_MAPPERS_BUILT_IN: [(&str, bool); 5] = [
    ("smysl-ollama", cfg!(feature = "smysl-ollama")),
    ("smysl-anthropic", cfg!(feature = "smysl-anthropic")),
    ("smysl-openai", cfg!(feature = "smysl-openai")),
    ("smysl-gemini", cfg!(feature = "smysl-gemini")),
    ("smysl-deepseek", cfg!(feature = "smysl-deepseek")),
];

pub mod stack;

/// The `smysl.` words (RFC-0014), only under the `smysl` feature (§S1).
#[cfg(feature = "smysl")]
pub mod smysl;

pub mod console;
pub mod console_effects;
pub mod console_text;
pub mod forecast;

pub mod logic;

pub mod values;

pub mod math;

pub mod control;

pub mod conditional;

pub mod seq;

pub mod oop;

/// The specialised arms Bund2 publishes — RFC-0005 §S6.
pub mod fragments;
pub mod library;
/// `bund/string`'s library group, and every `.`-suffixed sibling.
pub mod library_string;
/// The natives promotion may cross, as registration ids — D48's list read as a
/// table, beside §S6's fragments. D68 needs both: which calls may be inlined,
/// and which may be crossed.
pub mod promotable;
/// The Porter stemmer `string.tokenize.stemmed` needs, written out rather than
/// brought in -- see the module's own note for why, and for what verifies it.
mod stem;

pub mod check;
// RFC-0004 §S1: the workbench half of the natives' effects.
pub mod bench;

pub mod graph;
// Graph algorithms of Bund2's own, over the same MAP (D192).
pub mod graph_algorithms;

pub mod singles;

pub mod sysinfo;

pub mod json;

pub mod sort;

pub mod convert;

pub mod report;
// Script arguments, the filesystem, the clock, the process title, `io.graph`.
pub mod host;
mod http;
// `fs.cd` and `env.*`: the VM's directory and environment (RFC-0025 §S2).
pub mod os;
// The filesystem and path words (RFC-0025 §S6).
pub mod files;
// `filter`, `pipe` and `pipe.bound`: pipes a LIST at a time (RFC-0025 §S5).
pub mod pipes;
// `string.style`, `console.table`, `term.*`, `eprint`, `eprintln`
// (RFC-0025 §S7).
pub mod decor;
// `proc.*`: running programs without a shell (RFC-0025 §S3).
pub mod proc;
// The instant as a number, the clocks, RFC 3339 (RFC-0026 §S3).
pub mod time;
// Ids, random integers and strings, and `generator`.
pub mod random;
// `input`, `input*`, `password`, `bund.prompt`, `io.banner`, the host table.
/// `io.banner`'s font, drawn here and not by the GPL crate the reference
/// uses (D152).
mod banner;
pub mod terminal;
// `csv`, the data-file conditional.
pub mod data;
// The world file: `save.model` and `load.model`.
pub mod world;
// The local bus: `send`, `recv`, `bus.data` (D87).
pub mod bus;
// The program's own logging: the five `log.*` words (D90).
pub mod logging;
// `math.normalize`, `math.smoothing`, `seq.asc`/`seq.desc`, and the series
// reader they share.
pub mod series;
// base64, `unique` and `pull.workbench`.
pub mod encoding;
// Logic programming, a family of Bund2's own (RFC-0013, D226); the crate's
// first subdirectory.
pub mod kb;
// Biomathematics and genetics, a family of Bund2's own (RFC-0015, D250).
pub mod biomath;

/// Run a line of Bund source in `vm`, value by value, as `bund.eval` does
/// (`reference/Bund/src/stdlib/helpers/eval.rs:7-37`).
///
/// Public for the embedder: an interpreter has no parser of its own, so the
/// line a debugger's console is handed at a stop is run through this
/// (RFC-0008 §W2).
///
/// **The failure is the word's own, without `bund.eval`'s frame around it.**
/// `eval_source` prefixes the reference's `Attempt to evaluate value …`, which
/// carries the raw rendering of the value; that is `bund.eval`'s contract and
/// noise at a prompt where the person has just typed the line.
///
/// **It ends with the line and a caret under the term that failed** —
/// RFC-0003 §S5 at the console, where the place is the one thing the person
/// can act on. The line's lambdas are placed under the name `console`, so a
/// frame of one says where in the line it was written.
pub fn eval_line(vm: &mut dyn bund2_api::Vm, src: &str) -> Result<(), bund2_api::Error> {
    let terms = bund2_syntax::parse(src).map_err(|e| bund2_api::Error(e.render(src)))?;
    let lowered = bund2_syntax::lower_with_spans(&terms, src.len());
    vm.note_positions("console", src, &lowered.body_places());
    for (i, word) in lowered.values.iter().enumerate() {
        if word.dt() == bund2_value::NONE {
            continue;
        }
        if word.dt() == bund2_value::EXIT {
            break;
        }
        vm.apply(word.clone())
            .map_err(|e| match lowered.span_of(i) {
                Some(span) => bund2_api::Error(format!("{}\n{}", e.0, caret(src, span))),
                None => e,
            })?;
    }
    Ok(())
}

/// The line `span` starts on, and a caret under the span: what a console
/// shows beneath a failure.
fn caret(src: &str, span: bund2_syntax::Span) -> String {
    let start = span.start.min(src.len());
    let line_start = src
        .get(..start)
        .and_then(|b| b.rfind('\n'))
        .map_or(0, |i| i + 1);
    let line = src
        .get(line_start..)
        .and_then(|rest| rest.lines().next())
        .unwrap_or_default();
    let pad = src.get(line_start..start).map_or(0, |b| b.chars().count());
    let width = src
        .get(start..span.end.clamp(start, src.len()))
        .map_or(1, |t| t.chars().count().max(1));
    format!("  {line}\n  {}{}", " ".repeat(pad), "^".repeat(width))
}

/// Register everything this crate provides.
pub fn register_all(r: &mut bund2_api::Registry) {
    register_all_with(r, &host::HostOptions::default());
}

/// Register every word, with the host words set up as `opts` says: under
/// `--noio` the I/O words are registered as stubs that fail, as the reference
/// does.
pub fn register_all_with(r: &mut bund2_api::Registry, opts: &host::HostOptions) {
    host::register(r, opts);
    os::register(r, opts);
    files::register(r, opts);
    proc::register(r, opts);
    time::register(r);
    random::register(r);
    terminal::register(r, opts);
    data::register(r, opts);
    world::register(r, opts);
    bus::register(r, opts);
    logging::register(r);
    series::register(r);
    encoding::register(r);
    stack::register(r);
    console::register(r);
    console_text::register(r);
    console_effects::register(r);
    forecast::register(r);
    logic::register(r);
    values::register_words(r);
    math::register(r);
    control::register(r);
    conditional::register(r);
    seq::register(r);
    pipes::register(r);
    decor::register(r, opts);
    oop::register(r);
    convert::register_words(r);
    sort::register(r);
    json::register(r);
    sysinfo::register(r);
    singles::register(r);
    graph::register(r);
    graph_algorithms::register(r);
    library::register(r);
    library_string::register(r);
    kb::register(r);
    biomath::register(r);
    #[cfg(feature = "smysl")]
    smysl::register(r, opts);
    // After `singles`, which registers `bund.eval-file`, and before
    // `--noeval`'s stubs, whose message wins when both flags are set (D132).
    if opts.noio {
        host::register_noio_fetch_stubs(r);
    }
    // Last of all, so the stubs replace `bund.eval`, which `singles`
    // registers above, and `use`.
    if opts.noeval {
        host::register_noeval_stubs(r);
    }
    // After every registration and stub, so each is declared.
    bench::declare(r);
}

/// **What RFC-0005 §S5's promotion trusts about natives, checked rather than
/// assumed** — criteria 24 and 25.
///
/// Promotion keeps values in registers across a call to a native whose effect
/// is a fixed pair, so two things about every native must hold: a fixed effect
/// never hides a body the native runs, and no native reports at `Error`
/// severity mid-body, where a snapshot would read a short stack (D45). Both
/// were conventions until the eighth review found the first one broken
/// (`execute.`, F87). These tests turn them into properties.
#[cfg(test)]
mod honesty_tests {
    use bund2_api::Vm as _;
    use bund2_interp::Interp;
    use bund2_value::BundValue;

    /// **Criterion 24.** Run every native with a fixed effect against a stack
    /// *and* a workbench of lambdas, and assert no body starts. `entry_log`
    /// records every frame push (D42), so a native that runs its operand —
    /// through `eval_lambda`, `tail_lambda`, `scoped_call` or `apply` — shows
    /// up there whatever path it took. A word that is honest about running a
    /// body declares `StackEffect::opaque` and is skipped.
    ///
    /// Operands are lambdas only: a string would be a file name to half the
    /// library. So a native that runs a body only when handed something else
    /// is not caught here. `object` was one: it runs a class's `.init` and
    /// needs a registered class name to get there (F91). The corpus audit
    /// below catches what the programs reach, and this one covers the words
    /// they never call.
    #[test]
    fn no_fixed_effect_native_runs_a_body() {
        let mut probe = Interp::new();
        crate::register_all(&mut probe.registry);
        let body = bund2_syntax::compile("{ 1 }")
            .expect("compiles")
            .into_iter()
            .next()
            .expect("one value");
        let mut offenders = Vec::new();
        for (name, e) in probe.registry.declared_effects() {
            if e.opaque {
                continue;
            }
            let mut i = Interp::new();
            crate::register_all(&mut i.registry);
            for _ in 0..usize::from(e.consumes) + 2 {
                i.push(body.clone());
                i.push_workbench(body.clone());
            }
            i.entry_log = Some(Vec::new());
            // Failing is fine — most natives refuse a lambda. Running one is not.
            let _ = i.eval(&[BundValue::call(name.as_str())]);
            if i.entry_log.take().is_some_and(|log| !log.is_empty()) {
                offenders.push(name);
            }
        }
        assert!(
            offenders.is_empty(),
            "declared a fixed effect but ran a body: {offenders:?}"
        );
    }

    /// **F158: this crate reads the terminal in two functions and in no
    /// other.** `Terminal::line` and `secret`, both in `terminal.rs`, and both
    /// answering without touching standard input under this test build.
    ///
    /// This is the enforcement the earlier rule lacked. "Give `cargo test` a
    /// closed stdin" was true, written down after F141, and not checked by
    /// anything — and four test binaries were later found blocked on exactly
    /// the read it warned about. A reader added here that bypasses the two
    /// helpers would reintroduce that hang, silently, for whoever next runs
    /// the suite with a live stdin; this test fails first.
    ///
    /// A source scan, cut at each file's test module as its siblings are.
    /// `stdin().is_terminal()` is a question about the stream, not a read,
    /// and is not counted.
    /// Three spellings are looked for, which between them are every way this
    /// crate has ever reached standard input: `rustyline`'s read, `yapp`'s,
    /// and the standard library's handle.
    #[test]
    fn every_terminal_read_goes_through_the_two_helpers() {
        const READERS: [&str; 2] = ["terminal.rs: line", "terminal.rs: secret"];
        const READS_AT: [&str; 3] = [".readline(", "read_password", "stdin()"];
        const QUALIFIERS: [&str; 5] = ["pub", "const", "unsafe", "async", "extern"];
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut found = std::collections::BTreeSet::new();
        let mut dirs = vec![src.clone()];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(&dir).expect("dir reads") {
                let path = entry.expect("entry").path();
                if path.is_dir() {
                    dirs.push(path);
                    continue;
                }
                if path.extension().is_none_or(|x| x != "rs") {
                    continue;
                }
                let file = path
                    .strip_prefix(&src)
                    .map(|p| p.display().to_string())
                    .unwrap_or_default();
                let text = std::fs::read_to_string(&path).expect("reads");
                let shipped = text.split("#[cfg(test)]\nmod ").next().unwrap_or_default();
                let mut current = String::new();
                for line in shipped.lines() {
                    let t = line.trim_start();
                    if t.starts_with("//") {
                        continue;
                    }
                    if let Some(at) = t.find("fn ") {
                        let head_ok = t[..at].split_whitespace().all(|w| {
                            QUALIFIERS.iter().any(|q| w.starts_with(q)) || w.starts_with('"')
                        });
                        if head_ok {
                            current = t[at + 3..]
                                .split(['(', '<'])
                                .next()
                                .unwrap_or_default()
                                .to_string();
                        }
                    }
                    // Asking whether standard input is a terminal reads
                    // nothing and cannot block (`proc.exec`, RFC-0025 R22).
                    if READS_AT.iter().any(|m| line.contains(m))
                        && !line.contains("stdin().is_terminal()")
                    {
                        found.insert(format!("{file}: {current}"));
                    }
                }
            }
        }
        let want: std::collections::BTreeSet<String> =
            READERS.iter().map(|s| (*s).to_string()).collect();
        assert_eq!(
            found, want,
            "F158: standard input may be read only in `Terminal::line` and `secret`"
        );
    }

    /// **RFC-0025 criterion 4's scan: a reviewer's aid, not a completeness
    /// proof.** Over the shipped source of `bund2-stdlib`, `bund2-runtime`,
    /// `bund2-interp` and `bund2-cli`, a function whose body names a
    /// file-opening token must call `Context::resolve`, or be on the
    /// allow-list below with its reason. Each file is cut at its test module
    /// as the scan above cuts it; a file its parent declares under
    /// `#[cfg(test)]` is skipped whole; comments are skipped. A text scan
    /// cannot see a path handed to another crate through a `Vm` method, which
    /// is why `debug.profile` has a test of its own.
    #[test]
    fn every_path_opening_function_resolves_against_the_context() {
        const TOKENS: [&str; 14] = [
            "std::fs",
            "File::",
            "OpenOptions",
            "fs_extra::",
            "scan_dir",
            "from_path(",
            "Database::",
            ".is_file(",
            ".is_dir(",
            ".exists(",
            ".metadata(",
            "canonicalize",
            "absolutize",
            "read_dir",
        ];
        // Matched as text, so a `.resolve(` of another type counts too; none
        // of their callers names a token today.
        const RESOLVES: [&str; 2] = [".resolve(", "Context::resolve"];
        // `crate/file: function`, each with the reason it may open a path it
        // did not resolve.
        const ALLOWED: [&str; 27] = [
            // Helpers handed a path their caller already resolved.
            "bund2-stdlib/data.rs: read_frame",        // run_csv
            "bund2-stdlib/host.rs: fetch_uri_in",      // absolute file:// only
            "bund2-stdlib/smysl/handle.rs: canonical", // smysl.open, smysl.create
            "bund2-stdlib/smysl/handle.rs: open",      // a handle's canonical root
            "bund2-stdlib/smysl/write.rs: length",     // a handle's canonical root
            "bund2-stdlib/smysl/write.rs: read",       // a handle's canonical root
            "bund2-stdlib/smysl/model.rs: configuration", // refuses a relative path
            "bund2-stdlib/world.rs: open_world",       // world_path resolved it
            "bund2-cli/profile.rs: place_text",        // debug.profile, --profile
            // RFC-0025 M4: fs.glob's walk below the start it resolved (D310), and
            // fs.chmod's and fs.tempdir's helpers, handed a resolved path.
            "bund2-stdlib/files.rs: is_directory",
            "bund2-stdlib/files.rs: entries",
            "bund2-stdlib/files.rs: from",
            "bund2-stdlib/files.rs: below",
            "bund2-stdlib/files.rs: set_mode",
            "bund2-stdlib/files.rs: make_private_dir",
            // Test probes, compiled only under test features.
            "bund2-stdlib/smysl/probe.rs: at_pause",
            "bund2-stdlib/smysl/script.rs: complete",
            // Files the process opens for its command line, before any VM.
            "bund2-cli/main.rs: run_cli",
            "bund2-cli/main.rs: build",
            "bund2-cli/main.rs: place",
            "bund2-cli/main.rs: destination",
            "bund2-cli/main.rs: inspect",
            "bund2-cli/main.rs: make_executable",
            "bund2-cli/main.rs: run_with_prelude",
            "bund2-stdlib/smysl/unlock.rs: unlock",
            "bund2-stdlib/terminal.rs: save",
            // RFC-0026 M3: "local" reads the fixed absolute /etc/localtime (§S6).
            "bund2-stdlib/time.rs: local_zone",
        ];
        const QUALIFIERS: [&str; 5] = ["pub", "const", "unsafe", "async", "extern"];
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let allowed: std::collections::BTreeSet<&str> = ALLOWED.iter().copied().collect();
        let mut offenders = std::collections::BTreeSet::new();
        let mut used = std::collections::BTreeSet::new();
        for krate in ["bund2-stdlib", "bund2-runtime", "bund2-interp", "bund2-cli"] {
            let src = root.join(krate).join("src");
            // Files a parent declares under `#[cfg(test)]`, by path.
            let mut test_only = std::collections::BTreeSet::new();
            let mut files = Vec::new();
            let mut dirs = vec![src.clone()];
            while let Some(dir) = dirs.pop() {
                for entry in std::fs::read_dir(&dir).expect("dir reads") {
                    let path = entry.expect("entry").path();
                    if path.is_dir() {
                        dirs.push(path);
                    } else if path.extension().is_some_and(|x| x == "rs") {
                        files.push(path);
                    }
                }
            }
            for path in &files {
                let text = std::fs::read_to_string(path).expect("reads");
                let own = if path
                    .file_name()
                    .is_some_and(|n| n == "mod.rs" || n == "lib.rs" || n == "main.rs")
                {
                    path.parent()
                        .map(std::path::Path::to_path_buf)
                        .unwrap_or_default()
                } else {
                    path.with_extension("")
                };
                let lines: Vec<&str> = text.lines().map(str::trim).collect();
                for w in lines.windows(2) {
                    if w[0] == "#[cfg(test)]" {
                        let decl = w[1]
                            .trim_start_matches("pub(crate) ")
                            .trim_start_matches("pub ");
                        if let Some(name) =
                            decl.strip_prefix("mod ").and_then(|r| r.strip_suffix(';'))
                        {
                            test_only.insert(own.join(format!("{name}.rs")));
                            test_only.insert(own.join(name).join("mod.rs"));
                        }
                    }
                }
            }
            for path in &files {
                if test_only.contains(path) {
                    continue;
                }
                let file = path
                    .strip_prefix(&src)
                    .map(|p| p.display().to_string())
                    .unwrap_or_default();
                let text = std::fs::read_to_string(path).expect("reads");
                let shipped = text.split("#[cfg(test)]\nmod ").next().unwrap_or_default();
                let mut current = String::new();
                let mut bodies: std::collections::BTreeMap<String, (bool, bool)> =
                    std::collections::BTreeMap::new();
                for line in shipped.lines() {
                    let t = line.trim_start();
                    // An import names a token and opens nothing.
                    if t.starts_with("//") || t.starts_with("use ") {
                        continue;
                    }
                    if let Some(at) = t.find("fn ") {
                        let head_ok = t[..at].split_whitespace().all(|w| {
                            QUALIFIERS.iter().any(|q| w.starts_with(q)) || w.starts_with('"')
                        });
                        if head_ok {
                            current = t[at + 3..]
                                .split(['(', '<'])
                                .next()
                                .unwrap_or_default()
                                .to_string();
                        }
                    }
                    let entry = bodies.entry(current.clone()).or_default();
                    if TOKENS.iter().any(|m| t.contains(m)) {
                        entry.0 = true;
                    }
                    if RESOLVES.iter().any(|m| t.contains(m)) {
                        entry.1 = true;
                    }
                }
                for (f, (opens, resolves)) in bodies {
                    if !opens || resolves {
                        continue;
                    }
                    let key = format!("{krate}/{file}: {f}");
                    if allowed.contains(key.as_str()) {
                        used.insert(key);
                    } else {
                        offenders.insert(key);
                    }
                }
            }
        }
        assert!(
            offenders.is_empty(),
            "RFC-0025 criterion 4: these open a path without `Context::resolve`; resolve it, \
             or add the function to the allow-list with its reason:\n{offenders:#?}"
        );
        let stale: Vec<&&str> = allowed.iter().filter(|a| !used.contains(**a)).collect();
        assert!(
            stale.is_empty(),
            "allow-list entries that open nothing: {stale:?}"
        );
    }

    /// **Criterion 24, over the corpus.** Every program `conform` runs — each
    /// line of `tests/golden/HERMETIC.txt`, and each probe with a golden — run
    /// in process with [`Interp::effect_audit`] on. A native that declares a
    /// fixed effect may not start a body, file a tail request or dispatch a
    /// word, and its depth change must match its declaration.
    ///
    /// The test above samples operands, and passes only lambdas. This one uses
    /// the operands the programs actually hand each word, which is how it
    /// reaches `object`: that word runs a class's `.init`, and needs a
    /// registered class name to get there (F91). A word the corpus never
    /// calls is not reached, which is the test above's job.
    #[test]
    fn every_fixed_effect_native_keeps_its_effect_over_the_corpus() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let hermetic = std::fs::read_to_string(root.join("tests/golden/HERMETIC.txt"))
            .expect("HERMETIC.txt reads");
        let mut programs: Vec<std::path::PathBuf> = hermetic
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(|l| root.join(l))
            .collect();
        for entry in std::fs::read_dir(root.join("tests/probes")).expect("probes exist") {
            let path = entry.expect("entry").path();
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let golden = root
                .join("tests/golden/probes")
                .join(format!("{stem}.golden"));
            if path.extension().is_some_and(|x| x == "bund") && golden.exists() {
                programs.push(path);
            }
        }
        programs.sort();
        assert!(
            programs.len() > 80,
            "found only {} programs",
            programs.len()
        );

        let mut breaches = Vec::new();
        for path in &programs {
            let src = std::fs::read_to_string(path).expect("program reads");
            // A program that does not parse runs nothing, so it has nothing to
            // audit; its golden checks the parse error.
            let Ok(values) = bund2_syntax::compile(&src) else {
                continue;
            };
            let mut i = Interp::new();
            crate::register_all(&mut i.registry);
            i.effect_audit = Some(Vec::new());
            // Failing is fine: many programs fail on purpose.
            let _ = i.eval(&values);
            let shown = path
                .strip_prefix(&root)
                .unwrap_or(path)
                .display()
                .to_string();
            for b in i.effect_audit.take().unwrap_or_default() {
                breaches.push(format!("{shown}: {b}"));
            }
        }
        breaches.sort();
        breaches.dedup();
        assert!(
            breaches.is_empty(),
            "{} breach(es) of a declared effect:\n{}",
            breaches.len(),
            breaches.join("\n")
        );
    }

    /// One audited run of a native, kept for D55's comparison.
    struct Run {
        ok: bool,
        err: String,
        top: Vec<String>,
        kinds: Vec<u16>,
        wb: Vec<String>,
        /// The values beneath the operands are still the padding put there.
        /// A word that returns nothing and reorders what lies beneath —
        /// `rotate_stack_left` given the current stack's name — changes
        /// nothing else a run shows.
        intact: bool,
        breaches: Vec<String>,
        observed: Vec<String>,
        /// Whether the native reported anything through `Vm::report` — S4.
        reported: bool,
    }

    /// A reporter that only notes it was called. `Interp::reporter` is a
    /// `Box<dyn Reporter>`, so the note is shared rather than read back.
    #[derive(Debug)]
    struct Noting(std::rc::Rc<std::cell::Cell<bool>>);

    impl bund2_api::diag::Reporter for Noting {
        fn report(&mut self, _: &bund2_api::diag::Diagnostic) {
            self.0.set(true);
        }
    }

    impl Run {
        /// The same answer: status and error, and on success what it produced
        /// and what it left on the workbench. After a failure only the error
        /// counts, since what a failed native left behind is not its answer.
        fn same(&self, o: &Run) -> bool {
            self.ok == o.ok
                && self.err == o.err
                && (!self.ok || (self.top == o.top && self.wb == o.wb))
        }

        /// For a native whose answer varies by itself, such as a random one:
        /// the same status, and on success the same kinds produced.
        fn same_kind(&self, o: &Run) -> bool {
            self.ok == o.ok && (!self.ok || self.kinds == o.kinds)
        }
    }

    /// Blank what F14 says is not behaviour: ids and stamps, in the reference's
    /// rendering and in a heap value's `Debug`, whose identity counter and
    /// stamp cell differ on every run.
    fn without_ids(s: &str) -> String {
        let number = |c: char| !(c.is_ascii_digit() || matches!(c, '.' | 'e' | '+' | '-'));
        let mut s = blank(s, "id: \"", |c| c == '"');
        for prefix in [
            "stamp: ",
            "identity: Cell { value: ",
            "stamp: Cell { value: ",
        ] {
            s = blank(&s, prefix, number);
        }
        s
    }

    /// After each `prefix`, drop characters up to the first that `stop` accepts.
    ///
    /// The prefix is matched **without regard to case**. `string.upper` and
    /// `string.title` handed a lambda case-convert its rendering, id and stamp
    /// included, so `ID: "…"` and `Stamp: …` must be blanked too. ASCII
    /// lowercasing keeps every byte offset, so the search runs on a lowercased
    /// copy and the text kept is the original.
    fn blank(s: &str, prefix: &str, stop: impl Fn(char) -> bool) -> String {
        let lower = s.to_ascii_lowercase();
        let prefix = prefix.to_ascii_lowercase();
        let mut out = String::with_capacity(s.len());
        let mut at = 0;
        while let Some(i) = lower[at..].find(&prefix) {
            let keep = at + i + prefix.len();
            out.push_str(&s[at..keep]);
            let end = s[keep..].find(&stop).map_or(s.len(), |j| keep + j);
            at = end;
        }
        out.push_str(&s[at..]);
        out
    }

    /// Why D55 flagged a native, with the two answers that differed.
    fn differs_why(a: &Run, b: &Run) -> String {
        let show = |r: &Run| -> String {
            let s = if r.ok {
                format!("Ok {:?} {:?}", r.top, r.wb)
            } else {
                format!("Err {}", r.err)
            };
            s.chars().take(120).collect()
        };
        format!(
            "answers differently when the values beneath its operands change: {} / {}",
            show(a),
            show(b)
        )
    }

    /// Run `name` once under the effect audit, with `pad` beneath `ops`.
    fn run_one(
        template: &bund2_api::Registry,
        name: &str,
        produces: u8,
        pad: &[BundValue],
        ops: &[BundValue],
        wb: Option<&BundValue>,
    ) -> Run {
        // A clone of the prepared registry: every word, and the class the
        // OBJECT kind was made from.
        let mut i = Interp::new();
        i.registry = template.clone();
        for v in pad.iter().chain(ops) {
            i.push(v.clone());
        }
        if let Some(v) = wb {
            i.push_workbench(v.clone());
        }
        i.effect_audit = Some(Vec::new());
        let reported = std::rc::Rc::new(std::cell::Cell::new(false));
        i.reporter = Box::new(Noting(std::rc::Rc::clone(&reported)));
        let r = i.eval_indexed(&[BundValue::call(name)]);
        let breaches = i.effect_audit.take().unwrap_or_default();
        let observed = i.observations.take();
        let snap = i.snapshot();
        let n = usize::from(produces).min(snap.len());
        let top = &snap[snap.len() - n..];
        // A native that switched the current stack is looking at another
        // stack now; switches are §S5's epoch's business, and the effect audit
        // skips them too.
        let switched = i.current_name() != "main";
        let intact = switched
            || (snap.len() >= pad.len()
                && snap
                    .iter()
                    .zip(pad)
                    .all(|(got, put)| got.display() == put.display()));
        Run {
            intact,
            ok: r.is_ok(),
            err: r.err().map(|(_, e)| without_ids(&e.0)).unwrap_or_default(),
            top: top.iter().map(|v| without_ids(&v.display())).collect(),
            kinds: top.iter().map(BundValue::dt).collect(),
            wb: i
                .snapshot_workbench()
                .iter()
                .map(|v| without_ids(&v.display()))
                .collect(),
            breaches,
            observed,
            reported: reported.get(),
        }
    }

    /// The class the palette's OBJECT kind is made from.
    const CLASS: &str = ":C1 class :.class_name \"C1\" set register";
    /// Criterion 28's fifteen operand kinds. `"main"` is the current stack's
    /// name, so a word that takes a stack name is tried on the stack promotion
    /// would be holding (D55).
    const KINDS: &str = "7 2.5 true \"zz_nofile\" \"A\" \"C1\" \"main\" [ 1 2 ] list dict \
                         { 1 } { drop } nodata `dup :C1 object";
    // Natives that act on the host are never run here: the palette's `7`
    // would make `sleep.seconds` wait seven seconds, and its strings would
    // hand `fs.rm` real relative paths. Left unrun, they are not reached,
    // so promotion syncs before them as it does before an embedder's
    // native (D48, dated note 2026-09-11).
    // `password` and `bund.prompt` wait on the terminal for a line nobody
    // will type, and `save.model` would write a world file for each palette
    // string.
    //
    // **`bund.prompt` was missing from this list until F141**, and the cost
    // was not a failure but a *hang*: with stdin on a pipe or tty that
    // never reaches EOF, the read blocks and the whole crate's suite stops
    // with it. Two test binaries were found still resident five days after
    // the runs that started them, and a background run chained to a commit
    // never reached the commit. A hang leaves no failing test — only a run
    // that never ends, which in the background is indistinguishable from
    // one still going.
    //
    // `input` and `input*` read the terminal too and are not here: both are
    // `StackEffect::opaque`, which this audit skips before it runs
    // anything.
    //
    // **The four writers were found by the files they left behind.** The
    // palette's strings are filenames to `file.write`, so the first run
    // after it was implemented wrote `A`, `C1`, `dup`, `main` and
    // `zz_nofile` into the crate directory -- in the repository working
    // tree, as untracked files. The visible symptom was not those files
    // but the audit's own answer: `csv` and `sqlite` turned up as `now
    // reached`, because a palette string had become the name of a file
    // that existed and they could open it. A host write does not only act
    // on the host, it changes what the rest of the audit measures.
    //
    // `fs.is_file`, `fs.ls` and `filename` stay: the first two read the
    // working directory and answer `Ok` whatever is in it, and `filename`
    // is lexical and touches no filesystem at all.
    // **`system.shell` is the sharpest case, and it was not caught by a
    // symptom.** It hands its operand to `/bin/sh -c`, so leaving it here
    // unlisted means the audit executes fifteen palette strings as shell
    // commands on every run of `cargo test`. It never appeared as `now
    // reached` -- every palette string fails as a command, so the native
    // returns `Err` and is never certified -- and that is luck rather than
    // safety: the spawn had already happened by then, and a palette string
    // that happened to name a real command would have run it. Listed for
    // what it does, not for what it managed to do.
    const ACTS_ON_HOST: [&str; 35] = [
        "system.shell",
        "system.shell.",
        // RFC-0025's words that start a process (criterion 10).
        "proc.run",
        "proc.exec",
        // RFC-0025 M4's words that write to the host (criterion 10).
        "fs.mkdir",
        "fs.rmdir",
        "fs.touch",
        "file.append",
        "fs.symlink",
        "fs.chmod",
        "fs.tempdir",
        "fs.rm",
        "fs.cp",
        "fs.mv",
        "file.write",
        "file.write.",
        "sleep.seconds",
        // RFC-0026 §S3: the palette's `7` would wait, as it would for
        // `sleep.seconds` (criterion 15).
        "sleep.ms",
        "system.setproctitle",
        "system.setproctitle.",
        "password",
        "bund.prompt",
        "save.model",
        // RFC-0014's writing words (§S4), named here by the milestone that
        // registers each, as well as in `FEATURE_GATED`.
        "smysl.create",
        "smysl.unit",
        "smysl.rel",
        "smysl.label",
        "smysl.append",
        "smysl.text.add",
        "smysl.retract",
        "smysl.prove",
        // RFC-0014 Phase 2's (§P4), under `smysl-model`: each reaches a
        // model, and `smysl.commit` writes.
        "smysl.ingest",
        "smysl.answer",
        "smysl.commit",
        "smysl.ingest.text",
    ];

    // **Natives a feature gate may or may not have registered — F123.**
    //
    // `PROMOTABLE.txt` is one file and there are two builds. `string.grok`
    // and `string.grok.` exist only under `--features grok`, which D10 and
    // D40 keep off by default, so a list regenerated without the feature
    // fails `--all-features` with `now reached ["string.grok",
    // "string.grok."]`, and a list regenerated with it fails the default
    // build from the other side. No content of the file satisfies both.
    //
    // **Excluded at the source rather than subtracted afterwards.**
    // Filtering where the audits collect natives means they never *claim*
    // to have checked them; subtracting after the run would measure them
    // under `--all-features` and then discard the result, which is a
    // measurement taken and thrown away. Unreached is also the conservative
    // answer: promotion syncs before an unlisted native exactly as it does
    // before an embedder's, so a gated word costs speed and never meaning.
    //
    // Kept by hand, as `ACTS_ON_HOST` is, and for the same reason: a new
    // feature-gated native runs for real until it is named here. `grok`
    // binds these two. `smysl` binds every `smysl.` word and the
    // constructor `smysl`, each named here by the RFC-0014 milestone that
    // registers it.
    //
    // At the module's scope, not in the palette audit's body, because the
    // `UNVARIED` audit filters it too (RFC-0014 criterion 16): a gated
    // native with an operand the palette leaves at seven is in one build's
    // list and not the other's, as it would be in `PROMOTABLE.txt`.
    const FEATURE_GATED: [&str; 30] = [
        "string.grok",
        "string.grok.",
        "smysl",
        "smysl.agent",
        "smysl.answer",
        "smysl.append",
        "smysl.check",
        "smysl.commit",
        "smysl.create",
        "smysl.dossier",
        "smysl.get",
        "smysl.ingest",
        "smysl.ingest.text",
        "smysl.kb",
        "smysl.label",
        "smysl.measure",
        "smysl.open",
        "smysl.pack",
        "smysl.parse",
        "smysl.prove",
        "smysl.query",
        "smysl.rel",
        "smysl.retract",
        "smysl.salience",
        "smysl.status",
        "smysl.text.add",
        "smysl.texts",
        "smysl.trace",
        "smysl.unit",
        "smysl.write",
    ];

    /// **RFC-0014 criterion 16, complete (M10).** Each milestone named its
    /// own words in `FEATURE_GATED` and its writing words in `ACTS_ON_HOST`;
    /// this asks the registry. Under the feature, every `smysl.` word and
    /// the constructor `smysl` is in `FEATURE_GATED`, and nothing there
    /// names a `smysl` word the feature does not register; every word that
    /// appends to a library is in `ACTS_ON_HOST`. In the default build none
    /// of them is registered.
    #[test]
    fn the_smysl_family_is_gated_and_its_writers_act_on_the_host() {
        let mut i = Interp::new();
        crate::register_all(&mut i.registry);
        let registered: Vec<String> = i
            .registry
            .declared_effects()
            .into_iter()
            .map(|(n, _)| n)
            .filter(|n| n == "smysl" || n.starts_with("smysl."))
            .collect();
        // RFC-0014 Phase 2's words are registered only under `smysl-model`.
        const MODEL: [&str; 4] = [
            "smysl.answer",
            "smysl.commit",
            "smysl.ingest",
            "smysl.ingest.text",
        ];
        let gated: Vec<String> = FEATURE_GATED
            .iter()
            .filter(|n| **n == "smysl" || n.starts_with("smysl."))
            .filter(|n| cfg!(feature = "smysl-model") || !MODEL.contains(n))
            .map(|n| (*n).to_owned())
            .collect();
        if cfg!(feature = "smysl") {
            let mut sorted = registered.clone();
            sorted.sort();
            let mut want = gated.clone();
            want.sort();
            assert_eq!(sorted, want);
        } else {
            assert!(registered.is_empty(), "{registered:?}");
        }
        for w in [
            "smysl.create",
            "smysl.unit",
            "smysl.rel",
            "smysl.label",
            "smysl.append",
            "smysl.text.add",
            "smysl.retract",
            "smysl.prove",
        ]
        .into_iter()
        .chain(MODEL.into_iter().filter(|_| cfg!(feature = "smysl-model")))
        {
            assert!(
                ACTS_ON_HOST.contains(&w),
                "{w} writes and is not in ACTS_ON_HOST"
            );
            assert!(gated.iter().any(|g| g == w), "{w} is not in FEATURE_GATED");
        }
    }

    /// **RFC-0025 criterion 10.** Every word RFC-0025 adds that writes to
    /// the host or starts a process is in `ACTS_ON_HOST`, so the palette
    /// audits never run it; each is named here by the milestone that
    /// registers it. M3: `proc.run` and `proc.exec`. M4: `fs.mkdir`, `fs.rmdir`,
    /// `fs.touch`, `file.append`, `fs.symlink`, `fs.chmod` and `fs.tempdir`.
    #[test]
    fn rfc_0025s_words_that_act_on_the_host_are_listed() {
        let mut i = Interp::new();
        crate::register_all(&mut i.registry);
        for w in [
            "proc.run",
            "proc.exec",
            "fs.mkdir",
            "fs.rmdir",
            "fs.touch",
            "file.append",
            "fs.symlink",
            "fs.chmod",
            "fs.tempdir",
        ] {
            assert!(i.registry.effect_of(w).is_some(), "{w} is not registered");
            assert!(
                ACTS_ON_HOST.contains(&w),
                "{w} acts on the host and is not in ACTS_ON_HOST"
            );
        }
    }

    /// RFC-0025's forty words, M2 to M6 (criterion 2).
    const RFC_0025_WORDS: [&str; 40] = [
        "fs.cd",
        "env.get",
        "env.has",
        "env.set",
        "env.unset",
        "env.all",
        "env.home",
        "env.user",
        "proc.run",
        "proc.exec",
        "proc.which",
        "proc.pid",
        "fs.list",
        "fs.glob",
        "fs.stat",
        "fs.exists",
        "fs.is_dir",
        "fs.mkdir",
        "fs.rmdir",
        "fs.touch",
        "file.read",
        "file.append",
        "fs.symlink",
        "fs.readlink",
        "fs.realpath",
        "fs.chmod",
        "fs.tempdir",
        "system.path.join",
        "system.path.parent",
        "system.path.ext",
        "system.path.expand",
        "filter",
        "pipe",
        "pipe.bound",
        "string.style",
        "console.table",
        "term.is_tty",
        "term.size",
        "eprint",
        "eprintln",
    ];

    /// The ten §S4 leaves ungated under `--noio` (R8, D303, R16).
    const RFC_0025_UNGATED: [&str; 10] = [
        "system.path.join",
        "system.path.parent",
        "system.path.ext",
        "string.style",
        "console.table",
        "filter",
        "pipe",
        "pipe.bound",
        "eprint",
        "eprintln",
    ];

    /// **RFC-0025 criterion 12.** Under `--noio`, on an empty stack, every
    /// one of the forty words is a stub answering its namespace's text
    /// (R24), except exactly the ten of §S4. Under `--noexec` the stubs are
    /// exactly `proc.*` (§S4). All forty are registered.
    #[test]
    fn rfc_0025s_registry_sweep_under_noio_and_noexec() {
        let sweep = |opts: crate::host::HostOptions, flag: &str| -> Vec<String> {
            let mut stubbed = Vec::new();
            for w in RFC_0025_WORDS {
                let mut i = Interp::new();
                crate::register_all_with(&mut i.registry, &opts);
                assert!(i.registry.effect_of(w).is_some(), "{w} is not registered");
                let stream = bund2_syntax::compile(w).expect("a word compiles");
                let Err(e) = i.eval(&stream) else {
                    continue;
                };
                if e.0.ends_with(&format!("functions disabled with {flag}")) {
                    let group = w.rsplit_once('.').map_or(w, |(g, _)| g).to_uppercase();
                    assert!(
                        e.0.ends_with(&format!("bund {group} functions disabled with {flag}")),
                        "{w}: {}",
                        e.0
                    );
                    stubbed.push(w.to_string());
                }
            }
            stubbed
        };
        let noio = sweep(
            crate::host::HostOptions {
                noio: true,
                ..crate::host::HostOptions::default()
            },
            "--noio",
        );
        let want: Vec<String> = RFC_0025_WORDS
            .iter()
            .filter(|w| !RFC_0025_UNGATED.contains(w))
            .map(|w| w.to_string())
            .collect();
        assert_eq!(noio, want);
        let noexec = sweep(
            crate::host::HostOptions {
                noexec: true,
                ..crate::host::HostOptions::default()
            },
            "--noexec",
        );
        assert_eq!(noexec, ["proc.run", "proc.exec", "proc.which", "proc.pid"]);
    }

    /// **RFC-0005's assumption 23, scanned.** Criterion 28's palette varies a
    /// native's top two operands, or its top operand and the workbench for a
    /// workbench form, and puts `7` in every operand beneath those. So a
    /// native that took a stack name in one of the operands beneath would
    /// never be handed `"main"`, and D55's reason for having that kind in the
    /// palette would not reach it.
    ///
    /// Two checks. **The natives with such an operand are exactly the ones
    /// listed**, so the next one fails here until somebody reads what it does
    /// with that operand and adds it. And **none of them treats that operand
    /// as a stack's name**: each is run with the name of a second stack
    /// there, over every palette kind in the operands the palette does vary,
    /// and afterwards the current stack is still `main`, no stack has been
    /// made or dropped, and the second stack holds what it held.
    ///
    /// What this does not see is a native that only *read* the named stack.
    /// The list is what covers that: its entries were read when it was
    /// written, and none takes a name.
    #[test]
    fn no_native_takes_a_stack_name_in_an_operand_the_palette_leaves_at_seven() {
        // Sorted as `declared_effects` sorts. `save.model` is here because of
        // its depth and is not run: it writes a world file (`ACTS_ON_HOST`).
        // `graph.maxflow`'s third operand is its sink, a node's name looked
        // up in the graph (D192), as `graph.path`'s end is. `kb.word`'s is
        // the name of the variable its word reads the KB from when it runs
        // (RFC-0013 §S10): a variable's name, not a stack's. `kb.askable`'s
        // and `kb.table`'s third operand is the KB they name a predicate in
        // (§S9), and their forms' is the functor: none is a stack's name.
        // RFC-0024 §S3: `kb.tag`'s third operand is the KB it tags a clause
        // in, refused unless a KB (E01); its form's operands are the clause,
        // read as `kb.assert` reads one (E04–E06), and the tag, stored as a
        // value: none is a stack's name. §S7: `kb.contrary`'s fourth operand
        // is the KB it declares a contrary in (E01), and its others the two
        // predicates' functors, read as `kb.table`'s is, and their arity
        // (E09): none is a stack's name.
        // `math.betainc`'s first operand is x, a number its domain check
        // refuses unless it lies in [0, 1] (RFC-0015 §S4); its form's is too.
        // `dist.hypergeometric`'s first operand is N, a count its check
        // refuses unless it is a non-negative INTEGER (RFC-0015 §S7); its
        // form's is too. `stat.test.binom`'s first operand is k, a count its
        // check refuses unless it is a non-negative INTEGER (§S6); its form's
        // is too.
        // `bio.pwm.scan`'s first operand is s, the sequence it scans, read
        // as nucleotides and refused with E109 at any other character
        // (§S10); its form's is too.
        // `bio.align`'s and `bio.align.score`'s first operand is a, a
        // sequence read against the matrix, E101 unless a STRING (§S12);
        // their forms' is too.
        // `popgen.hwe`'s first operand is nAA, `popgen.fst`'s n1 and
        // `popgen.ld`'s nAB, counts their checks refuse unless non-negative
        // INTEGERs; `popgen.wf`'s and `popgen.wf.selection`'s is N, a count
        // refused unless from 1 to 10¹² (§S13). Their forms' are too.
        // RFC-0016 §S8: `stat.test.t2.opts`', `welch.opts`', `paired.opts`',
        // `mannwhitney.opts`', `ks2.opts`' and `stat.cor.test.*.opts`'
        // first operand is a, a series
        // read as `whole` reads
        // one, E115 unless a LIST or METRICS; `stat.test.binom.opts`' are k
        // and n, counts refused as `stat.test.binom`'s are; and
        // `rng.choice.weighted`'s is `list`, the list drawn from, whose
        // values are moved and never read as names (§S7). Their forms' are
        // too.
        // RFC-0018 §S9: `model.matrix`'s first operand is a frame, refused
        // unless it passes RFC-0017's check, and its second the response,
        // a column's name looked up in that frame; its form's are too.
        // Neither is a stack's name. `model.predict`'s first operand is a
        // fit, refused unless it passes §S7's check; its form's is too.
        // `model.compare`'s first two are fits, each refused unless it
        // passes that check; its form's are too.
        // RFC-0019 §S13: `dist.ncf`'s first operand is df1, a number its
        // check refuses unless it is finite and above 0 (§S2); its form's
        // is too. `stat.test.wilcoxon.opts`' first operand is x, and
        // `stat.test.wilcoxon.paired.opts`' a, each a series read as
        // `whole` reads one, E115 unless a LIST or METRICS (§S5); their
        // forms' are too. `stat.effect.cohend.opts`' first operand is a, a
        // series read the same way (§S12); its form's is too.
        // RFC-0020 §S12: `cluster.kmeans`' first operand is X, a data
        // MATRIX its check refuses unless a MATRIX of finite numbers (§S6);
        // its form's is too. `stat.test.manova`'s first operand is X, read
        // the same way (§S7); its form's is too. `mva.lda`'s first operand
        // is X, read the same way (§S8), and `mva.lda.predict`'s is a fit,
        // refused unless it passes §S8's check; their forms' are too.
        // RFC-0021 §S11: `surv.km`'s first operand is time, a series read as
        // `whole` reads one, E115 unless a LIST or METRICS (§S1); its form's
        // is too. `stat.test.logrank`'s first operand is time, read the same
        // way (§S8); its form's is too. `surv.cox`'s first operand is a
        // design, refused unless it passes `design::check` (§S9); its form's
        // is too.
        // RFC-0022 §S10: `fit.lme`'s first operand is a frame, refused
        // unless it passes the frame check (§S2), and its form's is too.
        // RFC-0023 §S9: `fit.glmm`'s first operand is a frame, read as
        // `fit.lme` reads it (§S2), and its form's is too.
        const UNVARIED: [&str; 118] = [
            "bio.align",
            "bio.align.",
            "bio.align.score",
            "bio.align.score.",
            "bio.pwm.scan",
            "bio.pwm.scan.",
            "cluster.kmeans",
            "cluster.kmeans.",
            "date.range",
            "dist.hypergeometric",
            "dist.hypergeometric.",
            "dist.ncf",
            "dist.ncf.",
            "fit.glmm",
            "fit.glmm.",
            "fit.lme",
            "fit.lme.",
            "frame.aggregate",
            "frame.aggregate.",
            "frame.factor.levels",
            "frame.factor.levels.",
            "frame.join",
            "frame.join.",
            "frame.matrix",
            "frame.matrix.",
            "frame.sort",
            "frame.sort.",
            "frame.with",
            "frame.with.",
            "get,",
            "graph.maxflow",
            "graph.maxflow.",
            "graph.path",
            "graph.path.",
            "kb.askable",
            "kb.askable.",
            "kb.contrary",
            "kb.contrary.",
            "kb.table",
            "kb.table.",
            "kb.tag",
            "kb.tag.",
            "kb.word",
            "math.betainc",
            "math.betainc.",
            "model.compare",
            "model.compare.",
            "model.matrix",
            "model.matrix.",
            "model.predict",
            "model.predict.",
            "mva.lda",
            "mva.lda.",
            "mva.lda.predict",
            "mva.lda.predict.",
            "popgen.fst",
            "popgen.fst.",
            "popgen.hwe",
            "popgen.hwe.",
            "popgen.ld",
            "popgen.ld.",
            "popgen.wf",
            "popgen.wf.",
            "popgen.wf.selection",
            "popgen.wf.selection.",
            "rng.choice.weighted",
            "rng.choice.weighted.",
            "save.model",
            "seq.asc",
            "seq.asc.",
            "seq.desc",
            "seq.desc.",
            "set",
            "set,",
            "set.",
            "set.,",
            "stat.cor.test.kendall.opts",
            "stat.cor.test.kendall.opts.",
            "stat.cor.test.pearson.opts",
            "stat.cor.test.pearson.opts.",
            "stat.cor.test.spearman.opts",
            "stat.cor.test.spearman.opts.",
            "stat.effect.cohend.opts",
            "stat.effect.cohend.opts.",
            "stat.test.binom",
            "stat.test.binom.",
            "stat.test.binom.opts",
            "stat.test.binom.opts.",
            "stat.test.ks2.opts",
            "stat.test.ks2.opts.",
            "stat.test.logrank",
            "stat.test.logrank.",
            "stat.test.mannwhitney.opts",
            "stat.test.mannwhitney.opts.",
            "stat.test.manova",
            "stat.test.manova.",
            "stat.test.paired.opts",
            "stat.test.paired.opts.",
            "stat.test.t2.opts",
            "stat.test.t2.opts.",
            "stat.test.welch.opts",
            "stat.test.welch.opts.",
            "stat.test.wilcoxon.opts",
            "stat.test.wilcoxon.opts.",
            "stat.test.wilcoxon.paired.opts",
            "stat.test.wilcoxon.paired.opts.",
            "surv.cox",
            "surv.cox.",
            "surv.km",
            "surv.km.",
            "tag",
            "tag.",
            "time.add.in",
            "time.add.in.opts",
            "time.diff.in",
            "time.format.in",
            "time.from_fields.in.opts",
            "time.start_of.in",
        ];
        const OTHER: &str = "zz_other";
        let mut setup = Interp::new();
        crate::register_all(&mut setup.registry);
        let src = format!("{CLASS}\n{KINDS}");
        setup
            .eval(&bund2_syntax::compile(&src).expect("compiles"))
            .expect("the palette builds");
        let palette = setup.snapshot();
        let template = setup.registry.clone();
        let k = palette.len();
        // How many operands the palette varies for this native: the same
        // rule as the audit below.
        let varied_of = |name: &str, e: &bund2_api::StackEffect| -> usize {
            let bench = name.ends_with('.') || name.ends_with(',');
            usize::from(e.consumes).min(if bench { 1 } else { 2 })
        };
        let unvaried: Vec<(String, bund2_api::StackEffect)> = setup
            .registry
            .declared_effects()
            .into_iter()
            .filter(|(n, e)| {
                !e.opaque
                    && !FEATURE_GATED.contains(&n.as_str())
                    && usize::from(e.consumes) > varied_of(n, e)
            })
            .collect();
        let names: Vec<&str> = unvaried.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(
            names, UNVARIED,
            "a fixed-effect native has an operand the palette never varies and is \
             not on the list; read what it does with that operand first"
        );

        let held = [BundValue::int(11), BundValue::str("held")];
        // An interpreter with a second stack holding two values, `main`
        // current, and `ops` on it.
        let prepared = |ops: &[BundValue], wb: Option<&BundValue>| -> Interp {
            let mut i = Interp::new();
            i.registry = template.clone();
            for v in &held {
                i.push_to(OTHER, v.clone());
            }
            // `push_to` leaves the stack it pushed to current.
            i.to_stack("main");
            for v in ops {
                i.push(v.clone());
            }
            if let Some(v) = wb {
                i.push_workbench(v.clone());
            }
            let quiet = std::rc::Rc::new(std::cell::Cell::new(false));
            i.reporter = Box::new(Noting(quiet));
            i
        };
        // What a native that took `OTHER` as a stack's name would have done.
        let disturbed = |i: &Interp| -> Option<String> {
            let mut stacks = i.stack_names();
            stacks.sort();
            if stacks != ["main", OTHER] {
                return Some(format!("the stacks are now {stacks:?}"));
            }
            let now: Vec<String> = i
                .snapshot_of(OTHER)
                .iter()
                .map(BundValue::display)
                .collect();
            let was: Vec<String> = held.iter().map(BundValue::display).collect();
            if now != was {
                return Some(format!("{OTHER} now holds {now:?}"));
            }
            (i.current_name() != "main")
                .then(|| format!("the current stack is now {}", i.current_name()))
        };
        assert_eq!(disturbed(&prepared(&[], None)), None, "as prepared");

        // **The detector fires on natives that do take a name**, one for each
        // of its three arms, so a pass below is not the detector being blind.
        for (word, name, arm) in [
            ("to_stack", OTHER, "current"),
            ("ensure_stack", "zz_made", "stacks are"),
            ("clear_in", OTHER, "holds"),
        ] {
            let mut i = prepared(&[BundValue::str(name)], None);
            i.eval_indexed(&[BundValue::call(word)])
                .unwrap_or_else(|(_, e)| panic!("{word} runs: {}", e.0));
            let why = disturbed(&i).unwrap_or_else(|| panic!("{word} was not seen"));
            assert!(why.contains(arm), "{word}: {why}");
        }

        let (mut runs, mut oks) = (0usize, 0usize);
        let mut offenders = std::collections::BTreeSet::new();
        for (name, e) in &unvaried {
            if ACTS_ON_HOST.contains(&name.as_str()) {
                continue;
            }
            let depth = usize::from(e.consumes);
            let bench = name.ends_with('.') || name.ends_with(',');
            let varied = varied_of(name, e);
            let wb: Vec<Option<usize>> = if bench {
                std::iter::once(None).chain((0..k).map(Some)).collect()
            } else {
                vec![None]
            };
            // Each operand beneath the varied ones takes the name in turn.
            for at in 0..depth - varied {
                for mut n in 0..k.pow(varied as u32) {
                    let mut ops = vec![BundValue::int(7); depth - varied];
                    ops[at] = BundValue::str(OTHER);
                    for _ in 0..varied {
                        ops.push(palette[n % k].clone());
                        n /= k;
                    }
                    for w in &wb {
                        let mut i = prepared(&ops, w.map(|x| &palette[x]));
                        let r = i.eval_indexed(&[BundValue::call(name)]);
                        runs += 1;
                        oks += usize::from(r.is_ok());
                        if let Some(why) = disturbed(&i) {
                            offenders
                                .insert(format!("{name}, operand {at} from the bottom: {why}"));
                        }
                    }
                }
            }
        }
        assert!(
            offenders.is_empty(),
            "a native used an operand the palette leaves at `7` as a stack's name: \
             {offenders:#?}"
        );
        // Thirteen natives were run, and some run of them reached `Ok` with
        // the name in place: the scan is not a list of early type errors.
        assert!(runs > 0 && oks > 0, "{runs} runs, {oks} of them Ok");
    }

    /// **Criterion 28 — D48, F94, D55.** Every fixed-effect native, run under
    /// the effect audit against a palette of fifteen operand kinds, with the top
    /// two operands drawn from every pair of kinds (deeper ones and three
    /// padding values are `7`), and — for a workbench form, a name ending in
    /// `.` or `,` — against every kind on the workbench as well.
    ///
    /// Two assertions. **No run breaches its declared effect.** And **the
    /// natives that some run brought to `Ok` with no breach are exactly the
    /// ones `tests/golden/PROMOTABLE.txt` lists.** That list is what RFC-0005
    /// §S5's promotion may cross (D48): a native nothing brought to `Ok` has a
    /// pair nothing has checked, and compiled code syncs before it as it does
    /// before an embedder's. Corpus reach is criterion 24's; this one reaches
    /// the words no program calls. It found `drop_stack` (F94).
    ///
    /// `BUND2_UPDATE_PROMOTABLE=1 cargo test -p bund2-stdlib promotable`
    /// rewrites the list after a deliberate change; the diff is the review.
    #[test]
    fn every_fixed_effect_native_keeps_its_pair_over_the_promotable_palette() {
        let mut setup = Interp::new();
        crate::register_all(&mut setup.registry);
        let src = format!("{CLASS}\n{KINDS}");
        setup
            .eval(&bund2_syntax::compile(&src).expect("compiles"))
            .expect("the palette builds");
        let palette = setup.snapshot();
        assert_eq!(palette.len(), 15, "fifteen operand kinds");
        // Kinds that display as their full rendering, id and stamp included:
        // the lambdas and the object. An answer built from one depends on
        // identity and time, which F14 says are not behaviour, and a word that
        // case-converts it respells `id:` in ways no scrubbing keeps up with.
        // D55's comparison skips tuples holding one; the breach, observation
        // and intact checks still run on them.
        let f14_kind: Vec<bool> = palette
            .iter()
            .map(|v| v.display().to_ascii_lowercase().contains("stamp"))
            .collect();
        let template = setup.registry.clone();
        let natives: Vec<(String, bund2_api::StackEffect)> = setup
            .registry
            .declared_effects()
            .into_iter()
            .filter(|(n, e)| {
                !e.opaque
                    && !ACTS_ON_HOST.contains(&n.as_str())
                    && !FEATURE_GATED.contains(&n.as_str())
            })
            .collect();

        let k = palette.len();
        let mut breaches = std::collections::BTreeSet::new();
        let mut reached = std::collections::BTreeSet::new();
        // D55: natives seen reading beyond their operands, with why.
        let mut reporters = std::collections::BTreeSet::new();
        let mut observers: std::collections::BTreeMap<String, String> =
            std::collections::BTreeMap::new();
        // What lies beneath the operands: the usual padding, and other values
        // for the comparison.
        let pad_a = vec![BundValue::int(7); 3];
        let pad_c = vec![
            BundValue::str("pad"),
            BundValue::float(0.5),
            BundValue::int(-3),
        ];
        for (name, e) in &natives {
            let depth = usize::from(e.consumes);
            let bench = name.ends_with('.') || name.ends_with(',');
            // A workbench form varies its top operand and the workbench; any
            // other varies its top two operands.
            let varied = depth.min(if bench { 1 } else { 2 });
            let tuples: Vec<Vec<usize>> = (0..k.pow(varied as u32))
                .map(|mut n| {
                    (0..varied)
                        .map(|_| {
                            let d = n % k;
                            n /= k;
                            d
                        })
                        .collect()
                })
                .collect();
            let wb: Vec<Option<usize>> = if bench {
                std::iter::once(None).chain((0..k).map(Some)).collect()
            } else {
                vec![None]
            };
            // D55, decided per native: whether two identical runs ever
            // differed, and the first difference of each kind.
            let (mut nondet, mut det_diff, mut kind_diff): (bool, Option<String>, Option<String>) =
                (false, None, None);
            for t in &tuples {
                for w in &wb {
                    // The operands: `7`s below the varied ones, up to the
                    // declared depth, then the varied kinds on top.
                    let mut ops: Vec<BundValue> = vec![BundValue::int(7); depth - varied];
                    ops.extend(t.iter().map(|&x| palette[x].clone()));
                    let wbv = w.map(|x| palette[x].clone());
                    let run = |pad: &[BundValue]| {
                        run_one(&template, name, e.produces, pad, &ops, wbv.as_ref())
                    };
                    // How many more identical runs F163's recheck makes.
                    // Sixteen puts a two-outcome coin at 1 in 131,072 and
                    // `string.random.word` far beyond counting.
                    const RECHECKS: usize = 16;
                    // D55's differential: padded twice, so a deterministic
                    // native answers alike both times; with nothing beneath
                    // its operands; and with other values beneath.
                    let a1 = run(&pad_a);
                    let a2 = run(&pad_a);
                    let b = run(&[]);
                    let c = run(&pad_c);
                    if a1.ok && a1.breaches.is_empty() {
                        reached.insert(name.clone());
                    }
                    for r in [&a1, &a2, &b, &c] {
                        if r.reported {
                            reporters.insert(name.clone());
                        }
                        breaches.extend(r.breaches.iter().cloned());
                        if let Some(o) = r.observed.first() {
                            observers.entry(name.clone()).or_insert_with(|| o.clone());
                        }
                        if r.ok && !r.intact {
                            observers.entry(name.clone()).or_insert_with(|| {
                                "changes the values beneath its operands".to_string()
                            });
                        }
                    }
                    let compare =
                        !t.iter().any(|&x| f14_kind[x]) && !w.is_some_and(|x| f14_kind[x]);
                    if compare {
                        if !a1.same(&a2) {
                            nondet = true;
                        }
                        let other = if a1.same(&b) { &c } else { &b };
                        if det_diff.is_none() && !a1.same(other) {
                            // **F163: ask again before calling it an
                            // observer.** `a1` and `a2` are the only evidence
                            // so far that this native is deterministic, and
                            // for a native with *no operands* there is one
                            // tuple, so that is one comparison in the whole
                            // audit. `string.random.word` draws `et` 4.8% of
                            // the time; two draws coincide in 0.95% of runs,
                            // the native then looks deterministic, and the
                            // difference below is read as observation --
                            // failing this test about once in 105 for a
                            // reason that is not in the code under test.
                            //
                            // So the identical run is repeated here, where it
                            // is cheap: only a native about to be flagged
                            // pays, and a real observer agrees with itself
                            // every time and is flagged exactly as before.
                            if !nondet && (0..RECHECKS).any(|_| !a1.same(&run(&pad_a))) {
                                nondet = true;
                            }
                            det_diff = Some(differs_why(&a1, other));
                        }
                        let other = if a1.same_kind(&b) { &c } else { &b };
                        if kind_diff.is_none() && !a1.same_kind(other) {
                            kind_diff = Some(differs_why(&a1, other));
                        }
                    }
                }
            }
            // A native that answered two identical runs differently even once
            // is random, and is compared by status and kinds alone everywhere;
            // one lucky match on a single tuple does not make it deterministic.
            if let Some(w) = if nondet { kind_diff } else { det_diff } {
                observers.entry(name.clone()).or_insert(w);
            }
        }
        let shown: Vec<&String> = breaches.iter().take(20).collect();
        assert!(
            breaches.is_empty(),
            "{} breach(es) of a declared effect, first 20:\n{shown:#?}",
            breaches.len()
        );

        // **D71's list against what ran — the twenty-third review's S4.**
        // `promotable::REPORTS_MID_BODY` is kept by hand and F157 is what that
        // cost: a reporting native was certified crossable. Every native this
        // audit runs has a fixed effect, so one that reported here is one D68
        // does not refuse, and it has to be on the list. One-directional: a
        // listed word that stayed quiet under this palette (`alias`, or a
        // `log.*` word beneath the threshold) is not a failure.
        let unlisted: Vec<&String> = reporters
            .iter()
            .filter(|n| !crate::promotable::reports_mid_body(n))
            .collect();
        assert!(
            unlisted.is_empty(),
            "fixed-effect natives reported through `Vm::report` and are not in \
             `promotable::REPORTS_MID_BODY`: {unlisted:?}"
        );

        // D55: a native seen reading beyond its operands is never crossed.
        let promotable: std::collections::BTreeSet<String> = reached
            .iter()
            .filter(|n| !observers.contains_key(*n))
            .cloned()
            .collect();

        // **Natives the host decides.** `system.ipv6` answers `Err` on a host
        // with no IPv6 address and `system.locale` on one with no locale set
        // (`crates/bund2-stdlib/src/host.rs`), which is the usual state of a
        // CI runner or a container. `PROMOTABLE.txt` is one file for every
        // host and lists both, from a host that has both. So a host where one
        // of them fails is not shown a stale list: the native is unreached
        // *here*, which says nothing about the list. Their pair is `0 -> 1`
        // on `Ok` and nothing is pushed on `Err`, so crossing one costs no
        // meaning on either kind of host.
        //
        // Kept by hand, as the two lists above are. A third such native shows
        // as `no longer reached` on the host where it fails.
        //
        // RFC-0025 criterion 10: `env.home` answers `Err` where `HOME` is
        // unset and `env.user` where `USER` and `LOGNAME` both are, so they
        // are listed from a host that has them.
        // RFC-0025 criterion 10: `term.size` answers `Err` off a terminal, so
        // the list is regenerated at one.
        const HOST_DECIDED: [&str; 5] = [
            "system.ipv6",
            "system.locale",
            "env.home",
            "env.user",
            "term.size",
        ];
        let absent_here: Vec<&str> = HOST_DECIDED
            .iter()
            .copied()
            .filter(|n| !reached.contains(*n))
            .collect();

        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let list = root.join("tests/golden/PROMOTABLE.txt");
        if std::env::var_os("BUND2_UPDATE_PROMOTABLE").is_some() {
            // A list written here would drop them for every host.
            assert!(
                absent_here.is_empty(),
                "this host cannot regenerate PROMOTABLE.txt: {absent_here:?} answered `Err` \
                 on it, and the list is written from a host where they answer `Ok`"
            );
            let mut out = String::from(
                "# Natives RFC-0005 §S5's promotion may cross (D48, D55): every\n\
                 # fixed-effect native criterion 28's palette brought to `Ok` with no\n\
                 # breach of its declared effect, and that D55's audit did not see\n\
                 # reading beyond its operands. Anything absent is synced before, as an\n\
                 # embedder's native is. Written by BUND2_UPDATE_PROMOTABLE=1 cargo\n\
                 # test -p bund2-stdlib promotable; never edited by hand.\n\
                 #\n\
                 # **One file, two builds — F123.** A native behind a Cargo feature is\n\
                 # registered in one build and not the other, so no content here could\n\
                 # be true for both: listed, the default build reports it `no longer\n\
                 # reached`; absent, `--all-features` reports it `now reached`. Such\n\
                 # natives are excluded from the audit in both builds (`FEATURE_GATED`,\n\
                 # crates/bund2-stdlib/src/lib.rs) and named below. Unlisted is the\n\
                 # conservative answer: promotion syncs before them as before an\n\
                 # embedder's native, which costs speed and never meaning.\n",
            );
            out.push_str(&format!(
                "# {} promotable of {} reached, of {} fixed-effect natives; {} reached natives\n\
                 # observe beyond their operands (D55) and are never crossed.\n",
                promotable.len(),
                reached.len(),
                natives.len(),
                reached.len() - promotable.len()
            ));
            for n in &promotable {
                out.push_str(n);
                out.push('\n');
            }
            out.push_str(
                "#\n# Reached, but seen reading beyond their operands (D55), so never crossed:\n",
            );
            for (n, why) in &observers {
                if reached.contains(n) {
                    out.push_str(&format!("# observes: {n} — {why}\n"));
                }
            }
            // What the palette never brought to `Ok`, so the list says what it
            // withholds. Comment lines, so the comparison below ignores them.
            out.push_str("#\n# Fixed-effect natives the palette never brought to `Ok`:\n");
            for (n, _) in &natives {
                if !reached.contains(n) {
                    out.push_str(&format!("# not reached: {n}\n"));
                }
            }
            // **The feature-gated names the header promises** — F123. Written
            // whichever build regenerates the file, because the exclusion is a
            // property of the audit rather than of the build that ran it: a
            // reader must be able to see what was withheld without opening
            // `lib.rs`.
            out.push_str(
                "#\n# Excluded in both builds because a Cargo feature decides whether they\n\
                 # exist at all (F123); never crossed by promotion:\n",
            );
            for n in FEATURE_GATED {
                out.push_str(&format!("# feature-gated: {n}\n"));
            }
            std::fs::write(&list, out).expect("writes the list");
            return;
        }
        let listed: std::collections::BTreeSet<String> = std::fs::read_to_string(&list)
            .expect("tests/golden/PROMOTABLE.txt exists")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
            .map(str::to_string)
            .collect();
        let gained: Vec<&String> = promotable.difference(&listed).collect();
        let lost: Vec<&String> = listed
            .difference(&promotable)
            .filter(|n| !absent_here.contains(&n.as_str()))
            .collect();
        // Why each lost native left, when D55 is the reason, so the review of a
        // stale list does not need the list rewritten first.
        let why: Vec<String> = lost
            .iter()
            .filter_map(|n| observers.get(*n).map(|w| format!("{n}: {w}")))
            .collect();
        assert!(
            gained.is_empty() && lost.is_empty(),
            "PROMOTABLE.txt is stale: now reached {gained:?}, no longer reached {lost:?}; \
             of those, D55 observers: {why:#?}"
        );
    }

    /// **RFC-0005 assumption 27, checked.** Every scan in this module cuts a
    /// file at its first `#[cfg(test)]` module and reads what precedes it, so
    /// shipped code after a test module is code no scan sees. `world.rs` had
    /// five functions there and `console.rs` one (the twenty-third review's
    /// S2). After the first test module, the only items a file may open at
    /// column 0 are further test modules.
    #[test]
    fn nothing_shipped_follows_a_test_module() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut dirs = vec![src.clone()];
        let mut found = Vec::new();
        let mut files = 0usize;
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(&dir).expect("src exists") {
                let path = entry.expect("entry").path();
                if path.is_dir() {
                    dirs.push(path);
                    continue;
                }
                if path.extension().is_none_or(|x| x != "rs") {
                    continue;
                }
                files += 1;
                let text = std::fs::read_to_string(&path).expect("reads");
                let Some((_, after)) = text.split_once("#[cfg(test)]\nmod ") else {
                    continue;
                };
                let mut gated = false;
                for line in after.lines().skip(1) {
                    // By keyword rather than "anything at column 0": a test's
                    // multi-line string literal puts Bund source there.
                    const OPENERS: [&str; 12] = [
                        "fn ",
                        "pub ",
                        "const ",
                        "static ",
                        "struct ",
                        "enum ",
                        "impl",
                        "type ",
                        "use ",
                        "mod ",
                        "macro_rules!",
                        "#[",
                    ];
                    if !OPENERS.iter().any(|o| line.starts_with(o)) {
                        continue;
                    }
                    if line == "#[cfg(test)]" {
                        gated = true;
                        continue;
                    }
                    if !(gated && line.starts_with("mod ")) {
                        found.push(format!("{}: {line}", path.display()));
                    }
                    gated = false;
                }
            }
        }
        assert!(
            files > 20,
            "the scan found {files} files; it is looking in the wrong place"
        );
        assert!(
            found.is_empty(),
            "shipped code after a test module, unseen by the scans: {found:#?}"
        );
    }

    /// **Criterion 25.** No shipped code in this crate reports at `Error`
    /// severity. Natives return errors; the embedder reports them after
    /// evaluation has returned. A native that reported one mid-body would get
    /// a stack snapshot under the default reporter while values were promoted.
    /// A source scan, so it sees paths no run reaches; each file is cut at its
    /// first `#[cfg(test)]` module, which in this crate always runs to the end.
    ///
    /// **It walks subdirectories** (RFC-0013 §S6, criterion 12a): it read
    /// `src/` alone, with one `read_dir`, and a native under `kb/` would have
    /// been out of its sight. It counts the files it reads under `kb/`, as
    /// `nothing_shipped_follows_a_test_module` counts its own, so a scan that
    /// stops descending fails here rather than passing on nothing.
    #[test]
    fn no_native_reports_at_error_severity() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut found = Vec::new();
        let mut dirs = vec![src.clone()];
        let mut under_kb = 0usize;
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(&dir).expect("src exists") {
                let path = entry.expect("entry").path();
                if path.is_dir() {
                    dirs.push(path);
                    continue;
                }
                if path.extension().is_none_or(|x| x != "rs") {
                    continue;
                }
                if path.starts_with(src.join("kb")) {
                    under_kb += 1;
                }
                let text = std::fs::read_to_string(&path).expect("reads");
                let shipped = text.split("#[cfg(test)]\nmod ").next().unwrap_or_default();
                for (n, line) in shipped.lines().enumerate() {
                    // **Comments are skipped, as D71's sibling scan already does.**
                    // The claim is about code; a doc comment *explaining* why a
                    // native does not report at `Error` severity names the thing
                    // it is promising not to do, and the first such comment —
                    // `logging.rs`'s, on D90's `log.error` mapping to `Warning` —
                    // was reported as a violation. A comment cannot report
                    // anything, so this is strictly more precise rather than
                    // weaker.
                    let t = line.trim_start();
                    if t.starts_with("//") {
                        continue;
                    }
                    if t.contains("Diagnostic::error") || t.contains("Severity::Error") {
                        found.push(format!("{}:{}", path.display(), n + 1));
                    }
                }
            }
        }
        assert!(
            under_kb > 0,
            "the scan read no file under src/kb/; it is not descending"
        );
        assert!(found.is_empty(), "reports at Error severity: {found:?}");
    }

    /// **D71's set: every native that reports a `Warning` or `Notice`
    /// mid-body** — F137, RFC-0005 §S5's reporter rule.
    ///
    /// A crossed call holds values in registers across it, and
    /// `Interp::report` snapshots the stack when the reporter wants one for
    /// that severity — so a native reporting mid-body while a crossing is live
    /// would show a **short stack**, which is Q34's shape. D71 keeps such a
    /// native out of the crossable table rather than reading the reporter, and
    /// this is what stops that table going stale: shipped code that gains a
    /// sixth report site fails here until it is named, and whoever names it has
    /// to decide whether it is reachable as a crossed call.
    ///
    /// **Being on this list is not the same as being excluded.** Four of the
    /// five are already unreachable as a crossed call — `while`, `for` and
    /// `*loop` are `StackEffect::opaque`, and `run_error` is a conditional arm
    /// run by `!`, which is opaque too. Only `alias` needs
    /// `promotable::REPORTS_MID_BODY`, and
    /// `a_native_that_reports_mid_body_is_not_crossable` asserts that end.
    ///
    /// A source scan, cut at each file's test module as criterion 25's is, and
    /// descending into subdirectories as criterion 11's does.
    #[test]
    fn every_native_reporting_mid_body_is_named() {
        const REPORTS: [&str; 15] = [
            // A notice, when a TRY block left an error the EXCEPT arm runs.
            "conditional.rs: run_error",
            // A warning, when the exit code is not an integer and 0 is taken
            // (F178). `StackEffect::opaque`, so no crossing reaches it.
            "host.rs: bund_exit",
            "control.rs: for_base",
            "control.rs: while_base",
            "seq.rs: loop_over_base",
            // The one that matters: `eff(2, 0)`, certified by the palette, and
            // refused a crossing only by D71's gate.
            // D90: the five `log.*` words all construct their diagnostic here.
            "logging.rs: diagnostic",
            "singles.rs: alias",
            // F62: a lambda bound to `endcontext` is warned about. In
            // `promotable::REPORTS_MID_BODY` beside `alias`.
            "values.rs: register",
            // The two debug REPLs report a failing line and keep going -- the
            // reference prints it and keeps going, and D36 says a word reports
            // rather than printing. `Warning`, because the session has not
            // stopped.
            "terminal.rs: debug_shell",
            "terminal.rs: debug_word",
            // Its whole reachable behaviour: Bund2 has no `--distributed`, so the
            // word reports that and returns, as the reference logs and returns.
            "terminal.rs: debug_display_distributed_info",
            // D190: a run that keeps no profile is warned and goes on.
            // `StackEffect::opaque`, so no crossing reaches it.
            "terminal.rs: debug_profile",
            // RFC-0013's W1: a query past 10,000,000 inferences is warned
            // once and goes on (D39). Only the asking words report it, and
            // they are `StackEffect::opaque`, so no crossing reaches it.
            "kb/words.rs: warn",
            // F62's warning, shared with `register` (§S10): `eff(3, 0)`, and
            // in `promotable::REPORTS_MID_BODY` beside it.
            "kb/words.rs: kb_word",
            // RFC-0014 §S4, §S8: every `smysl.` warning, the parse's, the
            // writer's omissions, a withdrawn edge and a failed
            // `write_index`, comes through this one function. No `smysl.`
            // word is in `PROMOTABLE.txt`, so no crossing reaches it.
            "smysl/words.rs: warn",
        ];
        const QUALIFIERS: [&str; 5] = ["pub", "const", "unsafe", "async", "extern"];
        const REPORTS_AT: [&str; 2] = ["Diagnostic::warning", "Diagnostic::notice"];
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut found = std::collections::BTreeSet::new();
        let mut dirs = vec![src.clone()];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(&dir).expect("dir reads") {
                let path = entry.expect("entry").path();
                if path.is_dir() {
                    dirs.push(path);
                    continue;
                }
                if path.extension().is_none_or(|x| x != "rs") {
                    continue;
                }
                let file = path
                    .strip_prefix(&src)
                    .map(|p| p.display().to_string())
                    .unwrap_or_default();
                let text = std::fs::read_to_string(&path).expect("reads");
                let shipped = text.split("#[cfg(test)]\nmod ").next().unwrap_or_default();
                let mut current = String::new();
                for line in shipped.lines() {
                    let t = line.trim_start();
                    if t.starts_with("//") {
                        continue;
                    }
                    if let Some(at) = t.find("fn ") {
                        let head_ok = t[..at].split_whitespace().all(|w| {
                            QUALIFIERS.iter().any(|q| w.starts_with(q)) || w.starts_with('"')
                        });
                        if head_ok {
                            current = t[at + 3..]
                                .split(['(', '<'])
                                .next()
                                .unwrap_or_default()
                                .to_string();
                        }
                    }
                    if REPORTS_AT.iter().any(|m| line.contains(m)) {
                        found.insert(format!("{file}: {current}"));
                    }
                }
            }
        }
        let named: std::collections::BTreeSet<String> =
            REPORTS.iter().map(|s| (*s).to_string()).collect();
        assert_eq!(
            found, named,
            "D71's mid-body reporting set and what shipped code actually reports differ"
        );
    }

    /// **D73's set: every native that changes which stack is current** — F140.
    ///
    /// Promotion syncs by *pushing*, and a push goes to whatever stack is
    /// current at that moment. A callee that changes the current stack while
    /// values are held in registers therefore moves them — the body's final
    /// sync lands them on the stack in force after the call, where Tier 0 put
    /// them before it. F140 measured that: `:w { 1 2 + stacks_left }` left one
    /// value on the wrong stack at the shipped threshold.
    ///
    /// `promotable::SWITCHES_STACK` keeps these out of the crossable table, and
    /// this is what stops that list going stale: shipped code that gains a
    /// new switcher fails here until someone names it and decides whether it
    /// is reachable as a crossed call.
    ///
    /// A source scan, cut at each file's test module as criterion 25's is, and
    /// descending into subdirectories as criterion 11's does.
    #[test]
    fn every_native_that_changes_the_current_stack_is_named() {
        const SWITCHES: [&str; 21] = [
            // Restores the stack it came from, but a scan cannot tell that and
            // the gate does not lean on it.
            "conditional.rs: endcontext",
            // **F195.** These push to, create or drop a stack by name. A stack
            // a push or an `ensure` creates becomes current (F89), and
            // dropping the current one moves the front.
            "singles.rs: conditional_move",
            "stack.rs: drop_stack",
            "stack.rs: dup_many_in",
            "stack.rs: dup_one_in",
            "stack.rs: ensure_stack",
            "stack.rs: ensure_stack_with_capacity",
            "stack.rs: fold_stack",
            "stack.rs: move_from",
            "stack.rs: move_word",
            "stack.rs: return_to",
            "stack.rs: rotate_stack_left",
            "stack.rs: rotate_stack_right",
            // The two that F140 is actually about: `eff(0, 0)`, so a crossing
            // syncs nothing before them.
            "stack.rs: stacks_left",
            "stack.rs: stacks_right",
            "stack.rs: swap_in",
            "stack.rs: to_current",
            "stack.rs: to_stack",
            "world.rs: load_stacks",
            // RFC-0013 §S5: a bridge runs λ on a scratch stack, switches
            // back if the scratch stack is still current, and drops it. The
            // asking words that reach it are `StackEffect::opaque`. §S16's
            // `ask` runs the same steps for a question.
            "kb/bridge.rs: ask",
            "kb/bridge.rs: run",
        ];
        const QUALIFIERS: [&str; 5] = ["pub", "const", "unsafe", "async", "extern"];
        const SWITCHERS: [&str; 7] = [
            ".to_stack(",
            ".rotate_stacks_left(",
            ".rotate_stacks_right(",
            // A stack these create becomes current (F89), and dropping the
            // current one moves the front. The scan did not look for them
            // until F195.
            ".ensure_stack(",
            ".ensure_stack_with_capacity(",
            ".push_to(",
            ".drop_stack(",
        ];
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut found = std::collections::BTreeSet::new();
        let mut dirs = vec![src.clone()];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(&dir).expect("dir reads") {
                let path = entry.expect("entry").path();
                if path.is_dir() {
                    dirs.push(path);
                    continue;
                }
                if path.extension().is_none_or(|x| x != "rs") {
                    continue;
                }
                let file = path
                    .strip_prefix(&src)
                    .map(|p| p.display().to_string())
                    .unwrap_or_default();
                let text = std::fs::read_to_string(&path).expect("reads");
                let shipped = text.split("#[cfg(test)]\nmod ").next().unwrap_or_default();
                let mut current = String::new();
                for line in shipped.lines() {
                    let t = line.trim_start();
                    if t.starts_with("//") {
                        continue;
                    }
                    if let Some(at) = t.find("fn ") {
                        let head_ok = t[..at].split_whitespace().all(|w| {
                            QUALIFIERS.iter().any(|q| w.starts_with(q)) || w.starts_with('"')
                        });
                        if head_ok {
                            current = t[at + 3..]
                                .split(['(', '<'])
                                .next()
                                .unwrap_or_default()
                                .to_string();
                        }
                    }
                    if SWITCHERS.iter().any(|m| line.contains(m)) {
                        found.insert(format!("{file}: {current}"));
                    }
                }
            }
        }
        let named: std::collections::BTreeSet<String> =
            SWITCHES.iter().map(|s| (*s).to_string()).collect();
        assert_eq!(
            found, named,
            "D73's stack-switching set and what shipped code actually switches differ"
        );
    }

    /// **Criterion 11's path set — RFC-0005 §S8, the twelfth review's S1.**
    /// Every function in this crate whose shipped code calls `Vm::eval_lambda`,
    /// `Vm::apply` or `Vm::scoped_call`. Each re-enters evaluation and spends a
    /// Rust frame per level, so each is a path criterion 11 measures `c_p` and
    /// `δ_p` over. A new re-entering function fails this test until it is
    /// named below, so the set cannot go stale the way a list kept in prose
    /// did, twice. A source scan, cut at each file's test module as criterion
    /// 25's is; a closure counts under the function it is written in. It
    /// matches each call in its method form and its path form (`vm.apply(`,
    /// `Vm::apply(`), reads a function head whatever its qualifiers, and
    /// descends into subdirectories (the thirteenth review's S2). It cannot
    /// see a call made through a function pointer or a macro, nor anything
    /// outside this crate (RFC-0005 assumption 24).
    #[test]
    fn every_reentering_function_is_named() {
        const REENTERING: [&str; 37] = [
            // RFC-0008 §W2: a line typed at a debugger stop, applied value by
            // value. Called from a safepoint and never from a native.
            "lib.rs: eval_line",
            "conditional.rs: run_context",
            "conditional.rs: run_error",
            "conditional.rs: run_ifthenelse",
            "conditional.rs: run_through",
            "conditional.rs: run_tryexcept",
            "control.rs: for_base",
            "control.rs: while_base",
            "data.rs: run_csv",
            "data.rs: run_sqlite",
            // `True` and `False` apply a CALL to `object`, as the reference
            // does, so a rebound `object` reaches them — which is exactly why
            // it re-enters rather than calling `object_word` directly.
            "oop.rs: bool_object",
            "oop.rs: dispatch_method",
            // `List`, `Floats` and `Intervals` apply a CALL to `object`, as
            // `bool_object` does and for its reason: a rebound `object` must
            // reach them too (RFC-0010 S1).
            "oop.rs: empty_of",
            // D225: `Integer` and `Float` apply a CALL to `object` for the
            // same reason.
            "oop.rs: number_object",
            // D223, D224: every number method applies a CALL to an operator
            // word through `operate`, so a rebound `+` reaches `Number`'s `+`
            // too.
            "oop.rs: operate",
            // D225: `not`, `size` and `isEmpty` apply `not` and `len` the same
            // way.
            "oop.rs: operate_one",
            "oop.rs: run_init",
            // RFC-0025 §S5: `filter` runs its lambda per element, and `pipe`
            // runs each stage, a LAMBDA or a STRING applied as a CALL.
            "pipes.rs: filter_word",
            "pipes.rs: pipe_word",
            "seq.rs: loop_base",
            "seq.rs: loop_over_base",
            "seq.rs: map_base",
            "seq.rs: times_base",
            "singles.rs: apply",
            "singles.rs: conditional_move",
            // `do` runs its lambda in a loop until the stack empties, and
            // `resolve` applies a PTR to whatever it found.
            "singles.rs: do_base",
            "singles.rs: eval_source_in",
            "singles.rs: resolve_word",
            // `debug.run` is `bund.eval` with a safepoint offered before each
            // term (D113.5).
            "terminal.rs: debug_run",
            // `debug` applies each value it steps over, so a stepped word can do
            // anything the language can -- which is the point of the word.
            "terminal.rs: debug_word",
            "terminal.rs: input_loop",
            // `execute_value` delegates to `execute_reached`, whose worklist
            // (F114) calls this for one value at a time. It holds both calls:
            // a name through `Vm::apply`, a reached lambda through
            // `Vm::eval_lambda` (F113).
            "values.rs: execute_one",
            // `text`, a closure in the registration: it applies a TEXTBUFFER,
            // which pushes, so it cannot recurse.
            "values.rs: register_words",
            // RFC-0013 §S5: a bridge's `scoped_call`. Opaque words reach it,
            // and `stack_ok` bounds a λ that runs another query. §S16: the
            // `ask` lambda's, the same way.
            "kb/bridge.rs: ask",
            "kb/bridge.rs: run",
            // RFC-0013 §S11: `query` runs `lambda` once per answer, as
            // `sqlite`'s runner runs its lambda once per row.
            "kb/query.rs: run_query",
            // RFC-0014 §S6: the `smysl` conditional runs `lambda` once per
            // unit its answer names, as `query`'s runner does. Scanned in
            // every build, though compiled only under `smysl`.
            "smysl/query.rs: run_smysl",
        ];
        const QUALIFIERS: [&str; 5] = ["pub", "const", "unsafe", "async", "extern"];
        // `.apply_placed(` is `.apply(` for an included file's top level, and
        // `.scoped_call_from(` is `.scoped_call(` for a placed body (D241).
        const CALLS: [&str; 10] = [
            ".eval_lambda(",
            ".apply(",
            ".apply_placed(",
            "::apply_placed(",
            ".scoped_call(",
            ".scoped_call_from(",
            "::eval_lambda(",
            "::apply(",
            "::scoped_call(",
            "::scoped_call_from(",
        ];
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut found = std::collections::BTreeSet::new();
        let mut dirs = vec![src.clone()];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(&dir).expect("dir reads") {
                let path = entry.expect("entry").path();
                if path.is_dir() {
                    dirs.push(path);
                    continue;
                }
                if path.extension().is_none_or(|x| x != "rs") {
                    continue;
                }
                let file = path
                    .strip_prefix(&src)
                    .map(|p| p.display().to_string())
                    .unwrap_or_default();
                let text = std::fs::read_to_string(&path).expect("reads");
                let shipped = text.split("#[cfg(test)]\nmod ").next().unwrap_or_default();
                let mut current = String::new();
                for line in shipped.lines() {
                    let t = line.trim_start();
                    if t.starts_with("//") {
                        continue;
                    }
                    // A head is `fn ` preceded only by qualifiers: `pub(super)`,
                    // `const`, `unsafe`, `async`, `extern "C"` and the like.
                    if let Some(at) = t.find("fn ") {
                        let head_ok = t[..at].split_whitespace().all(|w| {
                            QUALIFIERS.iter().any(|q| w.starts_with(q)) || w.starts_with('"')
                        });
                        if head_ok {
                            current = t[at + 3..]
                                .split(['(', '<'])
                                .next()
                                .unwrap_or_default()
                                .to_string();
                        }
                    }
                    if CALLS.iter().any(|m| line.contains(m)) {
                        found.insert(format!("{file}: {current}"));
                    }
                }
            }
        }
        let named: std::collections::BTreeSet<String> =
            REENTERING.iter().map(|s| (*s).to_string()).collect();
        assert_eq!(
            found, named,
            "criterion 11's path set and the functions that re-enter evaluation differ"
        );
    }
}
