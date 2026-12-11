# RFC-0025: Bund as an operating-system shell

- Status: **Draft**, revision 2 (2026-12-10). Revision 1 (`3d9df19`) was
  reviewed in `docs/rfc/reviews/RFC-0025-review-2026-12-10.md`. Appendix A
  maps each finding to the passage that answers it.
- Depends on: RFC-0004 (effects, `opaque`, `bund2 check`), RFC-0006
  (`--noio`, `--noeval`, the bundle's trailer, §B3a's by-name lists),
  RFC-0007 (VMs on threads, the bus, the process-global row), D249's
  `vm.spawn`.
- Decisions consumed: D21 (no golden holds a Bund2-only word), D36 (errors
  are reported), D37 (no panic), D48 and D55 (`PROMOTABLE.txt`), D52
  (`bund.exit`), D54 (`use` and `url` take URIs), D72 (Bund2's own words),
  D78 and D79 (the restriction flags, "not a sandbox"), D112 (the input
  seam), D132 (`--noio` stubs the fetching words), D173 (the command line's
  colour rule), D249 R7 (what a child VM inherits), D299 Z0 (extend, do not
  redefine).
- **Rulings: D301, Q1–Q9**, **RESOLVED** by the repository owner on
  2026-12-10, every question as recommended. Each dependent passage is
  marked **[Q*n*]**.
- **Rulings: D302, R1–R17**, the choices the draft made that D301 did not
  rule, **RESOLVED** by the repository owner on 2026-12-10, "all as
  recommended", each **A**. Each dependent passage is marked **[R*n*]**.
- **Ruling: D303**, which five words stay ungated under `--noio` (the
  review's B1), **RESOLVED** by the repository owner on 2026-12-10: **A**,
  all five ungated. Marked **[D303]**.
- **Rulings: D304, R18–R27**, revision 2's own readings, **RESOLVED** by
  the repository owner on 2026-12-11, "all as recommended", each **A**.
  Each dependent passage is marked **[R*n*]**.
- Ruling these does not accept the RFC.
- Source: `docs/research/08-os-shell.md`. Its measurements were made on
  `target/release/bund2` 0.61.0, macOS, 2026-12-10. So were this
  revision's.
- Lands on: `development/0.62.0`.
- Reference SHA: `reference/Bund` 21b40b0; `reference/rust_multistack`
  9a97675; `reference/rust_multistackvm` 4605832. Crates read in
  `~/.cargo/registry`, at the locked versions: `duct` 0.13.7,
  `terminal_size` 0.4.4, `smysl-provider` 1.22.0. The Rust standard library
  is the toolchain's, 1.95.0.

## Summary

Bund can already run as a shell: `input*` reads lines, `bund.eval` runs
them, and `system.shell` runs one command. Three things are missing. A
program cannot change directory or touch its environment. It cannot run a
program without a shell, or see that program's exit status and standard
error as values. And it has no way to move data between commands except by
building strings. This RFC adds 40 words in seven milestones:

- **a per-VM working directory and environment [Q7].** It stays exactly
  the process's until the program calls `fs.cd` or `env.set`. After that,
  every word that opens a relative path resolves it there, and every child
  starts there.
- **`proc.*` words [Q5]** that take an argument LIST and answer
  `{status, stdout, stderr}`;
- **the missing filesystem words [Q1]**;
- **pipe stages, a LIST at a time [Q3, Q4]**, with a bound that fails when
  it is hit;
- **decoration [Q8]** that turns colour off where the reporter does;
- **a `--noexec` restriction [Q6]** beside `--noio` and `--noeval`.

`bund_examples/bundsh` is written twice: first on today's words, then on
the new ones. No existing word changes meaning for a program that runs
today **[Z0]**, and `conform` and `coverage` do not move (D72).

## Motivation

Measured on 0.61.0 (research 08 §2, §3):

- **`cd` is impossible.** No word changes directory, and no shipped code in
  the workspace calls `set_current_dir` (§A2). `fs.cwd` only reads the
  directory (`crates/bund2-stdlib/src/host.rs:143-149`). Each
  `system.shell` is its own `/bin/sh`, so `"cd /tmp" sh drop "pwd" sh`
  answers the directory bund2 started in.
- **A program cannot see its environment.** No word reads or sets a
  variable. Bund2 reads several variables for its own purposes (§S2, "What
  reads which environment"), and a program can read none of them.
- **A command's outcome is an error or a string, nothing more.**
  `system.shell` answers standard output, and a non-zero exit is an error
  carrying duct's text (`host.rs:583-622`;
  `reference/Bund/src/stdlib/functions/system/shell.rs:42-52`). Standard
  error goes to the terminal. A program cannot be given standard input.
  The command string is passed unquoted (`host.rs:587-591`), so any
  quoting is the program's to do by hand.
- **A pipe built on the stack reverses order and loses data under a
  bound.** `| … sh lines { noop } loop { … } *loop` hands the consumer the
  lines last first. `ensure_stack_with_capacity` drops a value without a
  word when the stack is full (`crates/bund2-stdlib/src/stack.rs:378-391`;
  `reference/rust_multistack/src/ts_push.rs:54-56`).
- **The console words colour a pipe.** `"ok" console.text.green` writes
  `ESC[38;2;0;255;0m` into a pipe, and so does `display`. The reporter does
  not (D173).

## Current behaviour

This section is the preservation contract. Every behaviour below is kept
exactly for every program that does not call `fs.cd`, `env.set` or
`env.unset`. None of those three exists today, so no program that runs
today can tell the difference (§S2).

### The reading loop

- `input` takes a prompt, reads one line and pushes it trimmed. At Ctrl-C
  or Ctrl-D it pushes nothing (`reference/Bund/src/stdlib/functions/io/input.rs:20-57`,
  the prompt at `:30-38`, the trim at `:44`, end of input at `:46-51`).
- `input*` reads lines in a loop, pushing each one and running a lambda,
  until Ctrl-C or Ctrl-D (`input.rs:76-131`). The prompt is read once,
  before the loop (`:95-103`).
- Bund2 reads through the VM's `Input` (D112,
  `crates/bund2-stdlib/src/terminal.rs:34-60`). Measured: a piped standard
  input is read line by line, which is how `bund_examples/bund_repl/Makefile`'s
  `try` target drives a session.
- The reference's own shell is `bund.prompt { ?try … bund.eval … ! } input*`
  (`reference/Bund/examples/code_snippets/bund_shell.bund:21-30`).

### Running a command

`system.shell`/`sh` and the `.` forms (`host.rs:583-622`, aliases at
`:2167-2168`):

- The string is passed to `/bin/sh -c` unquoted, as the reference does
  (`shell.rs:42`).
- The word answers standard output with **every trailing `\n` and `\r`
  trimmed**, and leading and trailing spaces kept. That is duct's `read()`
  (`duct-0.13.7/src/lib.rs:279-287`; `host.rs:593-596` names the newlines
  only).
- **The command's standard output is always a pipe**, whatever bund2's own
  is: `read()` goes through `reader()`, which starts the expression with
  `stdout_capture()` (`duct-0.13.7/src/lib.rs:351-363`). Standard input and
  standard error are inherited. So `vi` or `less` under `system.shell` gets
  a terminal stdin and a pipe stdout. This answers Q72 from the source.
- A non-zero exit is an error: `SYSTEM.SHELL returns: command ["/bin/sh",
  "-c", "exit 3"] exited with code 3` (`host.rs:598-600`).
- Standard error passes through to the terminal (`host.rs:600-602`).
- The child inherits the process's directory and environment. duct is
  given neither `dir` nor `full_env` (`host.rs:616-618`).
- Measured: after a program removes its own working directory,
  `"echo hi" sh` still answers `hi`, after the shell's `getcwd` warning.
- Under `--noio` the word is a stub: `bund SYSTEM.SHELL functions disabled
  with --noio` (`shell.rs:65-67,77-83`; `host.rs:1987-1988`).

### The working directory and paths

- `fs.cwd` calls `current_dir()` at each call, and fails with
  `FS.CWD returned: <e>` (`reference/Bund/src/stdlib/functions/filesystem/cwd.rs:10-20`;
  `host.rs:143-149`). Measured: after a program removes its own directory,
  `fs.cwd` reports `FS.CWD returned: No such file or directory (os error 2)`.
- **Words that open a relative path against the process's directory.**
  Each passes the operand to the system as it is given:
  - `fs.ls`, `fs.ls.files`, `fs.ls.dir` and their `.` forms. They walk
    recursively and **answer paths rooted at the operand as given**:
    `"sub" fs.ls` answers `[ sub/a.txt ]` (measured), because the answer is
    `entry.path().display()` (`host.rs:192`;
    `reference/Bund/src/stdlib/functions/filesystem/ls.rs:51-66`).
  - `fs.cp`, `fs.mv` and `fs.rm`. Their errors echo the path, for example
    `Path "d/a.txt" exists` (`host.rs:208-278`, the text quoted at
    `:218-219`).
  - `file.write` (`host.rs:280-326`).
  - `filename`, which is lexical and joins a relative path to the working
    directory (`host.rs:328-366`).
  - `fs.is_file` (`host.rs:368-400`).
  - `io.textfile` (`host.rs:402-540`).
  - `csv`, which checks `is_file` when it makes its conditional and stores
    the name as given (`crates/bund2-stdlib/src/data.rs:42-57`, the check at
    `:52`, the text `CSV: csv file not found: {name}` at `:53`). It opens
    the file **when the conditional runs**, in `run_csv` → `read_frame` →
    `from_path` (`:214`, `:156-161`).
  - `sqlite`, the same shape: a check and the stored name at
    `data.rs:283-299`, and the open when it runs, in `run_sqlite`, with a
    second check (`:437-447`).
  - The world words (`crates/bund2-stdlib/src/world.rs:158-262`). These are
    `save`, `load`, `save.aliases`, `save.lambdas`, `load.aliases`,
    `load.lambdas`, `load.stacks`, `save.script`, `load.script`,
    `bootstrap`, `save.model` and `load.model`. `world_file` sanitises the
    name, path separators included, so a world file always lands in the
    working directory (`world.rs:33-48`).
  - `smysl.open` and `smysl.create`, behind the `smysl` feature. They take
    a library root and canonicalise it
    (`crates/bund2-stdlib/src/smysl/words.rs:63-73,100-115`;
    `smysl/handle.rs:78-86`). A spec's `path` in `smysl/text.rs:95-99` is the
    one other relative path the feature opens. `model.rs:67-73` refuses a
    relative config path, so nothing changes there.
- **Words that never open a relative path:**
  - `use` takes a URI (`host.rs:1503-1520`; D54).
  - `bund.eval-file` builds `file://{path}` and refuses a relative path
    (`crates/bund2-stdlib/src/singles.rs:369-413`, the reason at `:371-380`).
  - `file` needs an absolute path for the same reason (`host.rs:1475-1494`).

  All three are unchanged by this RFC.
- `system.path.split` and `system.path.filename` are lexical and ungated
  (`reference/Bund/src/stdlib/functions/system/unixpath.rs:99-111`;
  `host.rs:14-20`).

This list was made by searching `bund2-stdlib`, `bund2-runtime`,
`bund2-interp` and `bund2-cli` for file-opening calls, and following each
call to its word. Criterion 4 keeps it complete with a source scan, not
with a name list.

### Restrictions

- `--noio` and `--noeval` are the reference's flags
  (`reference/Bund/src/cmd/mod.rs:139-146`). Each swaps its group of words
  for stubs at registration (`host.rs:4-11,1955-1995`).
- Under `--noio`, the fetching words are stubs too: `url`, `url.`, `file`
  and `file.` (`host.rs:1991-1994`), and `use`, `use.`, `bund.eval-file`
  and `bund.eval-file.` (`register_noio_fetch_stubs`, `host.rs:1535-1556`;
  D132).
- A bundle records the restrictions as bits, `FLAG_NOIO` and `FLAG_NOEVAL`,
  in `FLAGS_KNOWN`. A runtime refuses a bundle carrying a bit it does not
  know (`crates/bund2-cli/src/bundle.rs:111-121,417-418`).
- **`BUND2_NOIO` and `BUND2_NOEVAL` apply to a bundle only.** They are read
  in `run_carried` (`crates/bund2-cli/src/main.rs:940-950`), where an
  environment variable may add a restriction and never remove one (D78).
  `bund2 script` reads its flags from the command line alone
  (`main.rs:541-545`).
- The literal that applies the floor is written out field by field, so a
  new field must be decided there (`main.rs:942-945`).
- D78 rules that these are word-group switches and must not be called a
  sandbox. RFC-0006 §B3a lists what each flag gates and leaves ungated, by
  name (`docs/rfc/RFC-0006-ahead-of-time-output.md:905-1447`).
- `vm.spawn` is registered as eight instances, one per combination of
  `--noio`, `--noeval` and `--nocolor`, because a native is a plain `fn`
  and cannot read its VM's options. A child inherits all three (D249 R7;
  `crates/bund2-runtime/src/vms.rs:21-24,293-310`).
