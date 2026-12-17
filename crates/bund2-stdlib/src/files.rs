//! **The filesystem and path words** — RFC-0025 §S6, D301 Q1 A.
//!
//! `fs.list`, `fs.glob`, `fs.stat`, `fs.exists`, `fs.is_dir`, `fs.mkdir`,
//! `fs.rmdir`, `fs.touch`, `file.read`, `file.append`, `fs.symlink`,
//! `fs.readlink`, `fs.realpath`, `fs.chmod`, `fs.tempdir`, and the four
//! `system.path.*` words.
//!
//! Every path operand resolves by §S2's rule, through
//! [`bund2_api::os::Context::resolve`]: unchanged while the VM has not moved,
//! when absolute, and when `""`; joined to the moved directory otherwise.
//! Every answer and message a word composes names the operand as given
//! (R23); `fs.realpath` and `fs.tempdir` answer a path by nature (D306).
//!
//! Each word is Bund2's own (D72), has no `.` form (R1), reports a failure
//! as `<NAME> returns: <reason>` (R2), and checks a shallow stack before it
//! pulls (§S1). Under `--noio` each is a stub with its namespace's text
//! (R24), except the three lexical words `system.path.join`, `.parent` and
//! `.ext`, which touch nothing (R8). A name that is not UTF-8, met in a
//! listing or answered by a link, is a refusal (R20); APFS cannot hold one,
//! so those tests run on Linux only.
//!
//! Measured on macOS (APFS, case-insensitive and case-sensitive volumes);
//! CI runs the same tests on Linux (Q9).

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs::Metadata;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use bund2_api::{Error, Registry, StackEffect, Vm, WordKind};
use bund2_value::BundValue;

use crate::host::HostOptions;
use crate::os::{fail, shallow, string};
use crate::pull::operand;

/// A path the system answered, as a STRING, or `<given>: <what> is not
/// UTF-8` (R20).
fn utf8(word: &str, given: &str, what: &str, p: PathBuf) -> Result<String, Error> {
    p.into_os_string()
        .into_string()
        .map_err(|_| fail(word, format!("{given}: {what} is not UTF-8")))
}

/// `fs.list` — `"dir" fs.list`: one directory level, a LIST of the entries'
/// **names**, hidden ones included, in byte order (R12). Unlike `fs.ls` it
/// does not walk and answers names, not paths.
///
/// A name that is not UTF-8 is `FS.LIST returns: a name in <dir> is not
/// UTF-8`, `<dir>` as given (R20). A directory that cannot be read is
/// `FS.LIST returns: <dir>: <io error>`. `""` is passed through, so it is
/// refused with the system's error.
fn fs_list(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "FS.LIST";
    shallow(vm, W, 1)?;
    let given = string(vm, W, 1, "path")?;
    let dir = vm.context().resolve(Path::new(&given)).into_owned();
    let rd = std::fs::read_dir(&dir).map_err(|e| fail(W, format!("{given}: {e}")))?;
    let mut names = Vec::new();
    for entry in rd {
        let entry = entry.map_err(|e| fail(W, format!("{given}: {e}")))?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| fail(W, format!("a name in {given} is not UTF-8")))?;
        names.push(name);
    }
    names.sort();
    vm.push(BundValue::list(
        names.into_iter().map(BundValue::str).collect(),
    ));
    Ok(())
}

/// `fs.stat` — `"path" fs.stat`: a MAP `{kind, size, modified, mode}` (R13).
///
/// A link is described, not followed (`symlink_metadata`). `kind` is
/// `"file"`, `"dir"`, `"symlink"` or `"other"`; `size` is in bytes;
/// `modified` is whole seconds since the Unix epoch, negative before it;
/// `mode` is the permission bits, `0o7777` of the mode, as an INTEGER, so
/// that `fs.chmod` can give it back. A path that cannot be described is
/// `FS.STAT returns: <path>: <io error>`.
fn fs_stat(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "FS.STAT";
    shallow(vm, W, 1)?;
    let given = string(vm, W, 1, "path")?;
    let path = vm.context().resolve(Path::new(&given)).into_owned();
    let m = std::fs::symlink_metadata(&path).map_err(|e| fail(W, format!("{given}: {e}")))?;
    let t = m.file_type();
    let kind = if t.is_symlink() {
        "symlink"
    } else if t.is_dir() {
        "dir"
    } else if t.is_file() {
        "file"
    } else {
        "other"
    };
    let modified = m.modified().map_err(|e| fail(W, format!("{given}: {e}")))?;
    let secs = match modified.duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => i64::try_from(d.as_secs()).unwrap_or(i64::MAX),
        Err(e) => i64::try_from(e.duration().as_secs()).map_or(i64::MIN, |s| -s),
    };
    let mut map = BTreeMap::new();
    map.insert("kind".to_owned(), BundValue::str(kind));
    map.insert(
        "size".to_owned(),
        BundValue::int(i64::try_from(m.len()).unwrap_or(i64::MAX)),
    );
    map.insert("modified".to_owned(), BundValue::int(secs));
    map.insert("mode".to_owned(), BundValue::int(mode_of(&m)));
    vm.push(BundValue::map(map));
    Ok(())
}

#[cfg(unix)]
fn mode_of(m: &Metadata) -> i64 {
    use std::os::unix::fs::PermissionsExt;
    i64::from(m.permissions().mode() & 0o7777)
}

#[cfg(not(unix))]
fn mode_of(m: &Metadata) -> i64 {
    if m.permissions().readonly() {
        0o444
    } else {
        0o666
    }
}

/// `fs.exists` — `"path" fs.exists`: BOOL, a link followed, so a broken link
/// answers `false`. Any path the system cannot describe answers `false`.
/// Whether a wrong-case name exists depends on the volume, not the system.
fn fs_exists(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "FS.EXISTS";
    shallow(vm, W, 1)?;
    let given = string(vm, W, 1, "path")?;
    let path = vm.context().resolve(Path::new(&given)).into_owned();
    vm.push(BundValue::boolean(std::fs::metadata(path).is_ok()));
    Ok(())
}

/// `fs.is_dir` — `"path" fs.is_dir`: BOOL, a link followed.
fn fs_is_dir(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "FS.IS_DIR";
    shallow(vm, W, 1)?;
    let given = string(vm, W, 1, "path")?;
    let path = vm.context().resolve(Path::new(&given)).into_owned();
    let dir = std::fs::metadata(path).is_ok_and(|m| m.is_dir());
    vm.push(BundValue::boolean(dir));
    Ok(())
}

/// `fs.mkdir` — `"dir" fs.mkdir` creates the directory and any missing
/// parents. An existing directory is not an error; an existing file is
/// `FS.MKDIR returns: <dir>: <io error>`. `""` creates nothing and is not an
/// error, as `create_dir_all` answers it.
fn fs_mkdir(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "FS.MKDIR";
    shallow(vm, W, 1)?;
    let given = string(vm, W, 1, "path")?;
    let path = vm.context().resolve(Path::new(&given)).into_owned();
    std::fs::create_dir_all(path).map_err(|e| fail(W, format!("{given}: {e}")))
}

/// `fs.rmdir` — `"dir" fs.rmdir` removes an **empty** directory. Anything
/// else is `FS.RMDIR returns: <dir>: <io error>`; recursive removal stays
/// `fs.rm`'s.
fn fs_rmdir(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "FS.RMDIR";
    shallow(vm, W, 1)?;
    let given = string(vm, W, 1, "path")?;
    let path = vm.context().resolve(Path::new(&given)).into_owned();
    std::fs::remove_dir(path).map_err(|e| fail(W, format!("{given}: {e}")))
}

/// `fs.touch` — `"name" fs.touch` creates the file if it is missing, and
/// otherwise sets its modification time to now, a directory's included. A
/// failure is `FS.TOUCH returns: <name>: <io error>`.
fn fs_touch(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "FS.TOUCH";
    shallow(vm, W, 1)?;
    let given = string(vm, W, 1, "path")?;
    let path = vm.context().resolve(Path::new(&given)).into_owned();
    let file = if std::fs::metadata(&path).is_ok_and(|m| m.is_dir()) {
        std::fs::File::open(&path)
    } else {
        std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(&path)
    };
    file.and_then(|f| f.set_modified(std::time::SystemTime::now()))
        .map_err(|e| fail(W, format!("{given}: {e}")))
}

