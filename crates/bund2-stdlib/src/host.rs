//! The host-touching words: script arguments, the filesystem, the clock, the
//! process title, and `io.graph`.
//!
//! **What `--noio` switches off, and how.** The reference swaps each I/O word
//! for a stub that fails with `bund <GROUP> functions disabled with --noio`,
//! choosing at registration (`reference/Bund/src/stdlib/functions/filesystem/cwd.rs:34-38`
//! and each sibling). [`register`] does the same from [`HostOptions`]. The
//! group named in the message is the reference's, including `fs.rm`'s, which
//! says `FS.CP` because `fs.rm` shares `fs.cp`'s file and stub
//! (`reference/Bund/src/stdlib/functions/filesystem/cp.rs:133-152`).
//! `args`, `sleep.seconds` and `io.graph` have no gate in the reference, and
//! none here.
//!
//! **`bund/system`'s path pair is here for subsystem cohesion, not because it
//! touches the host.** `system.path.split` and `system.path.filename`
//! manipulate a string and read no filesystem, and the reference does not gate
//! them with `--noio`: `init_stdlib` takes the command line and never consults
//! it (`reference/Bund/src/stdlib/functions/system/unixpath.rs`, `init_stdlib`).
//! They live beside `system.setproctitle` and `sleep.seconds` because all of
//! `bund/system` maps to one reference directory.
//!
//! **None of these can print twice the same way on every machine** except
//! `io.graph`, `args` on an empty command line, and the failure paths. The
//! probe `tests/probes/host-words.bund` pins those; the rest are unit-tested.

use std::sync::Mutex;

use bund2_api::{Error, Registry, StackEffect, Vm, WordKind};
use bund2_value::{BundValue, LIST, STRING};

use path_absolutize::Absolutize;

use crate::wb::Side;

fn eff(consumes: u8, produces: u8) -> StackEffect {
    StackEffect::fixed(consumes, produces)
}

/// How the host words are registered. The reference reads these from its
/// command line (`reference/Bund/src/cmd/mod.rs:139-146`).
#[derive(Debug, Clone, Copy, Default)]
pub struct HostOptions {
    /// `--noio`: register the I/O words as stubs that fail.
    pub noio: bool,
    /// `--nocolor`: `debug.display_hostinfo` draws its table without colour
    /// (`reference/Bund/src/stdlib/functions/debug_fun/debug_display_hostinfo.rs:156-160`).
    pub nocolor: bool,
    /// `--noeval`: `bund.eval` and `use` fail instead of evaluating
    /// (`reference/Bund/src/cmd/mod.rs:142-143`).
    pub noeval: bool,
    /// `--noexec`: the words that start a process (`proc.*`, `system.shell`)
    /// and SMYSL's library fail instead (RFC-0025 §S4). Under `--noio` too,
    /// the `--noio` text is the one reported (R7). Bund2's own flag.
    pub noexec: bool,
    /// The embedder's clock (RFC-0026 §S8), `None` for the real one. No
    /// command-line flag sets it (D313 Q10). It reaches the VM through its
    /// context, where a clock the context already has wins (T19).
    pub clock: Option<bund2_api::os::Clock>,
}

/// `bund.exit` — end the program (D52)
/// (`reference/Bund/src/stdlib/functions/bund/bund_exit.rs:10-31`).
///
/// With an empty stack the code is 0. Otherwise it is the value on top, and a
/// value that is not an INTEGER is logged and taken as 0 (`:22-28`). The code
/// is truncated `as i32` (`:30`). Where the reference calls `process::exit`,
/// this asks the embedder to end the program, and nothing after it runs.
fn bund_exit(vm: &mut dyn Vm) -> Result<(), Error> {
    let code = match vm.pull() {
        None => 0,
        Some(v) => v.as_int().unwrap_or_else(|| {
            // The reference logs this at error level and exits 0 (`:22-28`).
            // A warning, because the program is ending as it asked to.
            vm.report(bund2_api::diag::Diagnostic::warning(
                "Error in casting error code for exit: This Dynamic type is not integer",
            ));
            0
        }),
    };
    vm.request_exit(code as i32);
    Ok(())
}

/// The script's own arguments, the ones after `--`.
///
/// The reference keeps them in a global list that the runner fills before the
/// program starts (`reference/Bund/src/stdlib/functions/bund/bund_args.rs:12-17`,
/// filled at `reference/Bund/src/cmd/bund_script.rs:13-19`). A process runs one
/// script, so a process-wide list is the same shape.
static ARGS: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Set the script arguments `args` and `args.parse` answer with.
pub fn set_args(args: Vec<String>) {
    match ARGS.lock() {
        Ok(mut a) => *a = args,
        // A poisoned lock only means a panic elsewhere held it; the list is a
        // plain value and still the right thing to overwrite.
        Err(p) => *p.into_inner() = args,
    }
}

fn script_args() -> Result<Vec<String>, Error> {
    ARGS.lock()
        .map(|a| a.clone())
        .map_err(|e| Error(format!("Can not access ARGS: {e}")))
}

/// `args` — push the script arguments as a list of strings
/// (`reference/Bund/src/stdlib/functions/bund/bund_args.rs:20-36`).
fn args_word(vm: &mut dyn Vm) -> Result<(), Error> {
    let a = script_args()?;
    vm.push(BundValue::list(a.into_iter().map(BundValue::str).collect()));
    Ok(())
}

/// `args.parse` — split the script arguments into flags and plain arguments
/// with `argmap` (`bund_args.rs:39-81`).
///
/// Each flag maps to the list of values given for it, and `args` holds the
/// plain arguments. `args` is set **last** (`:78`), so a flag spelled `--args`
/// is overwritten by the plain list.
fn args_parse(vm: &mut dyn Vm) -> Result<(), Error> {
    let a = script_args()?;
    let (plain, flags) = argmap::parse(a.iter());
    let mut out = BundValue::map(Default::default());
    for (k, v) in flags {
        out = out.set(
            &k,
            BundValue::list(v.into_iter().map(BundValue::str).collect()),
        );
    }
    out = out.set(
        "args",
        BundValue::list(plain.into_iter().map(BundValue::str).collect()),
    );
    vm.push(out);
    Ok(())
}

/// The reference's depth guard for a word with a stack and a workbench form.
pub(crate) fn guard(vm: &dyn Vm, side: Side, prefix: &str) -> Result<(), Error> {
    if side.depth(vm) >= 1 {
        return Ok(());
    }
    Err(Error(match side {
        Side::Stack => format!("Stack is too shallow for inline {prefix}"),
        Side::Bench => format!("Workbench is too shallow for inline {prefix}"),
    }))
}

/// `fs.cwd` — push the working directory
/// (`reference/Bund/src/stdlib/functions/filesystem/cwd.rs:10-20`).
///
/// **The VM's** (RFC-0025 §S2): `current_dir()` at the call while the VM has
/// not moved, exactly as before, and the directory `fs.cd` stored once it
/// has. A moved directory that has since gone reports the system's error in
/// the reference's text, as `current_dir()` does for one removed under it.
fn fs_cwd(vm: &mut dyn Vm) -> Result<(), Error> {
    let cwd = vm
        .context()
        .current_dir()
        .map_err(|e| Error(format!("FS.CWD returned: {e}")))?;
    vm.push(BundValue::str(format!("{}", cwd.display())));
    Ok(())
}

/// Which entries a listing keeps:
/// `reference/Bund/src/stdlib/functions/filesystem/ls.rs:10-15`.
#[derive(Clone, Copy)]
enum Listing {
    Files,
    Directories,
    Both,
}

/// `fs.ls` and its variants — list a directory recursively
/// (`reference/Bund/src/stdlib/functions/filesystem/ls.rs:19-68`).
///
/// The directory comes from the word's side, but **the list always goes to the
/// stack** (`:66`), the `.` forms included. `fs.ls` skips backup files only, so
/// it lists hidden ones; `fs.ls.files` skips both; `fs.ls.dir` skips hidden
/// directories (`:55-59`). A directory that cannot be read is not an error:
/// `walk`'s errors are discarded (`:61`), and whatever was listed is pushed.
/// The order is the walk's, which is the filesystem's.
///
/// **After `fs.cd`** (RFC-0025 §S2) the walk starts at the operand resolved
/// against the VM's directory, and each entry is re-rooted at the operand as
/// given, by path components (D309): `"sub" fs.ls` answers `[ sub/a.txt ]`
/// there as it does in the process's directory, and `"./sub"` keeps its
/// `./`. `""` is passed through unjoined, as before.
fn fs_ls(vm: &mut dyn Vm, side: Side, what: Listing, prefix: &str) -> Result<(), Error> {
    guard(vm, side, prefix)?;
    let d = side
        .pull(vm)
        .ok_or_else(|| Error(format!("{prefix} returns: NO DATA #1")))?;
    let dir = d.as_str().ok_or_else(|| {
        Error(format!(
            "Error casting string for target {prefix}: This Dynamic type is not string"
        ))
    })?;
    let mut scan = match what {
        Listing::Files => scan_dir::ScanDir::files(),
        Listing::Directories => scan_dir::ScanDir::dirs(),
        Listing::Both => scan_dir::ScanDir::all(),
    };
    match what {
        Listing::Files => scan.skip_hidden(true).skip_backup(true),
        Listing::Directories => scan.skip_hidden(true),
        Listing::Both => scan.skip_backup(true),
    };
    // RFC-0025 §S2: the walk starts at the resolved operand, and once the VM
    // has moved each entry is re-rooted at the operand as given, by path
    // components (D309), so the answer reads as it would in that directory.
    let given = std::path::Path::new(&dir);
    let resolved = vm.context().resolve(given);
    let reroot = matches!(resolved, std::borrow::Cow::Owned(_));
    let mut res: Vec<BundValue> = Vec::new();
    let _ = scan.walk(&*resolved, |iter| {
        for (entry, _) in iter {
            let path = entry.path();
            let shown = match path.strip_prefix(&*resolved) {
                Ok(rel) if reroot => given.join(rel),
                _ => path,
            };
            res.push(BundValue::str(format!("{}", shown.display())));
        }
    });
    vm.push(BundValue::list(res));
    Ok(())
}

/// Which of `cp.rs`'s three operations a call is
/// (`reference/Bund/src/stdlib/functions/filesystem/cp.rs`, `FsOperations`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum FsOp {
    Copy,
    Move,
    Remove,
}

/// `fs.cp`, `fs.mv` and `fs.rm` — one base, as the reference has it
/// (`reference/Bund/src/stdlib/functions/filesystem/cp.rs`,
/// `stdlib_bund_file_cp_base`).
///
/// **The source is on top and the target beneath it**, and the target is a
/// *directory* the sources go into: `fs_extra::copy_items` takes a destination
/// directory, so `"d" "a.txt" fs.cp` writes `d/a.txt`, while
/// `"d/b.txt" "a.txt" fs.cp` fails with `No such file or directory`. The
/// options are `CopyOptions::new()`, whose `overwrite` is false, so copying
/// onto a path that already exists is an error and the word is not
/// idempotent: a second `fs.cp` of the same file says `Path "d/a.txt" exists`.
/// A directory source is copied recursively.
///
/// `fs.rm` has no target. The reference substitutes an empty string whose
/// cast cannot fail, so `NO DATA #2` and the target-cast error are
/// unreachable for it, and a path that does not exist is not an error.
///
/// The source is one path or a LIST of them, and the answer is `true`.
fn fs_copy_base(vm: &mut dyn Vm, op: FsOp, prefix: &str) -> Result<(), Error> {
    let need = if op == FsOp::Remove { 1 } else { 2 };
    if vm.depth() < need {
        return Err(Error(format!("Stack is too shallow for inline {prefix}")));
    }
    let v = vm
        .pull()
        .ok_or_else(|| Error(format!("{prefix} NO DATA #1")))?;
    // The target is cast before the source's type is examined, so a bad
    // target wins over a bad source (`cp.rs`, the `target_file_name` match).
    let target = if op == FsOp::Remove {
        String::new()
    } else {
        let t = vm
            .pull()
            .ok_or_else(|| Error(format!("{prefix} NO DATA #2")))?;
        t.as_str().ok_or_else(|| {
            Error(format!(
                "Error casting string for target {prefix}: This Dynamic type is not string"
            ))
        })?
    };
    let not_string = || {
        Error(format!(
            "Error casting string for {prefix}: This Dynamic type is not string"
        ))
    };
    let paths: Vec<String> = match v.dt() {
        STRING => vec![v.as_str().ok_or_else(not_string)?],
        LIST => {
            let items = v.as_list().ok_or_else(|| {
                Error(format!(
                    "Error casting list for {prefix}: This Dynamic type is not list"
                ))
            })?;
            let mut out = Vec::with_capacity(items.len());
            for i in items {
                out.push(i.as_str().ok_or_else(not_string)?);
            }
            out
        }
        _ => return Err(Error(format!("Incorrect #1 type for {prefix}"))),
    };
    // RFC-0025 §S2: each path resolves against the VM's directory. While it
    // has not moved, every path is handed over as given; once it has,
    // `fs_extra`'s own texts name the joined path it was handed (D307).
    let ctx = vm.context();
    let paths: Vec<std::path::PathBuf> = paths
        .iter()
        .map(|p| ctx.resolve(std::path::Path::new(p)).into_owned())
        .collect();
    let target = ctx.resolve(std::path::Path::new(&target)).into_owned();
    let options = fs_extra::dir::CopyOptions::new();
    let res = match op {
        FsOp::Copy => fs_extra::copy_items(&paths, &target, &options).map(|_| ()),
        FsOp::Move => fs_extra::move_items(&paths, &target, &options).map(|_| ()),
        FsOp::Remove => fs_extra::remove_items(&paths).map(|_| ()),
    };
    res.map_err(|e| Error(format!("{prefix} returns: {e}")))?;
    vm.push(BundValue::boolean(true));
    Ok(())
}

/// `file.write` and `file.write.` — write a string to a file
/// (`reference/Bund/src/stdlib/functions/filesystem/file_write.rs`,
/// `bund_file_write_base`).
///
/// **The filename comes from the stack in both forms**; only the data moves to
/// the workbench. So `file.write.` guards the stack for the name *and* the
/// workbench for the data, and the filename is the top of the stack:
/// `"text" "name" file.write`. Nothing is pushed — both operands are consumed
/// and the word answers with its effect alone.
///
/// `fs_extra::file::write_all` creates the file or truncates it. Neither
/// operand is converted: an INTEGER is refused by the cast, so
/// `1 2 "x.txt" file.write` fails at `NO CAST #2` having already consumed the
/// name and the data.
///
/// The `#1` messages say `returns NO DATA` and `returns NO CAST` while the
/// `#2` pair say `returns: NO DATA` and `returns: NO CAST` — the colon is in
/// one half and not the other, reproduced.
fn file_write(vm: &mut dyn Vm, side: Side, prefix: &str) -> Result<(), Error> {
    let need = if side == Side::Bench { 1 } else { 2 };
    if vm.depth() < need {
        return Err(Error(format!("Stack is too shallow for inline {prefix}")));
    }
    if side == Side::Bench && vm.workbench_depth() < 1 {
        return Err(Error(format!(
            "Workbench is too shallow for inline {prefix}"
        )));
    }
    let name_v = vm
        .pull()
        .ok_or_else(|| Error(format!("{prefix} returns NO DATA #1")))?;
    let name = name_v.as_str().ok_or_else(|| {
        Error(format!(
            "{prefix} returns NO CAST #1: This Dynamic type is not string"
        ))
    })?;
    let data_v = side
        .pull(vm)
        .ok_or_else(|| Error(format!("{prefix} returns: NO DATA #2")))?;
    let data = data_v.as_str().ok_or_else(|| {
        Error(format!(
            "{prefix} returns: NO CAST #2: This Dynamic type is not string"
        ))
    })?;
    // RFC-0025 §S2: the name resolves against the VM's directory.
    let path = vm
        .context()
        .resolve(std::path::Path::new(&name))
        .into_owned();
    fs_extra::file::write_all(&path, &data).map_err(|e| Error(format!("{prefix} returns: {e}")))?;
    Ok(())
}

/// `filename` and `filename.` — make a path absolute
/// (`reference/Bund/src/stdlib/functions/filesystem/filepath.rs`,
/// `bund_filename_base`).
///
/// `path_absolutize` is lexical: a relative path is joined to the working
/// directory and `.`/`..` are resolved in the string, with no filesystem
/// lookup and no symlink resolution. It therefore answers for a path that does
/// not exist, which is what makes it the companion to `file` — whose
/// `file://` URL needs an absolute path — and to `file.write`.
///
/// **Both forms answer on the stack**, the workbench form included, and
/// `filename.` guards the stack it does not read. That guard is F151: the
/// ordinary way to load the workbench consumes the stack, so `filename.`
/// fails whenever it is used as intended. It is reproduced in the reference's
/// order, stack first.
///
/// Where the reference unwraps `to_str`, this is lossy: a path that is not
/// UTF-8 renders with replacement characters rather than aborting (D37).
fn filename_word(vm: &mut dyn Vm, side: Side, prefix: &str) -> Result<(), Error> {
    if vm.depth() < 1 {
        return Err(Error(format!("Stack is too shallow for inline {prefix}")));
    }
    if side == Side::Bench && vm.workbench_depth() < 1 {
        return Err(Error(format!(
            "Workbench is too shallow for inline {prefix}"
        )));
    }
    let v = side
        .pull(vm)
        .ok_or_else(|| Error(format!("{prefix} returns: NO DATA")))?;
    let name = v
        .as_str()
        .ok_or_else(|| Error(format!("{prefix} returns: This Dynamic type is not string")))?;
    // RFC-0025 §S2, D305: while the VM has not moved, against the process's
    // directory as before; once it has, lexically against the VM's, `""`
    // included, and the answer is that joined path (D306).
    let ctx = vm.context();
    let given = std::path::Path::new(&name);
    let resolved = ctx.resolve(given);
    let abs = match ctx.moved() {
        Some(cwd) => resolved.absolutize_from(cwd),
        None => resolved.absolutize(),
    }
    .map_err(|e| Error(format!("{prefix} returned: {e}")))?;
    vm.push(BundValue::str(abs.to_string_lossy().into_owned()));
    Ok(())
}

/// `fs.is_file` and `fs_is_file.` — is the path a file
/// (`reference/Bund/src/stdlib/functions/filesystem/filesystem.rs`,
/// `bund_filesystem_base`).
///
/// **Both names read the stack**, and the second is spelled with an
/// underscore — F150. The reference's workbench branch is unreachable because
/// its workbench function passes `FromStack`, so there is one function here
/// registered under two names, which is what the reference registers. A
/// directory answers `false`, as does a path that does not exist.
fn fs_is_file(vm: &mut dyn Vm) -> Result<(), Error> {
    const P: &str = "FS.IS_FILE";
    if vm.depth() < 1 {
        return Err(Error(format!("Stack is too shallow for inline {P}")));
    }
    let v = vm
        .pull()
        .ok_or_else(|| Error(format!("{P} returns: NO DATA")))?;
    let name = v
        .as_str()
        .ok_or_else(|| Error(format!("{P} returns: This Dynamic type is not string")))?;
    // RFC-0025 §S2: the name resolves against the VM's directory.
    let is = vm.context().resolve(std::path::Path::new(&name)).is_file();
    vm.push(BundValue::boolean(is));
    Ok(())
}

/// How the bounded scan of a file ended — see [`io_textfile`].
enum Scan {
    /// The reader answered `None`: every line was read.
    AtEof,
    /// A line could not be read, which in practice is invalid UTF-8.
    Unreadable(std::io::Error),
    /// The bound was spent and the reader still had more to say.
    Never,
}