- SMYSL's provider runs `api_key_cmd` with `std::process::Command`, in the
  process's directory and environment, and reads `api_key_env` with
  `std::env::var` (`smysl-provider-1.22.0/src/map/auth.rs:54,72-85`).
  Under `--noio`, every SMYSL word that touches disk is a stub answering
  SM06 (`crates/bund2-stdlib/src/smysl/words.rs:15-17,26-27`).

### Stacks, lists and the marker

- `|` is an alias of `nodata` (`crates/bund2-stdlib/src/values.rs:824`).
- `fold` stops at a NODATA and consumes it
  (`reference/rust_multistack/src/ts_list.rs:8-24`; `stack.rs:586-605`).
- `*loop` walks the current stack down to a NODATA
  (`crates/bund2-stdlib/src/seq.rs:186-236`).
- `loop` and `map` take a LIST and a lambda (`seq.rs:156-162,274-280`).
- **One-operand LIST → LIST words:** `sort` and `unique`. Measured: `len`
  answers an INTEGER, and `head` and `tail` take a count beneath the LIST:
  `2 [ 3 1 2 ] head` answers `[ 3 1 ]` (`singles.rs:1108-1124`).
- There is no `filter` word.

### Output

- `print`, `println`, `nl` and `space` (`crates/bund2-stdlib/src/console.rs:148-180`).
- `console.text.*`, `console.box`, `console.title` and `console.clear`
  write the reference crate's escapes, unconditionally (D214;
  `crates/bund2-stdlib/src/console_text.rs:1-20`).
- `display` prints a `fmt` conditional through termimad
  (`reference/Bund/src/stdlib/functions/system/display.rs:15-77`;
  `singles.rs:897-912`). Measured: markdown tables render.
- **The reporter's colour rule:**
  - off on a pipe, which the `console` crate detects;
  - off under `--nocolor`, `NO_COLOR` or `BUND2_NOCOLOR`;
  - a variable counts as set unless it is empty or `"0"`.

  This is `bund2-cli`'s (`crates/bund2-cli/src/ui.rs:174-181`, the reading
  at `:177`; D173). The `console` crate is a dependency of `bund2-cli` only.
- Tables in reports are drawn with `comfy-table` (`crates/bund2-stdlib/src/report.rs:5`).
- Words write through `bund2_api::out`, never `println!`
  (`crates/bund2-api/src/out.rs:1-17`), and `out::stdout` is line-buffered
  (`:16-17`).

### The audits a new word meets

In `crates/bund2-stdlib/src/lib.rs`:

