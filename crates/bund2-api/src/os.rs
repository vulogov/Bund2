//! **A VM's working directory and environment** — RFC-0025 §S2, D301 Q7 B.
//!
//! `set_current_dir` and `set_var` are process-wide, and `vm.spawn` puts VMs
//! on threads in one process (RFC-0007). So the directory and environment a
//! program sees are its VM's, held here, and Bund2 never sets the process's.
//!
//! **Inherited until the program moves it.** A new [`Context`] is
//! [`Cwd::Inherited`] and [`Env::Inherited`] and costs nothing to make: no
//! `current_dir()` and no `vars_os()`. While it stays so, every word passes a
//! path operand to the system as given and every child inherits the process's
//! directory and environment, exactly as before this seam existed. `fs.cd`
//! makes the directory [`Cwd::Moved`]; the first `env.set` or `env.unset`
//! copies `vars_os()` once into [`Env::Owned`] and edits the copy.
//!
//! **An embedder that sets the process's directory or environment** is seen
//! by an inherited context and not by a moved or owned one (RFC-0025 A2).
//! Bund2 itself never does.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

/// `pipe.bound`'s default, in values (RFC-0025 §S5, R11).
pub const DEFAULT_PIPE_BOUND: usize = 1_048_576;

/// The VM's working directory.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum Cwd {
    /// The process's, read by the system at each call.
    #[default]
    Inherited,
    /// Where `fs.cd` moved it: canonical when it was stored.
    Moved(PathBuf),
}

/// The VM's environment.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum Env {
    /// The process's, read at each call.
    #[default]
    Inherited,
    /// A copy made at the first edit, ordered by bytes, so a child's
    /// environment is always given in the same order (R19).
    Owned(BTreeMap<OsString, OsString>),
}

/// A VM's directory, environment, pipe bound and `--nocolor` (RFC-0025 §S2),
/// and its clock (RFC-0026 §S8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    pub cwd: Cwd,
    pub env: Env,
    /// §S5's bound on a pipe stage's LIST, in values.
    pub pipe_bound: usize,
    /// `--nocolor`, from the VM's own host options (R26). One source per VM:
    /// whoever builds the VM overwrites it from the options.
    pub nocolor: bool,
    /// The embedder's clock, or `None` for the real one (RFC-0026 §S8).
    /// `Runtime::with_options_and_context` keeps a clock set here over the
    /// options' (T19), so a `vm.spawn` child and the debugger's child keep
    /// their parent's.
    pub clock: Option<Clock>,
}

/// **A clock the embedder supplies** (RFC-0026 §S8, D313 Q10 B).
///
/// `time.now` and RFC-0026's clock-reading words read it when it is set, and
/// the real clocks when it is not. It does not reach a value's lazy stamp
/// (D2, `.timestamp`), a METRICS sample's stamp or `fs.touch`: those are
/// made where no VM is in reach, so under a set clock `time.now` and
/// `.timestamp` can disagree.
///
/// **It carries no state.** A `fn() -> u128` captures nothing, so a clock
/// that advances keeps its state in a `static`, and two runtimes in one
/// process with different clocks need different functions.
#[derive(Debug, Clone, Copy)]
pub struct Clock {
    /// Nanoseconds since the Unix epoch, as `time.now` reads them.
    pub wall: fn() -> u128,
    /// Nanoseconds on a clock that never steps backwards, from an origin the
    /// embedder chooses: `time.mono` answers it as it is.
    pub mono: fn() -> u128,
}

/// **Equal by address.** Two clocks whose functions are at the same
/// addresses are the same functions; two that are not may still be, since
/// the compiler may duplicate or merge a function
/// (`unpredictable_function_pointer_comparisons`). Written by hand so the
/// comparison is the one that lint asks for (§S8).
impl PartialEq for Clock {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.wall, other.wall) && std::ptr::fn_addr_eq(self.mono, other.mono)
    }
}

impl Eq for Clock {}

impl Default for Context {
    fn default() -> Self {
        Self::inherited()
    }
}