/// `io.textfile` and `io.textfile.` — a file's lines as a LIST of strings
/// (`reference/Bund/src/stdlib/functions/io/textfile.rs`,
/// `string_io_textfile_base`).
///
/// The operand is a **path**, opened with `File::open` — not the `file://` URL
/// that `file` fetches through, so a relative path works here and does not
/// there. Both forms answer on their own side.
///
/// # Three ways the reference goes wrong, and one mechanism for all three
///
/// The reference calls `EasyReader::build_index` and then replays the index.
/// Measured against the oracle, that has three failure modes:
///
/// - **F159 — the last line twice.** A multi-line file ending in a newline
///   answers its last line again with the terminator attached:
///   `one\ntwo\nthree\n` is `[ one two three "three\n" ]`. Deterministic, and
///   **preserved**.
/// - **F160 — it never returns** when the file *begins* with a line
///   terminator. `build_index` is `while let Ok(Some(_)) = next_line()`, the
///   scan does not advance past an empty first line, and the index grows
///   without bound. D39 forbids reproducing a hang; D97 says what to answer.
/// - **F161 — it aborts** with `index out of bounds` when two or more
///   readable lines precede one that is not valid UTF-8. The scan stops at the
///   bad line, leaving the index one entry short, and the replay indexes past
///   it unchecked. D37 forbids reproducing an abort.
///
/// **The scan `build_index` runs is run here first, under a bound.** It is the
/// same loop from the same state — `next_line` on a fresh reader — so how it
/// ends says, before anything unbounded is called, which case this file is:
///
/// | the bounded scan… | so the reference… | and this… |
/// |---|---|---|
/// | spends the bound | never returns (F160) | reports, per D97 |
/// | stops on an unreadable line, ≥ 2 read | aborts (F161) | reports the line |
/// | stops on an unreadable line, 0 or 1 read | answers those lines | answers them |
/// | reaches end-of-file | answers, with F159 | replays the index |
///
/// Only the last row calls `build_index`, and by then the scan that proves it
/// finite has already finished. The replay is in bounds for the same reason:
/// a scan that ended at end-of-file left its last entry ending *at* the file's
/// size, which is the test the reader makes before it indexes.
///
/// **An earlier version drove `next_line` un-indexed and stopped there**, on
/// the argument that it is "the very scan `build_index` records". It is the
/// same scan and *not* the same answer: un-indexed, the extra read at the end
/// is an empty string where the indexed replay gives the duplicated line.
/// Found by diffing twelve file shapes against the oracle, eight of which
/// disagreed.
///
/// A directory is the host's: `File::open` succeeds on one, and
/// `EasyReader::new` seeks to its end. macOS allows the seek, the first read
/// fails and the answer is an **empty list**; Linux refuses it with EINVAL,
/// reported as the reference reports it
/// (`reference/Bund/src/stdlib/functions/io/textfile.rs:46,60-61`). An empty
/// file is the crate's own `Empty file`.
fn io_textfile(vm: &mut dyn Vm, side: Side, prefix: &str) -> Result<(), Error> {
    guard(vm, side, prefix)?;
    let v = side
        .pull(vm)
        .ok_or_else(|| Error(format!("{prefix} returns NO DATA #1")))?;
    let name = v.as_str().ok_or_else(|| {
        Error(format!(
            "{prefix} returned for #1: This Dynamic type is not string"
        ))
    })?;
    // RFC-0025 §S2: the name resolves against the VM's directory. An I/O
    // error names no path, so nothing here echoes the joined one.
    let path = vm
        .context()
        .resolve(std::path::Path::new(&name))
        .into_owned();
    let open = || std::fs::File::open(&path).map_err(|e| Error(format!("{prefix} returns: {e}")));
    let reader_of = |f: std::fs::File| {
        easy_reader::EasyReader::new(f).map_err(|e| Error(format!("{prefix} returns error: {e}")))
    };

    let file = open()?;
    // Taken before the reader owns the file: D39's bound is on data already
    // in hand. *n* bytes hold at most *n + 1* lines, and F159 adds one.
    let bound = file
        .metadata()
        .map(|m| m.len())
        .unwrap_or(0)
        .saturating_add(2);

    // The scan `build_index` would run, bounded.
    let mut probe = reader_of(file)?;
    let mut seen: Vec<String> = Vec::new();
    let mut reads: u64 = 0;
    let ended = loop {
        if reads >= bound {
            break Scan::Never;
        }
        reads += 1;
        match probe.next_line() {
            Ok(Some(line)) => seen.push(line),
            Ok(None) => break Scan::AtEof,
            Err(e) => break Scan::Unreadable(e),
        }
    };

    let lines: Vec<String> = match ended {
        Scan::Never => {
            return Err(Error(format!(
                "{prefix} returns error: the reader did not reach the end of the file"
            )));
        }
        // F161. With two or more lines read the reference's replay indexes
        // past its short index and the process dies; with fewer it never
        // reaches the indexed path and answers what it read.
        Scan::Unreadable(e) if seen.len() >= 2 => {
            return Err(Error(format!("{prefix} returns error: {e}")));
        }
        Scan::Unreadable(_) => seen,
        Scan::AtEof => {
            let mut reader = reader_of(open()?)?;
            // Finite: the bounded scan above is this loop, and it ended.
            let _ = reader.build_index();
            reader.bof();
            let cap = seen.len().saturating_add(2);
            let mut out: Vec<String> = Vec::new();
            loop {
                if out.len() > cap {
                    return Err(Error::internal(format!(
                        "{prefix}: the indexed replay of a file whose scan ended at \
                         end-of-file after {} lines yielded more than {cap}",
                        seen.len()
                    )));
                }
                match reader.next_line() {
                    Ok(Some(line)) => out.push(line),
                    // The reference breaks on `Ok(None)` and on any error.
                    Ok(None) | Err(_) => break,
                }
            }
            out
        }
    };
    side.push(
        vm,
        BundValue::list(lines.into_iter().map(BundValue::str).collect()),
    );
    Ok(())
}

/// `system.ip` and `system.ipv6` — the host's own address
/// (`reference/Bund/src/stdlib/functions/system/ip.rs`).
///
/// **`SYSTEM.IPv6` spells its version lower-case**, alone among the
/// subsystem's prefixes. Reproduced, because the text is what a program sees.
///
/// Neither is gated by `--noio`, though both interrogate the host's network
/// interfaces: `ip.rs`'s `init_stdlib` takes the command line and never reads
/// it. So does `locale.rs`'s. Only `shell.rs` in this subsystem gates.
///
/// **No golden can hold either answer.** An address names the machine, and
/// `system.ipv6` fails outright on a host with no IPv6 -- so even the shape of
/// the answer is not fixed, which is why the test asserts only that it either
/// pushes a string or reports the prefix.
fn system_ip(vm: &mut dyn Vm, v6: bool) -> Result<(), Error> {
    let (addr, prefix) = if v6 {
        (
            local_ip_address::local_ipv6().map(|a| a.to_string()),
            "SYSTEM.IPv6",
        )
    } else {
        (
            local_ip_address::local_ip().map(|a| a.to_string()),
            "SYSTEM.IP",
        )
    };
    let a = addr.map_err(|e| Error(format!("{prefix} returned: {e}")))?;
    vm.push(BundValue::str(a));
    Ok(())
}

/// `system.locale` — the host's locale
/// (`reference/Bund/src/stdlib/functions/system/locale.rs`).
///
/// A locale that cannot be determined is an **error**, not an empty string.
fn system_locale(vm: &mut dyn Vm) -> Result<(), Error> {
    let l =
        sys_locale::get_locale().ok_or_else(|| Error("SYSTEM.LOCALE can not be found".into()))?;
    vm.push(BundValue::str(l));
    Ok(())
}

/// `system.shell` and `system.shell.` — run a command through the shell
/// (`reference/Bund/src/stdlib/functions/system/shell.rs`,
/// `string_system_shell_base`).
///
/// `duct_sh::sh_dangerous` runs the string through `/bin/sh -c`, and the word
/// answers its **standard output** on the side it was called from. The name is
/// the crate's: the command is not quoted or escaped, so whatever the program
/// built is what the shell interprets. The reference calls it exactly this way
/// and `--noio` is the gate it provides, which is reproduced.
///
/// **What `read` does to the output, measured on the oracle.** Internal
/// newlines survive, *all* trailing newlines are trimmed -- `printf 'a\n\n\n'`
/// answers `a` -- and leading and trailing *spaces* are kept, so
/// `printf '  pad  '` answers `  pad  ` and this is not a general trim.
///
/// **A non-zero exit is an error**, and the text is duct's own:
/// `SYSTEM.SHELL returns: command ["/bin/sh", "-c", "exit 3"] exited with code
/// 3`. Standard error is not captured and passes through to the terminal, so
/// `no_such_command_xyz` prints the shell's complaint and then reports code
/// 127.
///
/// This is the well-formed workbench shape -- the guard checks the side it
/// reads -- which F151 records `filename.` getting wrong.
///
/// **The child's directory and environment are the VM's** (RFC-0025 §S2).
/// While the VM has not moved or owned its environment, duct is given
/// neither and the child inherits the process's, exactly as before, which
/// still runs after a program removed its own directory. After `fs.cd` the
/// child starts in the VM's directory, and after `env.set` or `env.unset`
/// with the VM's environment; after `fs.cd` into a directory since removed
/// it cannot start, and the word reports duct's error (A3).
fn system_shell(vm: &mut dyn Vm, side: Side, prefix: &str) -> Result<(), Error> {
    guard(vm, side, prefix)?;
    let v = side
        .pull(vm)
        .ok_or_else(|| Error(format!("{prefix} returns NO DATA #1")))?;
    let cmd = v.as_str().ok_or_else(|| {
        Error(format!(
            "{prefix} returned for #1: This Dynamic type is not string"
        ))
    })?;
    // RFC-0025 §S2: while the VM has not moved and owns no environment, duct
    // is given neither, and the child inherits the process's, as before.
    let mut expr = duct_sh::sh_dangerous(cmd);
    let ctx = vm.context();
    if let Some(dir) = ctx.moved() {
        expr = expr.dir(dir);
    }
    if let Some(env) = ctx.owned_env() {
        expr = expr.full_env(env.clone());
    }
    let out = expr
        .read()
        .map_err(|e| Error(format!("{prefix} returns: {e}")))?;
    side.push(vm, BundValue::str(out));
    Ok(())
}

/// Which of `unixpath.rs`'s two algorithms a call is
/// (`reference/Bund/src/stdlib/functions/system/unixpath.rs`,
/// `UnixPathAlgorithm`).
#[derive(Clone, Copy)]
enum PathOp {
    Split,
    Filename,
}

/// `system.path.split` and `system.path.filename`, with their workbench forms
/// (`reference/Bund/src/stdlib/functions/system/unixpath.rs`,
/// `string_system_path_base`).
///
/// **Both forms answer on their own side**, and each guards the side it reads
/// -- the workbench form checks the workbench, which is the shape F151 says
/// `filename.` gets wrong. So these are the well-formed pair and `filename.`
/// is the defective one, in two files that otherwise look alike.
///
/// `split` answers the path's components as a LIST of strings, **with the root
/// as a component of its own**: `/a/b` gives `[ / a b ]` and `a/b` gives
/// `[ a b ]`. Repeated and trailing separators collapse, `.` is dropped except
/// where it is the first component, and `..` is kept. The empty path answers
/// an empty list rather than failing. All measured against the oracle.
///
/// `filename` is the last component, and it **fails where there is none**:
/// `/`, the empty path, `.`, `..`, and anything whose last component is `..`.
/// That message names the path and *not the word*, so the two forms cannot be
/// told apart by their error -- the one place in this pair where the prefix is
/// not used.
///
/// `unix_path` rather than `std::path` is the reference's own choice, at the
/// version its lock resolves. On a Unix host the two agree, measured; the
/// crate is what keeps a component split meaning the same thing on a host
/// whose separator is not `/`, and no decision in the registers says which
/// hosts those are.
///
/// Where the reference unwraps `to_str`, this is lossy (D37). A component of a
/// path that arrived as a Bund STRING is already UTF-8, so the difference is
/// unreachable from the language.
fn system_path(vm: &mut dyn Vm, side: Side, op: PathOp, prefix: &str) -> Result<(), Error> {
    guard(vm, side, prefix)?;
    let v = side
        .pull(vm)
        .ok_or_else(|| Error(format!("{prefix} returns NO DATA #1")))?;
    let name = v.as_str().ok_or_else(|| {
        Error(format!(
            "{prefix} returned for #1: This Dynamic type is not string"
        ))
    })?;
    let path = unix_path::Path::new(name.as_str());
    match op {
        PathOp::Split => {
            let parts: Vec<BundValue> = path
                .iter()
                .map(|p| BundValue::str(p.to_string_lossy().into_owned()))
                .collect();
            side.push(vm, BundValue::list(parts));
        }
        PathOp::Filename => {
            let last = path
                .file_name()
                .ok_or_else(|| Error(format!("Error getting filename for: {name}")))?;
            side.push(vm, BundValue::str(last.to_string_lossy().into_owned()));
        }
    }
    Ok(())
}

/// `time.now` — the present moment as a TIME value
/// (`reference/rust_multistackvm/src/stdlib/time/timestamp.rs`,
/// `stdlib_time_now`).
///
/// Nanoseconds since the Unix epoch, as `Value::now` holds them. A clock set
/// before the epoch is reported rather than read as zero: a wrong time that
/// looks like a time is worse than none.
///
/// No golden can hold the answer; only its type can be asked.
fn time_now(vm: &mut dyn Vm) -> Result<(), Error> {
    // RFC-0026 §S8: the embedder's clock when one is set; with none, exactly
    // `SystemTime` as before.
    let at = crate::time::wall_ns(vm, "TIME.NOW")?;
    vm.push(BundValue::time(at));
    Ok(())
}

/// `time.timestamp` — a TIME value from an integer (`stdlib_time_make_timestamp`).
///
/// **The integer is cast `as u128`, so a negative one wraps** rather than
/// failing: `-1 time.timestamp` is the largest `u128`. Reproduced, with the
/// cast written the way the reference writes it.
///
/// Its shallow-stack message is lower-case — `inline time.timestamp` — where
/// its other two say `TIME.TIMESTAMP`, and one of those says `return error`
/// without the `s`. All three as the reference has them.
///
/// **What the answer is good for is very little** — see `Payload::Time`. It
/// can be compared and asked its type; it cannot be printed, converted or
/// added to.
fn time_timestamp(vm: &mut dyn Vm) -> Result<(), Error> {
    if vm.depth() < 1 {
        return Err(Error(
            "Stack is too shallow for inline time.timestamp".into(),
        ));
    }
    let v = vm
        .pull()
        .ok_or_else(|| Error("TIME.TIMESTAMP returns: NO DATA #1".into()))?;
    let stamp = v.as_int().ok_or_else(|| {
        Error("TIME.TIMESTAMP return error: This Dynamic type is not integer".into())
    })?;
    #[expect(clippy::cast_sign_loss, reason = "the reference's own `stamp as u128`")]
    vm.push(BundValue::time(stamp as u128));
    Ok(())
}

/// `sleep.seconds` — wait whole seconds
/// (`reference/Bund/src/stdlib/functions/system/sleep.rs:11-21`).
///
/// The count must be an INTEGER, and the reference converts it with `as u64`
/// (`:19`), so a negative count becomes one near `u64::MAX`.
///
/// **A count the clock cannot hold is refused** — F103 as corrected. That
/// count does not wait: adding it to the present overflows and the reference
/// aborts, `overflow when adding duration to instant`. Bund2 took the same
/// panic inside this word and reported it as its own internal error, which
/// D37 forbids. The test is the one the sleep would fail.
fn sleep_seconds(vm: &mut dyn Vm) -> Result<(), Error> {
    let v = vm
        .pull()
        .ok_or_else(|| Error("SLEEP::SECONDS: NO DATA #1".into()))?;
    let n = v.as_int().ok_or_else(|| {
        Error("SLEEP::SECONDS error casting seconds: This Dynamic type is not integer".into())
    })?;
    let wait = std::time::Duration::new(n as u64, 0);
    if std::time::Instant::now().checked_add(wait).is_none() {
        return Err(Error(format!(
            "SLEEP::SECONDS: the clock cannot wait {n} seconds"
        )));
    }
    spin_sleep::sleep(wait);
    Ok(())
}

/// `system.setproctitle` — set the title the operating system shows for the
/// process (`reference/Bund/src/stdlib/functions/system/proctitle.rs:10-43`).
/// It pushes nothing.
fn setproctitle(vm: &mut dyn Vm, side: Side, prefix: &str) -> Result<(), Error> {
    guard(vm, side, prefix)?;
    let v = side
        .pull(vm)
        .ok_or_else(|| Error(format!("{prefix} returns NO DATA #1")))?;
    let title = v.as_str().ok_or_else(|| {
        Error(format!(
            "{prefix} returned for #1: This Dynamic type is not string"
        ))
    })?;
    proctitle::set_title(title);
    Ok(())
}

/// Decode `%xx` escapes as curl does in a `file://` path. A `%` not followed
/// by two hex digits is kept as it is.
fn percent_decode(s: &str) -> Option<String> {
    String::from_utf8(percent_bytes(s)).ok()
}

/// [`percent_decode`] before the bytes are asked to be text: a credential
/// may decode to any byte.
fn percent_bytes(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        match (
            b.get(i),
            b.get(i + 1).copied().and_then(hex),
            b.get(i + 2).copied().and_then(hex),
        ) {
            (Some(b'%'), Some(h), Some(l)) => {
                out.push((h * 16 + l) as u8);
                i += 3;
            }
            (Some(c), _, _) => {
                out.push(*c);
                i += 1;
            }
            (None, _, _) => break,
        }
    }
    out
}

/// Fetch a URI's contents as text — the reference's `get_file_from_uri`
/// (`reference/Bund/src/stdlib/helpers/file_helper.rs:32-55`), with the
/// schemes D54 admits.
///
/// The reference hands every string to libcurl. That is why a bare path never
/// loads there: curl reads `lib.bund` as a host name, and `/abs/lib.bund` as a
/// malformed URL, and only `file:///abs/lib.bund` reads a file. Confirmed
/// against the oracle on 2026-09-11. So:
///
/// - **`file://`** takes an absolute path, optionally after the host
///   `localhost`, and decodes `%xx` as curl does. `file://relative/x` names a
///   host and fails, as it does under curl.
/// - **`http://`** is fetched by Bund2's own exchange (`http.rs`, D131)
///   with curl's defaults as the reference leaves them: no redirect is
///   followed, a 404's body is still the answer, the body has no size limit,
///   and the user agent is `ZBUS` (`:43`).
/// - **Anything else fails**, `https://` included until it is decided (D54).
///
/// The reference sets no proxy option (`:42-46`), so libcurl chooses one from
/// the environment, and [`proxy_for`] chooses the same one (F182).
///
/// **A string longer than 8,000,000 bytes is no URL to libcurl**, and an
/// `http:` one of exactly that length is refused as well, before any
/// connection; a `file:` URL of that length is read. Why the two differ by
/// a byte was not traced. `http::Uri` once stopped Bund2 at 65,534; when
/// Bund2 began writing its own requests (D131) nothing did, and it fetched
/// a URL of eight megabytes that the reference refuses.
///
/// Any failure is `None`, and the bytes are decoded lossily (`:46-54`).
pub(crate) fn fetch_uri(uri: &str) -> Option<String> {
    fetch_uri_in(uri, &|name| std::env::var(name).ok())
}

/// The proxy an `http://` fetch of `host` goes through, read from `env` as
/// libcurl reads it for the reference. `Ok(None)` is a direct fetch, and
/// `Err` is a proxy the fetch cannot use, which fails it.
///
/// The reference never names a proxy, so every rule here is libcurl's and was
/// measured against the oracle on 2026-10-09 (libcurl 8.7.1, macOS):
///
/// - The proxy is `http_proxy`, then `all_proxy`, then `ALL_PROXY`, and an
///   empty one counts as unset. **`HTTP_PROXY` is not read**: it is the name a
///   CGI host gives a request's `Proxy` header. Nor are `HTTPS_PROXY` and
///   `https_proxy`, which are for another scheme.
/// - The exceptions are `no_proxy`, or `NO_PROXY` when that is unset or empty.
///   See [`bypasses`].
/// - A proxy with no scheme is an HTTP one. One with any other scheme fails
///   the fetch here. libcurl would speak SOCKS or TLS to it; Bund2 speaks
///   neither, and fetching directly instead would ignore the setting. An
///   approved deviation (D124).
/// - **A scheme is letters, digits, `+`, `-` and `.` after a letter, then
///   `:/`**, and one to three slashes follow it, as for a URL
///   ([`Target::of`]). So `http:/127.0.0.1:8080` names a proxy, and
///   `127.0.0.1:8080/a://b` has no scheme: its `://` is in a path, which is
///   dropped. Splitting at the first `://` refused all three, where the
///   reference went through the proxy. Rows 705 to 720.
fn proxy_for(host: &str, env: &dyn Fn(&str) -> Option<String>) -> Result<Option<Proxy>, ()> {
    let set = |name: &str| env(name).filter(|v| !v.is_empty());
    let Some(proxy) = ["http_proxy", "all_proxy", "ALL_PROXY"]
        .into_iter()
        .find_map(set)
    else {
        return Ok(None);
    };
    let listed = set("no_proxy").or_else(|| set("NO_PROXY"));
    if listed.is_some_and(|list| bypasses(host, &list)) {
        return Ok(None);
    }
    let Some((scheme, rest)) = proxy_scheme(&proxy) else {
        return curls_proxy(&proxy, false).map(Some).ok_or(());
    };
    let slashes = rest.bytes().take_while(|b| *b == b'/').count();
    if !scheme.eq_ignore_ascii_case("http") || !(1..=3).contains(&slashes) {
        return Err(());
    }
    rest.get(slashes..)
        .and_then(|rest| curls_proxy(rest, true))
        .map(Some)
        .ok_or(())
}

/// A proxy's scheme and what follows its colon, when it has a scheme as
/// libcurl decides that for a string it may have to guess one for: a letter,
/// then letters, digits, `+`, `-` and `.`, then `:/`. `localhost:1080` has
/// none, since no slash follows the colon.
fn proxy_scheme(proxy: &str) -> Option<(&str, &str)> {
    let (scheme, rest) = proxy.split_once(':')?;
    let mut bytes = scheme.bytes();
    let named = bytes.next().is_some_and(|b| b.is_ascii_alphabetic())
        && bytes.all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'));
    (named && rest.starts_with('/')).then_some((scheme, rest))
}

