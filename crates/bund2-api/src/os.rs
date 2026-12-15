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

/// A VM's directory, environment, pipe bound and `--nocolor` (RFC-0025 §S2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    pub cwd: Cwd,
    pub env: Env,
    /// §S5's bound on a pipe stage's LIST, in values.
    pub pipe_bound: usize,
    /// `--nocolor`, from the VM's own host options (R26). One source per VM:
    /// whoever builds the VM overwrites it from the options.
    pub nocolor: bool,
}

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

#[cfg(test)]
mod tests {
    use super::*;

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