- **`ACTS_ON_HOST`** (`:650-675`, rationale `:611-649`) lists the words the
  palette must never run, because they write to the host or start a
  process.
- **The promotable palette** (`:1142-1160`) runs every other fixed-effect
  native against its operand palette. It requires the set that reaches
  `Ok` to equal `tests/golden/PROMOTABLE.txt`. That file is written by
  `BUND2_UPDATE_PROMOTABLE=1 cargo test -p bund2-stdlib promotable` and is
  never edited by hand (its header). RFC-0024 M1 regenerated it for its new
  words (`b3ac428`).
- **`HOST_DECIDED`** (`:1345-1358`) names the natives whose `Ok` depends on
  the host (`system.ipv6`, `system.locale`), so that one file holds for
  every host.
- **`every_reentering_function_is_named`** (`:1831-1870`) names every
  function that runs a lambda: `seq.rs: map_base` and its siblings.
- **`no_fixed_effect_native_runs_a_body`** (`:253-298`).
- **`every_terminal_read_goes_through_the_two_helpers`** (`:315-330`) scans
  the crate's source for reads of standard input.
- **`bund2 check`** has arms for `map` (`check.rs:1298`) and `*loop`
  (`:1364`). An opaque word without an arm ends its walk.

## Design

### S1. What this RFC adds, and the rule it keeps

**Forty words, all Bund2's own** (D72). None of their names is in
`bund2 words` (1350 names on 0.61.0), and a `grep` of
`reference/Bund/src` and `reference/rust_multistackvm/src` finds none of
them quoted (2026-12-10, and again by the first review). Each new word:

- **has a fixed declared effect**, except `filter` and `pipe`, which run
  lambdas and are `opaque` as `map` is;
- **has no `.` workbench form [R1]**;
- **is unit-tested on Linux in CI and on macOS on the owner's machine**, and
  its doc comment says which systems it was measured on **[Q9]**;
- **reports failures as `<NAME> returns: <reason>`**, with the name in
  capitals, as `file.write` does (`host.rs:324`) **[R2]**;
- **never panics** (D37).

No existing word is renamed, removed or given a new meaning **[Q1, Z0]**.

### S2. The VM's working directory and environment **[Q7]**

**A new seam, `bund2_api::os::Context`.** It holds four things:

- `cwd`: `Inherited` or `Moved(PathBuf)`;
- `env`: `Inherited` or `Owned(BTreeMap<OsString, OsString>)`. Ordered by
  bytes, so `env.all` and a child's environment always read in the same
  order **[R19]**;
- `pipe_bound`: §S5's bound;
- `nocolor`: the `--nocolor` flag, so §S7's words can read it **[R26]**.

**It is inherited until the program moves it.** A new context is
`Inherited` on both axes and costs nothing to make: no `current_dir()` and
no `vars_os()`. `fs.cd` makes `cwd` `Moved`. The first `env.set` or
`env.unset` copies `vars_os()` once into `Owned` and edits the copy. This
is what keeps every existing behaviour exact (review B2, M1):

| | `Inherited` (every program today) | `Moved` / `Owned` (after `fs.cd`, `env.set`, `env.unset`) |
|---|---|---|
| A path operand | passed to the system **as given**, as today | **relative**: the system call gets `cwd.join(p)`; every answer and message keeps `p` as given **[R23]**. **Absolute**: as given |
| `fs.cwd` | `current_dir()` at the call, and its error, as today | the moved path. Once it no longer exists, the reference's text from the system's error, `FS.CWD returned: No such file or directory (os error 2)`, as `current_dir()` reports it |
| A child process (`system.shell`, `proc.*`) | no `dir`, no `full_env`: duct and `Command` inherit, as today | `dir(cwd)` and/or `full_env(env)` (duct, `duct-0.13.7/src/lib.rs:763,847`; `Command::current_dir` and `env_clear().envs()`) |
| The colour rule's variables | the process's | the VM's `env` **[R14]** |

**Answers that echo a path.** After `fs.cd`, `"sub" fs.ls` walks
`cwd/sub` and answers `[ sub/a.txt ]`, as it does today in that directory.
The resolved prefix is replaced by the operand as given. Errors that quote
a path quote the operand. The `csv` and `sqlite` conditionals store the
name as given **[R23]**.

**When `csv` and `sqlite` resolve.** They resolve when they *run*, against
the context at that moment, because that is when they open the file today
(`data.rs:156-161,437-447`). Their `is_file` check at creation uses the
context at creation. A program that runs `fs.cd` between making the
conditional and running it gets the second directory's file. That is the
same thing the process's directory would give it.

**The `Vm` trait** gains `fn context(&self) -> &os::Context` and
`fn context_mut(&mut self) -> &mut os::Context`. Both are **required**, as
`cells` is (`crates/bund2-api/src/lib.rs:929-936`). The three implementors
are `Interp` (`crates/bund2-interp/src/lib.rs:2531`), `NoVm`
(`crates/bund2-api/src/lib.rs:2416`) and `Broken`
(`crates/bund2-stdlib/src/kb/bridge.rs:368`). Every `Interp`, whether made
by `Runtime` or by `Interp::new()` (the CLI's `infer` and `check`,
`main.rs:597,664,691,826`, and the tests), starts `Inherited`. So the
palette audit, which builds an `Interp` per run (`lib.rs:555`), copies
nothing.

**Children of the VM.**

- **`vm.spawn`** reads `vm.context()` at the call and sends it with the
  program. On Unix, paths and variables cross as bytes, through
  `OsStrExt`. A child of an `Inherited` parent starts `Inherited`. This
  extends D249 R7 with "the parent's directory and environment, as they
  are when `vm.spawn` runs". The context needs no instance of its own,
  because it is read at the call. Only `--noexec` doubles the instances
  (§S4).
- **`debug.break.if`'s condition VM [R3].** Its child is built by the
  CLI's console from a process-wide `RESTRICTIONS` (`crates/bund2-cli/src/debugger.rs:284-300`),
  through `Console::evaluate_condition(source, operands)`, which is given
  no VM (`crates/bund2-interp/src/debug.rs:190-199`). The method's
  caller, `condition_holds` (`debug.rs:535`), runs inside the interpreter
  and has the context.
  - So `Console` gains a **defaulted** method,
    `evaluate_condition_in(&mut self, source, operands, ctx: &os::Context)`,
    whose default calls `evaluate_condition`, and `condition_holds` calls
    it.
  - The CLI's console implements it and builds the child with the
    context.
  - The existing signature is untouched, so the test console
    (`debug.rs:1267`) and any embedder keep compiling.

**What reads which environment.** These keep reading the **process's**
environment and directory as they do today. `env.set` does not reach them,
and their doc comments will say so:

- `url`, `use` and `file`'s proxy variables (`host.rs:846-860`);
- `BUND_LOG_LEVEL`, read once (`logging.rs:137`);
- `COLUMNS` (`report.rs:79`);
- `BUND2_JIT_THRESHOLD` (`crates/bund2-runtime/src/lib.rs:74`);
- the history file's `XDG_CONFIG_HOME`, `HOME` and `APPDATA`
  (`terminal.rs:180-184`; F10);
- SMYSL's `api_key_env` and `api_key_cmd`, which run in the process's
  directory (`auth.rs:54,72-85`).

The VM's `env` is read by `env.*`, `system.path.expand`, `proc.which`'s
`PATH`, `fs.tempdir`'s `TMPDIR`, §S7's colour rule, and every child
process.

**Why per VM, and not the process.** `set_current_dir` and `set_var` are
process-wide, and `vm.spawn` puts VMs on threads in one process. RFC-0007's
process-global row (`docs/rfc/RFC-0007-concurrency-and-the-two-buses.md:686`)
gains a sentence: the directory and environment a program sees are its
VM's. Bund2 never calls `set_var`, which Rust 2024 marks `unsafe`.