/// An authority — `user@host:port` — taken apart as libcurl takes it. `None`
/// is an authority libcurl refuses.
///
/// **No part of it is passed on as text.** Bund2 once handed a URL to `ureq`,
/// which read it again with `http::Uri`, a second parser with its own rules;
/// whatever the two read differently was a fetch the reference would not
/// make (D127). Each part was found that way, one review after another, and
/// since D131 there is no second parser: the request is written from these
/// parts.
///
/// - **The port** is digits and nothing else, leading zeros allowed, from 1
///   to 65535; an empty one is `Some(None)`, the default. `http` reads a port
///   it cannot parse as no port, so `:65536` once fetched from port 80 where
///   the reference refuses the URL (F182's second note).
/// - **The host** is read by [`curls_host`]. `http::Uri` takes `a!b` and
///   `[zz]`, which libcurl refuses, and a proxy was asked for them.
/// - **The user part** holds no second `@`: `a@b@host` is refused. It is kept
///   as written here, and neither caller writes it into a URL unread: see
///   [`credentials`] for a URL's and [`curls_proxy`] for a proxy's.
struct Authority<'a> {
    user: Option<&'a str>,
    /// As libcurl has it after reading the URL, brackets included.
    host: String,
    /// `Some(None)` is a colon with nothing after it.
    port: Option<Option<u16>>,
}

impl<'a> Authority<'a> {
    fn of(text: &'a str) -> Option<Self> {
        let (user, hostport) = match text.rsplit_once('@') {
            Some((user, _)) if user.contains('@') => return None,
            Some((user, hostport)) => (Some(user), hostport),
            None => (None, text),
        };
        let (host, port) = match hostport.rsplit_once(':') {
            Some((host, port)) if !port.contains(']') => (host, Some(port)),
            _ => (hostport, None),
        };
        let host = curls_host(host)?;
        let port = match port {
            None => None,
            Some("") => Some(None),
            Some(digits) if digits.bytes().all(|b| b.is_ascii_digit()) => {
                // What is left after the zeros is at most five digits, or
                // it is over 65535 and does not parse.
                let n = digits.trim_start_matches('0').parse::<u16>().ok()?;
                Some(Some(n))
            }
            Some(_) => return None,
        };
        Some(Self { user, host, port })
    }
}

/// A URL's host as libcurl 8.7.1 has it once the URL is read, or `None` for
/// one it refuses. Measured against the oracle, rows 279 to 333 of
/// `docs/measurements/fetch-2026-10-09.md`.
///
/// - **A name** is letters, digits and `-`, `.`, `_`, `~`, `|`. libcurl
///   refuses every other punctuation byte, and with a proxy set that is the
///   only check there is: the name is never resolved here. `%xx` and a byte
///   above ASCII it accepts; Bund2 refuses both (D127).
/// - **An IPv4 address** in any spelling [`url_ipv4`] reads becomes four
///   decimal numbers.
/// - **An IPv6 address** is hex digits, colons and dots between brackets, and
///   has to parse. It is rewritten in [`curls_ipv6`]'s text when that is
///   shorter than what was written and left alone otherwise, so `[::A]` and
///   `[::ffff:7f00:1]` go out as written and `[0:0:0:0:0:0:0:A]` as `[::a]`.
///   A zone is refused (D127).
fn curls_host(text: &str) -> Option<String> {
    if let Some(inner) = text.strip_prefix('[') {
        let inner = inner.strip_suffix(']')?;
        if !inner
            .bytes()
            .all(|b| b.is_ascii_hexdigit() || b == b':' || b == b'.')
        {
            return None;
        }
        let short = curls_ipv6(inner.parse().ok()?);
        return Some(if short.len() < inner.len() {
            format!("[{short}]")
        } else {
            text.to_string()
        });
    }
    let named = |b: u8| b.is_ascii_alphanumeric() || b"-._~|".contains(&b);
    if text.is_empty() || !text.bytes().all(named) {
        return None;
    }
    Some(match url_ipv4(text) {
        Some(addr) => std::net::Ipv4Addr::from(addr).to_string(),
        None => text.to_string(),
    })
}

/// An IPv6 address in the text libcurl's own `inet_ntop` writes: lower-case
/// hex, the first longest run of two or more zero groups as `::`, and the
/// last four bytes in dotted form when the six groups before them are zero
/// or are five zeros and `ffff`. Rust's `Display` agrees except for the
/// first of those two, where it writes `::102:304` for `::1.2.3.4`.
fn curls_ipv6(addr: std::net::Ipv6Addr) -> String {
    let words = addr.segments();
    // (start, length) of the run that becomes `::`.
    let mut best = (0, 0);
    let mut run = (0, 0);
    for (i, word) in words.iter().enumerate() {
        if *word != 0 {
            run = (i + 1, 0);
            continue;
        }
        run.1 += 1;
        if run.1 > best.1 {
            best = run;
        }
    }
    if best.1 < 2 {
        best = (8, 0);
    }
    let dotted = best.0 == 0 && (best.1 == 6 || (best.1 == 5 && words.get(5) == Some(&0xffff)));
    let mut out = String::new();
    for (i, word) in words.iter().enumerate() {
        if i >= best.0 && i < best.0 + best.1 {
            if i == best.0 {
                out.push(':');
            }
            continue;
        }
        if i != 0 {
            out.push(':');
        }
        if i == 6 && dotted {
            let o = addr.octets();
            if let Some([a, b, c, d]) = o.get(12..) {
                out.push_str(&format!("{a}.{b}.{c}.{d}"));
            }
            return out;
        }
        out.push_str(&format!("{word:x}"));
    }
    if best.0 + best.1 == 8 && best.1 != 0 {
        out.push(':');
    }
    out
}

/// What a URL's user part puts in `Authorization: Basic`, as the oracle sent
/// it (rows 361 to 391): the name is what stands before the first colon and
/// the password the rest, each with its `%xx` decoded, joined by a colon
/// that is there even with no password. `None` is a user part libcurl
/// refuses: one that decodes to a zero byte, or holds a blank or a control
/// character as written.
///
/// The bytes go into a header and the request's URL has no user part. Sent
/// as written they were undecoded — `a%40b` for `a@b` — and a server that
/// checks them answered the two differently.
fn credentials(user: &str) -> Option<Vec<u8>> {
    if user.bytes().any(|b| b <= b' ' || b == 0x7f) {
        return None;
    }
    let (name, password) = user.split_once(':').unwrap_or((user, ""));
    let mut out = percent_bytes(name);
    out.push(b':');
    out.extend(percent_bytes(password));
    (!out.contains(&0)).then_some(out)
}

/// An HTTP proxy: where it listens, and what it is told of who asks.
#[derive(Debug, PartialEq)]
struct Proxy {
    /// As [`curls_host`] gives it.
    host: String,
    port: u16,
    /// The bytes for `Proxy-Authorization: Basic`.
    login: Option<Vec<u8>>,
}

/// The HTTP proxy a variable names: `rest` is its text after any scheme.
/// **The port is libcurl's default, 1080, when none is named**, and not 80,
/// where a different listener is (F182's first note). `host:` with nothing
/// after the colon is 1080 too when a scheme came first, and is refused when
/// none did. Whatever follows the address — a slash, a path, a query — is
/// dropped, as the reference ignores it. All measured.
///
/// **Its credentials are a URL's** ([`credentials`]): the name and the
/// password decoded, sent in a header, as the oracle sent them (rows 401 to
/// 419). Bund2 once could not, and failed any proxy whose credentials held
/// an escape (D128); since it writes the request itself it can (D131).
///
/// **One case is left of that, and it is the reference's defect**: when an
/// escape decodes to a byte below `0x20` the reference uses no proxy at all
/// and fetches directly (F185). Bund2 fails the fetch. Rows 393 to 400.
fn curls_proxy(rest: &str, had_scheme: bool) -> Option<Proxy> {
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = Authority::of(rest.get(..end)?)?;
    if authority.port == Some(None) && !had_scheme {
        return None;
    }
    let login = match authority.user {
        Some(user) => Some(credentials(user).filter(|login| login.iter().all(|b| *b >= b' '))?),
        None => None,
    };
    Some(Proxy {
        port: authority.port.flatten().unwrap_or(1080),
        host: authority.host,
        login,
    })
}

/// Whether `host` is on a `no_proxy` list, as libcurl 8.7.1 decides it.
///
/// The list is `*` alone, which names every host, or entries separated by
/// commas and blanks. What an entry matches depends on what the host is:
///
/// - **A name** matches an entry that is the name or a parent domain of it,
///   ignoring case, one leading dot on the entry, and one trailing dot on
///   either. `*.example.com` matches nothing: only the lone `*` is a wildcard.
/// - **An IPv4 address** matches the same address, or `address/bits` for a
///   prefix of 1 to 32 bits. The bits are what C's [`atoi`] reads, so `/0`
///   and `/x` mean the whole address, `/+8` is eight bits and `/-8` matches
///   nothing. The host is an address in any spelling [`url_ipv4`] reads, so
///   `127.1` is on a list naming `127.0.0.1`; an entry is one only as four
///   decimal numbers ([`ipv4`]). **An entry of 128 bytes or more matches no
///   address**, its prefix length included: libcurl copies an entry into a
///   buffer of that size to read it, and passes over one that does not fit.
///   A name's entry has no such limit. Rows 695 to 704.
/// - **An IPv6 address** is matched as a name is, by the text
///   [`curls_host`] gives it, without its brackets. So `[0:0:0:0:0:0:0:1]`
///   is on a list naming `::1` and not on one naming itself, no prefix
///   matches, `::1/128` included, and `[::FFFF:127.0.0.1]` is on a list
///   naming `0.1`, which is its last "domain". That is libcurl treating an
///   address as a host name, and it is what decides the listener.
///
/// An entry never carries a port. A host libcurl would refuse is on no list.
fn bypasses(host: &str, list: &str) -> bool {
    if list == "*" {
        return true;
    }
    let Some(host) = curls_host(host) else {
        return false;
    };
    let host = host.trim_start_matches('[').trim_end_matches(']');
    let entries = list.split([',', ' ', '\t']).filter(|e| !e.is_empty());
    if let Some(addr) = ipv4(host) {
        return entries.into_iter().filter(|e| e.len() < 128).any(|e| {
            let (net, bits) = match e.split_once('/') {
                Some((net, bits)) => (net, atoi(bits)),
                None => (e, 0),
            };
            match (ipv4(net), bits) {
                (Some(net), 0 | 32) => net == addr,
                (Some(net), bits @ 1..=31) => (net ^ addr) >> (32 - bits) == 0,
                _ => false,
            }
        });
    }
    let host = host.strip_suffix('.').unwrap_or(host);
    entries.into_iter().any(|e| {
        let e = e.strip_prefix('.').unwrap_or(e);
        let e = e.strip_suffix('.').unwrap_or(e);
        let Some(at) = host.len().checked_sub(e.len()) else {
            return false;
        };
        !e.is_empty()
            && host
                .get(at..)
                .is_some_and(|tail| tail.eq_ignore_ascii_case(e))
            && (at == 0 || host.as_bytes().get(at - 1) == Some(&b'.'))
    })
}

/// A dotted IPv4 address as a number, as the system's `inet_pton` reads one
/// for libcurl: that is who reads a `no_proxy` entry, and the two systems
/// measured disagree about leading zeros (D130).
///
/// - **macOS** takes them as decimal, however many: the oracle took
///   `0127.0.0.1` and a part with thirty zeros.
/// - **Linux** refuses a part with one, so there `127.0.0.01` is not an
///   address and is on no list for one. Every system that is not macOS is
///   read this way; only these two were measured, and Linux with glibc
///   alone.
///
/// That `inet_pton` is who decides is an inference: on macOS it reads the
/// strings the oracle's cells show, and libcurl was not read. And the rule
/// here is chosen when Bund2 is compiled, where the reference's is its C
/// library's when it runs (D130's note).
///
/// Rows 54, 135, 138 and 334 to 337 of the two tables in
/// `docs/measurements/`.
fn ipv4(text: &str) -> Option<u32> {
    ipv4_as(text, cfg!(target_os = "macos"))
}

/// [`ipv4`] with the system's rule passed in, so both are tested on either.
fn ipv4_as(text: &str, leading_zeros: bool) -> Option<u32> {
    let mut parts = text.split('.');
    let mut addr = 0u32;
    for _ in 0..4 {
        let part = parts.next()?;
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        if !leading_zeros && part.len() > 1 && part.starts_with('0') {
            return None;
        }
        let digits = part.trim_start_matches('0');
        let n = if digits.is_empty() {
            0
        } else {
            digits.parse::<u8>().ok()?
        };
        addr = (addr << 8) | u32::from(n);
    }
    parts.next().is_none().then_some(addr)
}

/// A URL's host as an IPv4 address, in every spelling libcurl normalises
/// before it asks whether the host is on a list: one to four numbers, each
/// decimal, octal after a leading `0`, or hexadecimal after `0x`, the last
/// one filling whatever bytes are left. So `127.1`, `2130706433`,
/// `0x7f.0.0.1` and `0177.0.0.1` are all `127.0.0.1`, and `127.0.0.010` is
/// `127.0.0.8`. Anything else — `127.0.0.09`, `127.0.0.256`, five parts — is
/// a name. Measured against the oracle, F182's note.
fn url_ipv4(host: &str) -> Option<u32> {
    let mut parts = [0u32; 4];
    let mut count = 0;
    for part in host.split('.') {
        let slot = parts.get_mut(count)?;
        let lower = part.to_ascii_lowercase();
        let (digits, radix) = match lower.strip_prefix("0x") {
            Some(hex) => (hex, 16),
            None if lower.len() > 1 && lower.starts_with('0') => (lower.get(1..)?, 8),
            None => (lower.as_str(), 10),
        };
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        *slot = u32::from_str_radix(digits, radix).ok()?;
        count += 1;
    }
    let (last, firsts) = parts.get(..count)?.split_last()?;
    // The last number has the bytes the others left: 4, 3, 2 or 1 of them.
    let room = 8 * (4 - firsts.len() as u32);
    if u64::from(*last) >> room != 0 {
        return None;
    }
    let mut addr = *last;
    for (i, part) in firsts.iter().enumerate() {
        if *part > 255 {
            return None;
        }
        addr |= part << (24 - 8 * i as u32);
    }
    Some(addr)
}

/// A fetchable URL as libcurl reads the spellings measured against the
/// oracle (F183). The scheme is in any case and may be followed by fewer
/// slashes than two.
enum Target {
    /// `file:` — the path, still percent-encoded.
    File(String),
    /// `http:` — everything after the slashes.
    Http(String),
}

impl Target {
    fn of(uri: &str) -> Option<Self> {
        let (scheme, rest) = uri.split_once(':')?;
        let slashes = rest.bytes().take_while(|b| *b == b'/').count();
        if scheme.eq_ignore_ascii_case("http") {
            // One, two or three slashes; none or four is refused.
            return match slashes {
                1..=3 => Some(Self::Http(rest.get(slashes..)?.to_string())),
                _ => None,
            };
        }
        if !scheme.eq_ignore_ascii_case("file") {
            return None;
        }
        // `file:/abs`, `file:///abs`, or a host that is this machine by one
        // of two names. `file://relative/x` names a host that is not.
        let path = match slashes {
            0 => return None,
            2 => {
                let after = rest.get(2..)?;
                let (host, path) = after.split_at_checked(after.find('/')?)?;
                if !host.eq_ignore_ascii_case("localhost") && host != "127.0.0.1" {
                    return None;
                }
                path
            }
            1 => rest,
            _ => rest.get(2..)?,
        };
        // A query or a fragment is not part of the file's name.
        let path = path.split(['?', '#']).next()?;
        Some(Self::File(path.to_string()))
    }
}

/// An `http:` URL, in the parts a request is written from.
struct HttpUrl {
    /// As [`curls_host`] gives it.
    host: String,
    /// `None` for 80, the scheme's own, whether it was written or not.
    port: Option<u16>,
    /// The path and the query, as they are sent.
    target: String,
    /// The bytes for `Authorization: Basic`, when the URL has a user part.
    login: Option<Vec<u8>>,
}

impl HttpUrl {
    /// `host`, or `host:port`: what `Host` carries, and what a proxy is
    /// asked for. The oracle sent no port for `:80` or `:080`.
    fn authority(&self) -> String {
        match self.port {
            Some(port) => format!("{}:{port}", self.host),
            None => self.host.clone(),
        }
    }
}

/// The parts of `rest`, which is an `http:` URL after its slashes, each as
/// libcurl sends it and each measured against the oracle:
///
/// - the host as [`curls_host`] gives it, so `Host` is `127.0.0.1` for
///   `127.1` and `[::1]` for `[0:0:0:0:0:0:0:1]`;
/// - the port as a number, and no port for 80 ([`Authority`]);
/// - the user part not at all: it becomes a header ([`credentials`]);
/// - the path with its dot segments removed — `/a/../b` is `/b` — and its
///   bytes above ASCII percent-encoded. A query is sent as written, and
///   `%2e%2e` is not a dot segment.
///
/// `None` is a URL libcurl refuses. **A blank or a control character
/// anywhere in it is one**, its fragment included: those are the bytes that
/// would end a line of the request.
fn http_url(rest: &str) -> Option<HttpUrl> {
    if rest.bytes().any(|b| b <= b' ' || b == 0x7f) {
        return None;
    }
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, tail) = rest.split_at_checked(end)?;
    let authority = Authority::of(authority)?;
    let login = match authority.user {
        Some(user) => Some(credentials(user)?),
        None => None,
    };
    let tail = tail.split('#').next()?;
    let (path, query) = match tail.split_once('?') {
        Some((path, query)) => (path, Some(query)),
        None => (tail, None),
    };
    let mut target = curls_path(path);
    if let Some(query) = query {
        target.push('?');
        target.push_str(query);
    }
    let port = authority.port.flatten().filter(|port| *port != 80);
    Some(HttpUrl {
        host: authority.host,
        port,
        target,
        login,
    })
}

/// A URL's path as libcurl sends it: dot segments removed as RFC 3986
/// §5.2.4 removes them, and every byte above ASCII written `%xx` in lower
/// case. `/a/b/..` is `/a/`, `/../x` is `/x`, and an empty path is `/`.
fn curls_path(path: &str) -> String {
    let mut kept: Vec<&str> = Vec::new();
    let mut segments = path.split('/').skip(1).peekable();
    while let Some(segment) = segments.next() {
        let last = segments.peek().is_none();
        match segment {
            "." | ".." => {
                if segment == ".." {
                    kept.pop();
                }
                // A dot segment at the end leaves the slash it followed.
                if last {
                    kept.push("");
                }
            }
            _ => kept.push(segment),
        }
    }
    let mut out = String::new();
    for segment in &kept {
        out.push('/');
        for byte in segment.bytes() {
            if byte.is_ascii() {
                out.push(byte as char);
            } else {
                out.push_str(&format!("%{byte:02x}"));
            }
        }
    }
    if out.is_empty() {
        out.push('/');
    }
    out
}