/// `file.read` — `"name" file.read`: the whole file as a STRING, from a plain
/// path, relative ones included, unlike `file`, which takes a URI. A file
/// that is not UTF-8 is `FILE.READ returns: <name> is not UTF-8`; one that
/// cannot be read is `FILE.READ returns: <name>: <io error>`.
fn file_read(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "FILE.READ";
    shallow(vm, W, 1)?;
    let given = string(vm, W, 1, "path")?;
    let path = vm.context().resolve(Path::new(&given)).into_owned();
    let bytes = std::fs::read(path).map_err(|e| fail(W, format!("{given}: {e}")))?;
    let text = String::from_utf8(bytes).map_err(|_| fail(W, format!("{given} is not UTF-8")))?;
    vm.push(BundValue::str(text));
    Ok(())
}

/// `file.append` — `"text" "name" file.append`: `file.write`'s operand order,
/// the name on top. Creates the file if it is missing. A failure is
/// `FILE.APPEND returns: <name>: <io error>`.
fn file_append(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "FILE.APPEND";
    shallow(vm, W, 2)?;
    let given = string(vm, W, 1, "name")?;
    let text = string(vm, W, 2, "text")?;
    let path = vm.context().resolve(Path::new(&given)).into_owned();
    std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .and_then(|mut f| f.write_all(text.as_bytes()))
        .map_err(|e| fail(W, format!("{given}: {e}")))
}

/// `fs.symlink` — `"target" "link" fs.symlink`: the link on top, as
/// `file.write`'s name is. The target is stored exactly as given, never
/// resolved, so a relative target is read from the link's own directory, as
/// `ln -s` stores it; the link's path resolves. A failure is
/// `FS.SYMLINK returns: <link>: <io error>`.
fn fs_symlink(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "FS.SYMLINK";
    shallow(vm, W, 2)?;
    let given = string(vm, W, 1, "link")?;
    let target = string(vm, W, 2, "target")?;
    let link = vm.context().resolve(Path::new(&given)).into_owned();
    symlink(&target, &link).map_err(|e| fail(W, format!("{given}: {e}")))
}

#[cfg(unix)]
fn symlink(target: &str, link: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}

#[cfg(not(unix))]
fn symlink(_target: &str, _link: &Path) -> std::io::Result<()> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "symbolic links are made on macOS and Linux only",
    ))
}

/// `fs.readlink` — `"link" fs.readlink`: the link's target as stored. A path
/// that is not a link is `FS.READLINK returns: <link>: <io error>`; a target
/// that is not UTF-8 is `FS.READLINK returns: <link>: the target is not
/// UTF-8` (R20).
fn fs_readlink(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "FS.READLINK";
    shallow(vm, W, 1)?;
    let given = string(vm, W, 1, "link")?;
    let path = vm.context().resolve(Path::new(&given)).into_owned();
    let target = std::fs::read_link(path).map_err(|e| fail(W, format!("{given}: {e}")))?;
    let target = utf8(W, &given, "the target", target)?;
    vm.push(BundValue::str(target));
    Ok(())
}

/// `fs.realpath` — `"path" fs.realpath`: canonical and physical, links
/// resolved, so absolute; the path must exist. `filename` stays lexical. A
/// failure is `FS.REALPATH returns: <path>: <io error>`; a real path that is
/// not UTF-8 is `FS.REALPATH returns: <path>: the real path is not UTF-8`.
fn fs_realpath(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "FS.REALPATH";
    shallow(vm, W, 1)?;
    let given = string(vm, W, 1, "path")?;
    let path = vm.context().resolve(Path::new(&given)).into_owned();
    let real = std::fs::canonicalize(path).map_err(|e| fail(W, format!("{given}: {e}")))?;
    let real = utf8(W, &given, "the real path", real)?;
    vm.push(BundValue::str(real));
    Ok(())
}

/// The mode `fs.chmod` takes: an INTEGER from 0 to `0o7777`, or a STRING of
/// one to four octal digits such as `"755"` (R13).
fn chmod_mode(word: &str, v: &BundValue) -> Result<u32, Error> {
    if let Some(n) = v.as_int() {
        return u32::try_from(n)
            .ok()
            .filter(|m| *m <= 0o7777)
            .ok_or_else(|| fail(word, format!("mode {n} is not between 0 and 0o7777")));
    }
    if let Some(s) = v.as_str() {
        let octal = !s.is_empty() && s.len() <= 4 && s.bytes().all(|b| (b'0'..=b'7').contains(&b));
        return octal
            .then(|| u32::from_str_radix(&s, 8).ok())
            .flatten()
            .ok_or_else(|| fail(word, format!("mode {s} is not one to four octal digits")));
    }
    Err(fail(
        word,
        format!(
            "the mode is {}, not an INTEGER or a STRING",
            v.type_name().to_uppercase()
        ),
    ))
}

/// `fs.chmod` — `"path" mode fs.chmod`: the mode on top, so that `"path"`
/// reads first (R25). The mode is an INTEGER, or a STRING of octal digits
/// such as `"755"` (R13); the mode is checked first, as it is on top. A
/// link is followed. A failure is `FS.CHMOD returns: <path>: <io error>`.
fn fs_chmod(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "FS.CHMOD";
    shallow(vm, W, 2)?;
    let mode = operand(vm, W, 1)?;
    let mode = chmod_mode(W, &mode)?;
    let given = string(vm, W, 2, "path")?;
    let path = vm.context().resolve(Path::new(&given)).into_owned();
    set_mode(&path, mode).map_err(|e| fail(W, format!("{given}: {e}")))
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
}

#[cfg(not(unix))]
fn set_mode(path: &Path, mode: u32) -> std::io::Result<()> {
    let mut p = std::fs::metadata(path)?.permissions();
    p.set_readonly(mode & 0o222 == 0);
    std::fs::set_permissions(path, p)
}

/// `fs.tempdir` — creates a new directory with an unpredictable name and
/// mode `0700`, and answers its canonical path, which is absolute (R21).
///
/// It is made under the VM's `TMPDIR`, or `/tmp` when that is unset or
/// empty; a relative `TMPDIR` resolves by §S2's rule. It does not call
/// `std::env::temp_dir()`, which reads the process's `TMPDIR`. The name is
/// `bund2-` and sixteen hex digits from the system's random source, and the
/// directory is created exclusively, so an existing name is never reused. It
/// is not removed automatically. A failure is
/// `FS.TEMPDIR returns: <base>: <io error>`.
fn fs_tempdir(vm: &mut dyn Vm) -> Result<(), Error> {
    use rand_core::TryRngCore as _;
    const W: &str = "FS.TEMPDIR";
    let ctx = vm.context();
    let base = ctx
        .var_os(OsStr::new("TMPDIR"))
        .filter(|v| !v.is_empty())
        .map_or_else(|| PathBuf::from("/tmp"), PathBuf::from);
    let shown = base.to_string_lossy().into_owned();
    let base = ctx.resolve(&base).into_owned();
    let mut last = None;
    for _ in 0..16 {
        let n = rand_core::OsRng
            .try_next_u64()
            .map_err(|e| fail(W, format!("{shown}: {e}")))?;
        let dir = base.join(format!("bund2-{n:016x}"));
        match make_private_dir(&dir) {
            Ok(()) => {
                let canon =
                    std::fs::canonicalize(&dir).map_err(|e| fail(W, format!("{shown}: {e}")))?;
                let canon = utf8(W, &shown, "the directory", canon)?;
                vm.push(BundValue::str(canon));
                return Ok(());
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => last = Some(e),
            Err(e) => return Err(fail(W, format!("{shown}: {e}"))),
        }
    }
    Err(fail(
        W,
        format!(
            "{shown}: {}",
            last.map_or_else(|| "no name was free".to_owned(), |e| e.to_string())
        ),
    ))
}

/// Create `dir`, failing if it exists, with mode `0700` whatever the umask.
#[cfg(unix)]
fn make_private_dir(dir: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
    std::fs::DirBuilder::new().mode(0o700).create(dir)?;
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))
}

#[cfg(not(unix))]
fn make_private_dir(dir: &Path) -> std::io::Result<()> {
    std::fs::DirBuilder::new().create(dir)
}

/// `system.path.join` — a LIST of STRINGs joined as one path, by
/// `Path::push`: an absolute element starts the path again, as `Path::join`
/// does, and `[ ]` answers `""`. Lexical, and not gated (R8).
fn path_join(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "SYSTEM.PATH.JOIN";
    shallow(vm, W, 1)?;
    let v = operand(vm, W, 1)?;
    let items = v.as_list().ok_or_else(|| {
        fail(
            W,
            format!(
                "the operand is {}, not a LIST",
                v.type_name().to_uppercase()
            ),
        )
    })?;
    let mut path = PathBuf::new();
    for (n, item) in items.iter().enumerate() {
        let s = item.as_str().ok_or_else(|| {
            fail(
                W,
                format!(
                    "element {} is {}, not a STRING",
                    n + 1,
                    item.type_name().to_uppercase()
                ),
            )
        })?;
        path.push(s);
    }
    vm.push(BundValue::str(path.to_string_lossy().into_owned()));
    Ok(())
}

