# RFC-0025: Bund as an operating-system shell

- Status: **Draft** (2026-12-10).
- Depends on: RFC-0004 (effects, `opaque`, `bund2 check`), RFC-0006
  (`--noio`, `--noeval`, the bundle's trailer), RFC-0007 (VMs on threads,
  the bus), D249's `vm.spawn`.
- Decisions consumed: D21 (no golden holds a Bund2-only word), D36 (errors
  are reported), D37 (no panic), D52 (`bund.exit`), D72 (Bund2's own
  words), D78 and D79 (the restriction flags, "not a sandbox"), D112 (the
  input seam), D173 (the command line's colour rule), D249 R7 (what a child
  VM inherits), D299 Z0 (extend, do not redefine).
- **Rulings: D301, Q1–Q9**, **RESOLVED** by the repository owner on
  2026-12-10, every question as recommended. Each dependent passage is
  marked **[Q*n*]**. Ruling these does not accept the RFC.
- **Rulings: D302, R1–R17**, the choices the draft made that D301 did not
  rule, **RESOLVED** by the repository owner on 2026-12-10, "all as
  recommended", each **A**. Each dependent passage is marked **[R*n*]**.
- Source: `docs/research/08-os-shell.md`, which this RFC turns into a design.
  Its measurements were made on `target/release/bund2` 0.61.0, macOS,
  2026-12-10.
- Lands on: `development/0.62.0`.
- Reference SHA: `reference/Bund` 21b40b0; `reference/rust_multistack`
  9a97675; `reference/rust_multistackvm` 4605832.

## Summary

Bund can already run as a shell: `input*` reads lines, `bund.eval` runs
them, and `system.shell` runs one command. Three things are missing. A
program cannot change directory or touch its environment. It cannot run a
program without a shell, or see that program's exit status and standard
error as values. And it has no way to move data between commands except by
building strings. This RFC adds 40 words in six milestones:

- a per-VM working directory and environment, which every path-taking word
  resolves against and every child inherits **[Q7]**;
- `proc.*` words that take an argument LIST and answer
  `{status, stdout, stderr}` **[Q5]**;
- the missing filesystem words **[Q1]**;
- LIST-at-a-time pipe stages with a bound that fails when it is hit
  **[Q3, Q4]**;
- decoration that turns colour off where the reporter does **[Q8]**;
- a `--noexec` restriction beside `--noio` and `--noeval` **[Q6]**.

`bund_examples/bundsh` is written twice: first on today's words, then on
the new ones. No existing word changes meaning **[Z0]**. `conform` and
`coverage` do not move (D72).

## Motivation

Measured on 0.61.0 (research 08 §2, §3):

- **`cd` is impossible.** No word changes directory, and nothing in
  `bund2-stdlib` calls `set_current_dir`. `fs.cwd` only reads the directory
  (`crates/bund2-stdlib/src/host.rs:143-149`). Each `system.shell` is its
  own `/bin/sh`, so `"cd /tmp" sh drop "pwd" sh` answers the directory
  bund2 started in.
- **The environment is invisible.** No word reads or sets a variable. The
  crate reads three variables for its own use: proxies (`host.rs:847`),
  `BUND_LOG_LEVEL` (`crates/bund2-stdlib/src/logging.rs:137`) and `COLUMNS`
  (`crates/bund2-stdlib/src/report.rs:79`).
- **A command's outcome is an error or a string, nothing more.**
  `system.shell` answers standard output, and a non-zero exit is an error
  carrying duct's text (`host.rs:583-622`;
  `reference/Bund/src/stdlib/functions/system/shell.rs:42-52`). Standard
  error goes to the terminal. A program cannot be given standard input.
  Every argument is quoted by hand into `sh_dangerous` (`host.rs:587-591`).
- **A pipe built on the stack reverses order and loses data under a
  bound.** `| … sh lines { noop } loop { … } *loop` hands the consumer the
  lines last first. `ensure_stack_with_capacity` drops a value without a
  word when the stack is full (`crates/bund2-stdlib/src/stack.rs:378-391`;
  `reference/rust_multistack/src/ts_push.rs:52-57`).
- **The console words colour a pipe.** `"ok" console.text.green` writes
  `ESC[38;2;0;255;0m` into a pipe, and so does `display`. The reporter does
  not (D173).

## Current behaviour

This section is the preservation contract. Every word named here keeps its
behaviour exactly, except that a relative path now resolves against the
VM's directory (§S2). That directory starts as the process's, so the two
agree until a program calls `fs.cd`.

### The reading loop

- `input` takes a prompt, reads one line and pushes it trimmed. At Ctrl-C
  or Ctrl-D it pushes nothing (`reference/Bund/src/stdlib/functions/io/input.rs:20-57`,
  the trim at `:44`, end of input at `:46-51`).
- `input*` reads lines in a loop, pushing each one and running a lambda,
  until Ctrl-C or Ctrl-D (`input.rs:95-130`). The prompt is read once
  (`:95-103`).