/// C's `atoi`, as libcurl calls it on a `no_proxy` entry's prefix length and
/// then reads the result as unsigned: blanks, one sign, the digits that
/// follow, and nothing for what comes after them. A number past 64 bits stops
/// at the largest, as `strtol` stops, and what is kept is the low 32 bits.
/// So `+8` is 8, `x` and `+` are 0, `4294967304` is 8, and `-8` is a number
/// far above 32. Rows 338 to 359.
fn atoi(text: &str) -> u32 {
    let text = text.trim_start_matches([' ', '\t', '\n', '\x0b', '\x0c', '\r']);
    let (negative, digits) = match text.strip_prefix('-') {
        Some(digits) => (true, digits),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    let mut n = 0i64;
    for digit in digits.bytes().take_while(u8::is_ascii_digit) {
        let digit = i64::from(digit - b'0');
        n = n.saturating_mul(10);
        n = if negative {
            n.saturating_sub(digit)
        } else {
            n.saturating_add(digit)
        };
    }
    n as u32
}

/// The longest string libcurl takes for a URL.
const URL_MAX: usize = 8_000_000;

/// [`fetch_uri`] with the environment as a function, so a test can name a
/// proxy without setting a variable every other test in the process reads.
fn fetch_uri_in(uri: &str, env: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    if uri.len() > URL_MAX {
        return None;
    }
    let bytes = match Target::of(uri)? {
        // The dot segments go from the text before the file system sees a
        // path, as libcurl takes them out for every scheme: through a link,
        // `/d/link/../t` is `/d/t` to the reference and somewhere else to
        // the system. `%2e%2e` is not one, so the path is decoded after.
        Target::File(path) => std::fs::read(percent_decode(&curls_path(&path))?).ok()?,
        Target::Http(_) if uri.len() == URL_MAX => return None,
        Target::Http(rest) => {
            let url = http_url(&rest)?;
            let proxy = proxy_for(&url.host, env).ok()?;
            let host = url.authority();
            crate::http::get(&crate::http::Request {
                connect: match &proxy {
                    Some(proxy) => (&proxy.host, proxy.port),
                    None => (&url.host, url.port.unwrap_or(80)),
                },
                host: &host,
                target: &url.target,
                login: url.login.as_deref(),
                proxy: proxy.as_ref().map(|proxy| proxy.login.as_deref()),
            })?
        }
    };
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

/// `file` and `url` — read a file, or fetch a URL, into a string
/// (`reference/Bund/src/stdlib/functions/filesystem/file.rs:15-78`).
///
/// `file` builds `file://{path}` and fetches it
/// (`reference/Bund/src/stdlib/helpers/file_helper.rs:57-59`). So **a relative
/// path fails**, as `file://relative/x` does under curl. Confirmed against the
/// oracle on 2026-09-11: `"tests/…/scores.csv" file` fails, and the same file
/// named absolutely reads. `url` fetches its operand as given. Any failure is
/// `{prefix} gets no data` (`file.rs:47-48`), and the answer goes back to the
/// word's side (`:42-45`).
fn fetch_word(vm: &mut dyn Vm, side: Side, prefix: &str, as_file: bool) -> Result<(), Error> {
    guard(vm, side, prefix)?;
    let v = side
        .pull(vm)
        .ok_or_else(|| Error(format!("{prefix} returns: NO DATA")))?;
    let name = v
        .as_str()
        .ok_or_else(|| Error(format!("{prefix} returns: This Dynamic type is not string")))?;
    let uri = if as_file {
        format!("file://{name}")
    } else {
        name
    };
    let text = fetch_uri(&uri).ok_or_else(|| Error(format!("{prefix} gets no data")))?;
    side.push(vm, BundValue::str(text));
    Ok(())
}

/// `use` — fetch Bund source and evaluate it in this VM
/// (`reference/Bund/src/stdlib/functions/bund/bund_use.rs:9-49`).
///
/// The operand is a URI for [`fetch_uri`], so a library is named
/// `file:///abs/lib.bund`, or built from `cwd`. The text is evaluated as
/// `bund.eval` evaluates a string (`:33`), so what it registers stays
/// registered, and its top level runs once (D3).
fn use_word(vm: &mut dyn Vm, side: Side, prefix: &str) -> Result<(), Error> {
    guard(vm, side, prefix)?;
    let v = side
        .pull(vm)
        .ok_or_else(|| Error(format!("{prefix} returns: NO DATA")))?;
    let addr = v
        .as_str()
        .ok_or_else(|| Error(format!("{prefix} returns: This Dynamic type is not string")))?;
    let src = fetch_uri(&addr).ok_or_else(|| Error(format!("{prefix} can not get from {addr}")))?;
    crate::singles::eval_source_placed(vm, &addr, &src)
}

/// `--noio`: the four words that read a file or a URL in order to run it
/// become stubs (D132). **The reference does not gate them**: `use` and
/// `bund.eval-file` are switched on `--noeval` alone
/// (`reference/Bund/src/stdlib/functions/bund/bund_use.rs:74-80`,
/// `bund_eval.rs:117-124`), so under its `--noio` a program still fetches any
/// `http://` URL and reads any file it can name, and runs what it gets. They
/// are the fetch's other two callers; `file` and `url`, which only return
/// the text, the reference does stub.
///
/// The messages have the reference's shape and Bund2's group names, since
/// the reference has no stub of this flag's for either. Applied after the
/// real words are registered and before `--noeval`'s stubs, so with both
/// flags a program is told what the reference tells it.
pub fn register_noio_fetch_stubs(r: &mut Registry) {
    for name in ["use", "use."] {
        r.register_native(
            name,
            |_vm| Err(Error("bund USE functions disabled with --noio".into())),
            StackEffect::opaque(0),
            WordKind::Sync,
        );
    }
    for name in ["bund.eval-file", "bund.eval-file."] {
        r.register_native(
            name,
            |_vm| {
                Err(Error(
                    "bund BUND.EVAL-FILE functions disabled with --noio".into(),
                ))
            },
            StackEffect::opaque(0),
            WordKind::Sync,
        );
    }
}

/// `--noeval`: the evaluating words become stubs that fail, as the reference
/// registers them (`reference/Bund/src/stdlib/functions/bund/bund_eval.rs:117-121`,
/// `bund_use.rs:74-76`), and `debug.run` with them (D120). Applied after every
/// other registration, so the stubs replace the real words, and `!!` follows
/// its target.
pub fn register_noeval_stubs(r: &mut Registry) {
    // **All four together, as the reference stubs them** — `bund.eval-file`
    // reads a file to *run* it, so in the reference it is the evaluating flag
    // that disables it and not `--noio`
    // (`reference/Bund/src/stdlib/functions/bund/bund_eval.rs`). In Bund2
    // `--noio` disables the file pair as well (D132).
    for name in [
        "bund.eval",
        "bund.eval.",
        "bund.eval-file",
        "bund.eval-file.",
    ] {
        r.register_native(
            name,
            |_vm| Err(Error("bund EVAL functions disabled with --noeval".into())),
            StackEffect::opaque(0),
            WordKind::Sync,
        );
    }
    for name in ["use", "use."] {
        r.register_native(
            name,
            |_vm| Err(Error("bund USE functions disabled with --noeval".into())),
            StackEffect::opaque(0),
            WordKind::Sync,
        );
    }
    // **D120: `debug.run` too, and this one is not the reference's.** It is
    // `bund.eval` with a safepoint offered before each term (D113.5), added by
    // Bund2, so the reference has no stub to copy and no boundary to inherit:
    // left out, a program built `--noeval` evaluated any string it held by
    // spelling the word differently. The message has the shape of the two
    // above, with the word as its group since the reference names none.
    r.register_native(
        "debug.run",
        |_vm| {
            Err(Error(
                "bund DEBUG.RUN functions disabled with --noeval".into(),
            ))
        },
        StackEffect::opaque(0),
        WordKind::Sync,
    );
    // **D121: and `debug.feed`.** It evaluates nothing itself: it queues a
    // line for the next word that reads. But `debug.shell` reads lines and
    // runs them, and is the reference's and ungated, so with this word a
    // program supplied the shell's line itself and a string ran under the
    // flag with nobody at the keyboard. The word that removes the operator is
    // Bund2's, so it is the one that is stubbed. The cost is stated in D121:
    // under the flag it cannot feed `input` either.
    r.register_native(
        "debug.feed",
        |_vm| {
            Err(Error(
                "bund DEBUG.FEED functions disabled with --noeval".into(),
            ))
        },
        StackEffect::opaque(0),
        WordKind::Sync,
    );
}

/// `io.graph` — draw a list of floats as a text chart with `rasciigraph`
/// (`reference/Bund/src/stdlib/functions/io/graph.rs:10-60`).
///
/// Every element must already be a FLOAT: it is `cast_float`ed, not converted
/// (`:35`), so `[ 1 2 ]` is refused. The chart always goes to the stack
/// (`:48`), the `.` form included.
///
/// **Where `rasciigraph` would crash, the word refuses** (F104). The chart is
/// [`ascii_plot`], a port of the crate's, so every chart the crate draws is
/// drawn the same; an empty list, a range too wide for the chart's rows, and
/// a chart too large for memory are refused instead of aborting.
fn io_graph(vm: &mut dyn Vm, side: Side, prefix: &str) -> Result<(), Error> {
    guard(vm, side, prefix)?;
    let v = side
        .pull(vm)
        .ok_or_else(|| Error(format!("{prefix} returns: NO DATA #1")))?;
    let items = v.as_list().ok_or_else(|| {
        Error(format!(
            "{prefix} casting data returns: This is not a LIST/PAIR value but {}",
            v.dt()
        ))
    })?;
    let mut series: Vec<f64> = Vec::with_capacity(items.len());
    for i in items {
        match *i.unboxed() {
            BundValue::Float(f, _) => series.push(f),
            _ => {
                return Err(Error(format!(
                    "{prefix} casting data element returns: This Dynamic type is not float: {}",
                    i.dt()
                )));
            }
        }
    }
    let check = || bund2_api::memguard::take().map(|t| t.error());
    vm.push(BundValue::str(ascii_plot(&series, prefix, check)?));
    Ok(())
}

/// `rasciigraph::plot(series, Config::default())`, ported line for line from
/// `rasciigraph-0.2.0/src/lib.rs:33-211`, **refusing where the crate
/// crashes** (F104).
///
/// The default configuration fixes the parts this needs: no width (so no
/// interpolation), height from the data, an offset of 3, no caption. The
/// arithmetic is the crate's, wrapping where its release build wraps — the
/// reference's, and Bund2's — so the text is the crate's to the character;
/// `ascii_plot_draws_what_rasciigraph_draws` holds it to the crate. Three
/// things are refused:
///
/// - **An empty list.** The crate reads the first value unconditionally
///   (`:146`), and the oracle aborts with `index out of bounds`.
/// - **A range the chart cannot hold.** The rows are the range in units
///   (`:62-90`), clamped to `u32` and `i32`; past that, a value lands outside
///   the grid (`[ 1e300 -1e300 ]`) and the crate indexes out of bounds. Every
///   cell is written through a checked index here.
/// - **A chart too large for memory.** The rows grow with the range, so
///   `[ 0.0 1e9 ]` asks for a billion; the grid is built row by row and D171's
///   guard is asked every few thousand, as `seq` asks it.
///
/// A list of NaNs draws, as it does in the crate: F104's first account said
/// it panicked, which measured against the crate it does not.
pub(crate) fn ascii_plot(
    series: &[f64],
    prefix: &str,
    mut check: impl FnMut() -> Option<Error>,
) -> Result<String, Error> {
    use std::borrow::Cow;
    const OFFSET: u32 = 3;
    const ROWS_BETWEEN_CHECKS: usize = 4096;
    if series.is_empty() {
        return Err(Error(format!(
            "{prefix}: an empty list has nothing to draw"
        )));
    }
    let too_wide = || {
        Error(format!(
            "{prefix}: the range of these values is too wide for the chart's rows"
        ))
    };
    let len_max = series.len();
    // `min_max` (`:236-244`): NaNs are skipped by the comparisons.
    let min = series
        .iter()
        .fold(f64::MAX, |accu, &x| if x < accu { x } else { accu });
    let max = series
        .iter()
        .fold(f64::MIN, |accu, &x| if x > accu { x } else { accu });
    let interval = (max - min).abs();
    let height: u32 = if interval == 0f64 {
        3
    } else if interval <= 1f64 {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the crate's `as` casts, saturating as they do there"
        )]
        let exp = (-interval.log10()).ceil() as u32;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the crate's `as` cast"
        )]
        let h = (interval * f64::from(10i32.wrapping_pow(exp))) as u32;
        h
    } else {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the crate's `as` cast"
        )]
        let h = interval as u32;
        h
    };
    let ratio = if interval != 0f64 {
        f64::from(height) / interval
    } else {
        1f64
    };
    let min2 = (min * ratio).round();
    let max2 = (max * ratio).round();
    #[expect(clippy::cast_possible_truncation, reason = "the crate's `as` casts")]
    let (int_min2, int_max2) = (min2 as i32, max2 as i32);
    #[expect(clippy::cast_possible_truncation, reason = "the crate's `as` cast")]
    let rows = f64::from(int_max2.wrapping_sub(int_min2)).abs() as i32;
    let width = len_max as u32 + OFFSET;

    let mut plot: Vec<Vec<Cow<'static, str>>> = Vec::new();
    for i in 0..=rows {
        if (i as usize).is_multiple_of(ROWS_BETWEEN_CHECKS)
            && i > 0
            && let Some(e) = check()
        {
            return Err(e);
        }
        plot.push(vec![Cow::Borrowed(" "); width as usize]);
    }
    let mut put = |r: i32, c: u32, s: Cow<'static, str>| -> Result<(), Error> {
        let cell = usize::try_from(r)
            .ok()
            .and_then(|r| plot.get_mut(r))
            .and_then(|line| line.get_mut(c as usize))
            .ok_or_else(too_wide)?;
        *cell = s;
        Ok(())
    };

    let mut precision: i32 = 2;
    let log_maximum = if min == 0f64 && max == 0f64 {
        -1f64
    } else {
        f64::max(max.abs(), min.abs()).log10()
    };
    if log_maximum < 0f64 {
        let digits = if log_maximum % 1f64 != 0f64 {
            log_maximum.abs()
        } else {
            log_maximum.abs() - 1f64
        };
        #[expect(clippy::cast_possible_truncation, reason = "the crate's `as` cast")]
        let digits = digits as i32;
        precision += digits;
    } else if log_maximum > 2f64 {
        precision = 0;
    }
    #[expect(clippy::cast_sign_loss, reason = "never negative, as in the crate")]
    let prec = precision as usize;
    let max_label_width = usize::max(format!("{max:.prec$}").len(), format!("{min:.prec$}").len());
    let mut y = int_min2;
    loop {
        if y > int_max2 {
            break;
        }
        let magnitude = if rows > 0 {
            max - f64::from(y.wrapping_sub(int_min2)) * interval / f64::from(rows)
        } else {
            f64::from(y)
        };
        let label = format!("{magnitude:lw$.prec$}", lw = max_label_width + 1);
        let w = y.wrapping_sub(int_min2);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the crate's `as` cast, clamped at zero as there"
        )]
        let h = f64::max(f64::from(OFFSET) - label.len() as f64, 0f64) as u32;
        put(w, h, Cow::Owned(label))?;
        put(w, OFFSET - 1, Cow::Borrowed("┤"))?;
        if y == int_max2 {
            break;
        }
        y += 1;
    }

    #[expect(clippy::cast_possible_truncation, reason = "the crate's `as` casts")]
    let at = |v: f64, base: f64| ((v * ratio).round() - base) as i32;
    if !series[0].is_nan() {
        let y0 = at(series[0], min2);
        put(rows.wrapping_sub(y0), OFFSET - 1, Cow::Borrowed("┼"))?;
    }
    let base = f64::from(int_min2);
    for x in 0..series.len() - 1 {
        let col = x as u32 + OFFSET;
        let (a, b) = (series[x], series[x + 1]);
        if a.is_nan() && b.is_nan() {
            continue;
        }
        if b.is_nan() && !a.is_nan() {
            put(rows.wrapping_sub(at(a, base)), col, Cow::Borrowed("─"))?;
            continue;
        }
        if a.is_nan() && !b.is_nan() {
            put(rows.wrapping_sub(at(b, base)), col, Cow::Borrowed("─"))?;
            continue;
        }
        let y0 = at(a, base);
        let y1 = at(b, base);
        if y0 == y1 {
            put(rows.wrapping_sub(y0), col, Cow::Borrowed("─"))?;
        } else {
            if y0 > y1 {
                put(rows.wrapping_sub(y1), col, Cow::Borrowed("╰"))?;
                put(rows.wrapping_sub(y0), col, Cow::Borrowed("╮"))?;
            } else {
                put(rows.wrapping_sub(y1), col, Cow::Borrowed("╭"))?;
                put(rows.wrapping_sub(y0), col, Cow::Borrowed("╯"))?;
            }
            #[expect(clippy::cast_possible_truncation, reason = "the crate's `as` casts")]
            let (start, end) = (
                (f64::min(f64::from(y0), f64::from(y1)) as i32).wrapping_add(1),
                f64::max(f64::from(y0), f64::from(y1)) as i32,
            );
            for y in start..end {
                put(rows.wrapping_sub(y), col, Cow::Borrowed("│"))?;
            }
        }
    }

    let mut res = plot
        .into_iter()
        .map(|line| line.concat())
        .collect::<Vec<String>>()
        .join("\n");
    res.pop();
    Ok(res)
}