/// `system.path.parent` — the path without its last component, `""` when
/// there is none (`"/"`, `""`), as `Path::parent` answers. Lexical, and not
/// gated (R8).
fn path_parent(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "SYSTEM.PATH.PARENT";
    shallow(vm, W, 1)?;
    let given = string(vm, W, 1, "path")?;
    let parent = Path::new(&given)
        .parent()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    vm.push(BundValue::str(parent));
    Ok(())
}

/// `system.path.ext` — the extension without its dot, `""` when there is
/// none, as `Path::extension` answers: `".bashrc"` has none. Lexical, and not
/// gated (R8).
fn path_ext(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "SYSTEM.PATH.EXT";
    shallow(vm, W, 1)?;
    let given = string(vm, W, 1, "path")?;
    let ext = Path::new(&given)
        .extension()
        .map(|e| e.to_string_lossy().into_owned())
        .unwrap_or_default();
    vm.push(BundValue::str(ext));
    Ok(())
}

/// `system.path.expand` — a leading `~` or `~/` becomes the VM's `HOME`.
/// Nothing else is expanded: `~user`, a `~` elsewhere and `$NAME` stay as
/// written, and `HOME` is read only when there is a `~` to expand. `HOME`
/// unset is `SYSTEM.PATH.EXPAND returns: HOME is not set`, and not UTF-8
/// `… HOME is not UTF-8`. Gated by `--noio`, because it reads the
/// environment.
fn path_expand(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "SYSTEM.PATH.EXPAND";
    shallow(vm, W, 1)?;
    let given = string(vm, W, 1, "path")?;
    let rest = match given.strip_prefix('~') {
        Some(rest) if rest.is_empty() || rest.starts_with('/') => rest,
        _ => {
            vm.push(BundValue::str(given));
            return Ok(());
        }
    };
    let home = crate::os::value_of(vm, W, "HOME")?;
    vm.push(BundValue::str(format!("{home}{rest}")));
    Ok(())
}

// ---------------------------------------------------------------------------
// fs.glob
// ---------------------------------------------------------------------------

/// One component of a compiled pattern.
enum Part {
    /// `.` or `..`: joined, never read.
    Special(String),
    /// No `*`, `?` or `[`: found by reading the directory and comparing
    /// names byte for byte (D311 row 1).
    Literal(String),
    /// Exactly `**`, consecutive ones collapsed.
    Recursive,
    /// Anything else, matched one name at a time, case-sensitive.
    Pattern(glob::Pattern, bool),
}

/// A place the walk has reached: the path as an answer names it, and the path
/// handed to the system.
struct Node {
    shown: String,
    sys: PathBuf,
}

impl Node {
    /// The directory as every `FS.GLOB` text spells it: `.` for the start of
    /// a relative pattern, `/` for an absolute one, otherwise as an answer
    /// would name it.
    fn dir(&self) -> &str {
        if self.shown.is_empty() {
            "."
        } else {
            &self.shown
        }
    }

    fn child(&self, name: &str) -> Node {
        let shown = if self.shown.is_empty() {
            name.to_owned()
        } else if self.shown.ends_with('/') {
            format!("{}{name}", self.shown)
        } else {
            format!("{}/{name}", self.shown)
        };
        // From an unmoved start, a name is handed over bare, as the crate's
        // `curdir` does, so `metadata(".")` is asked as `.` and not `./.`.
        let sys = if self.sys == Path::new(".") {
            PathBuf::from(name)
        } else {
            self.sys.join(name)
        };
        Node { shown, sys }
    }
}

const GLOB: &str = "FS.GLOB";

/// Compile `pattern`'s components (§S6, "Compiling"): the whole operand
/// first, then each component split at every `/`, a failing component's
/// position offset to count in the operand, in characters. Empty
/// components, from a doubled or a leading `/`, are dropped.
fn compile(pattern: &str) -> Result<Vec<Part>, Error> {
    let opts_err = |e: glob::PatternError| fail(GLOB, format!("{pattern}: {e}"));
    glob::Pattern::new(pattern).map_err(opts_err)?;
    let mut parts = Vec::new();
    let mut offset = 0;
    for comp in pattern.split('/') {
        let width = comp.chars().count();
        if !comp.is_empty() {
            let part = if comp == "." || comp == ".." {
                Part::Special(comp.to_owned())
            } else if comp == "**" {
                Part::Recursive
            } else if !comp.contains(['*', '?', '[']) {
                Part::Literal(comp.to_owned())
            } else {
                let p = glob::Pattern::new(comp).map_err(|e| {
                    opts_err(glob::PatternError {
                        pos: offset + e.pos,
                        msg: e.msg,
                    })
                })?;
                Part::Pattern(p, comp.starts_with('.'))
            };
            if !(matches!(part, Part::Recursive) && matches!(parts.last(), Some(Part::Recursive))) {
                parts.push(part);
            }
        }
        offset += width + 1;
    }
    Ok(parts)
}

/// The walk's state: the components, whether the pattern ended in `/`, and
/// the answers so far.
struct Walk {
    parts: Vec<Part>,
    dirs_only: bool,
    found: Vec<String>,
}

/// Whether `e` says the path is missing: only `ENOENT` and `ENOTDIR` do
/// (D311 row 3, D312).
fn missing(e: &std::io::Error) -> bool {
    matches!(
        e.kind(),
        std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
    )
}

impl Walk {
    /// Whether `node` is a directory, a link followed. Missing or not a
    /// directory is `false`; any other `metadata` error is a refusal naming
    /// it.
    fn is_directory(node: &Node) -> Result<bool, Error> {
        match std::fs::metadata(&node.sys) {
            Ok(m) => Ok(m.is_dir()),
            Err(e) if missing(&e) => Ok(false),
            Err(e) => Err(fail(GLOB, format!("{}: {e}", node.dir()))),
        }
    }

    /// The entries of a directory `metadata` said exists: any error opening
    /// or reading it is a refusal.
    fn entries(node: &Node) -> Result<Vec<std::fs::DirEntry>, Error> {
        let rd =
            std::fs::read_dir(&node.sys).map_err(|e| fail(GLOB, format!("{}: {e}", node.dir())))?;
        rd.map(|e| e.map_err(|e| fail(GLOB, format!("{}: {e}", node.dir()))))
            .collect()
    }

    fn not_utf8(node: &Node) -> Error {
        fail(GLOB, format!("a name in {} is not UTF-8", node.dir()))
    }

    /// Apply the components from `idx` on, below `node`.
    fn from(&mut self, node: Node, idx: usize) -> Result<(), Error> {
        if idx == self.parts.len() {
            if !self.dirs_only || Self::is_directory(&node)? {
                self.found.push(node.shown);
            }
            return Ok(());
        }
        // Missing, or not a directory, matches nothing (D311 row 3).
        if !Self::is_directory(&node)? {
            return Ok(());
        }
        let last = idx + 1 == self.parts.len();
        match &self.parts[idx] {
            Part::Special(s) => {
                let child = node.child(s);
                self.from(child, idx + 1)
            }
            Part::Literal(s) => {
                let want = OsStr::new(s.as_str());
                let hit = Self::entries(&node)?
                    .iter()
                    .any(|e| e.file_name().as_os_str() == want);
                if hit {
                    let child = node.child(s);
                    self.from(child, idx + 1)?;
                }
                Ok(())
            }
            Part::Pattern(p, dot) => {
                let (p, dot) = (p.clone(), *dot);
                // A name that must be a directory: a component follows, or
                // the pattern ends in `/`.
                let more = !last || self.dirs_only;
                let opts = glob::MatchOptions {
                    case_sensitive: true,
                    require_literal_separator: false,
                    require_literal_leading_dot: false,
                };
                for e in Self::entries(&node)? {
                    let name = e.file_name();
                    if name.as_encoded_bytes().first() == Some(&b'.') && !dot {
                        continue;
                    }
                    match name.to_str() {
                        Some(s) => {
                            if p.matches_with(s, opts) {
                                let child = node.child(s);
                                self.from(child, idx + 1)?;
                            }
                        }
                        // R20, D312 row 1: refused where an answer could be
                        // lost, passed over where it could not be answered.
                        None => {
                            if more {
                                match std::fs::metadata(e.path()) {
                                    Ok(m) if !m.is_dir() => continue,
                                    Err(err) if missing(&err) => continue,
                                    _ => return Err(Self::not_utf8(&node)),
                                }
                            }
                            return Err(Self::not_utf8(&node));
                        }
                    }
                }
                Ok(())
            }
            Part::Recursive => {
                if last {
                    // A final `**`, or one followed only by `/`: the
                    // directories below the base, not the base (D311 row 5).
                    self.below(&node, true, idx + 1)
                } else {
                    // Zero or more directories, then the rest.
                    let base = Node {
                        shown: node.shown.clone(),
                        sys: node.sys.clone(),
                    };
                    self.from(base, idx + 1)?;
                    self.below(&node, false, idx + 1)
                }
            }
        }
    }