- Bund2 reads through the VM's `Input` (D112,
  `crates/bund2-stdlib/src/terminal.rs:34-60`), so a piped standard input
  is read line by line. `bund_examples/bund_repl/Makefile`'s `try` target
  drives a session that way.
- The reference's own shell is `bund.prompt { ?try … bund.eval … ! } input*`
  (`reference/Bund/examples/code_snippets/bund_shell.bund:21-30`).

### Running a command

`system.shell`/`sh` and the `.` forms (`host.rs:583-622`, aliases at
`:2167-2168`):

- The string is passed to `/bin/sh -c` unquoted, as the reference does
  (`shell.rs:42`).
- The word answers standard output with **every trailing newline
  trimmed**, and leading and trailing spaces kept (`host.rs:593-596`).
- A non-zero exit is an error: `SYSTEM.SHELL returns: command ["/bin/sh",
  "-c", "exit 3"] exited with code 3` (`:598-600`).
- Standard error passes through to the terminal (`:600-602`).
- Under `--noio` the word is a stub: `bund SYSTEM.SHELL functions disabled
  with --noio` (`shell.rs:65-67,77-83`; `host.rs:1987-1988`).

### The working directory and paths

- `fs.cwd` pushes `current_dir()` and fails with `FS.CWD returned: <e>`
  (`reference/Bund/src/stdlib/functions/filesystem/cwd.rs:10-20`;
  `host.rs:143-149`).
- A relative path is opened against the process's directory by every word
  that opens one:
  - `fs.ls`, `fs.ls.files` and `fs.ls.dir`, which walk recursively
    (`reference/Bund/src/stdlib/functions/filesystem/ls.rs:51-66`;
    `host.rs:160-205`);
  - `fs.cp`, `fs.mv` and `fs.rm` (`host.rs:208-278`);
  - `file.write` (`host.rs:280-326`);
  - `filename`, which is lexical and joins to the working directory
    (`host.rs:328-366`);
  - `fs.is_file` (`host.rs:368-400`);
  - `io.textfile` (`host.rs:402-540`);
  - `use` and `bund.eval-file` (`host.rs:1503-1520`);
  - `csv` and `sqlite` (`crates/bund2-stdlib/src/data.rs:42-55,447`);
  - `save` and `load` (`crates/bund2-stdlib/src/world.rs`);
  - and the SMYSL words that take a path (`crates/bund2-stdlib/src/smysl/`:
    `model.rs`, `probe.rs`, `script.rs`, `text.rs`, `unlock.rs`, `write.rs`).

  This list comes from a search for file-opening calls. M2's first task is
  to confirm it word by word, and criterion 4 holds whatever it finds.
- `file` builds `file://{path}` and needs an absolute path (`host.rs:1475-1483`).
- `system.path.split` and `system.path.filename` are lexical and ungated
  (`reference/Bund/src/stdlib/functions/system/unixpath.rs:99-111`;
  `host.rs:14-20`).

### Restrictions

- `--noio` and `--noeval` are the reference's flags
  (`reference/Bund/src/cmd/mod.rs:139-146`). Each swaps its group of words
  for stubs at registration (`host.rs:4-11,1955-1990`).
- A bundle records them as bits, `FLAG_NOIO` and `FLAG_NOEVAL`, in
  `FLAGS_KNOWN` (`crates/bund2-cli/src/bundle.rs:111-121`).
- An environment variable may add either restriction at start-up and never
  remove one (D78; `crates/bund2-cli/src/main.rs:940-950`, `BUND2_NOIO` and
  `BUND2_NOEVAL`).
- D78 rules that these are word-group switches and must not be called a
  sandbox.
- `vm.spawn` is registered as eight instances, one per combination of
  `--noio`, `--noeval` and `--nocolor`, so a child inherits all three
  (D249 R7; `crates/bund2-runtime/src/vms.rs:21-24,293-310`).
- SMYSL's provider runs `api_key_cmd` as a process
  (`smysl-provider-1.22.0/src/map/auth.rs:72-83`). Under `--noio`, every
  SMYSL word that touches disk is a stub answering SM06
  (`crates/bund2-stdlib/src/smysl/words.rs:15-17,26-27`).

### Stacks, lists and the marker

- `|` is an alias of `nodata` (`crates/bund2-stdlib/src/values.rs:824`).
- `fold` stops at a NODATA and consumes it
  (`reference/rust_multistack/src/ts_list.rs:8-24`; `stack.rs:586-605`).
- `*loop` walks the current stack down to a NODATA
  (`crates/bund2-stdlib/src/seq.rs:175-181`).
- `loop` and `map` walk a LIST (`seq.rs:156-162,274-280`).
- `head` and `tail` take a count and a LIST (`crates/bund2-stdlib/src/singles.rs:1108-1124`).
- There is no `filter` word.

### Output