**At start, `PWD` may disagree with `fs.cwd`.** `PWD` is whatever the
parent shell exported, often a logical path, while `fs.cwd` answers the
physical `current_dir()`. They agree after the first `fs.cd`, which sets
both (R4).

**The words** (all gated by `--noio`; effects as `consumes → produces`):

| Word | Effect | Does |
|---|---|---|
| `fs.cd` | 1 → 0 | `"dir" fs.cd`. A relative path resolves against the current `cwd`, or against `current_dir()` while `Inherited`. It requires an existing directory and stores it canonicalised: physical, with links resolved. It also sets `PWD` to the new directory and `OLDPWD` to the old one in the VM's `env`, making `env` `Owned` **[R4]**. A missing directory is `FS.CD returns: <path>: <io error>`. No `~` expansion. |
| `env.get` | 1 → 1 | `"NAME" env.get` answers the value. An unset name is `ENV.GET returns: NAME is not set`. A value that is not UTF-8 is `ENV.GET returns: NAME is not UTF-8` **[R5]**. |
| `env.has` | 1 → 1 | BOOL. |
| `env.set` | 2 → 0 | `"NAME" "value" env.set`: name beneath, value on top, as `set` reads. Refuses a name that is empty or contains `=` or NUL, and a value that contains NUL. |
| `env.unset` | 1 → 0 | Unsetting an absent name is not an error. |
| `env.all` | 0 → 1 | A MAP of every UTF-8 pair. Pairs that are not UTF-8 are left out of the MAP but stay in `env`, so children still receive them unchanged **[R5]**. |
| `env.home` | 0 → 1 | `HOME` from the VM's `env`. `ENV.HOME returns: HOME is not set` when it is unset. |
| `env.user` | 0 → 1 | `USER`, else `LOGNAME`, from the VM's `env`. `ENV.USER returns: neither USER nor LOGNAME is set` when both are unset. |

### S3. Running programs **[Q5]**