    /// `**`'s descent below `node`. It skips dot names and never enters a
    /// link (D311 row 4). With `answer`, every directory below is an answer,
    /// a link to one included (D312 reading 30); otherwise each directory
    /// below takes the components from `next`.
    fn below(&mut self, node: &Node, answer: bool, next: usize) -> Result<(), Error> {
        for e in Self::entries(node)? {
            let name = e.file_name();
            if name.as_encoded_bytes().first() == Some(&b'.') {
                continue;
            }
            let t = e
                .file_type()
                .map_err(|err| fail(GLOB, format!("{}: {err}", node.dir())))?;
            if t.is_dir() {
                let s = name.to_str().ok_or_else(|| Self::not_utf8(node))?;
                let child = node.child(s);
                if answer {
                    self.found.push(child.shown.clone());
                    self.below(&child, true, next)?;
                } else {
                    let again = Node {
                        shown: child.shown.clone(),
                        sys: child.sys.clone(),
                    };
                    self.from(again, next)?;
                    self.below(&child, false, next)?;
                }
            } else if t.is_symlink() && answer {
                // Answered, a link followed to see a directory, and never
                // entered. A non-final `**` passes a link over unread.
                match std::fs::metadata(e.path()) {
                    Ok(m) if m.is_dir() => {
                        let s = name.to_str().ok_or_else(|| Self::not_utf8(node))?;
                        self.found.push(node.child(s).shown);
                    }
                    Ok(_) => {}
                    Err(err) if missing(&err) => {}
                    Err(err) => {
                        let s = name.to_str().ok_or_else(|| Self::not_utf8(node))?;
                        return Err(fail(GLOB, format!("{}: {err}", node.child(s).shown)));
                    }
                }
            }
        }
        Ok(())
    }
}

/// `fs.glob` — `"pattern" fs.glob`: a LIST of the matching paths, sorted by
/// path component in byte order, always case-sensitive (R12).
///
/// `fs.glob` walks for itself; the `glob` crate only compiles and matches
/// one name at a time (D310). A relative pattern starts at `.`, resolved in
/// the VM's directory, and answers relative paths, the same before and after
/// `fs.cd` into the same directory; an absolute one starts at `/`. Each
/// answer is the pattern's literal prefix as written, joined to the names
/// matched after it: doubled `/`s dropped, `.` and `..` kept where written,
/// nothing stripped (D310). The rules, each from §S6:
///
/// - every name is matched exactly, byte for byte: a literal component is
///   found by reading its directory, never by testing whether the path
///   exists, so the volume's case-folding and Unicode normalisation do not
///   reach it (D311 row 1);
/// - a name starting with `.` matches only a component starting with a
///   literal `.`; `.` and `..` are never answered by a pattern component
///   (D310 row 2, D311 row 2);
/// - `**` is zero or more directories, skipping dot names and never
///   entering a link; a final `**` answers the directories below its base,
///   a link to one included, and not the base (D311 rows 4 and 5, D312
///   reading 30);
/// - a pattern ending in `/` answers directories only, without the `/`;
/// - no match is a value: a missing parent, or one that is not a directory,
///   matches nothing. Any other `metadata` error, and any error reading an
///   existing directory, is `FS.GLOB returns: <dir>: <io error>` (D311 row
///   3, D312);
/// - a name that is not UTF-8 is `FS.GLOB returns: a name in <dir> is not
///   UTF-8` where an answer could be lost, and is passed over where it could
///   not be answered (R20, D312 row 1);
/// - a pattern that cannot compile is `FS.GLOB returns: <pattern>: <the
///   crate's error>`, its position counted in the whole operand.
///
/// `""` answers `[ ]`.
fn fs_glob(vm: &mut dyn Vm) -> Result<(), Error> {
    shallow(vm, GLOB, 1)?;
    let pattern = string(vm, GLOB, 1, "pattern")?;
    if pattern.is_empty() {
        vm.push(BundValue::list(Vec::new()));
        return Ok(());
    }
    let parts = compile(&pattern)?;
    let start = if pattern.starts_with('/') {
        Node {
            shown: "/".to_owned(),
            sys: PathBuf::from("/"),
        }
    } else {
        Node {
            shown: String::new(),
            sys: vm.context().resolve(Path::new(".")).into_owned(),
        }
    };
    let mut walk = Walk {
        parts,
        dirs_only: pattern.ends_with('/'),
        found: Vec::new(),
    };
    walk.from(start, 0)?;
    let mut found = walk.found;
    found.sort_by(|a, b| a.split('/').cmp(b.split('/')));
    found.dedup();
    vm.push(BundValue::list(
        found.into_iter().map(BundValue::str).collect(),
    ));
    Ok(())
}

// ---------------------------------------------------------------------------
// Registration
// ---------------------------------------------------------------------------

/// The words, their `--noio` GROUP, and their effects (§S6's table), as
/// `register` binds them. An empty GROUP is never stubbed (R8).
pub(crate) const WORDS: &[(&str, &str, u8, u8)] = &[
    ("fs.list", "FS", 1, 1),
    ("fs.glob", "FS", 1, 1),
    ("fs.stat", "FS", 1, 1),
    ("fs.exists", "FS", 1, 1),
    ("fs.is_dir", "FS", 1, 1),
    ("fs.mkdir", "FS", 1, 0),
    ("fs.rmdir", "FS", 1, 0),
    ("fs.touch", "FS", 1, 0),
    ("file.read", "FILE", 1, 1),
    ("file.append", "FILE", 2, 0),
    ("fs.symlink", "FS", 2, 0),
    ("fs.readlink", "FS", 1, 1),
    ("fs.realpath", "FS", 1, 1),
    ("fs.chmod", "FS", 2, 0),
    ("fs.tempdir", "FS", 0, 1),
    ("system.path.join", "", 1, 1),
    ("system.path.parent", "", 1, 1),
    ("system.path.ext", "", 1, 1),
    ("system.path.expand", "SYSTEM.PATH", 1, 1),
];

fn function(name: &str) -> Option<bund2_api::NativeFn> {
    Some(match name {
        "fs.list" => fs_list,
        "fs.glob" => fs_glob,
        "fs.stat" => fs_stat,
        "fs.exists" => fs_exists,
        "fs.is_dir" => fs_is_dir,
        "fs.mkdir" => fs_mkdir,
        "fs.rmdir" => fs_rmdir,
        "fs.touch" => fs_touch,
        "file.read" => file_read,
        "file.append" => file_append,
        "fs.symlink" => fs_symlink,
        "fs.readlink" => fs_readlink,
        "fs.realpath" => fs_realpath,
        "fs.chmod" => fs_chmod,
        "fs.tempdir" => fs_tempdir,
        "system.path.join" => path_join,
        "system.path.parent" => path_parent,
        "system.path.ext" => path_ext,
        "system.path.expand" => path_expand,
        _ => return None,
    })
}