- `print`, `println`, `nl` and `space` (`crates/bund2-stdlib/src/console.rs:148-180`).
- `console.text.*`, `console.box`, `console.title` and `console.clear`
  write the reference crate's escapes, unconditionally (D214;
  `crates/bund2-stdlib/src/console_text.rs:1-20`).
- `display` prints a `fmt` conditional through termimad
  (`reference/Bund/src/stdlib/functions/system/display.rs:15-77`;
  `singles.rs:897-912`). Measured: markdown tables render.
- The reporter's colour rule: off on a pipe (the `console` crate detects
  it), and off under `--nocolor`, `NO_COLOR` or `BUND2_NOCOLOR`
  (`crates/bund2-cli/src/ui.rs:174-181`; D173).
- Words write through `bund2_api::out`, never `println!`
  (`crates/bund2-api/src/out.rs:1-17`).

### The audit and the honesty tests

`ACTS_ON_HOST` lists the words the palette audit must never run, because
running them writes to the host or starts a process
(`crates/bund2-stdlib/src/lib.rs:630-660`).

## Design

### S1. What this RFC adds, and the rule it keeps

**Forty words, all Bund2's own** (D72), none of whose names exists in Bund2
or in the reference's sources (checked 2026-12-10). Each new word:

- **has a fixed declared effect**, except `filter` and `pipe`, which run
  lambdas and are `opaque` as `map` is;
- **has no `.` workbench form [R1]**, so a trailing `.` on these names stays
  free for later;
- **is unit-tested on Linux in CI and on macOS on the owner's machine**, and
  its doc comment says which systems it was measured on **[Q9]**;
- **reports failures as `<NAME> returns: <reason>`**, with the name in
  capitals, as the host words do (`host.rs:146,324`) **[R2]**;
- **never panics** (D37).

No existing word is renamed, removed or given a new meaning **[Q1, Z0]**.
The one widening is §S2's: a relative path resolves against the VM's
directory, which equals the process's until `fs.cd` changes it.

### S2. The VM's working directory and environment **[Q7]**

**A new seam, `bund2_api::os::Context`:**

- `cwd`: the directory, or the error `current_dir()` gave when the context
  was made;
- `env`: an ordered map from `OsString` to `OsString`;
- `pipe_bound`: §S5's bound.

`Context::from_process()` reads `current_dir()` and `vars_os()` once. The
`Vm` trait gains `fn context(&self) -> &os::Context` and
`fn context_mut(&mut self) -> &mut os::Context`. They are **required, with
no default**, as `cells` is, so an implementor cannot forget them.

**Who makes one.**

- An interpreter made by `Runtime` takes `from_process()`.
- `vm.spawn` serialises the parent's context and the child rebuilds it.
  On Unix, paths and variables cross as bytes, through `OsStrExt`. This
  extends D249 R7 with "the parent's directory and environment, as they are
  when `vm.spawn` runs".
- `debug.break.if`'s condition VM, which already inherits the program's
  restrictions, inherits its context too **[R3]**.

**How a path resolves.** `Context::resolve(p)`:

- an absolute `p` is unchanged;
- a relative `p` is joined to `cwd`;
- if `cwd` failed at start, `p` is unchanged, so it fails as it does today.

Every word in "Current behaviour — the working directory" opens
`resolve(p)` instead of `p`. `filename` absolutizes against `cwd`. `fs.cwd`
answers `cwd`, or its stored error with the reference's text,
`FS.CWD returned: <e>`. `file` is unchanged: it needs an absolute path
already.

**What a child process sees.** `system.shell` and every `proc.*` run with
`current_dir(cwd)` and exactly `env` (`env_clear` then `envs`). Until a
program calls `fs.cd` or `env.set`, that is the process's own directory and
environment, so `system.shell` is unchanged.

**Why not the process's directory.** `set_current_dir` and `set_var` are
process-wide, and `vm.spawn` puts VMs on threads in one process. A per-VM
context also means Bund2 never calls `set_var`, which Rust 2024 marks
`unsafe`.

**The words** (all gated by `--noio`; effects as `consumes → produces`):

| Word | Effect | Does |
|---|---|---|
| `fs.cd` | 1 → 0 | `"dir" fs.cd`. Resolves the path, requires an existing directory, and stores it canonicalised: physical, with links resolved **[R4]**. Sets `PWD`, and `OLDPWD` to the old `cwd`, in `env`, as a shell does **[R4]**. No `~` expansion: that is `system.path.expand`'s job. |
| `env.get` | 1 → 1 | `"NAME" env.get` answers the value. An unset name is `ENV.GET returns: NAME is not set`. A value that is not UTF-8 is a refusal naming the variable **[R5]**. |
| `env.has` | 1 → 1 | BOOL. |
| `env.set` | 2 → 0 | `"NAME" "value" env.set`: name beneath, value on top, as `set` reads. Refuses a name that is empty or contains `=` or NUL, and a value that contains NUL. |
| `env.unset` | 1 → 0 | Unsetting an absent name is not an error. |
| `env.all` | 0 → 1 | A MAP of every UTF-8 pair. Pairs that are not UTF-8 are left out of the MAP but stay in `env`, so children still receive them unchanged **[R5]**. |
| `env.home` | 0 → 1 | `HOME` from `env`. Fails when it is unset. |
| `env.user` | 0 → 1 | `USER`, else `LOGNAME`, from `env`. Fails when both are unset. |