impl Context {
    /// Inherited on both axes. Reads nothing.
    pub fn inherited() -> Self {
        Self {
            cwd: Cwd::Inherited,
            env: Env::Inherited,
            pipe_bound: DEFAULT_PIPE_BOUND,
            nocolor: false,
            clock: None,
        }
    }

    /// **The path a word hands the system for the operand `p`.**
    ///
    /// `p` unchanged while the directory is inherited, when `p` is absolute,
    /// and when `p` is empty (so `""` fails as it does today). Otherwise the
    /// moved directory joined to `p`. A word keeps `p` for anything it
    /// composes itself (R23).
    pub fn resolve<'a>(&self, p: &'a Path) -> Cow<'a, Path> {
        match &self.cwd {
            Cwd::Moved(dir) if !p.as_os_str().is_empty() && p.is_relative() => {
                Cow::Owned(dir.join(p))
            }
            _ => Cow::Borrowed(p),
        }
    }

    /// The moved directory, or `None` while inherited.
    pub fn moved(&self) -> Option<&Path> {
        match &self.cwd {
            Cwd::Moved(dir) => Some(dir),
            Cwd::Inherited => None,
        }
    }

    /// **The VM's directory now.** While inherited, `current_dir()` at the
    /// call, its error included. Once moved, the moved path while it exists,
    /// and otherwise the system's error for it, which is what `current_dir()`
    /// reports for a directory removed under it.
    pub fn current_dir(&self) -> std::io::Result<PathBuf> {
        match &self.cwd {
            Cwd::Inherited => std::env::current_dir(),
            Cwd::Moved(dir) => std::fs::metadata(dir).map(|_| dir.clone()),
        }
    }

    /// The owned environment, or `None` while inherited.
    pub fn owned_env(&self) -> Option<&BTreeMap<OsString, OsString>> {
        match &self.env {
            Env::Owned(map) => Some(map),
            Env::Inherited => None,
        }
    }

    /// One variable of the VM's environment.
    pub fn var_os(&self, name: &OsStr) -> Option<OsString> {
        match &self.env {
            Env::Inherited => std::env::var_os(name),
            Env::Owned(map) => map.get(name).cloned(),
        }
    }

    /// Every variable of the VM's environment, ordered by bytes.
    pub fn vars_os(&self) -> BTreeMap<OsString, OsString> {
        match &self.env {
            Env::Inherited => std::env::vars_os().collect(),
            Env::Owned(map) => map.clone(),
        }
    }

    /// Set a variable in the VM's environment, copying the process's first.
    /// The caller has checked the name and value (`env.set`).
    pub fn set_var(&mut self, name: OsString, value: OsString) {
        self.edit(|map| {
            map.insert(name, value);
        });
    }

    /// Remove a variable from the VM's environment, copying the process's
    /// first. Removing an absent name is not an error.
    pub fn remove_var(&mut self, name: &OsStr) {
        self.edit(|map| {
            map.remove(name);
        });
    }

    /// Edit the owned copy, making it from `vars_os()` on the first edit.
    fn edit(&mut self, f: impl FnOnce(&mut BTreeMap<OsString, OsString>)) {
        let mut map = match std::mem::take(&mut self.env) {
            Env::Owned(map) => map,
            Env::Inherited => std::env::vars_os().collect(),
        };
        f(&mut map);
        self.env = Env::Owned(map);
    }
}