pub fn register(r: &mut Registry, opts: &HostOptions) {
    // Ungated in the reference: `bund_args.rs:99-100`, `sleep.rs:32`,
    // `io/graph.rs:80-81`.
    r.register_native("args", args_word, eff(0, 1), WordKind::Sync);
    r.register_native("args.parse", args_parse, eff(0, 1), WordKind::Sync);
    r.register_native("sleep.seconds", sleep_seconds, eff(1, 0), WordKind::Sync);
    // `reference/Bund/src/stdlib/functions/bund/bund_exit.rs:41`, aliased at
    // `reference/Bund/src/stdlib/functions/create_aliases.rs:31`. Opaque: it
    // takes a value only when there is one.
    r.register_native(
        "bund.exit",
        bund_exit,
        StackEffect::opaque(0),
        WordKind::Sync,
    );
    r.register_alias("exit", "bund.exit");
    r.register_native(
        "io.graph",
        |vm| io_graph(vm, Side::Stack, "IO.GRAPH"),
        eff(1, 1),
        WordKind::Sync,
    );
    r.register_native(
        "io.graph.",
        |vm| io_graph(vm, Side::Bench, "IO.GRAPH."),
        eff(0, 1),
        WordKind::Sync,
    );

    // `vm/time`: registered by the VM crate itself, with no gate at all.
    r.register_native("time.now", time_now, eff(0, 1), WordKind::Sync);
    r.register_native("time.timestamp", time_timestamp, eff(1, 1), WordKind::Sync);
    crate::wb::bench!(r, "time.timestamp", time_timestamp);

    // Ungated, as the reference leaves them: `ip.rs` and `locale.rs` take the
    // command line and never read it.
    r.register_native(
        "system.ip",
        |vm| system_ip(vm, false),
        eff(0, 1),
        WordKind::Sync,
    );
    r.register_native(
        "system.ipv6",
        |vm| system_ip(vm, true),
        eff(0, 1),
        WordKind::Sync,
    );
    r.register_native("system.locale", system_locale, eff(0, 1), WordKind::Sync);

    // Ungated, because the reference does not gate them: pure string work.
    r.register_native(
        "system.path.split",
        |vm| system_path(vm, Side::Stack, PathOp::Split, "SYSTEM.PATH.SPLIT"),
        eff(1, 1),
        WordKind::Sync,
    );
    r.register_native(
        "system.path.split.",
        |vm| system_path(vm, Side::Bench, PathOp::Split, "SYSTEM.PATH.SPLIT."),
        eff(0, 0),
        WordKind::Sync,
    );
    r.register_native(
        "system.path.filename",
        |vm| system_path(vm, Side::Stack, PathOp::Filename, "SYSTEM.PATH.FILENAME"),
        eff(1, 1),
        WordKind::Sync,
    );
    r.register_native(
        "system.path.filename.",
        |vm| system_path(vm, Side::Bench, PathOp::Filename, "SYSTEM.PATH.FILENAME."),
        eff(0, 0),
        WordKind::Sync,
    );

    // The gated words, as real words or as the reference's stubs. The flag
    // is named in the text: `--noio`'s stubs are the reference's, and
    // `--noexec`'s are RFC-0025 §S1's, which gain the flag's name.
    macro_rules! stub {
        ($name:literal, $group:literal, $e:expr) => {
            stub!($name, $group, "--noio", $e)
        };
        ($name:literal, $group:literal, $flag:literal, $e:expr) => {
            r.register_native(
                $name,
                |_vm| {
                    Err(Error(
                        concat!("bund ", $group, " functions disabled with ", $flag).into(),
                    ))
                },
                $e,
                WordKind::Sync,
            );
        };
    }
    if opts.noio {
        stub!("fs.cwd", "FS.CWD", eff(0, 1));
        stub!("fs.ls", "FS.LS", eff(1, 1));
        stub!("fs.ls.", "FS.LS", eff(0, 1));
        stub!("fs.ls.dir", "FS.LS", eff(1, 1));
        stub!("fs.ls.dir.", "FS.LS", eff(0, 1));
        stub!("fs.ls.files", "FS.LS", eff(1, 1));
        stub!("fs.ls.files.", "FS.LS", eff(0, 1));
        stub!("fs.rm", "FS.CP", eff(1, 1));
        stub!("fs.cp", "FS.CP", eff(2, 1));
        stub!("fs.mv", "FS.CP", eff(2, 1));
        stub!("file.write", "FILE.WRITE", eff(2, 0));
        stub!("file.write.", "FILE.WRITE", eff(1, 0));
        stub!("filename", "FILEPATH", eff(1, 1));
        stub!("filename.", "FILEPATH", eff(0, 1));
        stub!("fs.is_file", "FILESYSTEM", eff(1, 1));
        // F150: this spelling exists in the `--noio` build alone, and
        // `fs_is_file.` exists only in the other one.
        stub!("fs.is_file.", "FILESYSTEM", eff(0, 1));
        // F152: `stdin` and `stdin.` are registered here and nowhere else.
        stub!("stdin", "FILE", eff(1, 1));
        stub!("stdin.", "FILE", eff(0, 0));
        stub!("io.textfile", "IO.TEXTFILE", eff(1, 1));
        stub!("io.textfile.", "IO.TEXTFILE", eff(0, 0));
        stub!("system.shell", "SYSTEM.SHELL", eff(1, 1));
        stub!("system.shell.", "SYSTEM.SHELL", eff(0, 0));
        stub!("system.setproctitle", "SYSTEM.SETPROCTITLE", eff(1, 0));
        stub!("system.setproctitle.", "SYSTEM.SETPROCTITLE", eff(0, 0));
        stub!("file", "FILE", eff(1, 1));
        stub!("file.", "FILE", eff(0, 0));
        stub!("url", "FILE", eff(1, 1));
        stub!("url.", "FILE", eff(0, 0));
    } else {
        r.register_native("fs.cwd", fs_cwd, eff(0, 1), WordKind::Sync);
        r.register_native(
            "fs.ls",
            |vm| fs_ls(vm, Side::Stack, Listing::Both, "FS.LS"),
            eff(1, 1),
            WordKind::Sync,
        );
        r.register_native(
            "fs.ls.",
            |vm| fs_ls(vm, Side::Bench, Listing::Both, "FS.LS."),
            eff(0, 1),
            WordKind::Sync,
        );
        r.register_native(
            "fs.ls.dir",
            |vm| fs_ls(vm, Side::Stack, Listing::Directories, "FS.LS.DIR"),
            eff(1, 1),
            WordKind::Sync,
        );
        r.register_native(
            "fs.ls.dir.",
            |vm| fs_ls(vm, Side::Bench, Listing::Directories, "FS.LS.DIR."),
            eff(0, 1),
            WordKind::Sync,
        );
        r.register_native(
            "fs.ls.files",
            |vm| fs_ls(vm, Side::Stack, Listing::Files, "FS.LS.FILES"),
            eff(1, 1),
            WordKind::Sync,
        );
        r.register_native(
            "fs.ls.files.",
            |vm| fs_ls(vm, Side::Bench, Listing::Files, "FS.LS.FILES."),
            eff(0, 1),
            WordKind::Sync,
        );
        r.register_native(
            "fs.rm",
            |vm| fs_copy_base(vm, FsOp::Remove, "FS.RM"),
            eff(1, 1),
            WordKind::Sync,
        );
        r.register_native(
            "fs.cp",
            |vm| fs_copy_base(vm, FsOp::Copy, "FS.CP"),
            eff(2, 1),
            WordKind::Sync,
        );
        r.register_native(
            "fs.mv",
            |vm| fs_copy_base(vm, FsOp::Move, "FS.MV"),
            eff(2, 1),
            WordKind::Sync,
        );
        r.register_native(
            "file.write",
            |vm| file_write(vm, Side::Stack, "FILE.WRITE"),
            eff(2, 0),
            WordKind::Sync,
        );
        r.register_native(
            "file.write.",
            |vm| file_write(vm, Side::Bench, "FILE.WRITE."),
            eff(1, 0),
            WordKind::Sync,
        );
        r.register_native(
            "filename",
            |vm| filename_word(vm, Side::Stack, "FILENAME"),
            eff(1, 1),
            WordKind::Sync,
        );
        r.register_native(
            "filename.",
            |vm| filename_word(vm, Side::Bench, "FILENAME."),
            eff(0, 1),
            WordKind::Sync,
        );
        r.register_native("fs.is_file", fs_is_file, eff(1, 1), WordKind::Sync);
        // F150: the underscore is the reference's registration, and the only
        // spelling of the workbench form that a default build binds.
        r.register_native("fs_is_file.", fs_is_file, eff(1, 1), WordKind::Sync);
        r.register_native(
            "io.textfile",
            |vm| io_textfile(vm, Side::Stack, "IO.TEXTFILE"),
            eff(1, 1),
            WordKind::Sync,
        );
        r.register_native(
            "io.textfile.",
            |vm| io_textfile(vm, Side::Bench, "IO.TEXTFILE."),
            eff(0, 0),
            WordKind::Sync,
        );
        if opts.noexec {
            // RFC-0025 §S4: `--noexec` stubs the words that start a process.
            // Under `--noio` too, the branch above has answered (R7).
            stub!("system.shell", "SYSTEM.SHELL", "--noexec", eff(1, 1));
            stub!("system.shell.", "SYSTEM.SHELL", "--noexec", eff(0, 0));
        } else {
            r.register_native(
                "system.shell",
                |vm| system_shell(vm, Side::Stack, "SYSTEM.SHELL"),
                eff(1, 1),
                WordKind::Sync,
            );
            r.register_native(
                "system.shell.",
                |vm| system_shell(vm, Side::Bench, "SYSTEM.SHELL."),
                eff(0, 0),
                WordKind::Sync,
            );
        }
        r.register_native(
            "system.setproctitle",
            |vm| setproctitle(vm, Side::Stack, "SYSTEM.SETPROCTITLE"),
            eff(1, 0),
            WordKind::Sync,
        );
        r.register_native(
            "system.setproctitle.",
            |vm| setproctitle(vm, Side::Bench, "SYSTEM.SETPROCTITLE."),
            eff(0, 0),
            WordKind::Sync,
        );
        r.register_native(
            "file",
            |vm| fetch_word(vm, Side::Stack, "FILE", true),
            eff(1, 1),
            WordKind::Sync,
        );
        r.register_native(
            "file.",
            |vm| fetch_word(vm, Side::Bench, "FILE.", true),
            eff(0, 0),
            WordKind::Sync,
        );
        // `file.rs:102-103`.
        r.register_native(
            "url",
            |vm| fetch_word(vm, Side::Stack, "URL", false),
            eff(1, 1),
            WordKind::Sync,
        );
        r.register_native(
            "url.",
            |vm| fetch_word(vm, Side::Bench, "URL.", false),
            eff(0, 0),
            WordKind::Sync,
        );
    }

    // `reference/Bund/src/stdlib/functions/bund/bund_use.rs:78-79`. Opaque:
    // the source can do anything. `--noeval` replaces both, afterwards, and
    // so does `--noio` (D132).
    r.register_native(
        "use",
        |vm| use_word(vm, Side::Stack, "USE"),
        StackEffect::opaque(1),
        WordKind::Sync,
    );
    r.register_native(
        "use.",
        |vm| use_word(vm, Side::Bench, "USE."),
        StackEffect::opaque(0),
        WordKind::Sync,
    );

    // `reference/Bund/src/stdlib/functions/create_aliases.rs:16-19,40`.
    r.register_alias("rm", "fs.rm");
    r.register_alias("cp", "fs.cp");
    r.register_alias("mv", "fs.mv");
    // `create_aliases.rs` again. **Missed when `system.shell` landed** -- the
    // words were implemented and their two aliases were not, though `cp` and
    // `mv` had been added beside `fs.cp` and `fs.mv` two commits earlier.
    // Found by diffing the alias tables, not by a test: nothing in the suite
    // asks whether an alias the reference binds is bound here.
    r.register_alias("sh", "system.shell");
    r.register_alias("sh.", "system.shell.");
    r.register_alias("ls", "fs.ls");
    r.register_alias("ls.", "fs.ls.");
    r.register_alias("cwd", "fs.cwd");
    r.register_alias("sleep", "sleep.seconds");
}

#[cfg(test)]
mod tests {
    use super::*;
    use bund2_interp::Interp;

    fn interp(opts: HostOptions) -> Interp {
        let mut i = Interp::new();
        crate::register_all_with(&mut i.registry, &opts);
        i
    }

    fn run(i: &mut Interp, src: &str) -> Result<(), String> {
        let stream = bund2_syntax::compile(src).map_err(|e| e.render(src))?;
        i.eval(&stream).map_err(|e| e.0)
    }