### S3. Running programs **[Q5]**

`system.shell` is kept exactly. The new words never pass through a shell:
the first element of the LIST is the program, and the rest are its
arguments, each passed as it is. No quoting is needed, so nothing can be
injected.

| Word | Effect | Does |
|---|---|---|
| `proc.run` | 1 → 1 | The operand is a LIST of STRINGs (argv), or a MAP `{argv: LIST, stdin: STRING}`. Runs the program to completion and answers a MAP `{status: INTEGER, stdout: STRING, stderr: STRING}`. A non-zero status is a value, not an error. |
| `proc.exec` | 1 → 1 | argv as for `proc.run`, with standard input, output and error **inherited**, so `vi` and `less` work. Answers the status as an INTEGER. Bund2's standard output is flushed first. |
| `proc.which` | 1 → 1 | `"name" proc.which` answers a LIST of the absolute paths of executables of that name on `env`'s `PATH`, in `PATH` order. The LIST is empty when there are none, so the word never fails on absence. A name containing `/` answers itself (resolved) if it is executable, else `[ ]`. |
| `proc.pid` | 0 → 1 | The process's id. Every VM in the process answers the same. |

**Details [R6]:**

- **The program is searched for on `env`'s `PATH`**, not the process's. A
  test sets `PATH` with `env.set` and runs a script that exists only there.
- **Output is kept exactly**: no trimming, unlike `system.shell`. It is
  decoded as UTF-8 with invalid bytes replaced (U+FFFD).
- **A program killed by a signal** answers `status` 128 + N, as shells do,
  plus a `signal: N` key.
- **`stdin` is written from a second thread**, so a program that fills its
  output pipe before it finishes reading cannot deadlock the call.
- **Refusals:** an operand that is not a LIST or MAP; an empty argv; an
  element that is not a STRING; a program that cannot be started
  (`PROC.RUN returns: <program>: <io error>`, for example not found or not
  executable). Starting is the only failure. An exit status never is.
- **Output is not bounded.** `proc.run` holds all of it in memory, as
  `system.shell` does today. §S5's bound applies between pipe stages, and a
  streaming `proc` stage belongs to D301's later "B" milestone.

Background processes (`spawn`, `wait`, `kill`) and job control are out of
scope (§S9).

### S4. `--noexec` **[Q6]**

- **A new flag, beside `--noio`.** `bund2 script --noexec` and
  `bund2 build --noexec`. `HostOptions` gains `noexec`. The bundle gains
  `FLAG_NOEXEC = 1 << 2`, added to `FLAGS_KNOWN`. `BUND2_NOEXEC` may add it
  at start-up and never remove it (D78). `bund2 build --inspect` lists it.
  The struct literal at `main.rs:946` must be extended explicitly; its
  comment exists to force exactly that choice.
- **What it stubs:** `proc.run`, `proc.exec`, `proc.which`, `proc.pid`,
  `system.shell` and `system.shell.`. Each fails with
  `bund <GROUP> functions disabled with --noexec`, in the reference's
  pattern.
- **Under both flags**, the `--noio` text is reported, because `--noio`
  is the older restriction **[R7]**.
- **Every new word is also under `--noio` [Q6, A inside B]**, including the
  read-only ones: `env.get`, `fs.stat`, `term.size`. The one exception is
  `system.path.join`, `.parent` and `.ext`: they are lexical and read
  nothing, so they stay ungated, as the reference leaves
  `system.path.split` (`unixpath.rs:99-111`) **[R8]**. `system.path.expand`
  reads `HOME` and is gated.
- **SMYSL.** A provider configured with `api_key_cmd` starts a process. So
  under `--noexec` the SMYSL words that `--noio` stubs are stubbed too, with
  SM06's pattern and `--noexec` in the text **[R9]**.
- **`vm.spawn`** becomes sixteen instances, one per combination of four
  flags, so a child inherits `--noexec` too (extending D249 R7).
- **What `--noexec` leaves ungated, stated as D78 requires.** It removes
  the words that start a process. It does not stop a program that fetches
  code (`url`, `use` under `--noio` alone; D79), and it is not a sandbox.

### S5. Pipes, a LIST at a time **[Q3, Q4]**

A stage is any word or lambda that takes one LIST and leaves one. The
existing `map`, `head`, `tail`, `sort`, `unique` and `len` are already
stages. Three words are added:

| Word | Effect | Does |
|---|---|---|
| `filter` | opaque(2) | `[ … ] { pred } filter` keeps the elements for which the lambda leaves `true`, in order. The same operand shape as `map` (`seq.rs:274-280`). A body that leaves anything other than a BOOL is a refusal. |
| `pipe` | opaque(2) | `<LIST> [ stage₁ stage₂ … ] pipe`. Runs each stage with the current LIST on top. A stage must leave exactly one value more than it found beneath it, and that value must be a LIST: `PIPE returns: stage 2 left no LIST`. When a LIST is longer than the bound, the pipe **fails**: `PIPE returns: stage 2 left 120000 values, over the bound of 100000` **[Q4 C]**. The input LIST is checked against the bound before stage 1. A stage is a LAMBDA, or a STRING naming a word **[R10]**. |
| `pipe.bound` | 1 → 0 | Sets the VM's bound, a positive INTEGER. The default is 1 048 576 values **[R11]**. It lives in the context, so a `vm.spawn` child inherits it. |

**The order is the LIST's**, so nothing is reversed. A producer is any word
that answers a LIST: `"cmd" sh lines`, `proc.run`'s `stdout` through
`lines`, `fs.list`, `fs.glob`.

**Why count values and not bytes.** A count can be checked at each stage
for the cost of one `len`. A byte measure of a value graph cannot. The
bound guards the pipe's own growth, not the process's memory, and
`proc.run`'s output is unbounded (§S3).

**What comes later, and is not built here.** D301's Q4 B: stages as VMs
joined by bounded bus channels, a writer blocking when its channel is full,
and a streaming producer over a child's output. It needs a ruling on how a
stage's VM is described, and gets its own RFC or amendment.

`ensure_stack_with_capacity`, `fold`, `*loop` and `|` are unchanged **[Z0]**.

### S6. Filesystem words **[Q1]**

All are gated by `--noio` except the three lexical path words (§S4). Every
path resolves through `Context::resolve`.

| Word | Effect | Does |
|---|---|---|
| `fs.list` | 1 → 1 | One directory level: a LIST of entry **names** in byte order, hidden entries included. Unlike `fs.ls`, it does not recurse, and its order is deterministic **[R12]**. |
| `fs.glob` | 1 → 1 | A LIST of matching paths, sorted, always case-sensitive. A relative pattern gives relative paths. Uses the `glob` crate, a new dependency that must pass `cargo deny` **[R12]**. |
| `fs.stat` | 1 → 1 | A MAP `{kind, size, modified, mode}`. `kind` is `"file"`, `"dir"`, `"symlink"` or `"other"`. A link is described, not followed (`symlink_metadata`). `modified` is whole seconds since the Unix epoch. `mode` is the permission bits as an INTEGER **[R13]**. |
| `fs.exists` | 1 → 1 | BOOL. Follows links. |
| `fs.is_dir` | 1 → 1 | BOOL. Follows links. |
| `fs.mkdir` | 1 → 0 | Creates the directory and any missing parents. An existing directory is not an error. |
| `fs.rmdir` | 1 → 0 | Removes an **empty** directory. Recursive removal stays `fs.rm`'s. |
| `fs.touch` | 1 → 0 | Creates the file if it is missing, else sets its modification time to now. |
| `file.read` | 1 → 1 | The whole file as a STRING, from a plain path, relative paths included, unlike `file`. A file that is not UTF-8 is a refusal. |
| `file.append` | 2 → 0 | `"text" "name" file.append`: the operand order of `file.write` (`host.rs:287`). Creates the file if it is missing. |
| `fs.symlink` | 2 → 0 | `"target" "link" fs.symlink`. |
| `fs.readlink` | 1 → 1 | The link's target as stored. |
| `fs.realpath` | 1 → 1 | Canonical and physical, and the path must exist. `filename` stays lexical. |
| `fs.chmod` | 2 → 0 | `"path" mode fs.chmod`. The mode is an INTEGER, or a STRING of octal digits such as `"755"` **[R13]**. |
| `fs.tempdir` | 0 → 1 | Creates a new directory under `env`'s `TMPDIR`, or the OS default, and answers its path. It is not removed automatically. |
| `system.path.join` | 1 → 1 | A LIST of STRINGs joined as one path. Lexical and ungated. |
| `system.path.parent` | 1 → 1 | The path without its last component. `""` when there is none. Lexical and ungated. |
| `system.path.ext` | 1 → 1 | The extension without its dot. `""` when there is none. Lexical and ungated. |
| `system.path.expand` | 1 → 1 | A leading `~` or `~/` becomes `env`'s `HOME`. Nothing else is expanded. Gated. |

**Where macOS and Linux differ.** These answers can differ between the two
systems, and each word's tests must pin both:

- APFS is case-insensitive by default, so `fs.exists` on a wrong-case name
  differs, while `fs.glob` stays case-sensitive on both.
- `TMPDIR` is a per-user `/var/folders` path on macOS and usually unset on
  Linux.
- `io.textfile` on a directory already differs (`host.rs:452-456`).