`system.shell` is kept exactly (§S2's table, first column). The new words
never pass through a shell: the first element of the LIST is the program,
and the rest are its arguments, each passed as it is.

| Word | Effect | Does |
|---|---|---|
| `proc.run` | 1 → 1 | The operand is a LIST of STRINGs (argv), or a MAP `{argv: LIST, stdin: STRING}`. Runs the program to completion and answers a MAP `{status: INTEGER, stdout: STRING, stderr: STRING}`. A non-zero status is a value, not an error. Standard input is the `stdin` STRING, or empty when none is given. |
| `proc.exec` | 1 → 1 | argv as for `proc.run`. Standard output and error are **inherited**, so `vi` and `less` can draw. Standard input is inherited **only when it is a terminal**, and is empty otherwise **[R22]**. Answers the status as an INTEGER. Before the child starts, Bund2's standard output is flushed through `out`'s handle (`out.rs:16-17`). |
| `proc.which` | 1 → 1 | `"name" proc.which` answers a LIST of the absolute paths of executables of that name on the VM's `PATH`, in `PATH` order. The LIST is empty when there are none, so absence is never an error. A name containing `/` is resolved by §S2's rule, and answers `[ path ]` if it is executable, else `[ ]`. |
| `proc.pid` | 0 → 1 | The process's id. Every VM in the process answers the same. |

**Details [R6]:**

- **`argv[0]` is resolved before the child starts.** The standard library
  leaves a relative program path under `current_dir` ambiguous: "it's
  ambiguous whether it should be interpreted relative to the parent's
  working directory or relative to `current_dir` … platform specific and
  unstable" (`std/src/process.rs:934-938`). So an `argv[0]` containing `/`
  is resolved by §S2's rule, as `proc.which` resolves it. A bare name is
  searched for on the VM's `PATH`: Bund2 searches as `proc.which` does and
  passes the absolute path, rather than relying on how `Command` searches
  ("an OS-defined way", `process.rs:619-625`). After `fs.cd`,
  `[ "./x.sh" ] proc.run` runs the `x.sh` in the VM's directory.
- **Output is kept exactly**: no trimming, unlike `system.shell`. It is
  decoded as UTF-8 with invalid bytes replaced (U+FFFD).
- **A program killed by a signal** answers `status` 128 + N, as shells do,
  plus a `signal: N` key.
- **`stdin` is written from a second thread**, so a program that fills its
  output pipe before it finishes reading cannot deadlock the call.
- **Refusals:**
  - an operand that is not a LIST or MAP;
  - an empty argv;
  - an element that is not a STRING;
  - a program that cannot be found or started, as
    `PROC.RUN returns: <program>: <io error>`.

  Starting is the only failure. An exit status never is.
- **Output is not bounded.** `proc.run` holds all of it in memory, as
  `system.shell` does today. §S5's bound applies between pipe stages, and a
  streaming stage belongs to D301's later "B" milestone.

Background processes (`spawn`, `wait`, `kill`) and job control are out of
scope (§S9).

### S4. `--noexec` **[Q6]**

- **The flag.** `bund2 script --noexec` and `bund2 build --noexec`
  (`parse_args`, `main.rs:541-545` and `:1102-1103`). `HostOptions` gains
  `noexec`, and the floor's literal gains it by name (`main.rs:942-950`).
- **The bundle.** It gains `FLAG_NOEXEC = 1 << 2`, in `FLAGS_KNOWN`, and
  `Inspected.noexec` (`bundle.rs:111-121,511-513`). `bund2 build --inspect`
  prints it in its restrictions line and floor sentence
  (`main.rs:1674-1684,1729`).
  - **Compatibility.** A runtime older than this RFC refuses a bundle with
    the bit set, rather than ignoring it (`bundle.rs:417-418`). A bundle is
    a copy of the binary that built it (`main.rs:1118-1120`), so a
    `--noexec` bundle never runs unrestricted.
- **`BUND2_NOEXEC`** may add the restriction to a **bundle** at start-up
  and never remove it, as `BUND2_NOIO` does, and only there (D78). Under
  `bund2 script` only the flag works.
- **Help.** Both help texts list the flag (`crates/bund2-cli/src/help.rs:19,30,95,109,122-123`),
  and the help test that asserts every flag is listed (`:285-300`) covers
  it.
- **What it stubs, and the texts [R24]:**
  - `proc.run`, `proc.exec`, `proc.which` and `proc.pid`:
    `bund PROC functions disabled with --noexec`;
  - `system.shell` and `system.shell.`:
    `bund SYSTEM.SHELL functions disabled with --noexec`;
  - the SMYSL words `--noio` stubs **[R9]**: `bund SMYSL functions disabled
    with --noexec`.
- **Under both flags**, the `--noio` text is reported **[R7]**.
- **`--noio` [Q6, D303].** It stubs every new word except exactly ten:
  - `system.path.join`, `.parent` and `.ext` **[R8]**;
  - `eprint` and `eprintln` **[R16]**;
  - `string.style`, `console.table`, `filter`, `pipe` and `pipe.bound`
    **[D303]**.

  Each `--noio` stub's GROUP is its namespace in capitals: `FS`, `FILE`,
  `ENV`, `PROC`, `TERM`, and `SYSTEM.PATH` for `system.path.expand`
  **[R24]**.
- **`vm.spawn`** becomes sixteen instances, one per combination of four
  flags, so a child inherits `--noexec` (extending D249 R7).
- **RFC-0006 §B3a is amended** on this RFC's acceptance. Its `--noio`
  list gains the thirty new gated words, by name. A `--noexec` list
  follows, by name. Each list then says what stays ungated, as §B3a does
  today:
  - **Under `--noexec` alone, a program can still fetch and run code**
    (`url`, `use`, `bund.eval-file`), **and read and write files.** It
    cannot start a process through any word.
  - **Under `--noio` alone, no word can start a process either.**
    `system.shell` is under `--noio` already, and `proc.*` are gated by
    `--noio` too [Q6, A inside B]. So `--noexec` is the narrower switch:
    processes off, files on.
- **It is not a sandbox (D78).** `vm.spawn` still starts threads. An
  embedder's natives are not covered. `compile lambda! !` still evaluates
  (D79).

### S5. Pipes, a LIST at a time **[Q3, Q4]**

A **stage** takes one LIST and leaves one. Of today's words, `sort` and
`unique` are stages as they stand. The rest are written as a lambda that
supplies their other operand: `{ 10 swap head }` for the first ten, and
`{ { string.upper } map }` to map. `len` is not a stage, because it
answers an INTEGER. Three words are added:

| Word | Effect | Does |
|---|---|---|
| `filter` | opaque(2) | `[ … ] { pred } filter` keeps the elements for which the lambda leaves `true`, in order. The same operand shape as `map` (`seq.rs:274-280`). A body that leaves anything other than a BOOL is `FILTER returns: the lambda left <type>, not a BOOL`. |
| `pipe` | opaque(2) | `<LIST> [ stage₁ stage₂ … ] pipe` runs each stage with the current LIST on top of the **current stack**. Other stacks and the workbench are not counted. A stage must leave exactly one value more than it found beneath it, and that value must be a LIST: `PIPE returns: stage 2 left no LIST`. A LIST longer than the bound **fails**: `PIPE returns: stage 2 left 120000 values, over the bound of 100000` **[Q4 C]**. The input LIST is checked before stage 1. A stage is a LAMBDA, or a STRING naming a word **[R10]**, which is looked up as a CALL is: a program's own lambda first, then aliases, then natives. An unknown name is `PIPE returns: stage 2: <name> not registered` **[R18]**. |
| `pipe.bound` | 1 → 0 | Sets the VM's bound, a positive INTEGER. Anything else is `PIPE.BOUND returns: the bound must be a positive INTEGER`. The default is 1 048 576 values **[R11]**. It lives in the context, so a `vm.spawn` child inherits it. |

**The order is the LIST's**, so nothing is reversed. A producer is any word
that answers a LIST: `"cmd" sh lines`, `proc.run`'s `stdout` through
`lines`, `fs.list`, `fs.glob`.

**Why count values and not bytes.** A count can be checked at each stage
for the cost of one `len`. A byte measure of a value graph cannot. The
bound guards the pipe's own growth, not the process's memory, and
`proc.run`'s output is unbounded (§S3).

**`bund2 check`.** `filter` gets `map`'s arm (`check.rs:1298`): one LIST
and one lambda in, one LIST out. `pipe` stays opaque, and the walk ends at
it, as at any opaque word whose effect depends on its operands. Both
functions join `every_reentering_function_is_named`.

**Later, and not built here:** D301's Q4 B. That is stages as VMs joined
by bounded bus channels, a writer blocking when its channel is full, and a
streaming producer over a child's output.

`ensure_stack_with_capacity`, `fold`, `*loop` and `|` are unchanged **[Z0]**.

### S6. Filesystem words **[Q1]**

All are gated by `--noio`, except the three lexical path words (§S4). Every
path resolves by §S2's rule and is echoed as given.

**A name that is not UTF-8**, met in a listing or answered by a link, is a
refusal naming the path lossily:
`FS.LIST returns: a name in <dir> is not UTF-8` **[R20]**. `filename`
stays lossy as it is (`host.rs:344-345`).

| Word | Effect | Does |
|---|---|---|
| `fs.list` | 1 → 1 | One directory level: a LIST of entry **names** in byte order, hidden entries included **[R12]**. |
| `fs.glob` | 1 → 1 | A LIST of matching paths, sorted, always case-sensitive. A relative pattern gives relative paths **[R12]**. `glob` becomes a direct dependency of `bund2-stdlib`. It is already in the build, at 0.3.4, through `grok` (`Cargo.lock:2015-2016`). |
| `fs.stat` | 1 → 1 | A MAP `{kind, size, modified, mode}`. `kind` is `"file"`, `"dir"`, `"symlink"` or `"other"`. A link is described, not followed (`symlink_metadata`). `modified` is whole seconds since the Unix epoch. `mode` is the permission bits as an INTEGER **[R13]**. |
| `fs.exists` | 1 → 1 | BOOL. Follows links. |
| `fs.is_dir` | 1 → 1 | BOOL. Follows links. |
| `fs.mkdir` | 1 → 0 | Creates the directory and any missing parents. An existing directory is not an error. |
| `fs.rmdir` | 1 → 0 | Removes an **empty** directory. Recursive removal stays `fs.rm`'s. |
| `fs.touch` | 1 → 0 | Creates the file if it is missing, else sets its modification time to now. |
| `file.read` | 1 → 1 | The whole file as a STRING, from a plain path, relative paths included, unlike `file`. A file that is not UTF-8 is a refusal. |
| `file.append` | 2 → 0 | `"text" "name" file.append`: the operand order of `file.write`, with the name on top (`host.rs:287`). Creates the file if it is missing. |
| `fs.symlink` | 2 → 0 | `"target" "link" fs.symlink`: the link on top, as `file.write`'s name is. |
| `fs.readlink` | 1 → 1 | The link's target as stored. |
| `fs.realpath` | 1 → 1 | Canonical and physical, and the path must exist. `filename` stays lexical. |
| `fs.chmod` | 2 → 0 | `"path" mode fs.chmod`: the mode on top, so that `"path"` reads first. The mode is an INTEGER, or a STRING of octal digits such as `"755"` **[R13, R25]**. |
| `fs.tempdir` | 0 → 1 | Creates a new directory with an unpredictable name and mode `0700`, under the VM's `TMPDIR`, or the OS default when it is unset. Answers its path. It is not removed automatically **[R21]**. |
| `system.path.join` | 1 → 1 | A LIST of STRINGs joined as one path. Lexical and ungated. |
| `system.path.parent` | 1 → 1 | The path without its last component. `""` when there is none. Lexical and ungated. |
| `system.path.ext` | 1 → 1 | The extension without its dot. `""` when there is none. Lexical and ungated. |
| `system.path.expand` | 1 → 1 | A leading `~` or `~/` becomes the VM's `HOME`. Nothing else is expanded. Gated. |

**Where macOS and Linux differ.** Each word's tests pin both:

- APFS is case-insensitive by default, so `fs.exists` on a wrong-case name
  differs, while `fs.glob` stays case-sensitive on both.
- `TMPDIR` is a per-user `/var/folders` path on macOS and usually unset on
  Linux.
- `io.textfile` on a directory already differs (`host.rs:452-456`).

### S7. Decoration **[Q8]**

`console.text.*`, `console.box`, `display` and `io.banner` are unchanged.
The new words follow the reporter's rule (§"Output"). It is reimplemented
in `bund2-stdlib`, because `console` is not a dependency there:

- colour is off when standard output is not a terminal (`std::io::IsTerminal`);
- or when the context's `nocolor` is set **[R26]**;
- or when `NO_COLOR` or `BUND2_NOCOLOR` is set in the VM's `env` **[R14]**,
  where a variable counts as set unless it is empty or `"0"`, as `ui.rs:177`
  reads it.

| Word | Effect | Does |
|---|---|---|
| `string.style` | 2 → 1 | `"text" "bold red" string.style` answers the text wrapped in escapes, or unchanged when colour is off. A style is space-separated names: `bold`, `dim`, `italic`, `underline`, the eight colours, `bright-` forms of each, and `on-` forms for backgrounds. An unknown name is `STRING.STYLE returns: unknown style <name>`. Ungated **[D303]**. |
| `console.table` | 1 → 1 | A LIST of MAPs, or a LIST of LISTs, answered as a STRING **[R15]**, drawn with `comfy-table`. For MAPs the columns are the union of keys in first-seen order. When standard output is a terminal, the table is bounded by its width. Without colour it keeps its borders and drops its escapes. Ungated **[D303]**. |
| `term.is_tty` | 0 → 1 | BOOL: is standard output a terminal. Gated. |
| `term.size` | 0 → 1 | A MAP `{columns, rows}` of **standard output's** terminal, through `terminal_size_of(stdout)`. Not `terminal_size()`, which falls back to stderr and then stdin (`terminal_size-0.4.4/src/unix.rs:4-19`), and whose stdin read the source scan at `lib.rs:315-330` would refuse. Off a terminal it is `TERM.SIZE returns: standard output is not a terminal`. Gated. |
| `eprint`, `eprintln` | 1 → 0 | Write a value's text to standard error through `out::stderr` (`out.rs`). This is the program's own output, as `print`'s is. It is not a diagnostic, which still goes through `Vm::report` (D36). Ungated **[R16]**. |

A prompt that changes per line needs no new word: `bundsh` loops on
`input`, which takes its prompt each time (`input.rs:30-38`), rather than
on `input*`, which reads it once.

### S8. `bund_examples/bundsh` **[Q2]**

**Stage A (M1), today's words only:**

- a loop as `bund_repl`'s (`bund_examples/bund_repl/repl.bund`: `repl.line`
  at `:72`, `input*` at `:86`);