    /// `BundValue` has no boolean accessor -- D1 keeps truthiness a word's
    /// business rather than the value's -- so a test that wants the BOOL it
    /// was handed reads the variant.
    fn truth(v: &BundValue) -> Option<bool> {
        match v {
            BundValue::Bool(b, _) => Some(*b),
            _ => None,
        }
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("bund2-host-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("scratch dir");
        d
    }

    #[test]
    fn noio_replaces_the_io_words_with_the_reference_stubs() {
        let mut i = interp(HostOptions {
            noio: true,
            ..HostOptions::default()
        });
        let e = run(&mut i, "fs.cwd").expect_err("stubbed");
        assert!(
            e.contains("bund FS.CWD functions disabled with --noio"),
            "{e}"
        );
        let e = run(&mut i, "\"x\" rm").expect_err("stubbed");
        assert!(
            e.contains("bund FS.CP functions disabled with --noio"),
            "{e}"
        );
        // Ungated words still run.
        run(&mut i, "0 sleep").expect("sleep is not gated");
    }

    #[test]
    fn file_reads_and_fs_ls_lists_and_fs_rm_removes() {
        let d = scratch("files");
        let f = d.join("a.txt");
        std::fs::write(&f, "hello").expect("write");
        let mut i = interp(HostOptions::default());

        run(&mut i, &format!("\"{}\" file", f.display())).expect("file");
        assert_eq!(i.peek().and_then(|v| v.as_str()).as_deref(), Some("hello"));

        run(&mut i, &format!("\"{}\" ls", d.display())).expect("ls");
        let listed = i
            .peek()
            .and_then(|v| v.as_list().map(<[BundValue]>::to_vec));
        assert_eq!(listed.map(|l| l.len()), Some(1));

        run(&mut i, &format!("\"{}\" rm", f.display())).expect("rm");
        assert!(!f.exists());
        let e = run(&mut i, &format!("\"{}\" file", f.display())).expect_err("gone");
        assert!(e.contains("FILE gets no data"), "{e}");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// The messages a golden cannot reach, because an error ends a program and
    /// a capture records one. Every text here was measured against the oracle
    /// on 2026-10-04.
    ///
    /// **The colon moves between the halves.** `#1` says `returns NO DATA` and
    /// `returns NO CAST`; `#2` says `returns: NO DATA` and `returns: NO CAST`.
    #[test]
    fn file_write_writes_and_reports_the_asymmetric_messages() {
        let d = scratch("write");
        let f = d.join("w.txt");
        let mut i = interp(HostOptions::default());
        run(&mut i, &format!("\"data\" \"{}\" file.write", f.display())).expect("write");
        assert_eq!(std::fs::read_to_string(&f).ok().as_deref(), Some("data"));
        assert_eq!(i.depth(), 0, "both operands consumed and nothing pushed");

        // Truncation, not append: the shorter second write wins outright.
        run(&mut i, &format!("\"ab\" \"{}\" file.write", f.display())).expect("rewrite");
        assert_eq!(std::fs::read_to_string(&f).ok().as_deref(), Some("ab"));

        // The data comes from the workbench and the name from the stack, so
        // `.` -- which empties the stack -- is not enough on its own.
        run(&mut i, &format!("\"wb\" . \"{}\" file.write.", f.display())).expect("wb write");
        assert_eq!(std::fs::read_to_string(&f).ok().as_deref(), Some("wb"));

        for (src, want) in [
            (
                "\"only\" file.write".to_string(),
                "Stack is too shallow for inline FILE.WRITE".to_string(),
            ),
            (
                "\"x\" . file.write.".to_string(),
                "Stack is too shallow for inline FILE.WRITE.".to_string(),
            ),
            (
                "\"name\" file.write.".to_string(),
                "Workbench is too shallow for inline FILE.WRITE.".to_string(),
            ),
            (
                "\"d\" 42 file.write".to_string(),
                "FILE.WRITE returns NO CAST #1: This Dynamic type is not string".to_string(),
            ),
            (
                "1 2 \"x.txt\" file.write".to_string(),
                "FILE.WRITE returns: NO CAST #2: This Dynamic type is not string".to_string(),
            ),
            (
                format!("\"d\" \"{}\" file.write", d.join("no/such/dir/x").display()),
                "FILE.WRITE returns: No such file or directory (os error 2)".to_string(),
            ),
        ] {
            let mut i = interp(HostOptions::default());
            let e = run(&mut i, &src).expect_err(&src);
            // The evaluator wraps a word's error with the value it was
            // evaluating, so the word's own text is the tail.
            assert!(e.ends_with(&want), "{src}:\n  got {e}\n want ...{want}");
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    /// `filename` is lexical: it joins a relative path to the working
    /// directory and resolves `.` and `..` in the string, with no filesystem
    /// lookup, so it answers for a path that does not exist.
    ///
    /// **F151 is asserted, not worked around**: `filename.` fails on an empty
    /// stack however loaded the workbench is, and the fourth case below is the
    /// only way to call it.
    #[test]
    fn filename_absolutizes_lexically_and_filename_dot_guards_the_wrong_side() {
        let mut i = interp(HostOptions::default());
        run(&mut i, "\"no/such/../file.txt\" filename").expect("absolutize");
        let answered = i.peek().and_then(|v| v.as_str()).expect("a path");
        let want = std::env::current_dir().expect("cwd").join("no/file.txt");
        assert_eq!(answered, format!("{}", want.display()));
        assert!(
            !std::path::Path::new(&answered).exists(),
            "no lookup happened"
        );

        for (src, want) in [
            ("filename", "Stack is too shallow for inline FILENAME"),
            (
                "42 filename",
                "FILENAME returns: This Dynamic type is not string",
            ),
            // F151: `.` moved the operand and emptied the stack, which is the
            // ordinary way to use a workbench form and the one that fails.
            (
                "\"x\" . filename.",
                "Stack is too shallow for inline FILENAME.",
            ),
            (
                "0 filename.",
                "Workbench is too shallow for inline FILENAME.",
            ),
        ] {
            let mut i = interp(HostOptions::default());
            let e = run(&mut i, src).expect_err(src);
            assert!(e.ends_with(want), "{src}:\n  got {e}\n want ...{want}");
        }

        // Reachable only with an unrelated value left on the stack, and the
        // answer lands on the stack rather than the workbench.
        let mut i = interp(HostOptions::default());
        run(&mut i, "\"rel.txt\" . 0 filename.").expect("the F151 shape");
        assert_eq!(i.workbench_depth(), 0, "the operand was consumed");
        assert_eq!(i.depth(), 2, "the 0 and the path, both on the stack");
    }

    /// `fs.cp` and `fs.mv` copy *into a directory*, do not overwrite, and
    /// answer `true`. F150's second name is checked here too: `fs_is_file.`
    /// reads the stack, because the reference's workbench function passes
    /// `FromStack`.
    #[test]
    fn fs_cp_and_mv_move_into_a_directory_and_fs_is_file_has_two_stack_names() {
        let d = scratch("cp");
        let from = d.join("a.txt");
        let into = d.join("into");
        std::fs::write(&from, "x").expect("seed");
        std::fs::create_dir_all(&into).expect("target dir");
        let mut i = interp(HostOptions::default());

        run(
            &mut i,
            &format!("\"{}\" \"{}\" fs.cp", into.display(), from.display()),
        )
        .expect("copy");
        assert!(
            into.join("a.txt").is_file() && from.is_file(),
            "copied, not moved"
        );
        assert_eq!(i.pull().as_ref().and_then(truth), Some(true));

        // `overwrite` is false, so the same copy twice is an error.
        let e = run(
            &mut i,
            &format!("\"{}\" \"{}\" fs.cp", into.display(), from.display()),
        )
        .expect_err("exists");
        assert!(
            e.contains("FS.CP returns: Path \"") && e.ends_with("\" exists"),
            "{e}"
        );

        let moved = d.join("b.txt");
        std::fs::write(&moved, "y").expect("seed");
        run(
            &mut i,
            &format!("\"{}\" \"{}\" fs.mv", into.display(), moved.display()),
        )
        .expect("move");
        assert!(
            into.join("b.txt").is_file() && !moved.exists(),
            "the source is gone"
        );

        // Both names read the stack; a directory and a missing path are false.
        for (src, want) in [
            (format!("\"{}\" fs.is_file", from.display()), true),
            (format!("\"{}\" fs_is_file.", from.display()), true),
            (format!("\"{}\" fs.is_file", d.display()), false),
            (
                format!("\"{}\" fs.is_file", d.join("gone").display()),
                false,
            ),
        ] {
            let mut i = interp(HostOptions::default());
            run(&mut i, &src).expect(&src);
            assert_eq!(i.pull().as_ref().and_then(truth), Some(want), "{src}");
        }

        for (src, want) in [
            (
                "\"only\" fs.cp".to_string(),
                "Stack is too shallow for inline FS.CP".to_string(),
            ),
            (
                "\"only\" fs.mv".to_string(),
                "Stack is too shallow for inline FS.MV".to_string(),
            ),
            (
                "42 \"src\" fs.cp".to_string(),
                "Error casting string for target FS.CP: This Dynamic type is not string"
                    .to_string(),
            ),
            (
                "\"dir\" 42 fs.cp".to_string(),
                "Incorrect #1 type for FS.CP".to_string(),
            ),
            (
                "\"dir\" [ 42 ] fs.cp".to_string(),
                "Error casting string for FS.CP: This Dynamic type is not string".to_string(),
            ),
            (
                "fs.is_file".to_string(),
                "Stack is too shallow for inline FS.IS_FILE".to_string(),
            ),
            (
                "42 fs.is_file".to_string(),
                "FS.IS_FILE returns: This Dynamic type is not string".to_string(),
            ),
        ] {
            let mut i = interp(HostOptions::default());
            let e = run(&mut i, &src).expect_err(&src);
            // The evaluator wraps a word's error with the value it was
            // evaluating, so the word's own text is the tail.
            assert!(e.ends_with(&want), "{src}:\n  got {e}\n want ...{want}");
        }

        // The source must exist, and the message names it.
        let mut i = interp(HostOptions::default());
        let e = run(
            &mut i,
            &format!(
                "\"{}\" \"{}\" fs.cp",
                into.display(),
                d.join("gone").display()
            ),
        )
        .expect_err("missing source");
        assert!(
            e.ends_with("does not exist or you don't have access!")
                && e.contains("FS.CP returns: Path \""),
            "{e}"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// `system.path.*`'s failures and its guard sides.
    ///
    /// **`filename` fails where the path has no last component** -- five
    /// shapes, and the message names the path rather than the word, so the
    /// stack and workbench forms are indistinguishable by it. An error ends a
    /// program, so these cannot live in the probe.
    ///
    /// **The guard is on the side the word reads**, which is what F151 says
    /// `filename.` gets wrong in the sibling file: `"x" . system.path.split.`
    /// succeeds with an empty stack, where `"x" . filename.` does not.
    #[test]
    fn system_path_guards_the_side_it_reads_and_names_the_path_when_there_is_no_filename() {
        // The well-formed shape: the stack is empty and the word does not care.
        let mut i = interp(HostOptions::default());
        run(&mut i, "\"/a/b\" . system.path.split.").expect("reads the workbench alone");
        assert_eq!(i.depth(), 0, "nothing reached the stack");
        assert_eq!(i.workbench_depth(), 1, "the list is on the workbench");
        run(&mut i, "\"/q/r.txt\" . system.path.filename.").expect("same for filename.");

        for (src, want) in [
            (
                "system.path.split",
                "Stack is too shallow for inline SYSTEM.PATH.SPLIT",
            ),
            (
                "system.path.split.",
                "Workbench is too shallow for inline SYSTEM.PATH.SPLIT.",
            ),
            (
                "system.path.filename",
                "Stack is too shallow for inline SYSTEM.PATH.FILENAME",
            ),
            (
                "system.path.filename.",
                "Workbench is too shallow for inline SYSTEM.PATH.FILENAME.",
            ),
            (
                "42 system.path.split",
                "SYSTEM.PATH.SPLIT returned for #1: This Dynamic type is not string",
            ),
            (
                "42 system.path.filename",
                "SYSTEM.PATH.FILENAME returned for #1: This Dynamic type is not string",
            ),
            // The five paths with no last component. The word is not named.
            (
                "\"/\" system.path.filename",
                "Error getting filename for: /",
            ),
            ("\"\" system.path.filename", "Error getting filename for: "),
            (
                "\".\" system.path.filename",
                "Error getting filename for: .",
            ),
            (
                "\"..\" system.path.filename",
                "Error getting filename for: ..",
            ),
            (
                "\"a/..\" system.path.filename",
                "Error getting filename for: a/..",
            ),
            // ...and the workbench form says exactly the same thing.
            (
                "\"/\" . system.path.filename.",
                "Error getting filename for: /",
            ),
        ] {
            let mut i = interp(HostOptions::default());
            let e = run(&mut i, src).expect_err(src);
            assert!(e.ends_with(want), "{src}:\n  got {e}\n want ...{want}");
        }
    }

    /// The reference does not gate the path pair with `--noio`: its
    /// `init_stdlib` takes the command line and never reads it. So these four
    /// are the only `bund/system` words that still work under the flag.
    #[test]
    fn the_path_pair_is_not_gated_by_noio() {
        let mut i = interp(HostOptions {
            noio: true,
            ..HostOptions::default()
        });
        run(&mut i, "\"/a/b.txt\" system.path.filename").expect("ungated");
        assert_eq!(i.peek().and_then(|v| v.as_str()).as_deref(), Some("b.txt"));
        run(&mut i, "\"/a/b\" system.path.split").expect("ungated");
        // The gated sibling in the same subsystem still refuses.
        let e = run(&mut i, "\"t\" system.setproctitle").expect_err("gated");
        assert!(
            e.contains("bund SYSTEM.SETPROCTITLE functions disabled with --noio"),
            "{e}"
        );
    }

    /// `io.textfile` across the reference's three failure modes — F159, F160
    /// and F161 — which is the whole reason the word is not a ten-line loop.
    ///
    /// **F159 is preserved**: a multi-line file ending in a newline answers its
    /// last line twice, the copy keeping its terminator.
    ///
    /// **F160 and F161 are corrected**, and neither has an oracle answer to
    /// compare against — the reference never returns on the first and aborts
    /// on the second. So these assertions are the only thing that says Bund2
    /// returns at all, and they are why the test exists: a regression here
    /// would be a hang or an abort, which no golden can record.
    #[test]
    fn io_textfile_keeps_the_duplicate_and_reports_where_the_reference_cannot_answer() {
        let d = scratch("textfile");
        let write = |name: &str, bytes: &[u8]| {
            let p = d.join(name);
            std::fs::write(&p, bytes).expect("seed");
            p
        };
        let lines = |p: &std::path::Path| -> Vec<String> {
            let mut i = interp(HostOptions::default());
            run(&mut i, &format!("\"{}\" io.textfile", p.display())).expect("reads");
            i.pull()
                .expect("a list")
                .as_list()
                .expect("a LIST")
                .iter()
                .map(|v| v.as_str().unwrap_or_default())
                .collect()
        };

        // No final newline: the lines, and nothing else.
        assert_eq!(
            lines(&write("a", b"one\ntwo\nthree")),
            ["one", "two", "three"]
        );
        // F159: one byte more, one element more -- the last line with its
        // terminator.
        assert_eq!(
            lines(&write("b", b"one\ntwo\nthree\n")),
            ["one", "two", "three", "three\n"]
        );
        // CRLF: stripped from the lines, kept on the duplicate.
        assert_eq!(
            lines(&write("c", b"one\r\ntwo\r\n")),
            ["one", "two", "two\r\n"]
        );
        // A single line starts at offset zero, never takes the indexed path,
        // and so its extra element is empty rather than a duplicate.
        assert_eq!(lines(&write("e", b"solo\n")), ["solo", ""]);
        // Blank lines in the middle and at the end are data.
        assert_eq!(lines(&write("f", b"x\n\n\ny")), ["x", "", "", "y"]);
        // A directory opens; what follows is the host's, not the OS's.
        // `EasyReader::new` seeks to the end first. Where the filesystem
        // allows that on a directory (macOS, and the Linux runner CI moved
        // to after 2e705b1) the first read then fails and the answer is
        // empty; where it refuses with EINVAL the reference reports it as
        // Bund2 does. Either is the reference's answer on that host.
        let mut i = interp(HostOptions::default());
        match run(&mut i, &format!("\"{}\" io.textfile", d.display())) {
            Ok(()) => {
                let v = i.pull().expect("a list");
                assert!(v.as_list().expect("a LIST").is_empty(), "{v:?}");
            }
            Err(e) => assert!(
                e.ends_with("IO.TEXTFILE returns error: Invalid argument (os error 22)"),
                "{e}"
            ),
        }

        let failure = |p: &std::path::Path| -> String {
            let mut i = interp(HostOptions::default());
            run(&mut i, &format!("\"{}\" io.textfile", p.display())).expect_err("fails")
        };

        // F160: the reference never returns on a leading line terminator --
        // one is enough, and what follows is irrelevant.
        for (name, bytes) in [
            ("h1", &b"\n"[..]),
            ("h2", &b"\n\n"[..]),
            ("h3", &b"\nlead\n"[..]),
            ("h4", &b"\r\nx\n"[..]),
        ] {
            let e = failure(&write(name, bytes));
            assert!(
                e.ends_with(
                    "IO.TEXTFILE returns error: the reader did not reach the end of the file"
                ),
                "{name}: {e}"
            );
        }
        // ...and a leading *space* is not a leading terminator.
        assert_eq!(lines(&write("h5", b" \nx")), [" ", "x"]);

        // F161: two readable lines and then invalid UTF-8 aborts the
        // reference. Here it reports the line, in the crate's own words.
        let e = failure(&write("u2", b"a\nb\n\xff\n"));
        assert!(
            e.contains("IO.TEXTFILE returns error: The line starting at byte: 4")
                && e.contains("is not valid UTF-8"),
            "{e}"
        );
        // With one readable line the reference answers it and drops the rest,
        // silently. Preserved, truncation included.
        assert_eq!(lines(&write("u1", b"a\n\xff\n")), ["a"]);
        // ...and with none, an empty list.
        assert!(lines(&write("u0", b"\xff\xfe\n")).is_empty());

        // An empty file is the crate's own error, and a missing one the OS's.
        let e = failure(&write("z", b""));
        assert!(e.ends_with("IO.TEXTFILE returns error: Empty file"), "{e}");
        let e = failure(&d.join("no-such-file"));
        assert!(
            e.ends_with("IO.TEXTFILE returns: No such file or directory (os error 2)"),
            "{e}"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// `io.textfile`'s guards and its `--noio` gate.
    #[test]
    fn io_textfile_guards_the_side_it_reads_and_is_gated() {
        for (src, want) in [
            ("io.textfile", "Stack is too shallow for inline IO.TEXTFILE"),
            (
                "io.textfile.",
                "Workbench is too shallow for inline IO.TEXTFILE.",
            ),
            (
                "42 io.textfile",
                "IO.TEXTFILE returned for #1: This Dynamic type is not string",
            ),
        ] {
            let mut i = interp(HostOptions::default());
            let e = run(&mut i, src).expect_err(src);
            assert!(e.ends_with(want), "{src}:\n  got {e}\n want ...{want}");
        }
        let mut n = interp(HostOptions {
            noio: true,
            ..HostOptions::default()
        });
        for src in ["\"x\" io.textfile", "io.textfile."] {
            let e = run(&mut n, src).expect_err(src);
            assert!(
                e.ends_with("bund IO.TEXTFILE functions disabled with --noio"),
                "{src}: {e}"
            );
        }
    }

    /// `system.shell`'s failures and the `--noio` gate -- the one word in this
    /// subsystem the reference does gate.
    ///
    /// **A non-zero exit reports duct's own text**, naming the argv it ran.
    /// That string is why `duct_sh` is a dependency rather than a
    /// `std::process::Command` by hand: nothing else produces it.
    #[test]
    fn system_shell_runs_a_command_and_reports_a_non_zero_exit() {
        let mut i = interp(HostOptions::default());
        run(&mut i, "\"echo hi\" system.shell").expect("runs");
        assert_eq!(i.peek().and_then(|v| v.as_str()).as_deref(), Some("hi"));

        for (src, want) in [
            (
                "system.shell",
                "Stack is too shallow for inline SYSTEM.SHELL",
            ),
            (
                "system.shell.",
                "Workbench is too shallow for inline SYSTEM.SHELL.",
            ),
            (
                "42 system.shell",
                "SYSTEM.SHELL returned for #1: This Dynamic type is not string",
            ),
            (
                "\"exit 3\" system.shell",
                "SYSTEM.SHELL returns: command [\"/bin/sh\", \"-c\", \"exit 3\"] exited with code 3",
            ),
        ] {
            let mut i = interp(HostOptions::default());
            let e = run(&mut i, src).expect_err(src);
            assert!(e.ends_with(want), "{src}:\n  got {e}\n want ...{want}");
        }

        // The gate, and its siblings' lack of one.
        let mut n = interp(HostOptions {
            noio: true,
            ..HostOptions::default()
        });
        for name in ["\"echo hi\" system.shell", "system.shell."] {
            let e = run(&mut n, name).expect_err(name);
            assert!(
                e.ends_with("bund SYSTEM.SHELL functions disabled with --noio"),
                "{name}: {e}"
            );
        }
    }

    /// The three that name the machine. None is gated by `--noio` -- `ip.rs`
    /// and `locale.rs` take the command line and never read it -- and no
    /// golden can hold any of their answers.
    ///
    /// **`system.ipv6` is allowed to fail**, and that is the point of the
    /// assertion's shape: a host without IPv6 reports rather than pushing, so
    /// the test asserts the *disjunction* -- a string, or an error naming the
    /// word's prefix -- rather than an address. Pinning a success here would
    /// be a test that passes on this machine and on no other.
    #[test]
    fn the_host_facts_either_answer_a_string_or_report_their_own_prefix() {
        for (src, prefix) in [
            ("system.ip", "SYSTEM.IP returned: "),
            ("system.ipv6", "SYSTEM.IPv6 returned: "),
            ("system.locale", "SYSTEM.LOCALE can not be found"),
        ] {
            let mut i = interp(HostOptions::default());
            match run(&mut i, src) {
                Ok(()) => {
                    let s = i.peek().and_then(|v| v.as_str()).expect("a string");
                    assert!(!s.is_empty(), "{src} answered an empty string");
                }
                Err(e) => assert!(e.contains(prefix), "{src} failed with the wrong text: {e}"),
            }
            // Ungated: the same call under --noio must behave the same way.
            let mut n = interp(HostOptions {
                noio: true,
                ..HostOptions::default()
            });
            let e = run(&mut n, src).err().unwrap_or_default();
            assert!(
                !e.contains("disabled with --noio"),
                "{src} is not gated in the reference: {e}"
            );
        }
    }

    /// **D132: `--noio` reaches the four words that read a file or a URL and
    /// run it**, where the reference's does not. D119's survey counted two
    /// words that read a file ungated and there were six; these are the
    /// other four. With both flags the message is `--noeval`'s, as it is in
    /// the reference.
    #[test]
    fn noio_reaches_the_four_words_that_fetch_and_run() {
        let lib = scratch("noio-fetch").join("lib.bund");
        std::fs::write(&lib, "\"ran\" println").expect("write");
        let path = lib.display().to_string();
        let programs = [
            (format!("\"file://{path}\" use"), "USE"),
            (format!("\"file://{path}\" use."), "USE"),
            ("\"http://127.0.0.1:9/lib.bund\" use".to_string(), "USE"),
            (format!("\"{path}\" bund.eval-file"), "BUND.EVAL-FILE"),
            (format!("\"{path}\" bund.eval-file."), "BUND.EVAL-FILE"),
        ];
        let mut n = interp(HostOptions {
            noio: true,
            ..HostOptions::default()
        });
        let mut both = interp(HostOptions {
            noio: true,
            noeval: true,
            ..HostOptions::default()
        });
        for (src, group) in &programs {
            let e = run(&mut n, src).expect_err(src);
            let want = format!("bund {group} functions disabled with --noio");
            assert!(e.ends_with(&want), "`{src}` gave: {e}");
            let e = run(&mut both, src).expect_err(src);
            assert!(
                e.ends_with("functions disabled with --noeval"),
                "`{src}` gave: {e}"
            );
        }
        // The flag does not reach evaluating a string the program holds.
        run(&mut n, "\"1\" bund.eval").expect("bund.eval is --noeval's");
        // And without it both words read the file.
        let mut d = interp(HostOptions::default());
        run(&mut d, &programs[0].0).expect("use");
        run(&mut d, &programs[3].0).expect("bund.eval-file");
        let _ = std::fs::remove_dir_all(lib.parent().expect("dir"));
    }

    /// **D119: `--noio` reaches `csv` and `sqlite`, where the reference's does
    /// not.** Both open a file the program names. The last program is the
    /// reason the handlers are stubbed and not only the words: `conditional`
    /// makes a CONDITIONAL of any type, so the read is reachable without
    /// calling `csv` at all.
    #[test]
    fn noio_reaches_the_two_words_that_read_a_data_file() {
        let mut n = interp(HostOptions {
            noio: true,
            ..HostOptions::default()
        });
        for (src, group) in [
            ("\"t.csv\" csv", "CSV"),
            ("\"t.csv\" csv.", "CSV"),
            ("\"t.db\" sqlite", "SQLITE"),
            (
                "conditional :type \"csv\" set :name \"t.csv\" set :lambda { drop } set !",
                "CSV",
            ),
            (
                "conditional :type \"sqlite\" set :name \"t.db\" set :lambda { drop } set !",
                "SQLITE",
            ),
        ] {
            let e = run(&mut n, src).expect_err(src);
            let want = format!("bund {group} functions disabled with --noio");
            assert!(e.ends_with(&want), "`{src}` gave: {e}");
        }
        // Without the flag neither is a stub: a missing file is what is wrong.
        let mut d = interp(HostOptions::default());
        for src in ["\"no-such-file.csv\" csv", "\"no-such-file.db\" sqlite"] {
            let e = run(&mut d, src).expect_err(src);
            assert!(!e.contains("disabled with --noio"), "`{src}` gave: {e}");
        }
    }

    /// F150 and F152: three names the reference registers in the `--noio`
    /// build alone. The default build binds none of them, and `--noio` binds
    /// each as the stub with the reference's own group name — so `fs.is_file.`
    /// is a word only where it refuses to run, and `stdin` has no
    /// implementation anywhere.
    #[test]
    fn three_names_exist_in_the_noio_build_alone() {
        let mut d = interp(HostOptions::default());
        for name in ["fs.is_file.", "stdin", "stdin."] {
            let e = run(&mut d, name).expect_err(name);
            assert!(
                !e.contains("disabled with --noio"),
                "{name} must not be bound in the default build: {e}"
            );
        }
        let mut n = interp(HostOptions {
            noio: true,
            ..HostOptions::default()
        });
        for (name, group) in [
            ("fs.is_file.", "FILESYSTEM"),
            ("stdin", "FILE"),
            ("stdin.", "FILE"),
            ("fs.is_file", "FILESYSTEM"),
            ("file.write", "FILE.WRITE"),
            ("filename", "FILEPATH"),
            ("fs.cp", "FS.CP"),
            ("fs.mv", "FS.CP"),
        ] {
            let e = run(&mut n, name).expect_err(name);
            let want = format!("bund {group} functions disabled with --noio");
            assert!(e.ends_with(&want), "{name}:\n  got {e}\n want ...{want}");
        }
        // And `fs_is_file.` is the other side of F150: bound here, not there.
        let e = run(&mut n, "fs_is_file.").expect_err("not in the noio build");
        assert!(!e.contains("disabled with --noio"), "{e}");
    }

    #[test]
    fn args_parse_splits_flags_from_plain_arguments() {
        set_args(vec!["--name".into(), "x".into(), "plain".into()]);
        let mut i = interp(HostOptions::default());
        run(&mut i, "args.parse").expect("parse");
        let m = i.peek().expect("a map");
        assert_eq!(
            m.get("name").map(|v| v.display()).as_deref(),
            Some("[ x :: ]")
        );
        assert_eq!(
            m.get("args").map(|v| v.display()).as_deref(),
            Some("[ plain :: ]")
        );
        set_args(Vec::new());
    }

    /// D54: what a URI may be, by curl's rules for `file://`.
    #[test]
    fn fetch_takes_file_urls_by_curls_rules() {
        let d = scratch("fetch");
        let f = d.join("a b.txt");
        std::fs::write(&f, "hi").expect("write");
        let abs = f.display().to_string();
        let encoded = abs.replace(' ', "%20");
        assert_eq!(
            fetch_uri(&format!("file://{encoded}")).as_deref(),
            Some("hi")
        );
        assert_eq!(
            fetch_uri(&format!("file://localhost{encoded}")).as_deref(),
            Some("hi")
        );
        assert_eq!(fetch_uri(&abs), None, "a bare path is not a URL");
        assert_eq!(
            fetch_uri("file://relative/x"),
            None,
            "a relative file URL names a host"
        );
        assert_eq!(fetch_uri("https://example.com/"), None, "https is deferred");

        // F183: the spellings the oracle reads, each measured.
        for url in [
            format!("FILE://{encoded}"),
            format!("file:{encoded}"),
            format!("file://LocalHost{encoded}"),
            format!("file://127.0.0.1{encoded}"),
            format!("file://{encoded}?x"),
            format!("file://{encoded}#f"),
        ] {
            assert_eq!(fetch_uri(&url).as_deref(), Some("hi"), "{url}");
        }
        // A `file:` URL of URL_MAX bytes is read, and one byte more is not.
        let padded = |n: usize| {
            let url = format!("file://{encoded}?");
            let fill = "a".repeat(n - url.len());
            format!("{url}{fill}")
        };
        assert_eq!(fetch_uri(&padded(URL_MAX)).as_deref(), Some("hi"));
        assert_eq!(fetch_uri(&padded(URL_MAX + 1)), None);
        // The fourteenth review's B3: dot segments leave the text before
        // the file system resolves anything, so a link, a file or nothing at
        // all may stand before a `..`. `%2e%2e` is not a dot segment.
        std::fs::create_dir_all(d.join("real/sub")).expect("mkdir");
        std::fs::write(d.join("t.txt"), "above the link").expect("write");
        std::fs::write(d.join("real/t.txt"), "above its target").expect("write");
        #[cfg(unix)]
        std::os::unix::fs::symlink(d.join("real/sub"), d.join("link")).expect("link");
        let dir = d.display().to_string();
        for (path, text) in [
            #[cfg(unix)]
            ("link/../t.txt", "above the link"),
            #[cfg(unix)]
            ("link/./../t.txt", "above the link"),
            #[cfg(unix)]
            ("link/%2e%2e/t.txt", "above its target"),
            ("nosuch/../t.txt", "above the link"),
            ("a%20b.txt/../t.txt", "above the link"),
            ("real/sub/../t.txt", "above its target"),
            ("./t.txt", "above the link"),
        ] {
            assert_eq!(
                fetch_uri(&format!("file://{dir}/{path}")).as_deref(),
                Some(text),
                "{path}"
            );
            assert_eq!(
                fetch_uri(&format!("file://localhost{dir}/{path}")).as_deref(),
                Some(text),
                "{path}"
            );
        }
        for url in [
            "file://localhost".to_string(),
            format!("file://127.1{encoded}"),
            format!("file://localhost:80{encoded}"),
            format!("file:{}", encoded.trim_start_matches('/')),
        ] {
            assert_eq!(fetch_uri(&url), None, "{url}");
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    /// F182: the proxy is chosen as libcurl chooses it for the reference.
    /// Every row is a measurement of the oracle, 2026-10-09.
    #[test]
    fn the_proxy_is_the_one_libcurl_would_take() {
        // A proxy as a URL would spell it, its credentials decoded.
        let shown = |proxy: Proxy| match proxy.login {
            Some(login) => format!(
                "http://{}@{}:{}",
                String::from_utf8_lossy(&login),
                proxy.host,
                proxy.port
            ),
            None => format!("http://{}:{}", proxy.host, proxy.port),
        };
        let pick = |vars: &[(&str, &str)]| {
            let vars: Vec<(String, String)> = vars
                .iter()
                .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
                .collect();
            proxy_for("127.0.0.1", &|name| {
                vars.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone())
            })
            .map(|proxy| proxy.map(shown))
        };
        assert_eq!(pick(&[]), Ok(None));
        assert_eq!(
            pick(&[("http_proxy", "p1")]),
            Ok(Some("http://p1:1080".into()))
        );
        assert_eq!(
            pick(&[("all_proxy", "p1")]),
            Ok(Some("http://p1:1080".into()))
        );
        assert_eq!(
            pick(&[("ALL_PROXY", "p1")]),
            Ok(Some("http://p1:1080".into()))
        );
        for ignored in ["HTTP_PROXY", "HTTPS_PROXY", "https_proxy"] {
            assert_eq!(pick(&[(ignored, "p1")]), Ok(None), "{ignored} is not read");
        }
        assert_eq!(
            pick(&[("http_proxy", "p1"), ("all_proxy", "p2")]),
            Ok(Some("http://p1:1080".into()))
        );
        assert_eq!(
            pick(&[("all_proxy", "p1"), ("ALL_PROXY", "p2")]),
            Ok(Some("http://p1:1080".into()))
        );
        assert_eq!(
            pick(&[("http_proxy", ""), ("all_proxy", "p2")]),
            Ok(Some("http://p2:1080".into()))
        );
        assert_eq!(
            pick(&[("all_proxy", ""), ("ALL_PROXY", "p2")]),
            Ok(Some("http://p2:1080".into()))
        );

        // The lower-case list wins unless it is empty.
        let p = ("http_proxy", "p1");
        assert_eq!(pick(&[p, ("no_proxy", "127.0.0.1")]), Ok(None));
        assert_eq!(pick(&[p, ("NO_PROXY", "127.0.0.1")]), Ok(None));
        assert_eq!(
            pick(&[p, ("no_proxy", ""), ("NO_PROXY", "127.0.0.1")]),
            Ok(None)
        );
        assert_eq!(
            pick(&[p, ("no_proxy", "other.example"), ("NO_PROXY", "127.0.0.1")]),
            Ok(Some("http://p1:1080".into()))
        );

        // A proxy that names no port is on 1080, which is libcurl's default
        // and not 80: the twelfth review's B1.
        let on = |proxy: &str| pick(&[("http_proxy", proxy)]);
        let at = |proxy: &str| Ok(Some(format!("http://{proxy}")));
        assert_eq!(on("127.0.0.1"), at("127.0.0.1:1080"));
        assert_eq!(on("http://localhost"), at("localhost:1080"));
        assert_eq!(on("u:p@127.0.0.1"), at("u:p@127.0.0.1:1080"));
        assert_eq!(
            on("http://0x7f.1:3128"),
            at("127.0.0.1:3128"),
            "the address, not the spelling"
        );
        assert_eq!(on("http://[0:0:0:0:0:0:0:1]:3128"), at("[::1]:3128"));
        // The fifteenth review's S2: a scheme takes one to three slashes, as
        // a URL's does, and a `://` in a path is not one.
        assert_eq!(on("http:/127.0.0.1:3128"), at("127.0.0.1:3128"));
        assert_eq!(on("http:///127.0.0.1:3128"), at("127.0.0.1:3128"));
        assert_eq!(on("HTTP:/u:p@127.0.0.1"), at("u:p@127.0.0.1:1080"));
        assert_eq!(
            on("u@127.0.0.1"),
            at("u:@127.0.0.1:1080"),
            "a colon even with no password"
        );
        assert_eq!(on("127.0.0.1:3128/a://b"), at("127.0.0.1:3128"));
        assert_eq!(on("localhost:3128/a://b"), at("localhost:3128"));
        for refused in [
            "http:////127.0.0.1:3128",
            "http:127.0.0.1:3128",
            "//127.0.0.1:3128",
            "x:/127.0.0.1:3128",
            "socks5:/127.0.0.1:3128",
            "http+x://127.0.0.1:3128",
            "1http://127.0.0.1:3128",
            "http:\\\\127.0.0.1:3128",
        ] {
            assert_eq!(on(refused), Err(()), "{refused}");
        }
        // Credentials are decoded as libcurl decodes them, and sent (D131).
        // Where one decodes to a control byte the reference goes on without
        // the proxy, and Bund2 fails the fetch (F185). The fourteenth
        // review's B2.
        for user in ["a%00b", "u:%00", "a%01b", "a%0ab", "u:%1f"] {
            assert_eq!(
                on(&format!("http://{user}@127.0.0.1:3128")),
                Err(()),
                "{user}"
            );
            assert_eq!(
                on(&format!("{user}@127.0.0.1:3128")),
                Err(()),
                "{user}, no scheme"
            );
        }
        for (user, login) in [
            ("", ":"),
            (":", ":"),
            ("u:", "u:"),
            (":p", ":p"),
            ("a:b:c", "a:b:c"),
            ("%zz", "%zz:"),
            ("a%", "a%:"),
            ("a%4", "a%4:"),
            ("a;b", "a;b:"),
            ("a%20b", "a b:"),
            ("a%40b:c%3Ad", "a@b:c:d"),
            ("a<b", "a<b:"),
            ("é", "é:"),
        ] {
            assert_eq!(
                on(&format!("http://{user}@127.0.0.1:3128")),
                at(&format!("{login}@127.0.0.1:3128")),
                "{user}"
            );
        }
        let bytes = |proxy: &str| curls_proxy(proxy, true).and_then(|proxy| proxy.login);
        assert_eq!(bytes("a%ffb@h:1").as_deref(), Some(&b"a\xffb:"[..]));
        assert_eq!(bytes("a%7fb@h:1").as_deref(), Some(&b"a\x7fb:"[..]));
        assert_eq!(on("http://127.0.0.1:/"), at("127.0.0.1:1080"));
        assert_eq!(on("http://[::1]"), at("[::1]:1080"));
        assert_eq!(on("http://[::1]:3128"), at("[::1]:3128"));
        assert_eq!(on("127.0.0.1:"), Err(()), "an empty port and no scheme");
        assert_eq!(on("HTTP://h:1"), at("h:1"));

        // What follows the address is dropped, with a scheme or without:
        // the thirteenth review's S2.
        for tail in ["/", "/x", "?q", "/x?q#f"] {
            assert_eq!(
                on(&format!("127.0.0.1:3128{tail}")),
                at("127.0.0.1:3128"),
                "{tail}"
            );
            assert_eq!(
                on(&format!("http://127.0.0.1{tail}")),
                at("127.0.0.1:1080"),
                "{tail}"
            );
        }

        // A port is a number from 1 to 65535 or the fetch fails. It is never
        // read as no port: the thirteenth review's B1.
        assert_eq!(on("http://127.0.0.1:03128"), at("127.0.0.1:3128"));
        for port in [
            "0",
            "65536",
            "99999",
            "65616",
            "4294967376",
            "3128x",
            "+3128",
            "-1",
            " 3128",
        ] {
            assert_eq!(on(&format!("http://127.0.0.1:{port}")), Err(()), "{port:?}");
            assert_eq!(
                on(&format!("127.0.0.1:{port}")),
                Err(()),
                "{port:?}, no scheme"
            );
        }
        assert_eq!(on("http://a@b@127.0.0.1:3128"), Err(()), "two user parts");

        // A scheme Bund2 cannot speak fails the fetch; it does not go direct.
        for scheme in ["socks5", "https", "ftp"] {
            assert_eq!(pick(&[("http_proxy", &format!("{scheme}://h:1"))]), Err(()));
        }
        // And a bypassed host never asks what the scheme was.
        assert_eq!(
            pick(&[("http_proxy", "socks5://h:1"), ("no_proxy", "*")]),
            Ok(None)
        );
    }

    /// F182: `no_proxy`, entry by entry, as the oracle's libcurl matched it.
    #[test]
    fn no_proxy_matches_as_libcurl_matches() {
        let v4 = "127.0.0.1";
        for yes in [
            "*",
            "127.0.0.1",
            "a.example, 127.0.0.1",
            "a.example 127.0.0.1",
            "a.example\t127.0.0.1",
            "127.0.0.0/8",
            "127.9.9.9/8",
            "126.0.0.0/7",
            "127.0.0.1/32",
            "127.0.0.1/0",
            "127.0.0.1/x",
            // The fourteenth review's B2: a prefix length as `atoi` reads it.
            "127.0.0.9/+8",
            "127.0.0.9/4294967304",
            "127.0.0.9/08",
            "127.0.0.9/8/1",
            "127.0.0.1/-0",
            "127.0.0.1/4294967296",
            "127.0.0.1/+",
            "127.0.0.1/",
            "127.0.0.1/+0x",
            "127.0.0.9/\n8",
        ] {
            assert!(bypasses(v4, yes), "{v4} is on {yes:?}");
        }
        for no in [
            "",
            " * ",
            "a.example,*",
            "127.0.0.1:80",
            "127.0.0",
            "0.0.1",
            "127.0.0.0/0",
            "127.0.0.1/33",
            "127.0.0.1/-1",
            "128.0.0.0/7",
            ".127.0.0.1",
            "127.0.0.1.",
            "127.0.0.1/+33",
            "127.0.0.9/-8",
            "127.0.0.9/-0",
            "127.0.0.9/4294967296",
            "127.0.0.9/4294967328",
            "127.0.0.1/99999999999999999999",
            "127.0.0.9/++8",
            "127.0.0.9/+-8",
            "0300.0.0.1",
            "127.0.0.256",
        ] {
            assert!(!bypasses(v4, no), "{v4} is not on {no:?}");
        }

        // The fifteenth review's S1: an entry of 128 bytes matches no
        // address, and is passed over.
        let long = |text: &str, n: usize, tail: &str| format!("{text}{}{tail}", "0".repeat(n));
        assert!(bypasses(v4, &long("127.0.0.0/", 116, "8")), "127 bytes");
        assert!(!bypasses(v4, &long("127.0.0.0/", 117, "8")), "128 bytes");
        assert!(
            bypasses(v4, &format!("127.0.0.1/{}", "x".repeat(117))),
            "127 bytes"
        );
        assert!(
            !bypasses(v4, &format!("127.0.0.1/{}", "x".repeat(118))),
            "128 bytes"
        );
        assert!(
            bypasses(v4, &format!("127.0.0.1/{},127.0.0.1", "x".repeat(118))),
            "the next entry is read"
        );
        assert!(bypasses(v4, &format!("{},127.0.0.1", "a".repeat(200))));

        let name = "x.bund2.invalid";
        // A name's entry has no such limit.
        assert!(bypasses(
            &format!("{}.{}.invalid", "a".repeat(40), "b".repeat(121)),
            &format!("{}.invalid", "b".repeat(121))
        ));
        for yes in [
            "x.bund2.invalid",
            "X.BUND2.INVALID",
            "bund2.invalid",
            ".bund2.invalid",
            "invalid",
            "x.bund2.invalid.",
        ] {
            assert!(bypasses(name, yes), "{name} is on {yes:?}");
        }
        for no in [
            "*.bund2.invalid",
            "d2.invalid",
            "y.x.bund2.invalid",
            "..bund2.invalid",
            "bund2.invalid..",
            ".",
        ] {
            assert!(!bypasses(name, no), "{name} is not on {no:?}");
        }
        assert!(
            bypasses("x.bund2.invalid.", "bund2.invalid"),
            "a host's trailing dot"
        );
        assert!(bypasses("localhost", "LOCALHOST"));

        // The host is an address however the URL spells it; an entry is one
        // only as four decimal numbers. The twelfth review's S1.
        for host in [
            "127.1",
            "2130706433",
            "0x7f.0.0.1",
            "0X7F.0.0.1",
            "0177.0.0.1",
            "127.0.1",
            "0x7f000001",
            "017700000001",
            "127.0.0.01",
            "127.0.0.0x1",
        ] {
            assert_eq!(url_ipv4(host), Some(0x7f00_0001), "{host}");
            assert!(bypasses(host, "127.0.0.1"), "{host}");
        }
        assert_eq!(
            url_ipv4("127.0.0.010"),
            Some(0x7f00_0008),
            "octal in a host"
        );
        // Leading zeros in an entry are the system's to read, and the two
        // measured read them differently (D130).
        let zeros = [
            "127.000.0.1",
            "0127.0.0.1",
            "00127.0.0.1",
            "127.0.0.0001",
            "127.0.0.01",
            "127.0.0.0000000000000000000000000000001",
        ];
        for entry in zeros {
            assert_eq!(ipv4_as(entry, true), Some(0x7f00_0001), "{entry} on macOS");
            assert_eq!(ipv4_as(entry, false), None, "{entry} on Linux");
            assert_eq!(
                bypasses(v4, entry),
                cfg!(target_os = "macos"),
                "{entry} here"
            );
        }
        assert_eq!(
            ipv4_as("127.0.0.010", true),
            Some(0x7f00_000a),
            "decimal in an entry"
        );
        assert_eq!(
            bypasses("127.0.0.10", "127.0.0.010"),
            cfg!(target_os = "macos")
        );
        for both in [true, false] {
            assert_eq!(ipv4_as("127.0.0.1", both), Some(0x7f00_0001));
            assert_eq!(ipv4_as("0.0.0.0", both), Some(0));
            assert_eq!(ipv4_as("10.0.200.255", both), Some(0x0a00_c8ff));
            for no in [
                "0300.0.0.1",
                "127.0.0.256",
                "127.0.0",
                "1.2.3.4.5",
                "127.0.0.1.",
                "",
                "a.b.c.d",
            ] {
                assert_eq!(ipv4_as(no, both), None, "{no:?}");
            }
        }
        assert!(bypasses("0", "0.0.0.0"));
        for name in [
            "127.0.0.09",
            "127.0.0.256",
            "127.0.65536",
            "1.2.3.4.5",
            "127..1",
            "0x",
            "",
        ] {
            assert_eq!(url_ipv4(name), None, "{name:?} is a name");
        }
        for entry in ["127.1", "0x7f.0.0.1", "2130706433", "0177.0.0.1"] {
            assert!(!bypasses(v4, entry), "{entry} is not an address in a list");
        }

        // An IPv6 host is on the list by the text libcurl gives it, matched
        // as a name is, and no other way.
        for host in ["[::1]", "[0:0:0:0:0:0:0:1]", "[::0001]"] {
            assert!(bypasses(host, "::1"), "{host}");
            for no in [
                "[::1]",
                "0:0:0:0:0:0:0:1",
                "0::1",
                "::1/128",
                "::1/0",
                "::/64",
                "::/8",
                "::0001",
            ] {
                assert!(!bypasses(host, no), "{host} is not on {no:?}");
            }
        }
        // That text is Rust's only sometimes: the fourteenth review's B2.
        assert!(bypasses("[::ffff:7f00:1]", "::ffff:7f00:1"));
        assert!(!bypasses("[::ffff:7f00:1]", "::ffff:127.0.0.1"));
        assert!(bypasses("[::FFFF:127.0.0.1]", "::ffff:127.0.0.1"));
        assert!(
            bypasses("[::FFFF:127.0.0.1]", "0.1"),
            "an address matched as a name has domains"
        );
        assert!(!bypasses("[::FFFF:127.0.0.1]", "127.0.0.1"));
        assert!(bypasses("[0:0:0:0:0:0:0:2]", "::2"));
        assert!(!bypasses("[0:0:0:0:0:0:0:2]", "::0.0.0.2"));
        // A host libcurl refuses is on no list, the wildcard's aside.
        assert!(!bypasses("a!b", "a!b"));

        for (text, n) in [
            ("8", 8),
            ("+8", 8),
            ("08", 8),
            ("8x", 8),
            ("", 0),
            ("x", 0),
            ("+", 0),
            ("-0", 0),
            ("++8", 0),
            ("+-8", 0),
            (" 8", 8),
            ("4294967296", 0),
            ("4294967304", 8),
            ("-8", u32::MAX - 7),
            ("-1", u32::MAX),
            ("99999999999999999999", u32::MAX),
            ("-99999999999999999999", 0),
            ("-4294967288", 8),
        ] {
            assert_eq!(atoi(text), n, "{text:?}");
        }
    }

    /// What a request is written from for a URL, part by part, each as the
    /// oracle sent it or refused it: the thirteenth review's B1, S4 and S5.
    #[test]
    fn a_url_is_rewritten_as_libcurl_sends_it() {
        let sent =
            |rest: &str| http_url(rest).map(|u| format!("http://{}{}", u.authority(), u.target));
        let login = |rest: &str| http_url(rest).and_then(|u| u.login);
        let to = |url: &str| Some(format!("http://{url}"));
        // The port is a number or the URL is refused; an empty one is none.
        assert_eq!(sent("h:8080/x"), to("h:8080/x"));
        assert_eq!(sent("h:008080/x"), to("h:8080/x"));
        assert_eq!(sent("h:/x"), to("h/x"));
        assert_eq!(sent("h/x"), to("h/x"));
        // 80 is the scheme's own port and is not sent, however it is written.
        assert_eq!(sent("h:80/x"), to("h/x"));
        assert_eq!(sent("h:080/x"), to("h/x"));
        // A blank or a control character anywhere refuses the URL.
        for url in [
            "h/a b", "h/a\tb", "h/x?a b", "h/x#a b", "h/x\n", "h/\x7f", "h /x",
        ] {
            assert_eq!(sent(url), None, "{url:?}");
        }
        // What `http::Uri` refused and libcurl sends: rows 208 to 211.
        for path in ["/a<b", "/a>b", "/a`b", "/a?<", "/a^b|c{d}e[f]", "/a\\b"] {
            assert_eq!(sent(&format!("h{path}")), to(&format!("h{path}")), "{path}");
        }
        for port in [
            "0",
            "65536",
            "99999",
            "65616",
            "4294967376",
            "80x",
            "+80",
            "-1",
            " 80",
            "80:80",
        ] {
            assert_eq!(sent(&format!("127.0.0.1:{port}/x")), None, "{port:?}");
            assert_eq!(sent(&format!("localhost:{port}/x")), None, "{port:?}");
        }
        // One user part, and it is a header and not part of the URL: the
        // name and the password decoded, a colon between them always. The
        // fourteenth review's B1 and S1.
        assert_eq!(sent("a:b:c@h:1/x"), to("h:1/x"));
        assert_eq!(sent("a@b@h:1/x"), None);
        assert_eq!(login("h:1/x"), None);
        for (user, basic) in [
            ("u:p", &b"u:p"[..]),
            ("a:b:c", b"a:b:c"),
            ("", b":"),
            (":", b":"),
            ("u:", b"u:"),
            (":p", b":p"),
            ("u", b"u:"),
            ("a%40b:c%3Ad", b"a@b:c:d"),
            ("u%20s", b"u s:"),
            ("a%0ab", b"a\nb:"),
            ("a%ffb", b"a\xffb:"),
            ("%zz", b"%zz:"),
            ("a%", b"a%:"),
            ("a%4", b"a%4:"),
            ("a<b", b"a<b:"),
            ("a|b", b"a|b:"),
            ("é", "é:".as_bytes()),
        ] {
            assert_eq!(
                login(&format!("{user}@h:1/x")).as_deref(),
                Some(basic),
                "{user:?}"
            );
            assert_eq!(sent(&format!("{user}@h:1/x")), to("h:1/x"), "{user:?}");
        }
        for user in ["a%00b", "u:%00", "u s", "a\tb", "a\x7fb"] {
            assert_eq!(sent(&format!("{user}@h:1/x")), None, "{user:?}");
        }
        // An address in four decimal numbers; a name as written.
        assert_eq!(sent("127.1:1/x"), to("127.0.0.1:1/x"));
        assert_eq!(sent("LOCALHOST:1/x"), to("LOCALHOST:1/x"));
        assert_eq!(sent("[::1]:1/x"), to("[::1]:1/x"));
        assert_eq!(sent("[::1]/x"), to("[::1]/x"));
        // A host is read here; with a proxy set nothing else would refuse
        // these. The fourteenth review's B1.
        for host in [
            "a!b",
            "a$b",
            "a&b",
            "a'b",
            "a(b",
            "a)b",
            "a*b",
            "a+b",
            "a,b",
            "a;b",
            "a=b",
            "127.0.0.1!",
            "127.0.0.1,1",
            "[zz]",
            "[::g]",
            "[1.2.3.4]",
            "[]",
            "[::1]x",
            "[:::1]",
            "[::1",
            "::1]",
            "a b",
            "a%41",
            "bücher",
            "[::1%25lo0]",
            "",
        ] {
            assert_eq!(sent(&format!("{host}:1/x")), None, "{host:?}");
            assert_eq!(
                curls_proxy(&format!("{host}:1"), true),
                None,
                "{host:?} as a proxy"
            );
        }
        for host in ["a~b", "a_b", "a-b", "a.b", "A1"] {
            assert_eq!(
                sent(&format!("{host}:1/x")),
                to(&format!("{host}:1/x")),
                "{host:?}"
            );
        }
        // An IPv6 host in libcurl's text when that is shorter, and as it was
        // written when it is not: the fourteenth review's S4.
        for (written, sent_as) in [
            ("[0:0:0:0:0:0:0:1]", "[::1]"),
            ("[::0001]", "[::1]"),
            ("[0::0:1]", "[::1]"),
            ("[0:0:0:0:0:0:0:2]", "[::2]"),
            ("[::2]", "[::2]"),
            ("[0:0:0:0:0:0:0:A]", "[::a]"),
            ("[::A]", "[::A]"),
            ("[::ffff:7f00:1]", "[::ffff:7f00:1]"),
            ("[::FFFF:127.0.0.1]", "[::FFFF:127.0.0.1]"),
            ("[1:0:0:2:0:0:0:3]", "[1:0:0:2::3]"),
            ("[1::2:0:0:0:3]", "[1:0:0:2::3]"),
            ("[0:0:1::]", "[0:0:1::]"),
            ("[::1.2.3.4]", "[::1.2.3.4]"),
            ("[0:0:0:0:0:0:102:304]", "[::1.2.3.4]"),
            ("[0:0:0:0:0:ffff:102:304]", "[::ffff:1.2.3.4]"),
            ("[1:2:3:4:5:6:7:8]", "[1:2:3:4:5:6:7:8]"),
            ("[1:0:2:0:3:0:4:0]", "[1:0:2:0:3:0:4:0]"),
            ("[0:0:0:0:0:0:0:0]", "[::]"),
            ("[1:0:0:0:0:0:0:0]", "[1::]"),
        ] {
            assert_eq!(curls_host(written).as_deref(), Some(sent_as), "{written}");
        }

        // The path: dot segments go, bytes above ASCII are escaped.
        for (path, want) in [
            ("", "/"),
            ("/", "/"),
            ("/a/../lib.bund", "/lib.bund"),
            ("/a/./b", "/a/b"),
            ("/a/b/..", "/a/"),
            ("/a/b/.", "/a/b/"),
            ("/../x", "/x"),
            ("/a/../../x", "/x"),
            ("/a//b", "/a//b"),
            ("/./", "/"),
            ("/..", "/"),
            ("/a/b/../../../c", "/c"),
            ("/a/./../b/", "/b/"),
            ("/a/%2e%2e/b", "/a/%2e%2e/b"),
            ("/a/.%2e/b", "/a/.%2e/b"),
            ("/a/..;x/b", "/a/..;x/b"),
            ("/a/...", "/a/..."),
            ("/a/..b/c", "/a/..b/c"),
            ("/.a/b", "/.a/b"),
            ("/a/..\\b", "/a/..\\b"),
            ("/é.bund", "/%c3%a9.bund"),
            ("/%C3%A9", "/%C3%A9"),
            ("/\u{a0}", "/%c2%a0"),
        ] {
            assert_eq!(curls_path(path), want, "{path:?}");
        }
        // A query is sent as written and a fragment is not sent.
        assert_eq!(sent("h/a/../b?x=/../y"), to("h/b?x=/../y"));
        assert_eq!(sent("h/a?q=é"), to("h/a?q=é"));
        assert_eq!(sent("h/a/../b#f/../z"), to("h/b"));
        assert_eq!(sent("h?x"), to("h/?x"));
        assert_eq!(sent("h/x?é#é"), to("h/x?é"));
    }

    /// F182, on the wire: a fetch goes to the proxy the environment names, and
    /// to the origin when the environment names it in a variable libcurl does
    /// not read. One listener plays both; the request line says which it was.
    #[test]
    fn a_fetch_goes_through_the_proxy_and_only_the_one_libcurl_reads() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("listener");
        let port = listener.local_addr().expect("addr").port();
        std::thread::spawn(move || {
            for conn in listener.incoming() {
                let Ok(mut conn) = conn else { break };
                let mut head = Vec::new();
                let mut byte = [0u8; 1];
                while !head.ends_with(b"\r\n\r\n") {
                    match conn.read(&mut byte) {
                        Ok(1) => head.push(byte[0]),
                        _ => break,
                    }
                }
                // A proxy is asked for the whole URL, as libcurl asks.
                let body = if head.starts_with(b"GET http://") {
                    "proxy"
                } else {
                    "origin"
                };
                let _ = write!(
                    conn,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
            }
        });
        let here = format!("http://127.0.0.1:{port}");
        let fetch = |host: &str, vars: &[(&str, &str)]| {
            let vars: Vec<(String, String)> = vars
                .iter()
                .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
                .collect();
            fetch_uri_in(&format!("http://{host}:{port}/lib.bund"), &|name| {
                vars.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone())
            })
        };
        let origin = Some("origin".to_string());
        let proxy = Some("proxy".to_string());
        assert_eq!(fetch("127.0.0.1", &[]), origin);
        assert_eq!(fetch("127.0.0.1", &[("http_proxy", &here)]), proxy);
        assert_eq!(fetch("127.0.0.1", &[("ALL_PROXY", &here)]), proxy);
        assert_eq!(
            fetch("127.0.0.1", &[("http_proxy", &format!("127.0.0.1:{port}"))]),
            proxy
        );
        assert_eq!(fetch("127.0.0.1", &[("HTTP_PROXY", &here)]), origin, "F182");
        assert_eq!(
            fetch("127.0.0.1", &[("HTTPS_PROXY", &here)]),
            origin,
            "F182"
        );
        assert_eq!(
            fetch(
                "127.0.0.1",
                &[("http_proxy", &here), ("no_proxy", "127.0.0.0/8")]
            ),
            origin
        );
        // A host nothing resolves is the proxy's to resolve, and nobody's when
        // the list takes the proxy away.
        assert_eq!(fetch("x.bund2.invalid", &[("http_proxy", &here)]), proxy);
        assert_eq!(
            fetch(
                "x.bund2.invalid",
                &[("http_proxy", &here), ("no_proxy", "invalid")]
            ),
            None
        );
        // A proxy that cannot be used fails the fetch rather than being skipped.
        assert_eq!(fetch("127.0.0.1", &[("http_proxy", "http://")]), None);
        // And one written with no scheme and a slash after it is used.
        assert_eq!(
            fetch(
                "127.0.0.1",
                &[("http_proxy", &format!("127.0.0.1:{port}/"))]
            ),
            proxy
        );
        // F183: a scheme in any case, and one slash or three for two.
        let spelt = |url: String| fetch_uri_in(&url, &|_| None);
        assert_eq!(spelt(format!("HTTP://127.0.0.1:{port}/x")), origin);
        assert_eq!(spelt(format!("http:/127.0.0.1:{port}/x")), origin);
        assert_eq!(spelt(format!("http:///127.0.0.1:{port}/x")), origin);
        assert_eq!(spelt(format!("http:////127.0.0.1:{port}/x")), None);
        assert_eq!(spelt(format!("http:127.0.0.1:{port}/x")), None);
        // A short spelling of the address is the address, to `no_proxy` too.
        assert_eq!(spelt(format!("http://127.1:{port}/x")), origin);
        assert_eq!(
            fetch(
                "0x7f.1",
                &[("http_proxy", &here), ("no_proxy", "127.0.0.1")]
            ),
            origin
        );
        assert_eq!(
            fetch(
                "127.0.0.1",
                &[("http_proxy", &format!("socks5://127.0.0.1:{port}"))]
            ),
            None
        );
    }

    #[test]
    fn use_evaluates_a_library_and_file_refuses_a_relative_path() {
        let d = scratch("use");
        let lib = d.join("lib.bund");
        std::fs::write(&lib, ":lib.x { 42 } register").expect("write");
        let mut i = interp(HostOptions::default());
        run(&mut i, &format!("\"file://{}\" use lib.x", lib.display())).expect("use");
        assert_eq!(i.peek().and_then(|v| v.as_int()), Some(42));
        let e = run(&mut i, "\"relative.txt\" file").expect_err("relative");
        assert!(e.contains("FILE gets no data"), "{e}");
        let e = run(&mut i, "\"lib.bund\" use").expect_err("bare");
        assert!(e.contains("USE can not get from lib.bund"), "{e}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn noeval_stubs_the_evaluating_words() {
        let mut i = interp(HostOptions {
            noeval: true,
            ..HostOptions::default()
        });
        for src in ["\"1\" bund.eval", "\"1\" !!", "\"file:///x\" use"] {
            let e = run(&mut i, src).expect_err("stubbed");
            assert!(e.contains("functions disabled with --noeval"), "{src}: {e}");
        }
    }

    /// **D120: `--noeval` reaches `debug.run`, which is Bund2's own word.** It
    /// evaluates a string as `bund.eval` does, so the flag that disables one
    /// disables the other. Without the flag it is not a stub: this VM has no
    /// console to attach, and that is what it says instead.
    #[test]
    fn noeval_reaches_debug_run() {
        let mut i = interp(HostOptions {
            noeval: true,
            ..HostOptions::default()
        });
        let e = run(&mut i, "\"40 2 +\" debug.run").expect_err("stubbed");
        assert!(
            e.ends_with("bund DEBUG.RUN functions disabled with --noeval"),
            "{e}"
        );
        let mut d = interp(HostOptions::default());
        let e = run(&mut d, "\"40 2 +\" debug.run").expect_err("no console here");
        assert!(!e.contains("disabled with --noeval"), "{e}");
    }

    /// **D121: `--noeval` reaches `debug.feed` too.** With it a program hands
    /// `debug.shell` its own line, and the shell runs it. Without the flag the
    /// word is not a stub.
    #[test]
    fn noeval_reaches_debug_feed() {
        let mut i = interp(HostOptions {
            noeval: true,
            ..HostOptions::default()
        });
        let e = run(&mut i, "\"40 2 +\" debug.feed").expect_err("stubbed");
        assert!(
            e.ends_with("bund DEBUG.FEED functions disabled with --noeval"),
            "{e}"
        );
        let mut d = interp(HostOptions::default());
        if let Err(e) = run(&mut d, "\"40 2 +\" debug.feed") {
            assert!(!e.contains("disabled with --noeval"), "{e}");
        }
    }

    /// D52: nothing runs after `exit`, inside a lambda or out of one, and the
    /// first code stands.
    #[test]
    fn exit_stops_the_program_and_keeps_its_code() {
        use bund2_api::Vm as _;
        let mut i = interp(HostOptions::default());
        run(&mut i, ":f { 1 7 exit 2 } register 0 f 3").expect("an exit is not a failure");
        assert_eq!(i.exit_requested(), Some(7));
        let left: Vec<i64> = i.snapshot().iter().filter_map(|v| v.as_int()).collect();
        assert_eq!(left, vec![0, 1], "nothing after the exit ran");

        let mut j = interp(HostOptions::default());
        run(&mut j, "exit").expect("runs");
        assert_eq!(j.exit_requested(), Some(0), "an empty stack exits 0");
    }

    /// **F103, F178.** A count the clock cannot hold is refused before the
    /// sleep that would panic on it. The reference aborts on both of these.
    #[test]
    fn sleep_refuses_a_count_the_clock_cannot_hold() {
        for src in [
            "-3 sleep.seconds",
            "-1 sleep",
            "9223372036854775807 sleep.seconds",
        ] {
            let mut i = interp(HostOptions::default());
            let e = run(&mut i, src).expect_err("refused");
            assert!(
                e.contains("SLEEP::SECONDS: the clock cannot wait"),
                "{src}: {e}"
            );
            assert!(!e.contains("internal error"), "{src}: {e}");
        }
        let mut i = interp(HostOptions::default());
        run(&mut i, "0 sleep.seconds").expect("a wait of nothing is a wait");
    }

    /// **F178.** An exit code that is not an integer is taken as 0, and said
    /// so — the reference logs the same sentence at error level.
    #[test]
    fn exit_with_a_code_that_is_not_an_integer_exits_zero() {
        use bund2_api::Vm as _;
        let mut i = interp(HostOptions::default());
        run(&mut i, "\"s\" exit").expect("an exit is not a failure");
        assert_eq!(i.exit_requested(), Some(0));
    }

    /// F112: a body a native runs synchronously, ending in `exit`, stops the
    /// native too. `map` used to see `Ok`, collect, and go on: `[1]` came back
    /// as a LIST, and `[1 2]` pushed its second item before the refusal.
    #[test]
    fn an_exit_ending_a_synchronous_body_stops_the_native_that_ran_it() {
        use bund2_api::Vm as _;
        for src in ["[ 1 ] { 7 exit } map", "[ 1 2 ] { 7 exit } map"] {
            let mut i = interp(HostOptions::default());
            run(&mut i, src).expect("an exit is not a failure");
            assert_eq!(i.exit_requested(), Some(7), "{src}");
            let left: Vec<Option<i64>> = i.snapshot().iter().map(BundValue::as_int).collect();
            assert_eq!(
                left,
                vec![Some(1)],
                "{src}: `map` stopped at the first item"
            );
        }
        // The control: `exit` not last already stopped at the next step.
        let mut k = interp(HostOptions::default());
        run(&mut k, "1 [ 1 ] { 7 exit 99 } map").expect("runs");
        let left: Vec<Option<i64>> = k.snapshot().iter().map(BundValue::as_int).collect();
        assert_eq!(left, vec![Some(1), Some(1)]);
    }

    /// RFC-0005's fourteenth review, B1 and S1. After an exit `?try` still
    /// pushes its `error` CONDITIONAL, and the `context` slot keeps the error
    /// its `try` body returned, wrapped by every native between the refusal
    /// and `?try`. Tier 0 never replaces that error, so compiled code must
    /// not either. The `bund.eval` and `context` rows pin F112's gates in
    /// `Interp::apply` and `Vm::scoped_call`: without them, those natives
    /// returned `Ok` and the refusal came later, without their wrapper.
    #[test]
    fn try_keeps_the_error_its_body_returned_after_an_exit() {
        use bund2_api::Vm as _;
        let cases = [
            ("{ 7 exit }", None),
            (
                "{ [ 1 ] { 7 exit } map }",
                Some("MAP: lambda execution returns error: "),
            ),
            (
                "{ 1 { 7 exit } times }",
                Some("TIMES: lambda execution returns error: "),
            ),
            (
                "{ \"7 exit\" bund.eval }",
                Some("Attempt to evaluate value"),
            ),
            (
                "{ :scratch context :run { 7 exit } set :run swap ! }",
                Some("CONTEXT lambda returns: "),
            ),
        ];
        for (body, wrapper) in cases {
            let src = format!(
                "?try :try {body} set :except {{ \"EXCEPT\" println }} set \
                 :recovery {{ \"RECOVERY\" println }} set !"
            );
            let mut i = interp(HostOptions::default());
            run(&mut i, &src).expect("an exit is not a failure");
            assert_eq!(i.exit_requested(), Some(7), "{body}");
            let top = i.peek().expect("`?try` left its CONDITIONAL");
            let ctx = top
                .get("context")
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            assert!(
                ctx.ends_with("the program asked to exit with code 7"),
                "{body}: {ctx}"
            );
            if let Some(w) = wrapper {
                assert!(
                    ctx.contains(w),
                    "{body}: the native's wrapper is kept: {ctx}"
                );
            }
        }
    }

    /// RFC-0005 criterion 30's drained-body and residual-path cases, Tier 0's
    /// half. `!` on a lambda files the body for the loop to drain rather than
    /// running it, so the exit happens one level further out than in the
    /// `?try` rows above. `map`'s wrapper must still reach the value `?try`
    /// leaves. The second body switches stacks first, which is what puts what
    /// follows on RFC-0005's residual path.
    #[test]
    fn a_drained_body_that_exits_through_a_native_keeps_its_error() {
        use bund2_api::Vm as _;
        for body in [
            "{ { [ 1 ] { 7 exit } map } ! }",
            "{ :scratch to_stack { [ 1 ] { 7 exit } map } ! }",
        ] {
            let src = format!(
                "?try :try {body} set :except {{ \"EXCEPT\" println }} set \
                 :recovery {{ \"RECOVERY\" println }} set !"
            );
            let mut i = interp(HostOptions::default());
            run(&mut i, &src).expect("an exit is not a failure");
            assert_eq!(i.exit_requested(), Some(7), "{body}");
            let top = i.peek().expect("`?try` left its CONDITIONAL");
            let ctx = top
                .get("context")
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            assert!(
                ctx.contains("MAP: lambda execution returns error: "),
                "{body}: the native's wrapper is kept: {ctx}"
            );
            assert!(
                ctx.ends_with("the program asked to exit with code 7"),
                "{body}: {ctx}"
            );
        }
    }

    /// F113, caught under `?try`: `!` on a LIST runs `{ 10 }` at once, then
    /// fails on `5`, which is not executable. What the lambda left survives
    /// the failure, as it does in the reference, and `?try`'s CONDITIONAL
    /// comes to rest above it.
    ///
    /// Until F113 this program was RFC-0005 criterion 26's, as the one place
    /// a `bund2-stdlib` native filed a tail request and then failed. The LIST
    /// arm no longer files, so F96's case is an embedder's again and the
    /// criterion cites `a_failed_native_leaves_no_tail_request`
    /// (`crates/bund2-interp/src/lib.rs`).
    #[test]
    fn a_list_execute_that_fails_keeps_what_earlier_items_left() {
        use bund2_api::Vm as _;
        let src = "?try :try { [ { 10 } 5 ] ! } set :except { \"EXCEPT\" println } set \
                   :recovery { \"RECOVERY\" println } set !";
        let mut i = interp(HostOptions::default());
        run(&mut i, src).expect("the error is caught");
        assert_eq!(i.exit_requested(), None, "nothing asked to exit");
        assert_eq!(i.depth(), 2, "`10` beneath `?try`'s CONDITIONAL");
        let top = i.peek().expect("`?try` left its CONDITIONAL");
        let ctx = top
            .get("context")
            .and_then(|v| v.as_str())
            .unwrap_or_default();
        assert!(
            ctx.contains("Received value is not of executable type"),
            "{ctx}"
        );
        let left: Vec<Option<i64>> = i.snapshot().iter().map(BundValue::as_int).collect();
        assert_eq!(left.first().copied(), Some(Some(10)), "`{{ 10 }}` had run");
    }

    /// **F116**, where it bites: the source `bund.eval` parses is a value the
    /// program built, so its depth is the program's choice. A 16,000-deep
    /// literal aborted the process; now the parser refuses and the refusal
    /// arrives as an ordinary Bund error, catchable by `?try`.
    #[test]
    fn evaluating_a_too_deeply_nested_string_reports_instead_of_aborting() {
        let n = bund2_syntax::MAX_NESTING + 1;
        let src = format!("\"{}1{}\" bund.eval", "[ ".repeat(n), " ]".repeat(n));
        let mut i = interp(HostOptions::default());
        let e = run(&mut i, &src).expect_err("refused, not fatal");
        assert!(e.contains("nesting deeper than"), "{e}");
    }

    /// **The port draws what the crate draws, and refuses where it crashes**
    /// (F104). Six thousand series — short and long, ranges from 1e-12 to a
    /// few thousand, negatives, NaNs, infinities, repeats — each drawn by
    /// `rasciigraph::plot` under `catch_unwind` and by [`ascii_plot`]: where
    /// the crate answers, the text is identical; where it panics, the port
    /// refuses. Ranges stay small enough for the crate's own grid to fit.
    #[test]
    fn ascii_plot_draws_what_rasciigraph_draws() {
        let mut state = 0x2026_1026_u64;
        let mut next = move || {
            state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        };
        let (mut drawn, mut refused) = (0, 0);
        for case in 0..6000 {
            let len = (next() % 12) as usize;
            let scale = [1e-12, 1e-6, 0.01, 0.5, 1.0, 7.0, 100.0, 2500.0][(next() % 8) as usize];
            let series: Vec<f64> = (0..len)
                .map(|_| match next() % 20 {
                    0 => f64::NAN,
                    1 if case % 7 == 0 => f64::INFINITY,
                    2 => 0.0,
                    _ => ((next() % 2001) as f64 - 1000.0) / 1000.0 * scale,
                })
                .collect();
            let loud = std::panic::take_hook();
            std::panic::set_hook(Box::new(|_| {}));
            let crate_says = std::panic::catch_unwind(|| {
                rasciigraph::plot(series.clone(), rasciigraph::Config::default())
            });
            std::panic::set_hook(loud);
            let port_says = ascii_plot(&series, "IO.GRAPH", || None);
            match crate_says {
                Ok(text) => {
                    assert_eq!(port_says.as_deref(), Ok(text.as_str()), "{series:?}");
                    drawn += 1;
                }
                Err(_) => {
                    assert!(port_says.is_err(), "{series:?}: the crate panics");
                    refused += 1;
                }
            }
        }
        assert!(
            drawn > 5000 && refused > 0,
            "{drawn} drawn, {refused} refused"
        );
        for (series, why) in [
            (vec![], "an empty list has nothing to draw"),
            (vec![1e300, -1e300], "too wide for the chart's rows"),
        ] {
            let e = ascii_plot(&series, "IO.GRAPH", || None).expect_err("refused");
            assert_eq!(
                e.0.strip_prefix("IO.GRAPH: ").map(|m| m.contains(why)),
                Some(true),
                "{e:?}"
            );
        }
        assert!(ascii_plot(&[f64::NAN, f64::NAN], "IO.GRAPH", || None).is_ok());
        // A billion rows: the guard is asked while the grid grows, and its
        // trip ends the word rather than the process. Here it trips at once.
        let mut asked = 0;
        let e = ascii_plot(&[0.0, 1.0e9], "IO.GRAPH", || {
            asked += 1;
            Some(Error("the OOM guard tripped".into()))
        })
        .expect_err("stopped by the guard");
        assert_eq!(e.0, "the OOM guard tripped");
        assert_eq!(asked, 1, "asked once, at the first chunk of rows");
    }

    #[test]
    fn io_graph_wants_floats() {
        let mut i = interp(HostOptions::default());
        let e = run(&mut i, "[ 1 2 ] io.graph").expect_err("ints refused");
        assert!(e.contains("IO.GRAPH casting data element returns"), "{e}");
    }

    /// What a TIME value refuses, each of which ends a program and so cannot
    /// sit in the probe. Every message measured on the oracle.
    ///
    /// The reference names `Val::Time` in equality and ordering and nowhere
    /// else, so printing and converting reach `conv`'s final arm and arithmetic
    /// reaches `numeric_op`'s -- which says `X` when the TIME is on top and
    /// lets the number's own arm say `Y` when it is underneath.
    #[test]
    fn a_time_value_refuses_what_the_reference_refuses() {
        for (src, want) in [
            (
                "1 time.timestamp println",
                "PRINTLN returns: Can not convert Value from 13",
            ),
            (
                "1 time.timestamp convert.to_string",
                "CONVERT.TO_STRING returned error: Can not convert Value from 13",
            ),
            (
                "1 time.timestamp convert.to_int",
                "CONVERT.TO_INTEGER returned error: Can not convert Value from 13",
            ),
            (
                "1 time.timestamp 2 time.timestamp +",
                "ADD returns error: Incompartible X argument for the math operations: 13",
            ),
            (
                "5 1 time.timestamp +",
                "ADD returns error: Incompartible X argument for the math operations: 13",
            ),
            (
                "1 time.timestamp 5 +",
                "ADD returns error: Incompartible Y argument for the math operations",
            ),
            (
                "[ 5 ] 1 time.timestamp -",
                "SUB returns error: Incompartible operation for the list",
            ),
            (
                "time.timestamp",
                "Stack is too shallow for inline time.timestamp",
            ),
        ] {
            let mut i = interp(HostOptions::default());
            let e = run(&mut i, src).expect_err(src);
            assert!(e.ends_with(want), "{src}: {e}");
        }
    }

    /// `-1 time.timestamp` wraps, because the reference casts `as u128`.
    #[test]
    fn a_negative_timestamp_wraps_as_the_reference_casts_it() {
        let mut i = interp(HostOptions::default());
        run(&mut i, "-1 time.timestamp").expect("made");
        assert_eq!(i.peek().and_then(|v| v.as_time()), Some(u128::MAX));
    }

    /// The conversions `display` can render and `conv` cannot -- F166.
    ///
    /// `convert.to_string` took `display`'s answer for every source, so a PAIR
    /// came back as `[ 2 ::  1 :: ]` where the oracle refuses it.
    #[test]
    fn to_string_refuses_what_conv_has_no_arm_for() {
        for (src, dt) in [("1 2 pair", 10), ("1.0 2.0 complex", 15)] {
            let mut i = interp(HostOptions::default());
            let e = run(&mut i, &format!("{src} convert.to_string")).expect_err(src);
            let want = format!("CONVERT.TO_STRING returned error: Can not convert Value from {dt}");
            assert!(e.ends_with(&want), "{src}: {e}");
        }
    }
}