pub fn register(r: &mut Registry, opts: &HostOptions) {
    for &(name, group, consumes, produces) in WORDS {
        let e = StackEffect::fixed(consumes, produces);
        let f: bund2_api::NativeFn = if opts.noio && !group.is_empty() {
            // §S4, R24: the namespace in capitals, at any depth.
            match group {
                "FS" => |_vm| Err(Error("bund FS functions disabled with --noio".into())),
                "FILE" => |_vm| Err(Error("bund FILE functions disabled with --noio".into())),
                _ => |_vm| {
                    Err(Error(
                        "bund SYSTEM.PATH functions disabled with --noio".into(),
                    ))
                },
            }
        } else if let Some(f) = function(name) {
            f
        } else {
            continue;
        };
        r.register_native(name, f, e, WordKind::Sync);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bund2_interp::Interp;
    use std::os::unix::fs::PermissionsExt;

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

    fn s(x: &str) -> BundValue {
        BundValue::str(x)
    }

    /// Push `args`, bottom first, run `word`, and answer what it left, or
    /// `None` when it left nothing.
    fn call(i: &mut Interp, args: Vec<BundValue>, word: &str) -> Result<Option<BundValue>, String> {
        let depth = Vm::depth(i);
        for a in args {
            Vm::push(i, a);
        }
        run(i, word)?;
        Ok(if Vm::depth(i) > depth {
            Vm::pull(i)
        } else {
            None
        })
    }

    fn one(i: &mut Interp, args: Vec<BundValue>, word: &str) -> BundValue {
        match call(i, args, word) {
            Ok(Some(v)) => v,
            other => panic!("{word}: {other:?}"),
        }
    }

    fn refused(i: &mut Interp, args: Vec<BundValue>, word: &str) -> String {
        match call(i, args, word) {
            Err(e) => e
                .split_once("returned error: ")
                .map_or(e.clone(), |(_, t)| t.to_owned()),
            Ok(v) => panic!("{word} answered {v:?}"),
        }
    }

    fn text(v: &BundValue) -> String {
        v.as_str().unwrap_or_default()
    }

    fn strs(v: &BundValue) -> Vec<String> {
        v.as_list()
            .unwrap_or_default()
            .iter()
            .map(|x| x.as_str().unwrap_or_default())
            .collect()
    }

    fn truth(v: &BundValue) -> bool {
        matches!(v, BundValue::Bool(true, _))
    }

    fn glob(i: &mut Interp, pattern: &str) -> Vec<String> {
        strs(&one(i, vec![s(pattern)], "fs.glob"))
    }

    /// A scratch directory and its canonical path, which `fs.cd` stores.
    fn scratch(name: &str) -> (PathBuf, String) {
        let d = std::env::temp_dir().join(format!("bund2-files-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let canon = std::fs::canonicalize(&d).unwrap();
        (d, canon.to_str().unwrap().to_string())
    }

    fn cd(i: &mut Interp, dir: &str) {
        call(i, vec![s(dir)], "fs.cd").unwrap();
    }

    fn touch(p: &Path, body: &str) {
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(p, body).unwrap();
    }

    /// Criterion 14's tree: `a.txt`, `.hidden.txt`, `sub/a.txt`,
    /// `sub/deep/b.txt`, `a/b/x`, `br[1]/in.txt`, `br1/decoy.txt`, and
    /// `d/up`, a link to `..`.
    fn tree(root: &Path, hidden: bool) {
        for f in [
            "a.txt",
            "sub/a.txt",
            "sub/deep/b.txt",
            "a/b/x",
            "br[1]/in.txt",
            "br1/decoy.txt",
        ] {
            touch(&root.join(f), f);
        }
        if hidden {
            touch(&root.join(".hidden.txt"), "h");
        }
        std::fs::create_dir_all(root.join("d")).unwrap();
        std::os::unix::fs::symlink("..", root.join("d/up")).unwrap();
    }

    /// Restores a directory's mode when the test ends, failing or not, before
    /// the scratch directory is removed.
    struct Mode(PathBuf);
    impl Drop for Mode {
        fn drop(&mut self) {
            let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o755));
        }
    }

    /// Criterion 2: each word's declared effect is §S6's table's, and one
    /// value short it says the shallow-stack text and leaves the stack.
    #[test]
    fn each_word_has_its_effect_and_refuses_a_shallow_stack() {
        let i = plain();
        assert_eq!(WORDS.len(), 19);
        for &(name, _, consumes, produces) in WORDS {
            let e = i.registry.effect_of(name).unwrap();
            assert_eq!(e, StackEffect::fixed(consumes, produces), "{name}");
            if consumes == 0 {
                continue;
            }
            let mut i = plain();
            let pre: String = (1..consumes).map(|_| "\"x\" ").collect();
            let err = run(&mut i, &format!("{pre}{name}")).unwrap_err();
            let want = format!("Stack is too shallow for inline {}", name.to_uppercase());
            assert!(err.ends_with(&want), "{name}: {err}");
            assert_eq!(Vm::depth(&i), usize::from(consumes - 1), "{name}");
        }
        // Criterion 15's three, by name: the value is still there.
        let mut i = plain();
        for w in ["file.append", "fs.symlink"] {
            let err = run(&mut i, &format!("\"x\" {w}")).unwrap_err();
            assert!(
                err.ends_with(&format!(
                    "Stack is too shallow for inline {}",
                    w.to_uppercase()
                )),
                "{err}"
            );
            assert_eq!(text(&Vm::pull(&mut i).unwrap()), "x");
        }
    }

    /// Criteria 2 and 12: under `--noio` every word but the three lexical
    /// ones is a stub with its namespace's text, on an empty stack; the three
    /// still answer (R8). Nothing here is stubbed under `--noexec` (§S4).
    #[test]
    fn under_noio_the_words_are_stubs_but_the_lexical_three() {
        let mut i = interp(HostOptions {
            noio: true,
            ..HostOptions::default()
        });
        let mut ungated = Vec::new();
        for &(name, group, _, _) in WORDS {
            if group.is_empty() {
                ungated.push(name);
                continue;
            }
            let err = run(&mut i, name).unwrap_err();
            assert!(
                err.ends_with(&format!("bund {group} functions disabled with --noio")),
                "{name}: {err}"
            );
            assert_eq!(Vm::depth(&i), 0, "{name}");
        }
        assert_eq!(
            ungated,
            ["system.path.join", "system.path.parent", "system.path.ext"]
        );
        assert_eq!(
            text(&one(&mut i, vec![s("a/b.txt")], "system.path.ext")),
            "txt"
        );
        let mut i = interp(HostOptions {
            noexec: true,
            ..HostOptions::default()
        });
        assert!(truth(&one(&mut i, vec![s("/")], "fs.is_dir")));
    }

    #[test]
    fn fs_list_answers_names_in_byte_order_hidden_ones_included() {
        let (d, canon) = scratch("list");
        for f in ["b.txt", "B.md", ".dot", "a/x"] {
            touch(&d.join(f), "");
        }
        let mut i = plain();
        let all = strs(&one(&mut i, vec![s(&canon)], "fs.list"));
        assert_eq!(all, [".dot", "B.md", "a", "b.txt"]);
        // After `fs.cd`, a relative operand resolves there.
        cd(&mut i, &canon);
        assert_eq!(strs(&one(&mut i, vec![s("a")], "fs.list")), ["x"]);
        let err = refused(&mut i, vec![s("nope")], "fs.list");
        assert!(err.starts_with("FS.LIST returns: nope: "), "{err}");
        let err = refused(&mut i, vec![s("b.txt")], "fs.list");
        assert!(err.starts_with("FS.LIST returns: b.txt: "), "{err}");
        let err = refused(&mut i, vec![s("")], "fs.list");
        assert!(err.starts_with("FS.LIST returns: : "), "{err}");
        let err = refused(&mut i, vec![BundValue::int(5)], "fs.list");
        assert_eq!(err, "FS.LIST returns: the path is INTEGER, not a STRING");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn fs_stat_describes_a_link_without_following_it() {
        let (d, canon) = scratch("stat");
        touch(&d.join("f"), "hello");
        std::fs::set_permissions(d.join("f"), std::fs::Permissions::from_mode(0o640)).unwrap();
        std::fs::create_dir(d.join("dir")).unwrap();
        std::os::unix::fs::symlink("nowhere", d.join("link")).unwrap();
        let _sock = std::os::unix::net::UnixListener::bind(d.join("sock")).unwrap();
        let mut i = plain();
        cd(&mut i, &canon);
        let get = |v: &BundValue, k: &str| v.as_map().and_then(|m| m.get(k).cloned()).unwrap();
        let f = one(&mut i, vec![s("f")], "fs.stat");
        assert_eq!(text(&get(&f, "kind")), "file");
        assert_eq!(get(&f, "size").as_int(), Some(5));
        assert_eq!(get(&f, "mode").as_int(), Some(0o640));
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let now = i64::try_from(now).unwrap();
        let modified = get(&f, "modified").as_int().unwrap();
        assert!((now - 60..=now + 1).contains(&modified), "{modified} {now}");
        assert_eq!(f.as_map().unwrap().len(), 4);
        assert_eq!(
            text(&get(&one(&mut i, vec![s("dir")], "fs.stat"), "kind")),
            "dir"
        );
        assert_eq!(
            text(&get(&one(&mut i, vec![s("link")], "fs.stat"), "kind")),
            "symlink"
        );
        assert_eq!(
            text(&get(&one(&mut i, vec![s("sock")], "fs.stat"), "kind")),
            "other"
        );
        let err = refused(&mut i, vec![s("nope")], "fs.stat");
        assert!(
            err.starts_with("FS.STAT returns: nope: No such file or directory"),
            "{err}"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn fs_exists_and_is_dir_follow_links() {
        let (d, canon) = scratch("exists");
        touch(&d.join("f"), "");
        std::fs::create_dir(d.join("dir")).unwrap();
        std::os::unix::fs::symlink("dir", d.join("to-dir")).unwrap();
        std::os::unix::fs::symlink("nowhere", d.join("broken")).unwrap();
        let mut i = plain();
        cd(&mut i, &canon);
        for (p, exists, dir) in [
            ("f", true, false),
            ("dir", true, true),
            ("to-dir", true, true),
            ("broken", false, false),
            ("nope", false, false),
            ("", false, false),
        ] {
            assert_eq!(truth(&one(&mut i, vec![s(p)], "fs.exists")), exists, "{p}");
            assert_eq!(truth(&one(&mut i, vec![s(p)], "fs.is_dir")), dir, "{p}");
        }
        // §S6: a wrong-case name exists where the volume says so; the test
        // asks the volume rather than assume it.
        touch(&d.join("CaseProbe.txt"), "");
        let folds = d.join("caseprobe.txt").exists();
        assert_eq!(
            truth(&one(&mut i, vec![s("caseprobe.txt")], "fs.exists")),
            folds
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn fs_mkdir_rmdir_and_touch() {
        let (d, canon) = scratch("mkdir");
        let mut i = plain();
        cd(&mut i, &canon);
        call(&mut i, vec![s("x/y/z")], "fs.mkdir").unwrap();
        assert!(d.join("x/y/z").is_dir());
        // An existing directory is not an error.
        call(&mut i, vec![s("x/y/z")], "fs.mkdir").unwrap();
        touch(&d.join("file"), "");
        let err = refused(&mut i, vec![s("file")], "fs.mkdir");
        assert!(err.starts_with("FS.MKDIR returns: file: "), "{err}");
        // Only an empty directory is removed.
        let err = refused(&mut i, vec![s("x/y")], "fs.rmdir");
        assert!(err.starts_with("FS.RMDIR returns: x/y: "), "{err}");
        call(&mut i, vec![s("x/y/z")], "fs.rmdir").unwrap();
        assert!(!d.join("x/y/z").exists());
        let err = refused(&mut i, vec![s("nope")], "fs.rmdir");
        assert!(
            err.starts_with("FS.RMDIR returns: nope: No such file"),
            "{err}"
        );
        // `fs.touch` creates, and otherwise moves the time to now.
        call(&mut i, vec![s("new.txt")], "fs.touch").unwrap();
        assert_eq!(std::fs::read(d.join("new.txt")).unwrap(), b"");
        let old = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
        for p in ["file", "x"] {
            std::fs::File::open(d.join(p))
                .unwrap()
                .set_modified(old)
                .unwrap();
            call(&mut i, vec![s(p)], "fs.touch").unwrap();
            let m = std::fs::metadata(d.join(p)).unwrap().modified().unwrap();
            assert!(m > old + std::time::Duration::from_secs(1_000_000), "{p}");
        }
        let err = refused(&mut i, vec![s("nope/new.txt")], "fs.touch");
        assert!(err.starts_with("FS.TOUCH returns: nope/new.txt: "), "{err}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn file_read_and_append() {
        let (d, canon) = scratch("read");
        let mut i = plain();
        cd(&mut i, &canon);
        call(&mut i, vec![s("one "), s("log.txt")], "file.append").unwrap();
        call(&mut i, vec![s("two"), s("log.txt")], "file.append").unwrap();
        assert_eq!(Vm::depth(&i), 0);
        assert_eq!(
            text(&one(&mut i, vec![s("log.txt")], "file.read")),
            "one two"
        );
        std::fs::write(d.join("bin"), [0xff, 0xfe]).unwrap();
        let err = refused(&mut i, vec![s("bin")], "file.read");
        assert_eq!(err, "FILE.READ returns: bin is not UTF-8");
        let err = refused(&mut i, vec![s("nope")], "file.read");
        assert!(
            err.starts_with("FILE.READ returns: nope: No such file"),
            "{err}"
        );
        let err = refused(&mut i, vec![s("x"), BundValue::int(1)], "file.append");
        assert_eq!(
            err,
            "FILE.APPEND returns: the name is INTEGER, not a STRING"
        );
        let err = refused(&mut i, vec![BundValue::int(1), s("log.txt")], "file.append");
        assert_eq!(
            err,
            "FILE.APPEND returns: the text is INTEGER, not a STRING"
        );
        let err = refused(&mut i, vec![s("x"), s("nope/f")], "file.append");
        assert!(err.starts_with("FILE.APPEND returns: nope/f: "), "{err}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn symlink_readlink_and_realpath() {
        let (d, canon) = scratch("links");
        touch(&d.join("sub/a.txt"), "");
        let mut i = plain();
        cd(&mut i, &canon);
        // The target is stored as given, the link's path resolves.
        call(&mut i, vec![s("a.txt"), s("sub/link")], "fs.symlink").unwrap();
        assert_eq!(
            std::fs::read_link(d.join("sub/link")).unwrap(),
            Path::new("a.txt")
        );
        assert_eq!(
            text(&one(&mut i, vec![s("sub/link")], "fs.readlink")),
            "a.txt"
        );
        assert_eq!(
            text(&one(&mut i, vec![s("sub/link")], "fs.realpath")),
            format!("{canon}/sub/a.txt")
        );
        assert_eq!(text(&one(&mut i, vec![s(".")], "fs.realpath")), canon);
        let err = refused(&mut i, vec![s("x"), s("sub/link")], "fs.symlink");
        assert!(
            err.starts_with("FS.SYMLINK returns: sub/link: File exists"),
            "{err}"
        );
        let err = refused(&mut i, vec![s("sub/a.txt")], "fs.readlink");
        assert!(err.starts_with("FS.READLINK returns: sub/a.txt: "), "{err}");
        let err = refused(&mut i, vec![s("nope")], "fs.realpath");
        assert!(
            err.starts_with("FS.REALPATH returns: nope: No such file"),
            "{err}"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn fs_chmod_takes_an_integer_or_octal_digits() {
        let (d, canon) = scratch("chmod");
        touch(&d.join("f"), "");
        let mode = || std::fs::metadata(d.join("f")).unwrap().permissions().mode() & 0o7777;
        let mut i = plain();
        cd(&mut i, &canon);
        call(&mut i, vec![s("f"), BundValue::int(0o600)], "fs.chmod").unwrap();
        assert_eq!(mode(), 0o600);
        call(&mut i, vec![s("f"), s("755")], "fs.chmod").unwrap();
        assert_eq!(mode(), 0o755);
        call(&mut i, vec![s("f"), s("0640")], "fs.chmod").unwrap();
        assert_eq!(mode(), 0o640);
        for (m, want) in [
            (s("8"), "mode 8 is not one to four octal digits"),
            (s(""), "mode  is not one to four octal digits"),
            (s("12345"), "mode 12345 is not one to four octal digits"),
            (s("+755"), "mode +755 is not one to four octal digits"),
            (BundValue::int(-1), "mode -1 is not between 0 and 0o7777"),
            (
                BundValue::int(0o10000),
                "mode 4096 is not between 0 and 0o7777",
            ),
            (
                BundValue::float(7.0),
                "the mode is FLOAT, not an INTEGER or a STRING",
            ),
        ] {
            // The mode is checked first, as it is on top.
            let err = refused(&mut i, vec![BundValue::int(1), m], "fs.chmod");
            assert_eq!(err, format!("FS.CHMOD returns: {want}"));
        }
        let err = refused(&mut i, vec![BundValue::int(1), s("644")], "fs.chmod");
        assert_eq!(err, "FS.CHMOD returns: the path is INTEGER, not a STRING");
        let err = refused(&mut i, vec![s("nope"), s("644")], "fs.chmod");
        assert!(
            err.starts_with("FS.CHMOD returns: nope: No such file"),
            "{err}"
        );
        assert_eq!(mode(), 0o640);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Criterion 14's `TMPDIR` cases, on both systems: set, set relative,
    /// unset and empty in the VM's environment.
    #[test]
    fn fs_tempdir_is_private_unpredictable_and_canonical() {
        let (d, canon) = scratch("tempdir");
        let mut i = plain();
        let at = |i: &mut Interp| text(&one(i, vec![], "fs.tempdir"));
        call(&mut i, vec![s("TMPDIR"), s(&canon)], "env.set").unwrap();
        let a = at(&mut i);
        let b = at(&mut i);
        assert_ne!(a, b);
        for t in [&a, &b] {
            let p = Path::new(t);
            assert_eq!(p.parent(), Some(Path::new(&canon)), "{t}");
            assert!(
                p.file_name()
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .starts_with("bund2-")
            );
            assert_eq!(
                std::fs::metadata(p).unwrap().permissions().mode() & 0o777,
                0o700
            );
        }
        // A relative `TMPDIR` resolves in the VM's directory.
        std::fs::create_dir(d.join("rel")).unwrap();
        cd(&mut i, &canon);
        call(&mut i, vec![s("TMPDIR"), s("rel")], "env.set").unwrap();
        let r = at(&mut i);
        assert_eq!(
            Path::new(&r).parent(),
            Some(d.canonicalize().unwrap().join("rel").as_path())
        );
        // Unset, and empty, it is `/tmp`, canonically.
        let tmp = std::fs::canonicalize("/tmp").unwrap();
        for set in ["\"TMPDIR\" env.unset", "\"TMPDIR\" \"\" env.set"] {
            run(&mut i, set).unwrap();
            let t = at(&mut i);
            assert_eq!(Path::new(&t).parent(), Some(tmp.as_path()), "{set}");
            let _ = std::fs::remove_dir(&t);
        }
        call(&mut i, vec![s("TMPDIR"), s("nope")], "env.set").unwrap();
        let err = refused(&mut i, vec![], "fs.tempdir");
        assert!(
            err.starts_with("FS.TEMPDIR returns: nope: No such file"),
            "{err}"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_path_words() {
        let mut i = plain();
        let list = |xs: &[&str]| BundValue::list(xs.iter().map(|x| s(x)).collect());
        for (xs, want) in [
            (&["a", "b", "c.txt"][..], "a/b/c.txt"),
            (&["/usr", "bin"][..], "/usr/bin"),
            (&["a", "/abs", "x"][..], "/abs/x"),
            (&["a/", "b"][..], "a/b"),
            (&[][..], ""),
        ] {
            assert_eq!(text(&one(&mut i, vec![list(xs)], "system.path.join")), want);
        }
        let err = refused(&mut i, vec![s("a")], "system.path.join");
        assert_eq!(
            err,
            "SYSTEM.PATH.JOIN returns: the operand is STRING, not a LIST"
        );
        let mixed = BundValue::list(vec![s("a"), BundValue::int(2)]);
        let err = refused(&mut i, vec![mixed], "system.path.join");
        assert_eq!(
            err,
            "SYSTEM.PATH.JOIN returns: element 2 is INTEGER, not a STRING"
        );
        for (p, parent, ext) in [
            ("a/b.txt", "a", "txt"),
            ("a", "", ""),
            ("/", "", ""),
            ("/a", "/", ""),
            ("", "", ""),
            (".bashrc", "", ""),
            ("x/a.tar.gz", "x", "gz"),
        ] {
            assert_eq!(
                text(&one(&mut i, vec![s(p)], "system.path.parent")),
                parent,
                "{p}"
            );
            assert_eq!(
                text(&one(&mut i, vec![s(p)], "system.path.ext")),
                ext,
                "{p}"
            );
        }
        call(&mut i, vec![s("HOME"), s("/home/u")], "env.set").unwrap();
        for (p, want) in [
            ("~", "/home/u"),
            ("~/x/y", "/home/u/x/y"),
            ("~user/x", "~user/x"),
            ("a/~", "a/~"),
            ("$HOME", "$HOME"),
        ] {
            assert_eq!(
                text(&one(&mut i, vec![s(p)], "system.path.expand")),
                want,
                "{p}"
            );
        }
        run(&mut i, "\"HOME\" env.unset").unwrap();
        assert_eq!(text(&one(&mut i, vec![s("x")], "system.path.expand")), "x");
        let err = refused(&mut i, vec![s("~/x")], "system.path.expand");
        assert_eq!(err, "SYSTEM.PATH.EXPAND returns: HOME is not set");
    }

    /// Criterion 14 over its tree, after `fs.cd` into it (the "before" half
    /// is a CLI test, A9).
    #[test]
    fn fs_glob_over_the_tree() {
        let (d, canon) = scratch("glob");
        tree(&d, true);
        let mut i = plain();
        cd(&mut i, &canon);
        for (pattern, want) in [
            ("*.txt", &["a.txt"][..]),
            (".*.txt", &[".hidden.txt"][..]),
            ("./sub/*.txt", &["./sub/a.txt"][..]),
            ("sub*/a.txt", &["sub/a.txt"][..]),
            ("sub/../*.txt", &["sub/../a.txt"][..]),
            ("sub/./*.txt", &["sub/./a.txt"][..]),
            ("sub//a.txt", &["sub/a.txt"][..]),
            ("br[[]1[]]/*.txt", &["br[1]/in.txt"][..]),
            (".*", &[".hidden.txt"][..]),
            ("nope/*.txt", &[][..]),
            ("a.txt/*", &[][..]),
            ("**/a.txt", &["a.txt", "sub/a.txt"][..]),
            ("d/**", &["d/up"][..]),
            ("d/up/*.txt", &["d/up/a.txt"][..]),
            ("sub/**", &["sub/deep"][..]),
            ("a/**/**/x", &["a/b/x"][..]),
            ("sub//", &["sub"][..]),
            ("*/", &["a", "br1", "br[1]", "d", "sub"][..]),
            ("/", &["/"][..]),
            (".", &["."][..]),
            ("./", &["."][..]),
            ("..", &[".."][..]),
            ("", &[][..]),
            ("a.txt", &["a.txt"][..]),
            (
                "*/*.txt",
                &["br1/decoy.txt", "br[1]/in.txt", "sub/a.txt"][..],
            ),
        ] {
            assert_eq!(glob(&mut i, pattern), want, "{pattern}");
        }
        // An absolute pattern answers absolute paths.
        assert_eq!(
            glob(&mut i, &format!("{canon}/sub/*.txt")),
            [format!("{canon}/sub/a.txt")]
        );
        cd(&mut i, "br[1]");
        assert_eq!(glob(&mut i, "*.txt"), ["in.txt"]);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// D311 row 1: every name is compared byte for byte, so the volume's
    /// case-folding and normal forms do not reach `fs.glob`.
    #[test]
    fn fs_glob_matches_names_exactly() {
        let (d, canon) = scratch("glob-exact");
        touch(&d.join("sub/a.txt"), "");
        touch(&d.join("a.txt"), "");
        touch(&d.join("cafe\u{301}/a.txt"), "");
        let mut i = plain();
        cd(&mut i, &canon);
        if d.join("SUB").exists() {
            assert_eq!(glob(&mut i, "SUB/*.txt"), Vec::<String>::new());
            assert_eq!(glob(&mut i, "A.TXT"), Vec::<String>::new());
        } else {
            eprintln!("skipped: {} is a case-sensitive volume", d.display());
        }
        // An NFC literal does not find an NFD directory, on APFS too.
        assert_eq!(glob(&mut i, "caf\u{e9}/*.txt"), Vec::<String>::new());
        assert_eq!(glob(&mut i, "cafe\u{301}/*.txt"), ["cafe\u{301}/a.txt"]);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn fs_glob_refuses_a_pattern_that_cannot_compile() {
        let mut i = plain();
        for (pattern, at) in [("x/a[/]b", 3), ("\u{e9}/a[/]b", 3), ("\u{e9}/a[", 3)] {
            let err = refused(&mut i, vec![s(pattern)], "fs.glob");
            assert_eq!(
                err,
                format!(
                    "FS.GLOB returns: {pattern}: Pattern syntax error near position {at}: \
                     invalid range pattern"
                )
            );
        }
        let err = refused(&mut i, vec![s("a**")], "fs.glob");
        assert!(
            err.starts_with("FS.GLOB returns: a**: Pattern syntax error"),
            "{err}"
        );
    }

    /// D312's `metadata` ruling, each case in a directory of its own.
    #[test]
    fn fs_glob_refuses_what_it_cannot_read() {
        let (d, canon) = scratch("glob-meta");
        let mut i = plain();
        cd(&mut i, &canon);
        // `locked/` at mode 0644 holding `sub/`: it lists, and `sub` cannot
        // be described.
        std::fs::create_dir_all(d.join("one/locked/sub")).unwrap();
        std::fs::set_permissions(d.join("one/locked"), std::fs::Permissions::from_mode(0o644))
            .unwrap();
        let guard1 = Mode(d.join("one/locked"));
        cd(&mut i, &format!("{canon}/one"));
        if std::fs::metadata(d.join("one/locked/sub")).is_ok() {
            eprintln!("skipped: locked/sub can be described here (root?)");
        } else {
            let err = refused(&mut i, vec![s("locked/*/x")], "fs.glob");
            assert_eq!(
                err,
                "FS.GLOB returns: locked/sub: Permission denied (os error 13)"
            );
        }
        // An unreadable directory (A17).
        std::fs::create_dir_all(d.join("two/u")).unwrap();
        std::fs::set_permissions(d.join("two/u"), std::fs::Permissions::from_mode(0o000)).unwrap();
        let guard2 = Mode(d.join("two/u"));
        cd(&mut i, &format!("{canon}/two"));
        if std::fs::read_dir(d.join("two/u")).is_ok() {
            eprintln!("skipped: a mode-000 directory is readable here (root?)");
        } else {
            let err = refused(&mut i, vec![s("u/*")], "fs.glob");
            assert_eq!(err, "FS.GLOB returns: u: Permission denied (os error 13)");
        }
        // A self-link.
        std::fs::create_dir_all(d.join("three")).unwrap();
        std::os::unix::fs::symlink("loop", d.join("three/loop")).unwrap();
        cd(&mut i, &format!("{canon}/three"));
        let eloop = std::fs::metadata(d.join("three/loop"))
            .unwrap_err()
            .to_string();
        for pattern in ["*/x", "**", "**/"] {
            let err = refused(&mut i, vec![s(pattern)], "fs.glob");
            assert_eq!(err, format!("FS.GLOB returns: loop: {eloop}"), "{pattern}");
        }
        assert_eq!(glob(&mut i, "*"), ["loop"]);
        // With `a.txt` beside it, a non-final `**` passes the link over.
        std::fs::create_dir_all(d.join("four")).unwrap();
        std::os::unix::fs::symlink("loop", d.join("four/loop")).unwrap();
        touch(&d.join("four/a.txt"), "");
        cd(&mut i, &format!("{canon}/four"));
        assert_eq!(glob(&mut i, "**/a.txt"), ["a.txt"]);
        drop((guard1, guard2));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// After `fs.cd` into a directory the program then removes, the start is
    /// missing, so everything answers `[ ]`.
    #[test]
    fn fs_glob_after_fs_cd_into_a_removed_directory() {
        let (d, canon) = scratch("glob-gone");
        std::fs::create_dir(d.join("gone")).unwrap();
        let mut i = plain();
        cd(&mut i, &format!("{canon}/gone"));
        std::fs::remove_dir(d.join("gone")).unwrap();
        for pattern in ["*", "./", ".", ".."] {
            assert_eq!(glob(&mut i, pattern), Vec::<String>::new(), "{pattern}");
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Criterion 14: over the tree without `.hidden.txt`, `fs.glob` answers
    /// what `glob::glob` answers, a leading `./` aside (A16). `glob::glob`
    /// reads the process's directory, so the test binary runs this test
    /// again as a child in the tree, and the child compares.
    #[test]
    fn fs_glob_agrees_with_the_glob_crate() {
        const CHILD: &str = "BUND2_FILES_GLOB_CHILD";
        const PATTERNS: [&str; 12] = [
            "*",
            "*.txt",
            "*/*",
            "*/*.txt",
            "sub/*.txt",
            "sub*/a.txt",
            "br[[]1[]]/*.txt",
            "a/?/x",
            "sub/deep/*",
            "./sub/*.txt",
            "sub/../*.txt",
            "[ab]*",
        ];
        if std::env::var_os(CHILD).is_some() {
            let mut i = plain();
            for p in PATTERNS {
                let crate_says: Vec<String> = ::glob::glob(p)
                    .unwrap()
                    .map(|r| r.unwrap().to_str().unwrap().to_owned())
                    .collect();
                let mut ours: Vec<String> = glob(&mut i, p)
                    .into_iter()
                    .map(|x| x.strip_prefix("./").map(str::to_owned).unwrap_or(x))
                    .collect();
                ours.sort();
                let mut theirs = crate_says;
                theirs.sort();
                assert_eq!(ours, theirs, "{p}");
            }
            return;
        }
        let (d, _) = scratch("glob-crate");
        tree(&d, false);
        let name = module_path!()
            .split("::")
            .skip(1)
            .chain(["fs_glob_agrees_with_the_glob_crate"])
            .collect::<Vec<_>>()
            .join("::");
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &name])
            .current_dir(&d)
            .env(CHILD, "1")
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(
            out.status.success() && stdout.contains("test result: ok. 1 passed;"),
            "{stdout}\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// R20 on Linux, where a name need not be UTF-8 (§S6, D312 row 1).
    #[cfg(target_os = "linux")]
    #[test]
    fn a_name_that_is_not_utf8_is_refused_where_an_answer_could_be_lost() {
        use std::os::unix::ffi::OsStrExt;
        let bad = |p: &Path, name: &[u8]| p.join(OsStr::from_bytes(name));
        let (d, canon) = scratch("glob-utf8");
        let mut i = plain();
        // `fs.list`.
        std::fs::create_dir(d.join("l")).unwrap();
        touch(&bad(&d.join("l"), b"bad\xff.txt"), "");
        cd(&mut i, &canon);
        let err = refused(&mut i, vec![s("l")], "fs.list");
        assert_eq!(err, "FS.LIST returns: a name in l is not UTF-8");
        // A literal passes over a non-UTF-8 sibling; `*` is refused.
        std::fs::create_dir(d.join("one")).unwrap();
        touch(&d.join("one/a.txt"), "");
        touch(&bad(&d.join("one"), b"bad\xff.txt"), "");
        cd(&mut i, &format!("{canon}/one"));
        assert_eq!(glob(&mut i, "a.txt"), ["a.txt"]);
        let err = refused(&mut i, vec![s("*")], "fs.glob");
        assert_eq!(err, "FS.GLOB returns: a name in . is not UTF-8");
        // `**` over a non-UTF-8 link to a directory.
        std::fs::create_dir_all(d.join("two/real")).unwrap();
        std::os::unix::fs::symlink("real", bad(&d.join("two"), b"ln\xff")).unwrap();
        cd(&mut i, &format!("{canon}/two"));
        let err = refused(&mut i, vec![s("**")], "fs.glob");
        assert_eq!(err, "FS.GLOB returns: a name in . is not UTF-8");
        // Beside only a non-UTF-8 dot file, `*` answers; beside only a
        // non-UTF-8 file, `*/x` answers.
        std::fs::create_dir(d.join("three")).unwrap();
        touch(&bad(&d.join("three"), b".h\xff"), "");
        cd(&mut i, &format!("{canon}/three"));
        assert_eq!(glob(&mut i, "*"), Vec::<String>::new());
        std::fs::create_dir(d.join("four")).unwrap();
        touch(&bad(&d.join("four"), b"f\xff"), "");
        cd(&mut i, &format!("{canon}/four"));
        assert_eq!(glob(&mut i, "*/x"), Vec::<String>::new());
        // A non-UTF-8 self-link alone (reading 28).
        std::fs::create_dir(d.join("five")).unwrap();
        std::os::unix::fs::symlink(OsStr::from_bytes(b"l\xff"), bad(&d.join("five"), b"l\xff"))
            .unwrap();
        cd(&mut i, &format!("{canon}/five"));
        let err = refused(&mut i, vec![s("*/x")], "fs.glob");
        assert_eq!(err, "FS.GLOB returns: a name in . is not UTF-8");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Criterion 4: every path word resolves a relative operand in the VM's
    /// directory after `fs.cd`, and echoes it as given.
    #[test]
    fn every_path_word_resolves_after_fs_cd() {
        let (d, canon) = scratch("resolve");
        touch(&d.join("in/a.txt"), "A");
        let mut i = plain();
        cd(&mut i, &canon);
        assert_eq!(strs(&one(&mut i, vec![s("in")], "fs.list")), ["a.txt"]);
        assert_eq!(glob(&mut i, "in/*"), ["in/a.txt"]);
        assert!(
            one(&mut i, vec![s("in/a.txt")], "fs.stat")
                .as_map()
                .is_some()
        );
        assert!(truth(&one(&mut i, vec![s("in/a.txt")], "fs.exists")));
        assert!(truth(&one(&mut i, vec![s("in")], "fs.is_dir")));
        assert_eq!(text(&one(&mut i, vec![s("in/a.txt")], "file.read")), "A");
        call(&mut i, vec![s("B"), s("in/a.txt")], "file.append").unwrap();
        call(&mut i, vec![s("m")], "fs.mkdir").unwrap();
        call(&mut i, vec![s("m/t")], "fs.touch").unwrap();
        call(
            &mut i,
            vec![s("in/a.txt"), BundValue::int(0o600)],
            "fs.chmod",
        )
        .unwrap();
        call(&mut i, vec![s("in/a.txt"), s("ln")], "fs.symlink").unwrap();
        assert_eq!(text(&one(&mut i, vec![s("ln")], "fs.readlink")), "in/a.txt");
        assert_eq!(
            text(&one(&mut i, vec![s("ln")], "fs.realpath")),
            format!("{canon}/in/a.txt")
        );
        assert_eq!(std::fs::read_to_string(d.join("in/a.txt")).unwrap(), "AB");
        assert!(d.join("m/t").is_file());
        std::fs::remove_file(d.join("m/t")).unwrap();
        call(&mut i, vec![s("m")], "fs.rmdir").unwrap();
        assert!(!d.join("m").exists());
        let _ = std::fs::remove_dir_all(&d);
    }
}