### S7. Decoration **[Q8]**

`console.text.*`, `console.box`, `display` and `io.banner` are unchanged.
The new words follow the reporter's rule (D173): colour is off when
standard output is not a terminal, or under `--nocolor`
(`HostOptions::nocolor`), `NO_COLOR` or `BUND2_NOCOLOR`. The two variables
are read from the VM's `env`, so a program can turn colour off for itself
**[R14]**.

| Word | Effect | Does |
|---|---|---|
| `string.style` | 2 → 1 | `"text" "bold red" string.style` answers the text wrapped in escapes, or unchanged when colour is off. A style is space-separated names: `bold`, `dim`, `italic`, `underline`, the eight colours, `bright-` forms of each, and `on-` forms for backgrounds. An unknown name is a refusal. Ungated. |
| `console.table` | 1 → 1 | A LIST of MAPs, or a LIST of LISTs, answered as a STRING table drawn with `comfy-table`, which the reporter already uses. For MAPs the columns are the union of keys in first-seen order. The table is bounded by the terminal's width when there is one. Without colour it keeps its borders and drops its escapes. Ungated **[R15]**. |
| `term.is_tty` | 0 → 1 | BOOL: is standard output a terminal. Gated. |
| `term.size` | 0 → 1 | A MAP `{columns, rows}` from the terminal, through `terminal_size`, already a dependency (`crates/bund2-stdlib/src/banner.rs:95`). Fails when standard output is not a terminal. Gated. |
| `eprint`, `eprintln` | 1 → 0 | Write a value's text to standard error through `out::stderr`. The program's own output, not a diagnostic. Ungated, as `print` is **[R16]**. |

A prompt that changes per line needs no new word: `bundsh` loops on
`input`, which takes its prompt each time (`input.rs:30-38`), rather than
on `input*`, which reads it once.

### S8. `bund_examples/bundsh` **[Q2]**

**Stage A (M1), today's words only:**

- a loop on `bundsh.line`, as `bund_repl` has (`bund_examples/bund_repl/repl.bund`);
- a banner, and a `fmt` welcome through `display`;
- builtins `help`, `stack`, `clear` and `exit`;
- **a line is Bund. A line starting with `!` sends the rest to `sh` under
  `?try`**, so a failing command reports and the loop goes on;
- a `|` pipeline demonstration over `sh`'s lines;
- an `ls` builtin drawing `fs.ls.files` as a markdown table through
  `display`.

Its README lists the walls it hits (no `cd`, no environment, no status, no
`vi`), each pointing to the milestone that removes it.

**Stage B (M7), on the new words:**

- `cd` with `~` and `-`;
- a prompt showing the directory and the last status, coloured by
  `string.style`;
- `env`, `which`, and `!cmd` through `proc.run` with its status kept;
- `!!cmd` through `proc.exec` for interactive programs **[R17]**;
- `ls -l` as a `console.table` over `fs.stat`;
- a `pipe` builtin.

**Tests.** Both stages have an `expected.txt`. Each test runs a scripted
session through a pipe, in a scratch directory the test creates, with
`NO_COLOR` set, as `bund_examples/epistemic_ledger`'s test does.

### S9. Not in this RFC

- **Background processes and job control.** That means `proc.spawn`,
  `proc.wait`, `proc.kill`, `fg` and Ctrl-Z. Job control needs process
  groups and terminal ownership, and is where a shell's complexity lives.
- **Streaming and blocking pipes.** D301 Q4 B, later (§S5).
- **Windows** **[Q9]**.
- **Completion and syntax highlighting** in `bundsh`'s editor.
- **Changing `console.text.*` or `display` for pipes [Q8]**, or
  `ensure_stack_with_capacity`'s bound **[Z0]**.

## Preservation analysis

