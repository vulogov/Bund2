# RFC-0025: Bund as an operating-system shell

- Status: **Draft**, revision 5 (2026-12-11). Revision 1 (`3d9df19`) was
  reviewed in `docs/rfc/reviews/RFC-0025-review-2026-12-10.md`, revision 2
  (`d9dc87b`) in `docs/rfc/reviews/RFC-0025-review-2026-12-11.md`,
  revision 3 (uncommitted) in
  `docs/rfc/reviews/RFC-0025-review-2026-12-11-r3.md`, and revision 4
  (`987b15a`) in `docs/rfc/reviews/RFC-0025-review-2026-12-11-r4.md`.
  Appendices A, B, C and D map each finding to the passage that answers it.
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
- **Ruling: D305**, **RESOLVED** by the repository owner on 2026-12-11. It
  corrects R18's lookup order to RFC-0002's and narrows R23 for
  `filename` (the second review's M4 and M3). Marked **[D305]**.
- **Ruling: D306**, **RESOLVED** by the repository owner on 2026-12-11:
  **A**. R23's exceptions are `filename`, `smysl.open` and `smysl.create`
  (the third review's M4). Marked **[D306]**.
- **Ruling: D307**, **RESOLVED** by the repository owner on 2026-12-11:
  **A**. After `fs.cd`, error text composed by code a word hands a path to
  (a crate, or the host behind `Vm::debugging`) names the path it was
  handed. R23 governs answers and the messages a word composes itself (the
  fourth review's M1). Marked **[D307]**.
- Ruling these does not accept the RFC.
- Source: `docs/research/08-os-shell.md`. Its measurements were made on
  `target/release/bund2` 0.61.0, macOS, 2026-12-10. So were this
  revision's.
- Lands on: `development/0.62.0`.
- Reference SHA: `reference/Bund` 21b40b0; `reference/rust_multistack`
  9a97675; `reference/rust_multistackvm` 4605832. Crates read in
  `~/.cargo/registry`, at the locked versions: `duct` 0.13.7,
  `terminal_size` 0.4.4, `smysl-provider` 1.22.0. The Rust standard library
  is the toolchain's, 1.95.0. `console` 0.15.11, the version `bund2-cli`
  pins (`crates/bund2-cli/Cargo.toml:37`), and `path-absolutize` 3.1.1.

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
  carrying duct's text (`host.rs:583-621`;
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

`system.shell`/`sh` and the `.` forms (`host.rs:583-621`, aliases at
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
    `:218`).
  - `file.write` (`host.rs:280-326`).
  - `filename`, which is lexical and joins a relative path to the working
    directory (`host.rs:328-366`).
  - `fs.is_file` (`host.rs:368-390`).
  - `io.textfile` (`host.rs:402-540`).
  - `csv` and its workbench form `csv.`, which check `is_file` when they
    make the conditional and store the name as given
    (`crates/bund2-stdlib/src/data.rs:42-57`, the check at `:52`, the text
    `CSV: csv file not found: {name}` at `:53`). The file is opened **when
    the conditional runs**, in `run_csv` → `read_frame` → `from_path`
    (`:214`, `:156-161`), after a second `is_file` check (`:235`).
  - `sqlite`, the same shape: a check and the stored name at
    `data.rs:283-299`, and the open when it runs, in `run_sqlite`, with a
    second check (`:437-447`).
  - The world words (`crates/bund2-stdlib/src/world.rs:158-305`), opened
    by `Database::create` (`world.rs:52`). These are
    `save`, `load`, `save.aliases`, `save.lambdas`, `save.stacks`,
    `load.aliases`, `load.lambdas`, `load.stacks`, `save.script`,
    `load.script`, `bootstrap`, `save.model` and `load.model`. `world_file` sanitises the
    name, path separators included, so a world file always lands in the
    working directory (`world.rs:33-48`).
  - `smysl.open` and `smysl.create`, behind the `smysl` feature. They take
    a library root and canonicalise it
    (`crates/bund2-stdlib/src/smysl/words.rs:63-73,100-115`;
    `smysl/handle.rs:78-86`).
  - `smysl.text.add` (`smysl/words.rs:295-300`), behind the same feature.
    It opens a spec's `path` in `text::spec` (`smysl/text.rs:95-99`), whose
    refusal `spec path {p} cannot be read` echoes it (`:97`). This is the
    one other relative path the feature opens. `model.rs:67-73` refuses a
    relative config path, so nothing changes there.
  - `debug.profile`. It takes a base path from the program
    (`crates/bund2-stdlib/src/terminal.rs:711-734`) and hands it to the
    host through `Vm::debugging`. The CLI writes `<base>.profile.md` and
    `<base>.profile.dot` (`crates/bund2-cli/src/main.rs:1975-1994`;
    `profile.rs:1131-1132`, D187), staged beside
    the target and renamed into place, against the **process's** directory
    (`crates/bund2-cli/src/profile.rs:1097-1123`, `Path::new(".")` for a
    bare name at `:1103-1106`). `--noio` stubs it
    (`terminal.rs:1114-1126`).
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
call to its word. Revision 2's search missed `debug.profile`, whose write
is in `bund2-cli` behind a `Vm` method, and `save.stacks` (second review,
B1 and N2). **What keeps it complete is a test per listed word**
(criterion 4), not the scan. Criterion 4's source scan over the four
crates is a reviewer's aid: it catches a new open spelled with one of its
tokens, and it cannot see a path handed to another crate through a `Vm`
method, which is how `debug.profile` was missed. Each word of that shape
gets its own test.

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
  new field must be decided there (the comment at `main.rs:942-945`, the
  literal at `:946-950`).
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
  `2 [ 3 1 2 ] head` answers `[ 3 1 ]` (`singles.rs:1143-1145`).
- There is no `filter` word.

### Output

- `print`, `println`, `nl` and `space` (`crates/bund2-stdlib/src/console.rs:148-180`).
- `console.text.*`, `console.box`, `console.title` and `console.clear`
  write the reference crate's escapes, unconditionally (D214;
  `crates/bund2-stdlib/src/console_text.rs:1-20`).
- `display` prints a `fmt` conditional through termimad
  (`reference/Bund/src/stdlib/functions/system/display.rs:15-77`;
  `singles.rs:897-912`). Measured: markdown tables render.
- **The reporter's colour rule** has two layers, judged per stream (D173):
  1. **The `console` crate's own detection**, at the version `bund2-cli`
     pins (`crates/bund2-cli/Cargo.toml:37`, `console = "=0.15.11"`).
     Colour is on when the stream is a terminal, **`NO_COLOR` is not set
     at all** (any value, empty included, turns it off), and **`TERM` is
     set and is not `dumb`** (`console-0.15.11/src/unix_term.rs:24-37`),
     and `CLICOLOR` is not `"0"`. **`CLICOLOR_FORCE`** set to anything but
     `"0"` overrides those conditions (`src/utils.rs:19-23`). This layer
     reads with `env::var` (`unix_term.rs:29`, `utils.rs:22`), so a value
     that is not UTF-8 counts as unset here: such a `NO_COLOR` does not
     turn colour off, and such a `CLICOLOR_FORCE` does not force it on.
  2. **`bund2-cli`'s overrides**, which can only turn it off: `--nocolor`,
     and `NO_COLOR` or `BUND2_NOCOLOR` with a value that is neither empty
     nor `"0"` (`crates/bund2-cli/src/ui.rs:174-181`, the reading at
     `:177`). This layer reads with `var_os`, so a value that is not UTF-8
     counts as set, and turns colour off. Measured by the fourth review: a
     non-UTF-8 `NO_COLOR` at a terminal leaves the reporter plain.

  **Which report shows it.** The fatal report judges standard output
  (`crates/bund2-cli/src/trace.rs:112`), and caught reports and warnings
  judge standard error (`:119`). Under the default `--report auto`, the
  fatal report draws its traceback only on an attended terminal. Anywhere
  else it hands the diagnostic to D173's table, which is never styled
  (`trace.rs:64-66`; `decisions.md:7555-7557`). So on a pipe,
  `CLICOLOR_FORCE` colours the fatal report only under `--report trace`.
  It colours a warning on standard error in either mode. The fourth review
  measured both.

  Measured by the second review under a pseudo-terminal: the reporter is
  plain under `NO_COLOR=0`, an empty `NO_COLOR`, `CLICOLOR=0`, `TERM=dumb`
  and an unset `TERM`, and coloured under `BUND2_NOCOLOR=0`. So the
  empty-or-`"0"` reading belongs to `BUND2_NOCOLOR` alone; `NO_COLOR` is
  off at any value through layer 1. The reporter reads the **process's**
  environment, once, at start (`ui::configure_colors`, called at
  `crates/bund2-cli/src/main.rs:231,2020`; `console` caches its own answer
  per stream, `console-0.15.11/src/utils.rs:25-28`). The `console` crate is a dependency of
  `bund2-cli` only.
- Tables in reports are drawn with `comfy-table` (`crates/bund2-stdlib/src/report.rs:5`).
- Words write through `bund2_api::out`, never `println!`
  (`crates/bund2-api/src/out.rs:1-17`), and `out::stdout` is line-buffered
  (`:16-17`).

### The audits a new word meets

In `crates/bund2-stdlib/src/lib.rs`:

- **`ACTS_ON_HOST`** (`:650-680`, rationale `:611-649`) lists the words the
  palette must never run, because they write to the host or start a
  process.
- **The promotable palette** (`:1142-1160`) runs every other fixed-effect
  native against its operand palette. It requires the set that reaches
  `Ok` to equal `tests/golden/PROMOTABLE.txt`. That file is written by
  `BUND2_UPDATE_PROMOTABLE=1 cargo test -p bund2-stdlib promotable` and is
  never edited by hand (its header). RFC-0024 M1 regenerated it for its new
  words (`b3ac428`).
- **`HOST_DECIDED`** (`:1345-1358`) names the natives whose `Ok` depends on
  the host (`system.ipv6`, `system.locale`). They **are** listed in
  `PROMOTABLE.txt`, "from a host that has both" (`:1346-1348`;
  `tests/golden/PROMOTABLE.txt:529-530`), and a host where one fails is not
  shown a stale list. `fs.cwd`, `fs.is_file` and `fs.ls` with its forms are
  in the file too (`PROMOTABLE.txt:211-218`).
- **`every_reentering_function_is_named`** (`:1831-1870`) names every
  function that runs a lambda: `seq.rs: map_base` and its siblings.
- **`no_fixed_effect_native_runs_a_body`** (`:253-298`).
- **`every_terminal_read_goes_through_the_two_helpers`** (`:315-330`) scans
  the crate's source for the spellings `.readline(`, `read_password` and
  `stdin()` (`:317`).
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
  bytes, so a child's environment is always given in the same order
  **[R19]**. `env.all`'s order is byte order whatever the context holds,
  because a MAP is a `BTreeMap` (`crates/bund2-value/src/lib.rs:201`);
- `pipe_bound`: §S5's bound;
- `nocolor`: the `--nocolor` flag, so §S7's words can read it **[R26]**.
  It always comes from the VM's own `HostOptions`. A `vm.spawn` child takes
  it from its instance's `HostOptions` (`crates/bund2-runtime/src/vms.rs:21-24,226-229`),
  which D249 R7 already makes the parent's. `with_options_and_context`
  overwrites the passed context's `nocolor` from the options and keeps its
  `cwd`, `env` and `pipe_bound`. So it has one source per VM.

**It is inherited until the program moves it.** A new context is
`Inherited` on both axes and costs nothing to make: no `current_dir()` and
no `vars_os()`. `fs.cd` makes `cwd` `Moved`. The first `env.set` or
`env.unset` copies `vars_os()` once into `Owned` and edits the copy. This
is what keeps every existing behaviour exact (review B2, M1):

| | `Inherited` (every program today) | `Moved` / `Owned` (after `fs.cd`, `env.set`, `env.unset`) |
|---|---|---|
| A path operand | passed to the system **as given**, as today | **relative and not empty**: the system call gets `cwd.join(p)`. Every answer, and every message the word composes, keeps `p` as given **[R23]**. Text composed by code the word hands the path to names `cwd.join(p)` **[D307]**. **Absolute**: as given. **`""`**: passed through as given, never joined, so it fails as it does today (`"" fs.ls` answers `[]`, `"" io.textfile` fails, measured by the second review). `filename` is the exception: it is not a system call, and its row follows |
| `filename`, `filename.` | `absolutize()` against the process's directory, as today; `""` answers that directory (measured) | `absolutize_from(cwd)` (`path-absolutize-3.1.1/src/lib.rs:454`): lexical, against the VM's directory, `""` included. Its answer is the joined path, an exception to R23 **[D305, D306]** |
| `smysl.open`, `smysl.create` | a handle whose `root` is the canonical path, as today (`smysl/words.rs:69-71,111-114`; `smysl/handle.rs:81-82`) | the same, with a relative root canonicalised in the VM's directory. Every SMYSL word refuses a relative root (`handle.rs:43-46`), so the operand cannot be echoed; an exception to R23 **[D306]** |
| `fs.cwd` | `current_dir()` at the call, and its error, as today | the moved path. Once it no longer exists, the reference's text from the system's error, `FS.CWD returned: No such file or directory (os error 2)`, as `current_dir()` reports it |
| A child process (`system.shell`, `proc.*`) | no `dir`, no `full_env`: duct and `Command` inherit, as today | `dir(cwd)` and/or `full_env(env)` (duct, `duct-0.13.7/src/lib.rs:763,847`; `Command::current_dir`, `std/src/process.rs:953`, its caveat at `:930-938`, and `env_clear().envs()`, `:925`) |
| The colour rule's variables | the process's | the VM's `env` **[R14]** |

**Answers that echo a path.** R23 governs echoes of an operand. The three
exceptions above answer a path by nature; so do the new `fs.realpath`,
`fs.tempdir`, `fs.cwd` and `proc.which` for a bare name, whose rows define
them (D306). After `fs.cd`, `"sub" fs.ls` walks
`cwd/sub` and answers `[ sub/a.txt ]`, as it does today in that directory.
The resolved prefix is replaced by the operand as given. An error the word
composes quotes the operand. The `csv` and `sqlite` conditionals store the
name as given **[R23]**.

That includes SMYSL's own refusals, which Bund2 composes. `handle::canonical`
composes `no SMYSL library at <root>` and `cannot reach <root>: <e>` from
the path it is handed (`smysl/handle.rs:78-82`). `smysl.create`'s
`create_dir_all` arm composes `cannot reach <root>` (`smysl/words.rs:108-110`).
`smysl.open` and `smysl.create` pass the operand as given beside the
resolved root, and these texts name the operand. Only the handle's `root`
answers the resolved path **[D306]**. `text::spec` takes the context and
resolves the spec's `path` itself, so `spec path {p} cannot be read` keeps
`p` (`smysl/text.rs:97`).

**Messages another component composes [D307].** Some error text is
composed by code the word hands a path to, not by the word. After `fs.cd`
that text names the path it was handed, `cwd.join(p)`, and nothing is
rewritten. While `Inherited` it is handed `p` and names `p`, exactly as
today. The cases are:

- **`fs_extra`**, for `fs.cp`, `fs.mv` and `file.write`. It quotes the
  path it checks: `Path "<path>" exists` and the does-not-exist texts
  (`fs_extra-1.3.0/src/file.rs:97-123`; `host.rs:218`), and
  `Path "<path>" is not a file!` for `file.write` onto a directory
  (`file.rs:402-405`). `fs.mv` reaches these through `move_items`
  (`lib.rs:496`). A file move calls `copy` (`file.rs:245-255`), and a
  directory move composes its own texts (`dir.rs:1072-1091`). For a
  directory target, `fs_extra` builds the destination itself
  (`lib.rs:213`). So after `"/w" fs.cd`, `"d" "a.txt" fs.cp` onto an
  existing file reports `Path "/w/d/a.txt" exists`.
- **`graphitesql`**, for `sqlite`. Its `CantOpen(path)`
  (`graphitesql-0.1.7/src/vfs/std_file.rs:215-216`) arises only for
  `NotFound`, and `run_sqlite` checks `is_file` on the same name just
  before the open (`data.rs:437-447`). So it is reachable only if the file
  is removed between the two. Every other failure is `Error::Io` with no
  path (`std_file.rs:201-203,217`). Measured by the fourth review: an
  unreadable database reports `disk I/O error: Permission denied (os
  error 13)`.
- **The host behind `Vm::debugging`**, for `debug.profile`. `place_text`
  reports `writing <path>: …` for `<joined base>.profile.dot` or `.md`
  (`crates/bund2-cli/src/profile.rs:1116,1131-1132`).

A `std::io::Error` names no path. So neither do `csv`'s I/O errors, which
display it (`csv-1.4.0/src/error.rs:132`), nor `redb`'s (4.2.0 in the
lock), which wrap it. A world file's name is a bare file name in any case
(`world.rs:33-48`). Criterion 4 tests the `fs_extra` and `debug.profile`
texts after `fs.cd`.

**When `csv` and `sqlite` resolve.** They resolve when they *run*, against
the context at that moment, because that is when they open the file today
(`data.rs:156-161,437-447`). Their `is_file` check at creation uses the
context at creation, and their second check when they run (`data.rs:235`,
and `sqlite`'s at `:437-447`) uses the context at run time, as the open
does. A program that runs `fs.cd` between making the conditional and
running it gets the second directory's file. That is the same thing a
process-wide `cd` would give it.

**The `Vm` trait** gains `fn context(&self) -> &os::Context` and
`fn context_mut(&mut self) -> &mut os::Context`. Both are **required**, as
`cells` is (`crates/bund2-api/src/lib.rs:929-936`). A default is
impossible for `context_mut`, which must hand out a `&mut` the implementor
owns. `Console` is different: an embedder implements it to attach a
debugger, so its new method is defaulted. An embedder **calls** `Vm`
through `Interp` and has no reason to implement it; one that did gains
two methods that return a field. That break is stated in the release
notes. The three implementors
are `Interp` (`crates/bund2-interp/src/lib.rs:2531`), `NoVm`
(`crates/bund2-api/src/lib.rs:2416`) and `Broken`
(`crates/bund2-stdlib/src/kb/bridge.rs:368`). Every `Interp`, whether made
by `Runtime` or by `Interp::new()` (the CLI's `infer` and `check`,
`main.rs:597,664,691,826`, and the tests), starts `Inherited`. The palette
audit builds an `Interp` per run (`lib.rs:555`). It copies nothing unless
the run calls `env.set` or `env.unset`. Those words have fixed effects and
do not act on the host, so the palette runs them on its strings
(`lib.rs:604`), and each such run copies `vars_os()` once into that run's
own VM. This is harmless and stays inside the run.

**Children of the VM.**

- **`vm.spawn`** reads `vm.context()` at the call and sends it with the
  program. On Unix, paths and variables cross as bytes, through
  `OsStrExt`. A child of an `Inherited` parent starts `Inherited`. This
  extends D249 R7 with "the parent's directory and environment, as they
  are when `vm.spawn` runs". The context needs no instance of its own,
  because it is read at the call. Only `--noexec` doubles the instances
  (§S4).
- **The condition VM of `debug.break.if` and of a watch [R3].** Its
  child is built by the CLI's console from a process-wide `RESTRICTIONS`
  (`crates/bund2-cli/src/debugger.rs:284-300`, the child at `:300`,
  `Runtime::with_options(&opts)`), through
  `Console::evaluate_condition(source, operands)`, which is given no VM
  (`crates/bund2-interp/src/debug.rs:193-199`). Its caller,
  `Debug::condition_holds` (`debug.rs:535`), is a method of `Debug` and
  holds only the console and its said-once set; it has no context either.
  Its two callers in the interpreter do: the break condition
  (`crates/bund2-interp/src/lib.rs:1481`) and the watch condition, D191
  (`:2563`).
  - `Console` gains a **defaulted** method,
    `evaluate_condition_in(&mut self, source, operands, ctx: &os::Context)`,
    whose default calls `evaluate_condition`.
  - `condition_holds` gains a `ctx: &os::Context` parameter and calls the
    new method. Both callers pass `self.context()`.
  - `Runtime` gains `with_options_and_context(&HostOptions, os::Context)`.
    The CLI's `evaluate_in_child` (`debugger.rs:298-300`) takes the context
    and builds the child with it, and so does `vm.spawn`.
  - The CLI has two consoles, `OverInput` and `Stdio`, each with its own
    `evaluate_condition` (`debugger.rs:427-428,468-469`). Both override the
    new method with the same one line into `evaluate_in_child`, and
    criterion 9 runs the condition test under each, because a console that
    forgot the override would still compile and evaluate in the process's
    directory.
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
  directory (`auth.rs:54,72-85`);
- the reporter's colour: `NO_COLOR`, `BUND2_NOCOLOR` (`ui.rs:177`), and the
  `console` crate's `NO_COLOR`, `TERM`, `CLICOLOR` and `CLICOLOR_FORCE`
  (§"Output"). So after `"NO_COLOR" "1" env.set`, `string.style` is plain
  and the program's own diagnostics stay coloured. That is R14 and R27
  together, and the doc comments of `env.set` and `string.style` say so.

The VM's `env` is read by `env.*`, `system.path.expand`, `proc.which`'s
`PATH`, `fs.tempdir`'s `TMPDIR`, §S7's colour rule, and every child
process.

**Why per VM, and not the process.** `set_current_dir` and `set_var` are
process-wide, and `vm.spawn` puts VMs on threads in one process. RFC-0007's
process-global row (`docs/rfc/RFC-0007-concurrency-and-the-two-buses.md:686`)
gains a sentence: the directory and environment a program sees are its
VM's. Bund2 never calls `set_var`, which Rust 2024 marks `unsafe`
(the repository says why at `crates/bund2-runtime/src/tier.rs:2490-2493`).

**At start, `PWD` may disagree with `fs.cwd`.** `PWD` is whatever the
parent shell exported, often a logical path, while `fs.cwd` answers the
physical `current_dir()`. They agree after the first `fs.cd`, which sets
both (R4).

**The words** (all gated by `--noio`; effects as `consumes → produces`):

| Word | Effect | Does |
|---|---|---|
| `fs.cd` | 1 → 0 | `"dir" fs.cd`. A relative path resolves against the current `cwd`, or against `current_dir()` while `Inherited`. It requires an existing directory and stores it canonicalised: physical, with links resolved. It also sets `PWD` to the new directory and `OLDPWD` to the old one in the VM's `env`, making `env` `Owned` **[R4]**. A missing directory is `FS.CD returns: <path>: <io error>`, with the operand as given. `""` is passed through by §S2's rule, so `"" fs.cd` is refused with the system's error, and is not a no-op as `cd ""` is in some shells. No `~` expansion. |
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
| `proc.which` | 1 → 1 | `"name" proc.which` answers a LIST of the absolute paths of executables of that name on the VM's `PATH`, in `PATH` order, with `PATH`'s entries read as the details below say. The LIST is empty when there are none, so absence is never an error. A name containing `/` is resolved by §S2's rule, and answers `[ name ]`, the operand as given **[R23]**, if it is executable, else `[ ]`. |
| `proc.pid` | 0 → 1 | The process's id. Every VM in the process answers the same. |

**Details [R6]:**

- **`argv[0]` is resolved before the child starts.** The standard library
  leaves a relative program path under `current_dir` ambiguous: "it's
  ambiguous whether it should be interpreted relative to the parent's
  working directory or relative to `current_dir` … platform specific and
  unstable" (`std/src/process.rs:934-938`). So an `argv[0]` containing `/`
  is resolved by §S2's rule, as `proc.which` resolves it. A bare name is
  searched for on the VM's `PATH`. Bund2 searches as `proc.which` does and
  passes the absolute path, rather than relying on how `Command` searches
  ("an OS-defined way", `process.rs:619-625`). After `fs.cd`,
  `[ "./x.sh" ] proc.run` runs the `x.sh` in the VM's directory.
- **How `PATH`'s entries are read**, by `proc.which` and the bare-name
  search alike, so that every answer is absolute:
  - an **absolute** entry is used as given;
  - a **relative** entry (`.`, `bin`) is joined to the VM's directory:
    `cwd` once moved, and `current_dir()` at the search while `Inherited`.
    If `current_dir()` fails, relative entries are skipped. This departs
    from §S2's pass-through for `Inherited`, because the answer must be
    absolute and is not an echo of an operand;
  - an **empty** entry (`::`, or a leading or trailing `:`) is read as `.`,
    as POSIX reads it, and then joined as a relative entry is. It is not
    `""`, so §S2's `""` rule does not apply to it;
  - an **unset** `PATH` in the VM's `env` means no search. `proc.which`
    answers `[ ]`, and a bare `argv[0]` is refused as not found. Bund2
    applies no default path of its own.

  A bare name found nowhere is `PROC.RUN returns: <name>: not found on
  PATH` (and `PROC.EXEC returns: …`).
- **A binary's `argv[0]` is the operand as given**, not the resolved path.
  `Command::new(abs)` would pass the absolute path as `argv[0]`;
  `CommandExt::arg0` (`std/src/os/unix/process.rs:167-172`) sets it back,
  which matters to multi-call programs that dispatch on it. **A `#!`
  script's `$0` is the resolved path**: the kernel runs the interpreter
  with the path given to `execve` in place of `argv[0]`. Measured on macOS
  by the third review, 2026-12-11 (`exec -a ./x.sh "$PWD/x.sh"` prints the
  absolute path; `exec -a myname /bin/sh -c 'echo $0'` prints `myname`).
  Linux was not read **[UNGROUNDED]** (`docs/registers/open-questions.md`,
  Q73). Criterion 6's test answers it on CI, and §S3 is corrected if Linux
  differs.
- **Output is kept exactly**: no trimming, unlike `system.shell`. It is
  decoded as UTF-8 with invalid bytes replaced (U+FFFD).
- **A program killed by a signal** answers `status` 128 + N, plus a
  `signal: N` key.
- **Ctrl-C while a child runs** is handled as it is under `system.shell`
  today. No shipped code installs a `SIGINT` handler (searched for
  `ctrlc`, `signal_hook`, `sigaction` and `libc::signal`, 2026-12-11). The
  child and bund2 share the terminal's foreground process group, so Ctrl-C
  ends both, and a `bundsh` session with them. A shell ignores `SIGINT`
  while it waits; doing the same belongs with job control (§S9).
  `bundsh`'s README states the limit.
- **`stdin` is written from a second thread**, so a program that fills its
  output pipe before it finishes reading cannot deadlock the call.
- **Refusals:**
  - an operand that is not a LIST or MAP;
  - an empty argv;
  - an element that is not a STRING;
  - a program that cannot be found or started, as
    `PROC.RUN returns: <program>: <io error>`, with the operand as given.
    After `fs.cd` into a directory since removed, starting fails here too
    (A3).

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
- **Help.** Both help texts list the flag (`crates/bund2-cli/src/help.rs:19,30,95,109,122-123`).
  The help test checks two hand-kept arrays against the text, "kept by
  hand" (`help.rs:271-302`), so `--noexec` is added to both arrays in M3;
  the test then fails if either text omits it.
- **What it stubs, and the texts [R24]:**
  - `proc.run`, `proc.exec`, `proc.which` and `proc.pid`:
    `bund PROC functions disabled with --noexec`. `proc.which` and
    `proc.pid` start nothing, and are stubbed anyway so that one namespace
    has one gate: a program under `--noexec` sees the whole of `proc.*`
    refused, not half of it;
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
| `pipe` | opaque(2) | `<LIST> [ stage₁ stage₂ … ] pipe` runs each stage with the current LIST on top of the **current stack**. Other stacks and the workbench are not counted. A stage must leave exactly one value more than it found beneath it, and that value must be a LIST: `PIPE returns: stage 2 left no LIST`. A LIST longer than the bound **fails**: `PIPE returns: stage 2 left 120000 values, over the bound of 100000` **[Q4 C]**. The input LIST is checked before stage 1. A stage is a LAMBDA, or a STRING naming a word **[R10]**, which is dispatched exactly as a CALL of that name is, through `Vm::apply`, in RFC-0002's order: command, `autoadd`, `$`, alias, lambda, native (`docs/rfc/RFC-0002-symbols-and-words.md:206-221`; `crates/bund2-interp/src/lib.rs:826-841`). An unknown name is `PIPE returns: stage 2: <name> not registered` **[R18, D305]**. Under `autoadd`, a CALL is appended into the value beneath (`crates/bund2-interp/src/lib.rs:859-876`), so a STRING stage appends a CALL to the LIST, which passes the stage check; that follows from "exactly as a CALL", and criterion 13 pins it. |
| `pipe.bound` | 1 → 0 | Sets the VM's bound, a positive INTEGER. Anything else is `PIPE.BOUND returns: the bound must be a positive INTEGER`. The default is 1 048 576 values **[R11]**. It lives in the context, so a `vm.spawn` child inherits it (criterion 13). |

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
stays lossy as it is (`host.rs:344-345`). Such a name cannot be made on
APFS: creating `bad\xff.txt` fails with `EILSEQ`, "Illegal byte sequence"
(measured by the second review, 2026-12-11). R20's tests are therefore
`#[cfg(target_os = "linux")]` and run in CI only.

| Word | Effect | Does |
|---|---|---|
| `fs.list` | 1 → 1 | One directory level: a LIST of entry **names** in byte order, hidden entries included **[R12]**. |
| `fs.glob` | 1 → 1 | A LIST of matching paths, sorted, always case-sensitive. A relative pattern gives relative paths **[R12]**. `glob` becomes a direct dependency of `bund2-stdlib`. It is in the lock at 0.3.4 (`Cargo.lock:2015-2016`) only as a dependency of `grok` (`Cargo.lock:2027-2032`), which is an optional feature, off by default (`crates/bund2-stdlib/Cargo.toml:119-125,317`). So this adds a crate to the default build. It is pure Rust, so D10 and D40 are not touched. |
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

- Case. Measured on the owner's machine, 2026-12-11: the boot volume
  (`/private/tmp`) is case-insensitive APFS, where `ls caseprobe.txt`
  finds `CaseProbe.txt`, and `/Volumes/HOME` is case-sensitive APFS
  (`diskutil info`). So `fs.exists` on a wrong-case name depends on the
  volume, not only the OS, and its test does not assume either. `fs.glob`
  stays case-sensitive everywhere.
- `TMPDIR`. On the owner's macOS it is a per-user `/var/folders/…` path
  (measured, 2026-12-11). `fs.tempdir`'s tests run with it set and with it
  unset on both systems, rather than assume either.
- `io.textfile` on a directory already differs (`host.rs:452-456`).

### S7. Decoration **[Q8]**

`console.text.*`, `console.box`, `display` and `io.banner` are unchanged.
The new words follow the reporter's rule, both layers (§"Output"), judged
on **standard output**. It is reimplemented in `bund2-api` as one pure
function, `os::colour(is_tty, nocolor, lookup)`, because `console` is not a
dependency of `bund2-stdlib`. `lookup` reads the VM's `env` **[R14]** and
answers `Option<OsString>`, so each layer can read a variable as the
reporter's does. Colour is on exactly when:

1. **layer 1**, reading a variable as `env::var` does (a value that is not
   UTF-8 counts as unset): standard output is a terminal
   (`std::io::IsTerminal`), `NO_COLOR` is not set at all, `TERM` is set and
   is not `dumb`, and `CLICOLOR` is not `"0"`; **or** `CLICOLOR_FORCE` is
   set and is not `"0"`;
2. **and layer 2**, reading a variable as `var_os` does (any value counts
   as set): the context's `nocolor` is clear **[R26]**, and neither
   `NO_COLOR` nor `BUND2_NOCOLOR` is set to a value other than empty or
   `"0"`.

Criterion 15 tests the function over a table of every case §"Output"
lists, with the reporter's measured answer beside each.

| Word | Effect | Does |
|---|---|---|
| `string.style` | 2 → 1 | `"text" "bold red" string.style` answers the text wrapped in escapes, or unchanged when colour is off. A style is space-separated names: `bold`, `dim`, `italic`, `underline`, the eight colours, `bright-` forms of each, and `on-` forms for backgrounds. An unknown name is `STRING.STYLE returns: unknown style <name>`. Ungated **[D303]**. |
| `console.table` | 1 → 1 | A LIST of MAPs, or a LIST of LISTs, answered as a STRING **[R15]**, drawn with `comfy-table`. For MAPs the columns are the union of keys in first-seen order. When standard output is a terminal, the table is bounded by its width from `terminal_size_of(stdout)`, as `term.size` reads it, and not by `COLUMNS`, which the reporter uses for its own tables (`report.rs:78-84`); off a terminal it is not bounded. Without colour it keeps its borders and drops its escapes. Ungated **[D303]**. |
| `term.is_tty` | 0 → 1 | BOOL: is standard output a terminal. Gated. |
| `term.size` | 0 → 1 | A MAP `{columns, rows}` of **standard output's** terminal, through `terminal_size_of(stdout)`, because the size wanted is that of the stream the program is printing to. Not `terminal_size()`, which falls back to stderr and then stdin (`terminal_size-0.4.4/src/unix.rs:4-19`), and so answers a size when stdout is a pipe. Off a terminal it is `TERM.SIZE returns: standard output is not a terminal`. Gated. |
| `eprint`, `eprintln` | 1 → 0 | Write a value's text to standard error through `out::stderr`. This is the program's own output, as `print`'s is. Unlike `print`, a failed write is silent: `out::stderr` drops it, "there is no stream left to report it on" (`crates/bund2-api/src/out.rs:39-47`; `print`'s at `:29-36` reports). It is not a diagnostic, which still goes through `Vm::report` (D36). Ungated **[R16]**. |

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
then read the script's own lines (R22). Its `!` lines run no command that
reads standard input, because `system.shell`'s child inherits it too
(`duct-0.13.7/src/lib.rs:351-363` captures stdout only). Whether
`rustyline` on a pipe reads ahead of the line it returns is not measured;
the test's design does not depend on it, and A7 states it.

### S9. Not in this RFC

- **Background processes and job control.** That means `proc.spawn`,
  `proc.wait`, `proc.kill`, `fg` and Ctrl-Z, and ignoring `SIGINT` while a
  child runs (§S3).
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
| `system.shell`'s child directory and environment | **Preserved** while the context is `Inherited`, which is always so for a program that runs today. This includes running after the program removed its own directory (measured). After `fs.cd`/`env.set` it runs in the VM's. **Changed for a moved VM only:** after `fs.cd` into a directory that has since been removed, the child cannot start, and the word fails with `SYSTEM.SHELL returns: <duct's error>` (`host.rs:618`'s `map_err`), where an `Inherited` VM still runs the command (A3). Criterion 5 pins the text. |
| `system.shell` under `--noexec` | **New**, under a flag the reference does not have. |
| Relative paths in the path words of "Current behaviour", their answers (`fs.ls`'s rooted paths), the `csv`/`sqlite` stored `name`, and the messages that echo a path | **Preserved exactly** while `Inherited`. After `fs.cd` the system call resolves against the VM's directory. Answers, and the messages the word composes, still show the operand as given **[R23]** (SMYSL's SM01 texts and `smysl.text.add`'s spec refusal included, §S2). |
| `use`, `bund.eval-file`, `file` on a relative path | **Preserved**: refused as today. Not resolved. |
| `fs.cwd`: its answer, its failure text, and its failure after the program removed its directory | **Preserved exactly** while `Inherited`: `current_dir()` at the call. After `fs.cd`, the same text when the moved directory has gone. |
| World files landing in the working directory | **Preserved** while `Inherited`. After `fs.cd`, the VM's directory. |
| `fs.ls` recursion and order, `filename` lexical and lossy, `io.textfile`'s F159 | **Preserved.** |
| `filename`'s answer after `fs.cd`, `""` included | **Changed for a moved VM only**: it joins the VM's directory, and its answer is that path, an exception to R23 **[D305, D306]**. Today it joins the process's, which is the same directory while `Inherited`. |
| `smysl.open`/`smysl.create`'s handle root after `fs.cd` | **Changed for a moved VM only**: the canonical path in the VM's directory, an exception to R23 **[D306]**. While `Inherited`, unchanged. |
| `debug.profile`'s two files after `fs.cd` | **Changed for a moved VM only**: `debug_profile` resolves its base by §S2's rule before `Vm::debugging`, so the CLI writes `<base>.profile.md` and `.dot` in the VM's directory, and its write error names the joined path **[D307]**. While `Inherited`, unchanged. `--profile <base>`'s end-of-run report is a command-line file and stays in the process's directory, so after `fs.cd` the two can land in different directories. |
| `""` as a path operand | **Preserved**: passed through, never joined, in both columns of §S2's table. |
| Messages composed by code a word hands a path to (`fs_extra` for `fs.cp`, `fs.mv` and `file.write`; `graphitesql` for `sqlite`; `place_text` for `debug.profile`) | **Preserved exactly** while `Inherited`, since they are handed the operand. **Changed for a moved VM only**: after `fs.cd` they name the path they were handed, `cwd.join(p)`, or a path the crate built from it, such as `Path "/w/d/a.txt" exists` **[D307]**. |
| A bare name under `proc.*` with an empty, relative or missing `PATH` entry, or with `PATH` unset | **New words only**: an empty entry is `.`, relative entries join the VM's directory, and an unset `PATH` finds nothing (§S3). `system.shell`'s `/bin/sh` searches as it does today. |
| Ctrl-C while a child of `proc.exec` or `proc.run` runs | **As `system.shell` today**: no handler, so bund2 ends with the child (§S3). |
| `fs.cd ""` | **New word**: refused with the system's error (§S2). |
| A child's `argv[0]` under `proc.*` | **New words only**: for a binary, the operand as given, through `CommandExt::arg0`; for a `#!` script, `$0` is the resolved path (§S3). `system.shell` is unchanged. |
| `input`, `input*`, `bund.prompt` | **Preserved.** |
| `|`, `fold`, `*loop`, `ensure_stack_with_capacity`, `sort`, `unique`, `head`, `tail`, `len`, `map` | **Preserved.** |
| `console.text.*`, `console.box`, `display`, `io.banner` | **Preserved**, colour included **[Q8]**. |
| Proxies, `BUND_LOG_LEVEL`, `COLUMNS`, `BUND2_JIT_THRESHOLD`, the history path, SMYSL's key variables and command | **Preserved**: they read the process, and `env.set` does not reach them. Stated in each word's documentation. |
| `--noio`, `--noeval`: their groups, texts and bundle bits | **Preserved.** `--noio` gains 30 new words, none of which a reference program can call. |
| `bund2 build --inspect` | **Extended**: a third restriction name in its restrictions line, and `BUND2_NOEXEC` in its floor sentence, which today names `BUND2_NOIO` and `BUND2_NOEVAL` (`main.rs:1729`). Older binaries print the bit as `unknown (flag bits 0x04 …)` (`main.rs:1681-1684`). |
| `HostOptions`' struct literals | **Extended** by a `noexec` field. It derives `Default` (`crates/bund2-stdlib/src/host.rs:41-51`). Only the literals that name every field break: `vms.rs:226-230` and the CLI's floor (`main.rs:946-950`). `bund2-async/src/host.rs:865` and the tests use `..Default::default()` and do not. Both break in M3 and gain the field; an embedder's full literal would too, stated in the release notes. |
| The reporter's colour beside the new words' | **Agree** on every case of §"Output" while the VM's `env` is `Inherited`. After `env.set` of a colour variable they may differ, because the reporter reads the process (R14, R27; §S2). |
| A LAMBDA on the bus; an embedder's `bund2-async` `Host` VMs | **Stated**: a LAMBDA runs with the receiving VM's context. A VM an embedder builds starts `Inherited` and never sees another VM's `fs.cd`. RFC-0007's rows `:685` and `:686` both gain the sentence. |
| RFC-0006 §B3a's by-name lists | **Amended** (§S4). |
| RFC-0007's rows for a LAMBDA on the bus and process-global state | **Amended**: one sentence each (§S2; criterion 20). |
| `vm.spawn` inheritance | **Extended**: the context and `--noexec` (D249 R7). |
| `Console` (`bund2-interp`) | **Extended** by a defaulted method. The existing method and its implementors are unchanged. |
| The `Vm` trait | **Extended** by two required methods. Its three implementors gain them. |
| SMYSL words | **Preserved**, plus `--noexec` stubs **[R9]**. |
| `tests/golden/PROMOTABLE.txt` | **Regenerated** by its own route, per milestone (criterion 10). Its existing entries, `fs.cwd`, `fs.is_file` and `fs.ls` with its forms among them (`:211-218`), stay. Reading the context does not bar promotion: a promoted native is still called with the real `Interp` (A6), and the context is not a stack value promotion holds. New words enter it as the palette decides, with host-dependent ones in `HOST_DECIDED`. |
| `bund2 check` over a program using `filter` or `pipe` | `filter` is walked as `map`. The walk ends at `pipe` (§S5). |
| `bund2 infer` | Runs a program's own words, as today. A user word that calls a new host word runs it, as one that calls `system.shell` does now (`main.rs:597-660`). |
| `conform` 143/159, CEILING 143/159; `IMPLEMENTED` 597/602, `COVERAGE` 577/602 (measured on `development/0.62.0` at `ec957e7` by `cargo xtask conform` and `cargo xtask coverage`) | **Unchanged** (D72). No new name is in the reference's registry. |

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
  native cannot read `HostOptions` (`vms.rs:21-24`) **[R26]**. The context
  takes it from `HostOptions` at build, so it has one source (§S2).
- **A6.** A promoted native is called with the real `Interp`, so it may
  read `vm.context()` without a sync before it. Promotion holds stack
  values in compiled code; the context is not one. RFC-0005's barrier rule
  is about reading the stack beyond a word's arity, which the context is
  not (`docs/rfc/RFC-0005-cranelift-tier.md:7335-7345`; D48).
- **A7.** `rustyline` on a pipe is not relied on to leave unread lines in
  the pipe. R22 keeps `proc.exec` from taking them in any case, and §S8's
  test has no line that reads standard input.
- **A8.** CI has `HOME` and `USER` set, for `env.home` and `env.user`'s
  success tests. Their failure tests unset them in the VM's `env`, not the
  process's.
- **A9.** The tests for `Inherited` behaviour that need the process's own
  directory, `"sub" fs.ls` with no `fs.cd` and a program that removes its
  own directory, run as subprocess tests in `crates/bund2-cli/tests/`, so
  no test moves or removes the test runner's directory.
- **A10.** CI's environment carries no `CLICOLOR_FORCE`. Criterion 15's
  "no escapes on a pipe" would fail under it, as the reporter's would
  under `--report trace`.
- **A11.** Ctrl-C reaching bund2 while a child runs is accepted for this
  RFC, as it is under `system.shell` today (§S3, §S9).
- **A12.** Every SMYSL refusal that names a root a program gave is
  composed in `bund2-stdlib`, so it can be given the operand (§S2). The
  roots SMYSL's own crates handle afterwards are the canonical ones the
  handle holds.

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
- **Carrying `--noexec` in the context**, which would keep `vm.spawn` at
  eight instances. Rejected: `--noio` and `--noeval` stub at registration,
  so a stubbed word is absent from the program's world rather than checked
  at each call, and `bund2 words`, the `--noio` sweep and §B3a's lists all
  read that registration. `--noexec` keeps the same shape (R24).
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
   - two sibling VMs on threads hold different directories at once.

   The condition VM's context is checked by behaviour, in criterion 9.
4. **Existing words, untouched and then resolved.**
   - The existing tests of every word in "Current behaviour — the working
     directory" pass unmodified.
   - A subprocess test (A9) runs `"sub" fs.ls` with no `fs.cd` and gets
     `[ sub/a.txt ]`.
   - For each of those words, a test runs it after `fs.cd` into a scratch
     directory and shows the relative path resolving there, with the
     operand echoed as given. The exceptions are tested for what they
     answer instead: `filename` and `filename.` answer the VM's directory
     joined, `""` included **[D305]**; `smysl.open` and `smysl.create`
     answer a canonical root in the VM's directory **[D306]**. The list
     includes `smysl.text.add`, whose spec `path` resolves in the VM's
     directory.
   - SMYSL's refusals after `fs.cd` name the operand: `smysl.open` on a
     missing relative root (`no SMYSL library at <operand>`), and
     `smysl.create` and `smysl.text.add` on unreachable paths (§S2).
   - `debug.profile`'s test is a CLI test run with `--profile`. It finds
     `<base>.profile.md` and `<base>.profile.dot` in the VM's directory.
   - `""` after `fs.cd` gives what it gives today, for `fs.ls` and
     `io.textfile`.
   - Messages composed by code a word hands a path to name the joined
     path after `fs.cd` **[D307]**, and are unchanged while `Inherited`.
     Tests after `"<scratch>" fs.cd`: `"d" "a.txt" fs.cp` onto an existing
     `d/a.txt` reports `Path "<scratch>/d/a.txt" exists`; `fs.mv` onto an
     existing target reports its `fs_extra` text with the joined path;
     `file.write` onto a directory reports `Path "<scratch>/<name>" is not
     a file!`; and `debug.profile`'s write error names
     `<scratch>/<base>.profile.dot` or `.md`. `graphitesql`'s
     `CantOpen(path)` is not tested: it is reachable only through a race
     (§S2).
   - **A reviewer's aid, not a completeness proof:** a source scan, in
     the manner of `every_terminal_read_goes_through_the_two_helpers`,
     over the shipped source of `bund2-stdlib`, `bund2-runtime`,
     `bund2-interp` and `bund2-cli`.
     - **What it reads.** Each file is split at its test module,
       `"#[cfg(test)]\nmod "`, as the existing scan splits
       (`crates/bund2-stdlib/src/lib.rs:337`), not at its first
       `#[cfg(test)]`. That matters because `terminal.rs` has a
       `#[cfg(test)]` statement at `:197`, long before its test module.
       A file is skipped whole when its parent declares it under
       `#[cfg(test)]`, as `smysl/mod.rs:171-190` declares `text_tests`,
       `model_tests` and their siblings. The `tests.rs` files under
       `biomath/` are declared the same way. Comments are skipped.
     - **The rule.** It works **per function**. It fails on a function
       whose body names `std::fs`, `File::`, `OpenOptions`, `fs_extra::`,
       `scan_dir`, `from_path(`, `Database::`, `.is_file(`, `.is_dir(`,
       `.exists(`, `.metadata(`, `canonicalize`, `absolutize` or
       `read_dir`, and does not call `Context::resolve`, unless the
       function is on the allow-list below. Each entry carries its reason.
     - **Helpers handed a path their caller already resolved**, named with
       that caller:
       - `read_frame` (`data.rs:156`; `run_csv`);
       - `fetch_uri_in` (`host.rs:1445`; `use`, `file`, `url` and
         `bund.eval-file`, absolute only, because `Target::of` refuses
         `file://relative`, `host.rs:1286-1293`);
       - `handle::canonical` and `handle::open` (`smysl/handle.rs:81,123`),
         `write::length` and `write::read` (`smysl/write.rs:217,226`), and
         `model::configuration` (`smysl/model.rs:66`): `smysl.open`,
         `smysl.create` and the words that use a handle's canonical root;
       - `open_world` (`world.rs:51`): the world words, which resolve the
         sanitised name (`world.rs:33-48`) before calling it;
       - `place_text` (`crates/bund2-cli/src/profile.rs:1097`):
         `debug.profile`, and `--profile`'s report.
     - **Test probes**, compiled only under test features, whose flag files
       are named by the test harness and never by a program:
       `probe::at_pause` (`smysl/probe.rs:72`, `smysl-panic-probe`) and
       `script::complete` (`smysl/script.rs:161`, `smysl-model-probe`).
     - **Files the process opens before any VM exists, or for the command
       line rather than a program:**
       - `bund2-cli/src/main.rs:192` `run_cli`: the `script`, `infer` and
         `check` files, and the `bund2 p.bund` shortcut;
       - `:1175` `build`: `build`'s `--file`, D176's `--include`s, its
         output's identity, and the running executable `bundle.rs` reads;
       - `:1501` `place` and `:1553` `destination`: `build`'s output,
         staged and renamed;
       - `:1624` `inspect`: `--inspect`'s artefact;
       - `:1737` `make_executable`: the output's mode;
       - `:1957` `run_with_prelude`: the `--trace` file (`:1999`);
       - `bund2-stdlib/src/smysl/unlock.rs:24` `unlock`: `bund2 smysl
         unlock`'s root, from its command line;
       - `bund2-stdlib/src/terminal.rs:235` `Session::save`: the history
         file (`:180-184`).
     - **When it is met.** The scan passes on the M2 tree with exactly
       this list. `text::spec` is not on it, because it takes the context
       and resolves (§S2). A later milestone that adds an entry names it
       and its reason in its commit.

     `graphitesql` is not a token, because it also names types
     (`data.rs:325-326,375-376`). The scan cannot see a path handed to
     another crate through a `Vm` method; each such word has its own test,
     as `debug.profile` does above.
5. **`system.shell` unchanged.** Its existing tests (`host.rs:2722-2731`
   and the rest) pass unmodified. New tests show:
   - with an `Inherited` context, it still answers after the program
     removed its own directory (a subprocess test, A9);
   - after `fs.cd` and `env.set`, its child runs in the VM's directory with
     the VM's environment;
   - after `fs.cd` into a directory the program then removes, it fails
     with `SYSTEM.SHELL returns: <duct's error>`. The test records the
     exact text on each system.
6. **`proc.run`.** Unit tests show:
   - status, stdout and stderr come back exactly;
   - a non-zero status is a value;
   - a signal-killed child gives 128 + N and a `signal` key;
   - `stdin` is fed, and a 1 MiB round trip through `cat` does not
     deadlock;
   - a program is found on a `PATH` set by `env.set`;
   - after `fs.cd`, `[ "./x.sh" ]` runs the script in the new directory,
     and the script's `$0` is the resolved path (§S3). On Linux this test
     answers Q73;
   - `[ "sh" "-c" "echo $0" ]` prints `sh`, the operand as given, through
     `arg0`;
   - a bare name is found through a relative `PATH` entry, resolved in
     the VM's directory;
   - each refusal of §S3.
7. **`proc.exec`.** A unit test with `sh -c 'exit 7'` answers 7. A test
   with standard input not a terminal shows the child reading nothing
   (R22). A CLI test shows a child's standard output and standard error
   reaching the process's own, after a `print` made before the call (the
   flush).
8. **`proc.which` and `proc.pid`.** `PATH` order, an empty LIST for an
   absent name, and a name with `/`. Each `PATH` case of §S3, with absolute
   answers in every one: an empty entry and a leading `:` (the VM's
   directory); a relative entry while `Inherited` (a subprocess test, A9)
   and after `fs.cd`; `PATH` unset by `env.unset` (`[ ]`, and `proc.run`
   refused as not found). `proc.pid` equals `std::process::id()`.
9. **`env.*` and `fs.cd`.** Unit tests show:
   - every refusal of §S2's table;
   - `env.all` omitting a non-UTF-8 pair that a child still receives (R5);
   - `env.home` and `env.user` failing as stated;
   - `fs.cd` storing a canonical path and setting `PWD` and `OLDPWD` (R4);
   - `fs.cd` refusing a missing directory, and `""`;
   - `env.has` and `env.unset`, including unsetting an absent name;
   - `debug.break.if`'s condition, and a watch condition, each seeing the
     `fs.cwd` that `fs.cd` set (R3), under each of the CLI's two consoles.
     These are `bund2-cli` tests, because the default `evaluate_condition`
     declines (`debug.rs:193-199`).
10. **The audits** *(per milestone)*:
    - every new word that writes to the host or starts a process is in
      `ACTS_ON_HOST`, asserted by a hand list as
      `the_smysl_family_is_gated_and_its_writers_act_on_the_host` does
      (`lib.rs:750`): `fs.mkdir`, `fs.rmdir`, `fs.touch`,
      `file.append`, `fs.symlink`, `fs.chmod`, `fs.tempdir`, `proc.run`
      and `proc.exec`;
    - `term.size`, `env.home` and `env.user`, whose `Ok` depends on the
      host, are in `HOST_DECIDED` (and so listed, from a host where they
      succeed);
    - `tests/golden/PROMOTABLE.txt` is regenerated by
      `BUND2_UPDATE_PROMOTABLE=1 cargo test -p bund2-stdlib promotable`
      and its diff is reviewed in the milestone's commit. Its existing
      entries do not leave it. The same file passes on Linux CI and on the
      owner's macOS run (criterion 18); a word that passes on one and not
      the other joins `HOST_DECIDED`. Because the regeneration refuses to
      write on a host where a `HOST_DECIDED` word answers `Err`
      (`crates/bund2-stdlib/src/lib.rs:1364-1370`), and `term.size`
      answers `Err` off a terminal, each regeneration from M6 on runs
      `cargo test` at a terminal on the owner's machine;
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
    - both help texts list it, checked by
      `the_text_names_the_flags_the_parsers_take` once `--noexec` is in its
      two arrays (`help.rs:271-302`);
    - `bund2 build --inspect`'s floor sentence names `BUND2_NOEXEC`.
12. **`--noio`.** A registry sweep under `--noio` finds every new word a
    stub except exactly the ten of §S4, each with its GROUP text. Its
    output, with the same sweep under `--noexec`, is what amends RFC-0006
    §B3a's lists, as §B3a's own `--noio` list was measured
    (`docs/rfc/RFC-0006-ahead-of-time-output.md:953-955`).
13. **`pipe` and `filter`.** Tests show:
    - stages run in order, and order is kept end to end;
    - a stage that leaves no LIST is refused;
    - a LIST over the bound fails with the stated text, at the stage that
      made it, and an input over the bound fails before stage 1;
    - a STRING stage is dispatched as a CALL **[D305]**: a name bound as
      both an alias and a lambda runs the alias's target, and a `$`-name
      skips the lambda; an unknown one is refused; under `autoadd` it
      appends the CALL to the LIST;
    - `pipe.bound` set in a parent is the bound in its `vm.spawn` child;
    - `pipe.bound` refuses a value that is not a positive INTEGER;
    - `filter` keeps order and refuses a non-BOOL;
    - `bund2 check` walks `filter` as `map`.
14. **Filesystem words.** Each has tests of its answer and its refusals.
    R20's non-UTF-8 name is tested on Linux only (§S6). They resolve after
    `fs.cd` as criterion 4 requires. The `TMPDIR` cases are tested on both
    systems, and `fs.exists`'s case test asks the volume rather than
    assume it (§S6).
15. **Decoration.** Tests show:
    - `os::colour` agrees with the reporter's **fatal report under
      `--report trace`**, which judges standard output as §S7 does
      (`crates/bund2-cli/src/trace.rs:112`). `--report trace` is needed
      because under the default `auto` the fatal report off a terminal is
      the unstyled table, whatever the variables say (§"Output"). The
      table of cases, with the expected answer:

      | Case | Answer | Measured |
      |---|---|---|
      | a terminal, `TERM=xterm-256color`, nothing else set | on | fourth review |
      | a pipe | off | second review |
      | a terminal, `NO_COLOR` set to `1`, to `0`, or empty | off | fourth review |
      | a terminal, `NO_COLOR` not UTF-8 | **off**, through layer 2's `var_os` (`ui.rs:177`) | fourth review |
      | a terminal, `BUND2_NOCOLOR=1` | off | from `ui.rs:177` |
      | a terminal, `BUND2_NOCOLOR=0` or empty | on | fourth review |
      | a terminal, `CLICOLOR=0` | off | fourth review |
      | a terminal, `TERM` unset or `dumb` | off | second review |
      | a terminal, `TERM` empty | on | fourth review |
      | a pipe, `CLICOLOR_FORCE=1` or empty | on | fourth review |
      | a pipe, `CLICOLOR_FORCE=0` | off | fourth review |
      | a pipe, `CLICOLOR_FORCE=1` with `NO_COLOR=1` | off | fourth review |
      | a pipe, `CLICOLOR_FORCE=1` with `NO_COLOR=` | on | fourth review |
      | a pipe, `CLICOLOR_FORCE` not UTF-8 | off: not forced, through layer 1's `env::var` (`utils.rs:22`) | from the source |
      | `nocolor` in the context, or `--nocolor` | off | from `ui.rs:174-181` |

      The owner's terminal run measures every row on both the reporter
      and `os::colour` (criterion 18);
    - `string.style` and `console.table` emit no escapes on a pipe; with
      `CLICOLOR_FORCE=1` set by `env.set` they emit escapes on a pipe, and
      a `NO_COLOR=1` set by `env.set` after it removes them (A10);
    - `term.size` refuses off a terminal;
    - `eprintln`'s text reaches standard error and not standard output;
    - `console.text.green`'s bytes on a pipe are unchanged.

    The terminal half, that escapes appear on a terminal, is checked on the
    owner's machine (criterion 18). CI has no terminal.
16. **`bundsh`.** Stage A and Stage B each build with `make`, and each
    passes its CLI test (§S8), whose session has no line that reads
    standard input. Both are listed in `bund_examples/README.md`.
17. **Q72** is closed by §"Running a command"'s reading of duct
    (`duct-0.13.7/src/lib.rs:351-363`). The register entry
    (`docs/registers/open-questions.md:13`) is updated on acceptance, and
    its pointer to "RFC-0025 A3" becomes this criterion.
18. **Platforms** *(per milestone)*. CI (Linux) runs every test. Before each
    milestone is committed, `cargo test` passes on the owner's macOS
    machine for the crates the milestone touches: `bund2-api`,
    `bund2-interp`, `bund2-stdlib`, `bund2-runtime` and `bund2-cli` as
    applicable. Each new word's doc comment names the systems it was
    measured on.
19. **No panic** *(per milestone)*. `cargo clippy --workspace
    --all-features -- -D warnings` passes under the workspace's denied
    lints.
20. **The amendments.** On acceptance, RFC-0006 §B3a carries criterion 12's
    two lists, and RFC-0007's rows `:685` and `:686` carry §S2's
    sentence. A reader checks each against this RFC in the acceptance
    commit.

## Implementation plan

| M | Content | Criteria |
|---|---|---|
| **M1** | `bund_examples/bundsh`, stage A, on today's words | 1, 16 (stage A), 18, 19 |
| **M2** | `os::Context` (inherited until moved), the `Vm` methods, the path words resolving (`debug.profile`, `filename`, the SMYSL roots and `smysl.text.add`'s spec included), SMYSL's refusals naming the operand, `fs.cwd`, `vm.spawn`, `with_options_and_context` and the `Console` sibling method carrying it; `fs.cd`, `env.*` | 1, 2, 3, 4, 5, 9, 10, 12, 18, 19 |
| **M3** | `proc.*`; `--noexec` (flag, bundle bit, variable, help arrays, `--inspect`, sixteen `vm.spawn` instances, SMYSL stubs) | 1, 2, 6, 7, 8, 10, 11, 12, 18, 19 |
| **M4** | §S6's filesystem and path words | 1, 2, 4, 10, 12, 14, 18, 19 |
| **M5** | `filter`, `pipe`, `pipe.bound`; `bund2 check`'s arm for `filter` | 1, 2, 10, 12, 13, 18, 19 |
| **M6** | `string.style`, `console.table`, `term.*`, `eprint`, `eprintln` | 1, 2, 10, 12, 15, 18, 19 |
| **M7** | `bundsh` stage B; release notes, including the `Vm` and `HostOptions` additions | 1, 16 (stage B), 17, 18, 19 |
| **Acceptance** | RFC-0006 §B3a and RFC-0007's two rows amended; Q72's entry updated | 20 |

## Open questions

D301 ruled Q1–Q9, D302 ruled R1–R17, D303 ruled the first review's B1,
D304 ruled R18–R27, D305 corrected R18 and narrowed R23, D306 named
R23's three exceptions, and D307 left text another component composes
naming the path it was handed. None remains open. Q73 (§S3, Linux's `$0`
for a script) is an ungrounded fact, not a decision, and criterion 6
answers it. R1–R27 are kept here as the index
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

- **R18.** A STRING `pipe` stage is looked up as a CALL. An unknown name
  is refused. *Alternative:* natives only. D304's gloss, "lambda, then
  alias, then native", was wrong; **D305** rules the stage is dispatched
  exactly as a CALL, in RFC-0002's order.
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
  not the resolved path. *Alternative:* echo the resolved path. **D305**
  excepts `filename`, and **D306** `smysl.open` and `smysl.create`, whose
  answers are resolved paths. **D307** confines R23 to answers and the
  messages a word composes. Text composed by code the word hands a path to
  names the path it was handed.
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

## Appendix B: the second review, finding by finding

`docs/rfc/reviews/RFC-0025-review-2026-12-11.md`.

| Finding | Answered in |
|---|---|
| B1 `debug.profile` and the scan | "The working directory and paths": `debug.profile` listed, the search's miss stated; criterion 4's scan over four crates with the path queries among its tokens; Preservation; the plan's M2 |
| M1 the reporter's colour rule | §"Output", both layers; §S7's `os::colour`; §S2, "What reads which environment"; criterion 15's table; ERRATA for research 08 |
| M2 criterion 10 and `PROMOTABLE.txt` | "The audits a new word meets", `HOST_DECIDED` restated; criterion 10 rewritten; A6; Preservation |
| M3 `filename` and R23 | D305; §S2's table; criterion 4; Preservation |
| M4 R18's order | D305; §S5's `pipe` row; criterion 13; R18 |
| N1 citations | `host.rs:368-390`, `world.rs:158-264`, `lib.rs:650-680`; `condition_holds` (N5); the help test (N4); `term.size` (N3) |
| N2 the list's omissions | `save.stacks`, `csv.`, `data.rs:235`; §S2's run-time check |
| N3 `term.size`'s reason | §S7 |
| N4 the help arrays | §S4; criterion 11 |
| N5 R3's plumbing | §S2, "Children of the VM": `condition_holds`'s parameter, both callers, `with_options_and_context`; criterion 9 |
| N6 the process's own directory | A9; criteria 4 and 5 |
| N7 `pipe.bound` at M2 | moved from criterion 3 to criterion 13 |
| N8 non-UTF-8 on APFS | §S6; criterion 14 |
| N9 `""` | §S2's table; criterion 4; Preservation |
| N10 crate-composed messages | §S2; criterion 4; Preservation |
| N11 `argv[0]` | §S3, `CommandExt::arg0`; criterion 6; Preservation |
| N12 `system.shell`'s stdin | §S8; A7; criterion 16 |
| N13 `nocolor`'s source; `--noexec` in the context | §S2's `nocolor`; A5; Alternatives |
| N14 embedders | §S2, the `Vm` trait paragraph; Preservation's `HostOptions` row; the plan's M7 |
| N15 the bus and embedders' VMs | Preservation; criterion 20 |
| N16 `eprint`'s failures | §S7 |
| N17 `console.table`'s width | §S7 |
| N18 ERRATA | `docs/research/ERRATA.md`, research 08's entry |
| N19 Q72's pointer and dates | criterion 17; the header |
| N20 the amendments | criteria 12 and 20; the plan's acceptance row |
| N21 `proc.which` and `proc.pid` under `--noexec` | §S4 |
| §1.2 uncited claims | `console`'s version; `grok`'s edge; `tier.rs:2490-2493`; R19's note; §S6's measurements; `std/src/process.rs:925-938` |
| §5 criteria gaps | criteria 7 (the flush), 9 (`env.has`, `env.unset`, the watch) and 11 (`--inspect`'s sentence) |
| §7 assumptions | A6–A9; §S2 (`""`, messages, the constructor); §S3 (`proc.which`'s echo) |

## Appendix C: the third review, finding by finding

`docs/rfc/reviews/RFC-0025-review-2026-12-11-r3.md`.

| Finding | Answered in |
|---|---|
| M1 `arg0` and a script's `$0` | §S3, binaries and scripts separated; criterion 6; Preservation |
| M2 the scan | "The working directory and paths", the scan demoted to an aid; criterion 4's per-function rule, `Database::` added, `graphitesql` dropped, the helper allow-list |
| M3 the message rewrite | §S2, per operand, exact joined paths, `fs_extra` and `graphitesql` only; criterion 4's mixed case; Preservation |
| M4 R23's other exceptions | D306; §S2's table; criterion 4; Preservation; R23 |
| N1 `debug.profile`'s names | the path list; criterion 4; Preservation |
| N2 `HostOptions` literals | Preservation; "Restrictions" |
| N3 `current_dir`'s citation | §S2's table |
| N4 `glob` and `grok` | §S6 |
| N5 `""` and `filename` | §S2's table; criterion 4 |
| N6 `debug.profile`'s message; `--profile` | §S2; Preservation |
| N7 `autoadd` | §S5; criterion 13 |
| N8 the two consoles | §S2, "Children of the VM"; criterion 9 |
| N9 `nocolor` and the constructor | §S2's `nocolor` |
| N10 the colour table | criterion 15; A10 |
| N11 `PROMOTABLE.txt` at a terminal | criterion 10 |
| N12 relative `PATH` entries | §S3; criterion 6 |
| N13 D305's premise | D306 |
| N14 uncited figures | Preservation's numbers row; §"Output" |
| N15 criterion 3's bullet | criterion 3 |
| N16 `world.rs`'s range | the path list, `158-305` |
| N17 ERRATA | no change |
| N18 Preservation's `$0` | Preservation |

## Appendix D: the fourth review, finding by finding

`docs/rfc/reviews/RFC-0025-review-2026-12-11-r4.md`.

| Finding | Answered in |
|---|---|
| M1 the message rewrite | **D307** (option A): no rewriting. §S2, "Messages another component composes"; criterion 4's message tests (the joined path; `fs.mv` and `file.write` added; `graphitesql` not tested, reachable only through a race); Preservation; R23 |
| M2 the scan | criterion 4: the split at `#[cfg(test)]\nmod ` (`lib.rs:337`); files declared under `#[cfg(test)]` skipped; `open_world` and the two probes on the allow-list, and `text::spec` taking the context; the CLI's entries named by function; met on the M2 tree with exactly that list |
| M3 the colour table | §"Output", each layer's reading and which report shows colour; §S7, `lookup` answering `Option<OsString>`, read per layer; criterion 15's table against `--report trace`, with the non-UTF-8 `NO_COLOR` (off), empty `TERM` (on) and non-UTF-8 `CLICOLOR_FORCE` (not forced) rows; A10 |
| N1 `singles.rs` | "Stacks, lists and the marker", `:1143-1145` |
| N2 ranges | `host.rs:583-621`, `:218`, `debugger.rs:298-300` |
| N3 SMYSL's refusal texts | §S2, after "Answers that echo a path"; criterion 4; Preservation; A12 |
| N4 `smysl.text.add` | the path list; §S2 (`text::spec` resolves); criterion 4 |
| N5 `fs_extra`'s other messages | §S2's `fs_extra` case; criterion 4 |
| N6 `PATH`'s entries | §S3, "How `PATH`'s entries are read"; criterion 8; Preservation |
| N7 two ungrounded claims | §S3: Linux `[UNGROUNDED]`, Q73 in `open-questions.md`, answered by criterion 6; "as shells do" dropped |
| N8 the palette and `env.set` | §S2, the `Vm` trait paragraph |
| N9 Ctrl-C | §S3; §S9; A11; Preservation |
| N10 `system.shell` in a removed directory | Preservation; §S3's refusals; criterion 5 |
| N11 citations | `csv-1.4.0/src/error.rs:132` and `redb` 4.2.0 (§S2); RFC-0005 `:7335-7345` (A6) |
| N12 `fs.cd ""` | `fs.cd`'s row; criterion 9; Preservation |