- a banner, and a `fmt` welcome through `display`;
- builtins `help`, `stack`, `clear` and `exit`;
- **a line is Bund, and a line starting with `!` sends the rest to `sh`
  under `?try`**, so a failing command reports and the loop goes on;
- a `|` pipeline demonstration over `sh`'s lines;
- an `ls` builtin drawing `fs.ls.files` as a markdown table through
  `display`.

Its README lists the walls it hits: no `cd`, no environment, no status, no
`vi`. Each points to the milestone that removes it.

**Stage B (M7), on the new words:**

- `cd` with `~` and `-`;
- a prompt showing the directory and the last status, coloured by
  `string.style`, read by `input` per line;
- `env`, `which`, and `!cmd` through `proc.run` with its status kept;
- `!!cmd` through `proc.exec` for interactive programs **[R17]**;
- `ls -l` as a `console.table` over `fs.stat`;
- a `pipe` builtin.

**Tests.** Each stage has a CLI test in `crates/bund2-cli/tests/`, as each
example has. The test:

1. creates a scratch directory with known files;
2. runs the stage's built binary or `bund2 script` there, with `NO_COLOR=1`;
3. feeds a scripted session on standard input, one command per line;
4. compares standard output with the example's `expected.txt`.

The scripted session uses no `!!` line, because `proc.exec`'s child would
then read the script's own lines (R22).

### S9. Not in this RFC

- **Background processes and job control.** That means `proc.spawn`,
  `proc.wait`, `proc.kill`, `fg` and Ctrl-Z.
- **Streaming and blocking pipes.** D301 Q4 B, later (§S5).
- **Windows** **[Q9]**.
- **Completion and syntax highlighting** in `bundsh`'s editor.
- **Changing `console.text.*` or `display` for pipes [Q8]**, or
  `ensure_stack_with_capacity`'s bound **[Z0]**.