| Behaviour | Disposition |
|---|---|
| `system.shell`: `/bin/sh -c`, stdout only, trailing newlines trimmed, its error texts, stderr passed through, its `--noio` stub | **Preserved exactly.** Its child now runs in the VM's directory and environment, which equal the process's until `fs.cd` or `env.set`. No program that runs on the reference can call either. |
| `system.shell` under `--noexec` | **New**, under a flag the reference does not have. |
| Relative paths in the words listed under "Current behaviour" | **Preserved** for every program that does not call `fs.cd`. After `fs.cd` they resolve against the new directory, which is the point of `fs.cd`. |
| `fs.cwd`: answer and failure text | **Preserved.** The failure is taken when the context is made rather than at the call. That differs only if the process's directory disappears between the two, and nothing in a program can cause that except outside interference. |
| `fs.ls` recursion and order, `filename` lexical, `file` absolute-only, `io.textfile`'s F159 | **Preserved.** New words sit beside them. |
| `input`, `input*`, `bund.prompt` | **Preserved.** |
| `|`, `fold`, `*loop`, `ensure_stack_with_capacity` | **Preserved.** |
| `console.text.*`, `console.box`, `display`, `io.banner` | **Preserved**, colour included **[Q8]**. |
| `--noio`, `--noeval`: their groups, texts and bundle bits | **Preserved.** `--noio` gains the new words, which no reference program can call. |
| `vm.spawn` inheritance | **Extended**: the context and `--noexec` (D249 R7 amended by this RFC's acceptance). |
| SMYSL words | **Preserved**, plus `--noexec` stubs **[R9]**. |
| `conform` 143/159, CEILING 143/159; `IMPLEMENTED` 597/602, `COVERAGE` 577/602 | **Unchanged** (D72): no new name is in the reference's registry. |

### Assumptions, stated

- **A1.** Rust's `Command` searches the child's `PATH` when the caller has
  set `PATH` explicitly. §S3's test checks this rather than relying on it.
- **A2.** No word in Bund2 sets the process's directory or environment
  today. This was checked by searching `bund2-stdlib` and `bund2-api` for
  `set_current_dir`, `set_var` and `remove_var` on 2026-12-10, together
  with `bund2-interp` and `bund2-runtime`. The one hit is a test that
  sets `BUND2_JIT_THRESHOLD` (`crates/bund2-runtime/src/tier.rs:2486-2541`),
  not shipped code. If an
  embedder does, the context, which was read at start, will not see it.
  That is the point of a per-VM context, and is stated in its doc comment.
- **A3.** Whether a program under `system.shell` can use the terminal when
  bund2 runs on one is not measured **[UNGROUNDED]**, Q72. `proc.exec`
  exists so the answer does not matter to `bundsh`.

## Alternatives considered

- **A process-wide `cd`** (D301 Q7 A). Rejected: a race between `vm.spawn`
  threads, and `set_var` is `unsafe` for the same reason.
- **Changing `system.shell` to answer a MAP** (Q5 B). Rejected: it
  redefines a reference word (Z0).
- **A FIFO stack, or producers that push in reverse** (Q3 B, C). Rejected
  for this RFC. One revives F27's dead path and D29's settled words; the
  other is a convention every producer must remember.
- **Making `ensure_stack_with_capacity` fail instead of dropping.**
  Rejected: it redefines a reference word. `pipe`'s bound is new and
  separate.
- **One `os.*` namespace** (Q1 B). Rejected: `fs.cd` belongs beside `fs.cwd`.
- **Gating processes with `--noio` alone** (Q6 A). Rejected: a bundle
  should be able to refuse starting programs while still reading files.
- **`.` forms for every new word.** Not chosen **[R1]**. Nothing in the
  shell needs them, and adding them later is additive.

## Acceptance criteria

1. **Numbers unchanged.** `cargo xtask conform` reads 143/159, CEILING
   143/159, and `cargo xtask coverage` reads `IMPLEMENTED` 597/602 and
   `COVERAGE` 577/602, before and after every milestone.
2. **Forty names.** `bund2 words` lists exactly the 40 names of §S2–§S7 in
   addition to today's 1350. `bund2 effects` declares each as the tables
   say, and `cargo xtask effects` agrees, or records each disagreement
   with its reason.
3. **The context seam.** `Vm::context` and `Vm::context_mut` are required
   trait methods, and every implementor in the workspace provides them. A
   unit test shows a `vm.spawn` child answering the parent's `fs.cwd` and
   `env.get` after the parent's `fs.cd` and `env.set`. Another shows two
   sibling VMs on threads holding different directories at once.
4. **Every path word resolves against the context.** For each word listed
   under "Current behaviour — the working directory", as M2 confirms the
   list, a test calls `fs.cd` into a scratch directory and shows a relative
   path resolving there. The list and the tests are kept in step by a test
   that names them.
5. **`system.shell` unchanged.** Its existing tests pass unmodified. A new
   test shows its child running in the VM's directory with the VM's
   environment.
6. **`proc.run`:**
   - status, stdout and stderr come back exactly;
   - a non-zero status is a value, not an error;
   - a signal-killed child gives 128 + N and a `signal` key;
   - `stdin` is fed, and a 1 MiB round trip through `cat` does not
     deadlock;
   - the program is found on `PATH` as set by `env.set`;
   - each refusal of §S3 has a test.
7. **`proc.exec`.** It runs a program with inherited standard streams and
   answers its status. Tested with `sh -c 'exit 7'`.
8. **`--noexec`:**
   - each word of §S4 is a stub with its text;
   - under both `--noio` and `--noexec`, the `--noio` text is reported;
   - `bund2 build --noexec` records the bit and `--inspect` prints it;
   - `BUND2_NOEXEC=1` adds it, and no variable removes it;
   - a `vm.spawn` child inherits it;
   - the SMYSL words are stubbed under it.
9. **`--noio`.** Every new word except the three lexical path words,
   `string.style`, `console.table`, `filter`, `pipe`, `pipe.bound`,
   `eprint` and `eprintln` is a stub under `--noio`, each with its text.
10. **The audit.** Every new word that writes to the host or starts a
    process is in `ACTS_ON_HOST` (`crates/bund2-stdlib/src/lib.rs`):
    `fs.mkdir`, `fs.rmdir`, `fs.touch`, `file.append`, `fs.symlink`,
    `fs.chmod`, `fs.tempdir`, `fs.cd`, `proc.run`, `proc.exec` and
    `eprint`/`eprintln`. A test fails if a registered `proc.`, `fs.` or
    `file.` word that writes is missing from it.
11. **`pipe`:**
    - stages run in order;
    - order is preserved end to end;
    - a stage that leaves no LIST is refused;
    - a LIST over the bound fails with the stated text, at the stage that
      made it;
    - `pipe.bound` is inherited by a `vm.spawn` child.
12. **Filesystem words.** Each has tests of its answer and its refusals.
    The case-sensitivity and `TMPDIR` differences are tested on both
    systems.
13. **Decoration:**
    - `string.style` and `console.table` emit escapes on a terminal and
      none on a pipe, or under `NO_COLOR` (whether from the process or set
      by `env.set`), `BUND2_NOCOLOR` or `--nocolor`;
    - `console.text.green`'s bytes on a pipe are unchanged.
14. **`bundsh`.** Stage A and Stage B each build with `make`. Each passes a
    CLI test comparing a scripted session with its `expected.txt`, run in a
    scratch directory with `NO_COLOR=1`. Both are listed in
    `bund_examples/README.md`.
15. **Platforms.** CI (Linux) runs every test. The owner's macOS run of
    `cargo test -p bund2-stdlib` passes before each milestone is
    committed. Each new word's doc comment names the systems it was
    measured on.
16. **No panic.** `cargo clippy --workspace -- -D warnings` passes under the
    workspace's denied lints. No `unwrap`, `expect` or `panic!` in shipped
    code.
17. **Q72** is grounded by a measurement at a terminal before acceptance,
    or carried forward explicitly.

## Implementation plan

| M | Content | Criteria |
|---|---|---|
| **M1** | `bund_examples/bundsh`, stage A, on today's words | 1, 14 (stage A) |
| **M2** | `os::Context`, the `Vm` methods, `resolve` in every path word, `fs.cwd` through it, `vm.spawn` and the debugger child inheriting it; `fs.cd`, `env.*` | 1, 2, 3, 4, 5, 9, 10, 15, 16 |
| **M3** | `proc.*`, `--noexec` (flag, bundle bit, variable, sixteen `vm.spawn` instances, SMYSL stubs) | 6, 7, 8 |
| **M4** | §S6's filesystem and path words | 12 |
| **M5** | `filter`, `pipe`, `pipe.bound` | 11 |
| **M6** | `string.style`, `console.table`, `term.*`, `eprint`, `eprintln` | 13 |
| **M7** | `bundsh` stage B; release notes | 14 (stage B), 17 |

## Open questions

D301 ruled Q1–Q9. The readings below were this draft's, and D302 ruled
every one as written ("all as recommended", 2026-12-10). They are kept
here as the index to the **[R*n*]** marks.

- **R1.** No `.` workbench forms for the new words.
- **R2.** Failure texts: `<NAME> returns: <reason>`, with the name in
  capitals.
- **R3.** `debug.break.if`'s condition VM inherits the context.
- **R4.** `fs.cd` stores the canonical, physical path, and sets `PWD` and
  `OLDPWD`.
- **R5.** An environment value that is not UTF-8: `env.get` refuses it,
  `env.all` leaves it out, and a child still receives it.
- **R6.** `proc.run` keeps output exactly, decodes lossily, reports a
  signal as 128 + N plus `signal`, and fails only when the program cannot
  be started.
- **R7.** Under `--noio` and `--noexec` together, the `--noio` text is
  reported.
- **R8.** `system.path.join`, `.parent` and `.ext` are lexical and
  ungated, as `system.path.split` is.
- **R9.** `--noexec` also stubs the SMYSL words that `--noio` stubs.
- **R10.** A `pipe` stage is a LAMBDA, or a STRING naming a word.
- **R11.** `pipe.bound`'s default is 1 048 576 values.
- **R12.** `fs.list` answers names in byte order. `fs.glob` is always
  case-sensitive and adds the `glob` crate.
- **R13.** `fs.stat`'s `modified` is epoch seconds and `mode` an INTEGER.
  `fs.chmod` takes an INTEGER or a STRING of octal digits.
- **R14.** The colour rule's variables are read from the VM's `env`.
- **R15.** `console.table` answers a STRING, rather than printing.
- **R16.** `eprint` and `eprintln` are named beside `print` and are
  ungated.
- **R17.** In `bundsh`, `!!cmd` runs through `proc.exec`.
- **Q72** (`docs/registers/open-questions.md`): `system.shell` at a
  terminal, unmeasured **[UNGROUNDED]**.