/// **Whether a new word styles its output** — RFC-0025 §S7, the reporter's
/// colour rule reimplemented as one pure function, so the VM's `env` can
/// answer where the reporter reads the process's (R14).
///
/// `lookup` answers a variable from the VM's environment. Each layer reads it
/// as the layer it copies does:
///
/// 1. **`console` 0.15.11's own detection**, which reads with `env::var`, so
///    a value that is not UTF-8 counts as unset (`is_a_color_terminal` in
///    `console-0.15.11/src/unix_term.rs`; `default_colors_enabled` in
///    `src/utils.rs`): on when `is_tty`, `NO_COLOR` is not set at all,
///    `TERM` is set and is not `dumb`, and `CLICOLOR` is not `"0"`; or when
///    `CLICOLOR_FORCE` is set and is not `"0"`.
/// 2. **`bund2-cli`'s overrides** (`configure_colors` in `ui.rs`), which
///    read with `var_os` and can only turn it off: `nocolor` (`--nocolor`,
///    R26), or `NO_COLOR` or `BUND2_NOCOLOR` set to anything but empty or
///    `"0"`.
pub fn colour(is_tty: bool, nocolor: bool, lookup: impl Fn(&str) -> Option<OsString>) -> bool {
    // Layer 1 reads as `env::var` does: a non-UTF-8 value is an `Err`.
    let var = |name: &str| lookup(name).and_then(|v| v.into_string().ok());
    let terminal = is_tty && var("NO_COLOR").is_none() && var("TERM").is_some_and(|t| t != "dumb");
    let layer1 = (terminal && var("CLICOLOR").is_none_or(|v| v != "0"))
        || var("CLICOLOR_FORCE").is_some_and(|v| v != "0");
    // Layer 2 reads as `var_os` does: any value counts as set.
    let off = |name: &str| lookup(name).is_some_and(|v| !v.is_empty() && v != "0");
    layer1 && !nocolor && !off("NO_COLOR") && !off("BUND2_NOCOLOR")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RFC-0025 criterion 15's table: every case §"Output" lists, with the
    /// reporter's measured answer.
    #[test]
    fn colour_agrees_with_the_reporters_table() {
        use std::os::unix::ffi::OsStringExt;
        let bad = || OsString::from_vec(vec![0xff, 0xfe]);
        let term = ("TERM", Some(OsString::from("xterm-256color")));
        // (case, is_tty, nocolor, variables, answer)
        type Case<'a> = (&'a str, bool, bool, Vec<(&'a str, Option<OsString>)>, bool);
        let cases: Vec<Case> = vec![
            (
                "a terminal, TERM set",
                true,
                false,
                vec![term.clone()],
                true,
            ),
            ("a pipe", false, false, vec![term.clone()], false),
            (
                "NO_COLOR=1",
                true,
                false,
                vec![term.clone(), ("NO_COLOR", Some("1".into()))],
                false,
            ),
            (
                "NO_COLOR=0",
                true,
                false,
                vec![term.clone(), ("NO_COLOR", Some("0".into()))],
                false,
            ),
            (
                "NO_COLOR empty",
                true,
                false,
                vec![term.clone(), ("NO_COLOR", Some("".into()))],
                false,
            ),
            (
                "NO_COLOR not UTF-8",
                true,
                false,
                vec![term.clone(), ("NO_COLOR", Some(bad()))],
                false,
            ),
            (
                "BUND2_NOCOLOR=1",
                true,
                false,
                vec![term.clone(), ("BUND2_NOCOLOR", Some("1".into()))],
                false,
            ),
            (
                "BUND2_NOCOLOR=0",
                true,
                false,
                vec![term.clone(), ("BUND2_NOCOLOR", Some("0".into()))],
                true,
            ),
            (
                "BUND2_NOCOLOR empty",
                true,
                false,
                vec![term.clone(), ("BUND2_NOCOLOR", Some("".into()))],
                true,
            ),
            (
                "CLICOLOR=0",
                true,
                false,
                vec![term.clone(), ("CLICOLOR", Some("0".into()))],
                false,
            ),
            ("TERM unset", true, false, vec![], false),
            (
                "TERM=dumb",
                true,
                false,
                vec![("TERM", Some("dumb".into()))],
                false,
            ),
            (
                "TERM empty",
                true,
                false,
                vec![("TERM", Some("".into()))],
                true,
            ),
            (
                "a pipe, CLICOLOR_FORCE=1",
                false,
                false,
                vec![("CLICOLOR_FORCE", Some("1".into()))],
                true,
            ),
            (
                "a pipe, CLICOLOR_FORCE empty",
                false,
                false,
                vec![("CLICOLOR_FORCE", Some("".into()))],
                true,
            ),
            (
                "a pipe, CLICOLOR_FORCE=0",
                false,
                false,
                vec![("CLICOLOR_FORCE", Some("0".into()))],
                false,
            ),
            (
                "a pipe, CLICOLOR_FORCE=1, NO_COLOR=1",
                false,
                false,
                vec![
                    ("CLICOLOR_FORCE", Some("1".into())),
                    ("NO_COLOR", Some("1".into())),
                ],
                false,
            ),
            (
                "a pipe, CLICOLOR_FORCE=1, NO_COLOR empty",
                false,
                false,
                vec![
                    ("CLICOLOR_FORCE", Some("1".into())),
                    ("NO_COLOR", Some("".into())),
                ],
                true,
            ),
            (
                "a pipe, CLICOLOR_FORCE not UTF-8",
                false,
                false,
                vec![("CLICOLOR_FORCE", Some(bad()))],
                false,
            ),
            (
                "TERM not UTF-8",
                true,
                false,
                vec![("TERM", Some(bad()))],
                false,
            ),
            (
                "CLICOLOR not UTF-8",
                true,
                false,
                vec![term.clone(), ("CLICOLOR", Some(bad()))],
                true,
            ),
            (
                "CLICOLOR empty",
                true,
                false,
                vec![term.clone(), ("CLICOLOR", Some("".into()))],
                true,
            ),
            (
                "BUND2_NOCOLOR not UTF-8",
                true,
                false,
                vec![term.clone(), ("BUND2_NOCOLOR", Some(bad()))],
                false,
            ),
            ("nocolor", true, true, vec![term.clone()], false),
            (
                "nocolor, forced",
                false,
                true,
                vec![("CLICOLOR_FORCE", Some("1".into()))],
                false,
            ),
        ];
        for (case, tty, nocolor, vars, want) in cases {
            let lookup = |name: &str| {
                vars.iter()
                    .find(|(n, _)| *n == name)
                    .and_then(|(_, v)| v.clone())
            };
            assert_eq!(colour(tty, nocolor, lookup), want, "{case}");
        }
    }

    #[test]
    fn a_fresh_context_is_inherited_and_copies_nothing() {
        let c = Context::inherited();
        assert_eq!(c.cwd, Cwd::Inherited);
        assert_eq!(c.env, Env::Inherited);
        assert_eq!(c.pipe_bound, DEFAULT_PIPE_BOUND);
        assert!(c.owned_env().is_none());
        assert!(c.moved().is_none());
    }

    #[test]
    fn resolve_passes_through_while_inherited_and_joins_once_moved() {
        let mut c = Context::inherited();
        assert_eq!(c.resolve(Path::new("a")), Path::new("a"));
        c.cwd = Cwd::Moved(PathBuf::from("/w"));
        assert_eq!(c.resolve(Path::new("a/b")), Path::new("/w/a/b"));
        assert_eq!(c.resolve(Path::new("./a")), Path::new("/w/./a"));
        assert_eq!(c.resolve(Path::new("/abs")), Path::new("/abs"));
        assert_eq!(c.resolve(Path::new("")), Path::new(""));
    }

    #[test]
    fn the_first_edit_copies_the_process_environment_once() {
        let mut c = Context::inherited();
        c.set_var("BUND2_OS_TEST_X".into(), "1".into());
        let owned = c.owned_env().expect("owned after set");
        assert_eq!(
            owned.get(OsStr::new("BUND2_OS_TEST_X")),
            Some(&OsString::from("1"))
        );
        if let Some(path) = std::env::var_os("PATH") {
            assert_eq!(c.var_os(OsStr::new("PATH")), Some(path));
        }
        c.remove_var(OsStr::new("BUND2_OS_TEST_X"));
        c.remove_var(OsStr::new("BUND2_OS_TEST_X"));
        assert_eq!(c.var_os(OsStr::new("BUND2_OS_TEST_X")), None);
        assert_eq!(std::env::var_os("BUND2_OS_TEST_X"), None);
    }
}