- **Moving Bund2's own environment reads to the VM's `env`** (§S2, "What
  reads which environment").

## Preservation analysis

| Behaviour | Disposition |
|---|---|
| `system.shell`: `/bin/sh -c`, stdout only, trailing `\n`/`\r` trimmed, its error texts, stderr passed through, its `--noio` stub | **Preserved exactly.** |
| `system.shell`'s child directory and environment | **Preserved** while the context is `Inherited`, which is always so for a program that runs today. This includes running after the program removed its own directory (measured). After `fs.cd`/`env.set` it runs in the VM's. |
| `system.shell` under `--noexec` | **New**, under a flag the reference does not have. |
| Relative paths in the path words of "Current behaviour", their answers (`fs.ls`'s rooted paths), the `csv`/`sqlite` stored `name`, and the messages that echo a path | **Preserved exactly** while `Inherited`. After `fs.cd` the system call resolves against the VM's directory, and answers and messages still show the operand as given **[R23]**. |
| `use`, `bund.eval-file`, `file` on a relative path | **Preserved**: refused as today. Not resolved. |
| `fs.cwd`: its answer, its failure text, and its failure after the program removed its directory | **Preserved exactly** while `Inherited`: `current_dir()` at the call. After `fs.cd`, the same text when the moved directory has gone. |
| World files landing in the working directory | **Preserved** while `Inherited`. After `fs.cd`, the VM's directory. |
| `fs.ls` recursion and order, `filename` lexical and lossy, `io.textfile`'s F159 | **Preserved.** |
| `input`, `input*`, `bund.prompt` | **Preserved.** |
| `|`, `fold`, `*loop`, `ensure_stack_with_capacity`, `sort`, `unique`, `head`, `tail`, `len`, `map` | **Preserved.** |
| `console.text.*`, `console.box`, `display`, `io.banner` | **Preserved**, colour included **[Q8]**. |
| Proxies, `BUND_LOG_LEVEL`, `COLUMNS`, `BUND2_JIT_THRESHOLD`, the history path, SMYSL's key variables and command | **Preserved**: they read the process, and `env.set` does not reach them. Stated in each word's documentation. |
| `--noio`, `--noeval`: their groups, texts and bundle bits | **Preserved.** `--noio` gains 30 new words, none of which a reference program can call. |
| `bund2 build --inspect` | **Extended**: a third restriction name. Older binaries print it as `unknown (flag bits 0x04 …)` (`main.rs:1681-1684`). |
| RFC-0006 §B3a's by-name lists | **Amended** (§S4). |
| RFC-0007's process-global row | **Amended**: one sentence (§S2). |
| `vm.spawn` inheritance | **Extended**: the context and `--noexec` (D249 R7). |
| `Console` (`bund2-interp`) | **Extended** by a defaulted method. The existing method and its implementors are unchanged. |
| The `Vm` trait | **Extended** by two required methods. Its three implementors gain them. |
| SMYSL words | **Preserved**, plus `--noexec` stubs **[R9]**. |
| `tests/golden/PROMOTABLE.txt` | **Regenerated** by its own route (M5 of the review). Any new word that reads the context or the host must not appear in it (§"Acceptance criteria", 10). |
| `bund2 check` over a program using `filter` or `pipe` | `filter` is walked as `map`. The walk ends at `pipe` (§S5). |
| `bund2 infer` | Runs a program's own words, as today. A user word that calls a new host word runs it, as one that calls `system.shell` does now (`main.rs:597-660`). |
| `conform` 143/159, CEILING 143/159; `IMPLEMENTED` 597/602, `COVERAGE` 577/602 | **Unchanged** (D72). No new name is in the reference's registry. |

### Assumptions, stated

- **A1.** `Command` is not relied on to search `PATH`. Bund2 resolves
  `argv[0]` itself (§S3), because the standard library calls both the
  search and a relative path under `current_dir` OS-defined
  (`std/src/process.rs:619-625,934-938`).
- **A2.** No shipped code in Bund2 sets the process's directory or
  environment. This was checked by searching every crate for
  `set_current_dir`, `set_var` and `remove_var` on 2026-12-10. The one hit
  is a test that sets `BUND2_JIT_THRESHOLD`
  (`crates/bund2-runtime/src/tier.rs:2486-2541`). If an embedder does, an
  `Inherited` context sees the change and an `Owned` one does not. That is
  stated in the seam's documentation.
- **A3.** A program may remove or rename its own directory. While
  `Inherited`, the kernel decides, as today. After `fs.cd`, the stored path
  is a string. `fs.cwd` reports the system's error once it has gone, and a
  child is refused a directory that no longer exists.
- **A4.** Only the current stack is counted by `pipe`'s rule (§S5).
- **A5.** `--nocolor` reaches §S7's words through the context, because a
  native cannot read `HostOptions` (`vms.rs:21-24`) **[R26]**.

## Alternatives considered

- **A process-wide `cd`** (D301 Q7 A). Rejected: a race between `vm.spawn`
  threads, and `set_var` is `unsafe` for the same reason.
- **A context copied eagerly at start** (revision 1). Rejected by the
  first review, B2 and M1. Joining every relative operand to the directory
  changed `fs.ls`'s answers, the stored `csv` name and several messages,
  and it made `system.shell` fail after a program removed its own
  directory. Inheriting until moved changes nothing.
- **Changing `system.shell` to answer a MAP** (Q5 B). Rejected: it
  redefines a reference word (Z0).
- **A FIFO stack, or producers that push in reverse** (Q3 B, C). Rejected
  for this RFC. One revives F27's dead path and D29's settled words; the
  other is a convention every producer must remember.
- **Making `ensure_stack_with_capacity` fail instead of dropping.**
  Rejected: it redefines a reference word.
- **Changing `Console::evaluate_condition`'s signature for R3.** Rejected
  for a defaulted sibling method, which breaks no implementor.
- **Encoding the context in `vm.spawn`'s instances.** Rejected: the
  context is read at the call, and only flags need instances.
- **One `os.*` namespace** (Q1 B). Rejected: `fs.cd` belongs beside `fs.cwd`.
- **`.` forms for every new word.** Not chosen **[R1]**.

## Acceptance criteria

Criteria marked *(per milestone)* are checked at every milestone, over the
words that milestone has added so far.

1. **Numbers unchanged** *(per milestone)*. `cargo xtask conform` reads
   143/159, CEILING 143/159, and `cargo xtask coverage` reads
   `IMPLEMENTED` 597/602 and `COVERAGE` 577/602.
2. **Names and effects** *(per milestone)*. `bund2 words` gains exactly the
   milestone's names, 40 after M6. A unit test asserts each new word's
   declared effect against §S2–§S7's tables. `cargo xtask effects` has no
   oracle row for a Bund2-only word, so it checks nothing here.
3. **The context seam.** `Vm::context` and `Vm::context_mut` are required
   trait methods, and the compiler holds all three implementors to them.
   Unit tests show:
   - a fresh context copies nothing and is `Inherited`;
   - a `vm.spawn` child answers the parent's `fs.cwd` and `env.get` after
     the parent's `fs.cd` and `env.set`;
   - two sibling VMs on threads hold different directories at once;
   - `pipe.bound` is inherited.
4. **Existing words, untouched and then resolved.**
   - The existing tests of every word in "Current behaviour — the working
     directory" pass unmodified.
   - A new test runs `"sub" fs.ls` with no `fs.cd` and gets `[ sub/a.txt ]`.
   - For each of those words, a test runs it after `fs.cd` into a scratch
     directory and shows the relative path resolving there, with the
     operand echoed as given.
   - A source scan, in the manner of
     `every_terminal_read_goes_through_the_two_helpers`, fails if a file in
     `bund2-stdlib` opens a path through `std::fs`, `File`, `OpenOptions`,
     `fs_extra`, `scan_dir`, `csv`, `graphitesql` or `redb` without
     `Context::resolve`. A reviewed allow-list holds the exceptions (`use`,
     `bund.eval-file`, `file`, `model.rs`'s absolute config path).
5. **`system.shell` unchanged.** Its existing tests (`host.rs:2722-2731`
   and the rest) pass unmodified. New tests show:
   - with an `Inherited` context, it still answers after the program
     removed its own directory;
   - after `fs.cd` and `env.set`, its child runs in the VM's directory with
     the VM's environment.
6. **`proc.run`.** Unit tests show:
   - status, stdout and stderr come back exactly;
   - a non-zero status is a value;
   - a signal-killed child gives 128 + N and a `signal` key;
   - `stdin` is fed, and a 1 MiB round trip through `cat` does not
     deadlock;
   - a program is found on a `PATH` set by `env.set`;
   - after `fs.cd`, `[ "./x.sh" ]` runs the script in the new directory;
   - each refusal of §S3.
7. **`proc.exec`.** A unit test with `sh -c 'exit 7'` answers 7. A test
   with standard input not a terminal shows the child reading nothing
   (R22).
8. **`proc.which` and `proc.pid`.** `PATH` order, an empty LIST for an
   absent name, and a name with `/`. `proc.pid` equals
   `std::process::id()`.
9. **`env.*` and `fs.cd`.** Unit tests show:
   - every refusal of §S2's table;
   - `env.all` omitting a non-UTF-8 pair that a child still receives (R5);
   - `env.home` and `env.user` failing as stated;
   - `fs.cd` storing a canonical path and setting `PWD` and `OLDPWD` (R4);
   - `fs.cd` refusing a missing directory;
   - `debug.break.if`'s condition seeing the `fs.cwd` that `fs.cd` set
     (R3).
10. **The audits** *(per milestone)*:
    - every new word that writes to the host or starts a process is in
      `ACTS_ON_HOST`, asserted by a hand list as
      `the_smysl_family_is_gated_and_its_writers_act_on_the_host` does
      (`lib.rs:750`): `fs.mkdir`, `fs.rmdir`, `fs.touch`,
      `file.append`, `fs.symlink`, `fs.chmod`, `fs.tempdir`, `proc.run`
      and `proc.exec`;
    - `term.is_tty`, `term.size`, `env.home` and `env.user`, whose `Ok`
      depends on the host, are in `HOST_DECIDED` or `ACTS_ON_HOST`;
    - `tests/golden/PROMOTABLE.txt` is regenerated by
      `BUND2_UPDATE_PROMOTABLE=1 cargo test -p bund2-stdlib promotable`
      and its diff is reviewed in the milestone's commit;
    - no word that reads the context or the host (`fs.cd`, `env.*`,
      `proc.which`, `proc.pid`, `term.*`) is listed as promotable;
    - `filter` and `pipe`'s functions are in
      `every_reentering_function_is_named`;
    - `cargo test -p bund2-stdlib` passes.
11. **`--noexec`.** Tests show:
    - each word of §S4 is a stub with its stated text;
    - under both flags, the `--noio` text is reported;
    - `bund2 build --noexec` records the bit, and `--inspect` prints it;
    - `BUND2_NOEXEC=1` adds it to a bundle, and no variable removes it;
    - a `vm.spawn` child inherits it;
    - the SMYSL words are stubbed under it, with `--all-features`;
    - both help texts list it.
12. **`--noio`.** A registry sweep under `--noio` finds every new word a
    stub except exactly the ten of §S4, each with its GROUP text.
13. **`pipe` and `filter`.** Tests show:
    - stages run in order, and order is kept end to end;
    - a stage that leaves no LIST is refused;
    - a LIST over the bound fails with the stated text, at the stage that
      made it, and an input over the bound fails before stage 1;
    - a STRING stage is resolved as a CALL, and an unknown one is refused;
    - `pipe.bound` refuses a value that is not a positive INTEGER;
    - `filter` keeps order and refuses a non-BOOL;
    - `bund2 check` walks `filter` as `map`.
14. **Filesystem words.** Each has tests of its answer and its refusals,
    including R20's non-UTF-8 name. They resolve after `fs.cd` as
    criterion 4 requires. The case and `TMPDIR` differences are tested on
    Linux in CI, and on macOS in the owner's run (criterion 18).
15. **Decoration.** Tests show:
    - `string.style` and `console.table` emit no escapes on a pipe, or
      under `NO_COLOR` (from the process, or set by `env.set`), under
      `BUND2_NOCOLOR`, or with `nocolor` in the context;
    - an empty or `"0"` value counts as unset;
    - `term.size` refuses off a terminal;
    - `eprintln`'s text reaches standard error and not standard output;
    - `console.text.green`'s bytes on a pipe are unchanged.

    The terminal half, that escapes appear on a terminal, is checked on the
    owner's machine (criterion 18). CI has no terminal.
16. **`bundsh`.** Stage A and Stage B each build with `make`, and each
    passes its CLI test (§S8). Both are listed in `bund_examples/README.md`.
17. **Q72** is closed by §"Running a command"'s reading of duct
    (`duct-0.13.7/src/lib.rs:351-363`). The register entry is updated on
    acceptance.
18. **Platforms** *(per milestone)*. CI (Linux) runs every test. Before each
    milestone is committed, `cargo test` passes on the owner's macOS
    machine for the crates the milestone touches: `bund2-api`,
    `bund2-interp`, `bund2-stdlib`, `bund2-runtime` and `bund2-cli` as
    applicable. Each new word's doc comment names the systems it was
    measured on.
19. **No panic** *(per milestone)*. `cargo clippy --workspace
    --all-features -- -D warnings` passes under the workspace's denied
    lints.

## Implementation plan

| M | Content | Criteria |
|---|---|---|
| **M1** | `bund_examples/bundsh`, stage A, on today's words | 1, 16 (stage A), 18, 19 |
| **M2** | `os::Context` (inherited until moved), the `Vm` methods, the path words resolving, `fs.cwd`, `vm.spawn` and the `Console` sibling method carrying it; `fs.cd`, `env.*` | 1, 2, 3, 4, 5, 9, 10, 12, 18, 19 |
| **M3** | `proc.*`; `--noexec` (flag, bundle bit, variable, help, `--inspect`, sixteen `vm.spawn` instances, SMYSL stubs); RFC-0006 §B3a's lists | 1, 2, 6, 7, 8, 10, 11, 12, 18, 19 |
| **M4** | §S6's filesystem and path words | 1, 2, 4, 10, 12, 14, 18, 19 |
| **M5** | `filter`, `pipe`, `pipe.bound`; `bund2 check`'s arm for `filter` | 1, 2, 10, 12, 13, 18, 19 |
| **M6** | `string.style`, `console.table`, `term.*`, `eprint`, `eprintln` | 1, 2, 10, 12, 15, 18, 19 |
| **M7** | `bundsh` stage B; release notes | 1, 16 (stage B), 17, 18, 19 |

## Open questions

D301 ruled Q1–Q9, D302 ruled R1–R17, D303 ruled the review's B1, and
D304 ruled R18–R27. None remains open. R1–R27 are kept here as the index
to the **[R*n*]** marks:

- **R1.** No `.` workbench forms.
- **R2.** `<NAME> returns: <reason>`.
- **R3.** The condition VM inherits the context. The mechanism is §S2's
  defaulted `Console` method.
- **R4.** `fs.cd`: canonical and physical; `PWD` and `OLDPWD`.
- **R5.** Non-UTF-8 environment values.
- **R6.** `proc.run`'s output and failures.
- **R7.** `--noio`'s text under both flags.
- **R8.** The three lexical path words ungated.
- **R9.** `--noexec` stubs the SMYSL words `--noio` stubs.
- **R10.** A stage is a LAMBDA or a STRING.
- **R11.** `pipe.bound`'s default.
- **R12.** `fs.list` and `fs.glob`.
- **R13.** `fs.stat` and `fs.chmod`.
- **R14.** Colour variables from the VM's `env`.
- **R15.** `console.table` answers a STRING.
- **R16.** `eprint` and `eprintln`, ungated.
- **R17.** `!!cmd` in `bundsh`.

**Revision 2's readings, ruled by D304** (2026-12-11), each as proposed.
Each is what the review's findings made necessary; the alternatives are
kept as the record of what was not chosen.

- **R18.** A STRING `pipe` stage is looked up as a CALL: lambda, then
  alias, then native. An unknown name is refused. *Alternative:* natives
  only.
- **R19.** The VM's `env` is ordered by bytes. *Alternative:* insertion
  order.
- **R20.** A non-UTF-8 file name met by a new word is a refusal naming the
  path lossily. *Alternative:* lossy, as `filename` is.
- **R21.** `fs.tempdir` makes an unpredictable name with mode `0700`.
  *Alternative:* a predictable name, or the umask's mode.
- **R22.** `proc.exec`'s child inherits standard input only when it is a
  terminal, and gets an empty one otherwise. This keeps a piped `bundsh`
  session's lines from being taken by its child, and keeps an embedder's
  `Input` (D112) from losing them. *Alternative:* always inherit.
- **R23.** After `fs.cd`, answers and messages echo the operand as given,
  not the resolved path. *Alternative:* echo the resolved path.
- **R24.** Stub GROUPs: the namespace in capitals (`FS`, `FILE`, `ENV`,
  `PROC`, `TERM`, `SYSTEM.PATH`). Under `--noexec`: `PROC`,
  `SYSTEM.SHELL`, `SMYSL`. *Alternative:* one GROUP per word, as each
  reference file has its own.
- **R25.** `fs.chmod` takes the path beneath and the mode on top.
  *Alternative:* the path on top, as `file.write`'s name is.
- **R26.** `--nocolor` reaches the new words through the context.
  *Alternative:* a no-colour variant chosen at registration, as `--noio`
  stubs are.
- **R27.** Bund2's own environment reads stay on the process (§S2, "What
  reads which environment"). *Alternative:* move the proxy and SMYSL key
  reads to the VM's `env`, which would mean changing SMYSL's provider
  configuration path.

## Appendix A: the first review, finding by finding

`docs/rfc/reviews/RFC-0025-review-2026-12-10.md`.

| Finding | Answered in |
|---|---|
| B1 the gate | D303; §S4's ten; criterion 12 |
| B2 `resolve` changes answers | §S2, inherited until moved, and its table; R23; criterion 4; Preservation |
| B3 the path-word list | "Current behaviour — the working directory", rewritten; `use`/`bund.eval-file`/`file` unchanged; criterion 4's source scan |
| M1 a removed directory | §S2's table; A3; criterion 5; Preservation |
| M2 who reads which environment | §S2, "What reads which environment"; R27; Motivation corrected; Preservation |
| M3 relative `argv[0]` | §S3, `argv[0]` resolved; A1; criterion 6 |
| M4 R3's mechanism | §S2, `evaluate_condition_in`; criterion 9 |
| M5 the audits | "The audits a new word meets"; criterion 10; §S5's `check` arm |
| M6 missing criteria, milestone map | criteria 7–15; *per milestone* marks; the plan's table |
| M7 D78 by name | §S4: the texts (R24), the CLI and help work, bundle-only `BUND2_NOEXEC`, compatibility, §B3a amended; the `url`/`use` error corrected |
| M8 stages | §S5's first paragraph |
| N1 citations | `seq.rs:186-236`, `input.rs:76-131`, `lib.rs:650-675`, `singles.rs:369-413`, `host.rs:324` for R2, `world.rs:33-48,158-262`, `smysl/words.rs:63-73,100-115` |
| N2 `\r` | "Running a command"; Preservation |
| N3 `xtask effects` | criterion 2 |
| N4 Q72 | "Running a command"; criterion 17 |
| N5 `term.size` | §S7, `terminal_size_of(stdout)` |
| N6 the example test | §S8, "Tests" |
| N7 `--nocolor` | §S2's `nocolor`; §S7; A5; R26 |
| N8 a terminal in CI | criterion 15's last paragraph |
| N9 `--all-features` | criteria 11 and 19 |
| N10 operand order | §S6, `fs.symlink` and `fs.chmod`; R25 |
| N11 non-UTF-8 names | §S6; R20 |
| N12 `proc.exec` and `Input` | §S3; R22; §S8's test |
| N13 RFC-0007's row | §S2; Preservation |
| N14 `Interp::new()` | §S2, the `Vm` trait paragraph |
| N15 `vm.spawn` and the context | §S2, "Children of the VM" |
| N16 `PWD` at start | §S2 |
