# RFC-0025: Bund as an operating-system shell

- Status: **Accepted** (2026-12-14) by the repository owner ("accept"),
  at revision 20, after nineteen reviews and their amendments. On
  acceptance RFC-0006 §B3a and RFC-0007's two rows were amended and Q72's
  entry updated (criteria 17 and 20). The choices revision 20 made for
  the nineteenth review's N2 and N3 (SM06 checked by building the
  refusal; the owner's SMYSL run before M3's commit) are accepted with
  it. Revision 20 (2026-12-14). Revision 1 (`3d9df19`) was
  reviewed in `docs/rfc/reviews/RFC-0025-review-2026-12-10.md`, revision 2
  (`d9dc87b`) in `docs/rfc/reviews/RFC-0025-review-2026-12-11.md`,
  revision 3 (uncommitted) in
  `docs/rfc/reviews/RFC-0025-review-2026-12-11-r3.md`, and revision 4
  (`987b15a`) in `docs/rfc/reviews/RFC-0025-review-2026-12-11-r4.md`, and
  revision 5 (`c3b2037`) in
  `docs/rfc/reviews/RFC-0025-review-2026-12-11-r5.md`, and revision 6
  (uncommitted) in `docs/rfc/reviews/RFC-0025-review-2026-12-11-r6.md`,
  and revision 7 (`48e806f`) in
  `docs/rfc/reviews/RFC-0025-review-2026-12-11-r7.md`, and revision 8
  (uncommitted) in `docs/rfc/reviews/RFC-0025-review-2026-12-11-r8.md`,
  and revision 9 (`b9f60aa`) in
  `docs/rfc/reviews/RFC-0025-review-2026-12-12.md`, and revision 10
  (`0a630ea`) in `docs/rfc/reviews/RFC-0025-review-2026-12-12-r2.md`,
  and revision 11 (`61bfeca`) in
  `docs/rfc/reviews/RFC-0025-review-2026-12-12-r3.md`, and revision 12
  (`7ef2498`) in `docs/rfc/reviews/RFC-0025-review-2026-12-12-r4.md`,
  and revision 13 (`957b7bc`) in
  `docs/rfc/reviews/RFC-0025-review-2026-12-13.md`, and revision 14
  (uncommitted) in `docs/rfc/reviews/RFC-0025-review-2026-12-13-r2.md`,
  and revision 15 (`3fc63aa`) in
  `docs/rfc/reviews/RFC-0025-review-2026-12-13-r3.md`, and revision 16
  (`e9d1134`) in `docs/rfc/reviews/RFC-0025-review-2026-12-14.md`, and
  revision 17 (`3ded460`) in
  `docs/rfc/reviews/RFC-0025-review-2026-12-14-r2.md`, and revision 18
  (`2bf419d`) in `docs/rfc/reviews/RFC-0025-review-2026-12-14-r3.md`,
  and revision 19 (`e61ad76`) in
  `docs/rfc/reviews/RFC-0025-review-2026-12-14-r4.md`. Appendices A to S
  map each finding to the passage that answers it. The appendices are a
  record: a line number in one is as of the revision it answered, and
  the body is what holds now.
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
  handed. R23 then governs the answers and messages a word composes
  itself, as D308 and D309 complete it (the fourth review's M1). Marked
  **[D307]**.
- **Ruling: D308**, **RESOLVED** by the repository owner on 2026-12-11:
  **A**. D307 covers any text that code composes from the path it is
  handed, answers included (the fifth review's M1). Marked **[D308]**. The
  owner also confirmed that R27 covers the locale reads (the fifth
  review's N6), recorded in D309.
- **Ruling: D309**, **RESOLVED** by the repository owner on 2026-12-11:
  **A**. An answer whose structure the word knows, a walk's entries or a
  glob's matches, is re-rooted at the operand by path components. Only
  text whose structure the word does not know names the path it was
  handed (the sixth review's M1). Marked **[D309]**.
- **Ruling: D310**, **RESOLVED** by the repository owner on 2026-12-11,
  each row as recommended. `fs.glob` walks for itself, matching names with
  the `glob` crate's `Pattern` and refusing a name that is not UTF-8, and
  builds each answer from the pattern as written; `*` and `?` do not match
  a leading dot; `cargo xtask cite` softens only Q30's line numbers in the
  registers (the seventh review's M1 and M2). Marked **[D310]**. The
  owner also confirmed four readings recorded under D310: `fs.glob`
  refuses an unreadable directory and keeps a leading `./`; `fs.tempdir`
  falls back to `/tmp`; `fs.cd` with no current directory leaves `OLDPWD`
  unset.
- **Ruling: D311**, **RESOLVED** by the repository owner on 2026-12-12,
  each row as recommended (the eighth review's M1-M4 and N14). `fs.glob`
  matches literal components by exact name; never answers `.` or `..`
  for a pattern component;
  answers `[ ]` for a missing prefix; does not descend into a linked
  directory under `**`; treats a trailing `**` as the crate does. `console.table`
  follows R14 with no `comfy-table` styling or terminal check. In a
  register, `cite` fails only a citation into `reference/`. R27's general
  reading is confirmed. Marked **[D311]**.
- **Ruling: D312**, **RESOLVED** by the repository owner on 2026-12-12
  (the ninth review's M3 and M2). `fs.glob` refuses a non-UTF-8 name only
  where an answer could be lost: a pattern component matched against its
  directory, or `**` that would answer it or descend into it.
  `console.table` bolds the header text of a LIST of MAPs and nothing
  else. Marked **[D312]**. The owner also confirmed six readings recorded
  under D312, all on 2026-12-12: a literally named linked base of `**` is
  entered; a component's error position counts in the operand; `"sub//"`
  answers `sub`; in a removed directory `fs.glob` answers what reading
  `.` gives; a non-UTF-8 link to a directory that `**` would answer is
  refused; and a non-UTF-8 name no component could answer, a dot name
  under a component without a leading literal `.` or a non-directory
  where a directory is needed, is passed over. It further confirmed, on the same
  day, six readings revision 12 made: `"."` after `fs.cd` into a removed
  directory answers `[ ]`; and `console.table`'s column order, cell text,
  empty cells, refusals, and `""` for an operand with no columns (§S7).
  On the same day the owner ruled `string.style`'s escapes (16-colour
  SGR codes, each closed by its own reset) and confirmed that a final
  `..` in a removed directory answers as a final `.` does, both recorded
  under D312, with the owner's choice of `UTF8_ROUND_CORNERS` for
  `console.table`. The owner also confirmed three readings revision 13
  made, D312 readings 14-16: `console.table`'s refusal order, and
  `string.style`'s refusal of two colours and its empty style. On
  2026-12-13 the owner kept `string.style`'s bytes and corrected their
  stated reason (nesting holds across groups only), ruled that a
  `console.table` cell's escapes are measured as text, and confirmed
  readings 17 and 18 (§S7), and then readings 19-24, revision 14's
  `string.style` edges: whitespace and case, a repeated name, `red
  bright-red`, refusal order, non-STRING operands, an empty text. On
  the same day it ruled three more, recorded under D312: a `metadata`
  error other than "not found" in `fs.glob`'s walk is a refusal;
  `"red red"` is refused as a repeat; and a bad style on an empty text
  is refused. It also confirmed readings 25 and 26: a whitespace-only
  style is empty, and a refusal echoes the style as written. On
  2026-12-14 it ruled the new words' shallow-stack text (the existing
  words' wording, the name in capitals) and confirmed reading 27,
  `string.style`'s whole check order, both under D312, then readings
  28 and 29: a non-UTF-8 name whose `metadata` fails gets the "not
  UTF-8" text, and `"*"` answers a self-link; and reading 30: a `**`
  reads a link's target only where it would answer it, and never enters
  one. Later that day it confirmed, under D312, that SMYSL's `--noexec`
  stubs carry SM06, as its `--noio` stubs do, and the two dated notes
  glossing reading 30.
- Ruling these does not accept the RFC.
- Source: `docs/research/08-os-shell.md`. Its measurements were made on
  `target/release/bund2` 0.61.0, macOS, 2026-12-10. So were this
  revision's.
- Lands on: `development/0.62.0`.
- Reference SHA: `reference/Bund` 21b40b0; `reference/rust_multistack`
  9a97675; `reference/rust_multistackvm` 4605832. Crates read in
  `~/.cargo/registry`, at the locked versions: `duct` 0.13.7,
  `terminal_size` 0.4.4, `unicode-width` 0.2.2, `convert_case` 0.7.1, `smysl-provider` 1.22.0, `fs_extra` 1.3.0,
  `graphitesql` 0.1.7, `csv` 1.4.0, `sys-locale` 0.3.2, `scan_dir` 0.3.3,
  `glob` 0.3.4, `rustyline` 14.0.0, `crossterm` 0.29.0, `termimad` 0.31.3,
  `redb` 4.2.0, `comfy-table` 7.2.2, `path-absolutize` 3.1.1, and
  `console` 0.15.11, the
  version `bund2-cli` pins (the `console` dependency in
  `crates/bund2-cli/Cargo.toml`). The Rust standard library is the
  toolchain's, 1.95.0.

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
  directory (`fs_cwd` in `crates/bund2-stdlib/src/host.rs`). Each
  `system.shell` is its own `/bin/sh`, so `"cd /tmp" sh drop "pwd" sh`
  answers the directory bund2 started in.
- **A program cannot see its environment.** No word reads or sets a
  variable. Bund2 reads several variables for its own purposes (§S2, "What
  reads which environment"), and a program can read none of them.
- **A command's outcome is an error or a string, nothing more.**
  `system.shell` answers standard output, and a non-zero exit is an error
  carrying duct's text (`system_shell` in `host.rs`;
  `reference/Bund/src/stdlib/functions/system/shell.rs:42-52`). Standard
  error goes to the terminal. A program cannot be given standard input.
  The command string is passed unquoted (the doc comment of
  `system_shell`, `host.rs`), so any quoting is the program's to do by
  hand.
- **A pipe built on the stack reverses order and loses data under a
  bound.** `| … sh lines { noop } loop { … } *loop` hands the consumer the
  lines last first. `ensure_stack_with_capacity` drops a value without a
  word when the stack is full (`crates/bund2-stdlib/src/stack.rs`,
  `ensure_stack_with_capacity`;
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
  `Terminal` in `crates/bund2-stdlib/src/terminal.rs`). Measured: a piped standard
  input is read line by line, which is how `bund_examples/bund_repl/Makefile`'s
  `try` target drives a session.
- The reference's own shell is `bund.prompt { ?try … bund.eval … ! } input*`
  (`reference/Bund/examples/code_snippets/bund_shell.bund:21-30`).

### Running a command

`system.shell`/`sh` and the `.` forms (`system_shell` in `host.rs`, the
aliases in `register`):

- The string is passed to `/bin/sh -c` unquoted, as the reference does
  (`shell.rs:42`).
- The word answers standard output with **every trailing `\n` and `\r`
  trimmed**, and leading and trailing spaces kept. That is duct's `read()`
  (`duct-0.13.7/src/lib.rs:279-287`; the doc comment of `system_shell` in
  `host.rs`, "What `read` does to the output", names the newlines only).
- **The command's standard output is always a pipe**, whatever bund2's own
  is: `read()` goes through `reader()`, which starts the expression with
  `stdout_capture()` (`duct-0.13.7/src/lib.rs:351-363`). Standard input and
  standard error are inherited. So `vi` or `less` under `system.shell` gets
  a terminal stdin and a pipe stdout. This answers Q72 from the source.
- A non-zero exit is an error: `SYSTEM.SHELL returns: command ["/bin/sh",
  "-c", "exit 3"] exited with code 3` (the doc comment of `system_shell`
  in `host.rs`).
- Standard error passes through to the terminal (the same doc comment).
- The child inherits the process's directory and environment. duct is
  given neither `dir` nor `full_env` (the `duct_sh::sh_dangerous` call in
  `system_shell`, `host.rs`).
- Measured: after a program removes its own working directory,
  `"echo hi" sh` still answers `hi`, after the shell's `getcwd` warning.
- Under `--noio` the word is a stub: `bund SYSTEM.SHELL functions disabled
  with --noio` (`shell.rs:65-67,77-83`; the `system.shell` stub in
  `register`, `host.rs`).

### The working directory and paths

- `fs.cwd` calls `current_dir()` at each call, and fails with
  `FS.CWD returned: <e>` (`reference/Bund/src/stdlib/functions/filesystem/cwd.rs:10-20`;
  `fs_cwd` in `host.rs`). Measured: after a program removes its own directory,
  `fs.cwd` reports `FS.CWD returned: No such file or directory (os error 2)`.
- **Words that open a relative path against the process's directory.**
  Each passes the operand to the system as it is given:
  - `fs.ls`, `fs.ls.files`, `fs.ls.dir` and their `.` forms. They walk
    recursively and **answer paths rooted at the operand as given**:
    `"sub" fs.ls` answers `[ sub/a.txt ]` (measured), because the answer is
    `entry.path().display()` (`fs_ls` in `host.rs`;
    `reference/Bund/src/stdlib/functions/filesystem/ls.rs:51-66`).
  - `fs.cp`, `fs.mv` and `fs.rm` (`fs_copy_base` in `host.rs`). `fs.cp`'s
    and `fs.mv`'s errors can echo the path, for example `Path "d/a.txt"
    exists` (the text quoted in `fs_copy_base`'s doc comment). `fs.rm`'s
    never do: `fs_extra`'s
    `remove_items` returns a bare I/O error
    (`fs_extra-1.3.0/src/lib.rs:788-802`, `file.rs:327-336`,
    `dir.rs:1392-1398`). Neither does `fs.mv` on a missing source, which
    fails first in `get_size` (`lib.rs:511`).
  - `file.write` (`file_write` in `host.rs`).
  - `filename`, which is lexical and joins a relative path to the working
    directory (`filename_word` in `host.rs`).
  - `fs.is_file` (`fs_is_file` in `host.rs`).
  - `io.textfile` (`io_textfile` in `host.rs`).
  - `csv` and its workbench form `csv.`, which check `is_file` when they
    make the conditional and store the name as given
    (`csv_word` in `crates/bund2-stdlib/src/data.rs`, with the check and
    the text `CSV: csv file not found: {name}`). The file is opened **when
    the conditional runs**, in `run_csv` → `read_frame` → `from_path`
    (`data.rs`), after a second `is_file` check in `run_csv`.
  - `sqlite`, the same shape: a check and the stored name in
    `sqlite_word` (`data.rs`), and the open when it runs, in `run_sqlite`,
    with a second check.
  - The world words (`register` in `crates/bund2-stdlib/src/world.rs`),
    opened by `Database::create` (`open_world` in `world.rs`). These are
    `save`, `load`, `save.aliases`, `save.lambdas`, `save.stacks`,
    `load.aliases`, `load.lambdas`, `load.stacks`, `save.script`,
    `load.script`, `bootstrap`, `save.model` and `load.model`. `world_file` sanitises the
    name, path separators included, so a world file always lands in the
    working directory (`world_file` in `world.rs`).
  - `smysl.open` and `smysl.create`, behind the `smysl` feature. They take
    a library root and canonicalise it
    (`smysl_open` and `smysl_create` in
    `crates/bund2-stdlib/src/smysl/words.rs`; `canonical` in
    `smysl/handle.rs`).
  - `smysl.text.add` (`smysl_text_add` in `smysl/words.rs`), behind the
    same feature. It opens a spec's `path` in `text::spec`
    (`smysl/text.rs`), whose refusal `spec path {p} cannot be read` echoes
    it. This is the one other relative path the feature opens.
    `configuration` in `smysl/model.rs` refuses a relative config path, so
    nothing changes there.
  - `debug.profile`. It takes a base path from the program
    (`debug_profile` in `crates/bund2-stdlib/src/terminal.rs`) and hands
    it to the host through `Vm::debugging`. The CLI writes
    `<base>.profile.md` and `<base>.profile.dot` (`run_with_prelude` in
    `crates/bund2-cli/src/main.rs`; `write_both` in `profile.rs`, D187),
    staged beside the target and renamed into place, against the
    **process's** directory (`place_text` in
    `crates/bund2-cli/src/profile.rs`, `Path::new(".")` for a bare name).
    `--noio` stubs it (the RFC-0011 §S8 stub in `register`,
    `terminal.rs`).
- **Words that never open a relative path:**
  - `use` takes a URI (`use_word` in `host.rs`; D54).
  - `bund.eval-file` builds `file://{path}` and refuses a relative path
    (`bund_eval_file_base` in `crates/bund2-stdlib/src/singles.rs`, the
    reason in its doc comment).
  - `file` needs an absolute path for the same reason (`fetch_word` in
    `host.rs`).

  All three are unchanged by this RFC.
- `system.path.split` and `system.path.filename` are lexical and ungated
  (`reference/Bund/src/stdlib/functions/system/unixpath.rs:99-111`;
  the module comment of `host.rs`, "`bund/system`'s path pair").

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
  for stubs at registration (the module comment of `host.rs`, "What
  `--noio` switches off", and the `stub!` arms of its `register`).
- Under `--noio`, the fetching words are stubs too: `url`, `url.`, `file`
  and `file.` (the `stub!` arms of `register`, `host.rs`), and `use`,
  `use.`, `bund.eval-file` and `bund.eval-file.`
  (`register_noio_fetch_stubs`, `host.rs`; D132).
- A bundle records the restrictions as bits, `FLAG_NOIO` and `FLAG_NOEVAL`,
  in `FLAGS_KNOWN`. A runtime refuses a bundle carrying a bit it does not
  know (`FLAGS_KNOWN` in `crates/bund2-cli/src/bundle.rs`, checked in
  `carried`).
- **`BUND2_NOIO` and `BUND2_NOEVAL` apply to a bundle only.** They are read
  in `run_carried` (`crates/bund2-cli/src/main.rs`), where an
  environment variable may add a restriction and never remove one (D78).
  `bund2 script` reads its flags from the command line alone
  (`parse_args` in `main.rs`).
- The literal that applies the floor is written out field by field, so a
  new field must be decided there (the comment "Exhaustive on purpose — no
  `..Default::default()`" and the `HostOptions` literal after it, in
  `run_carried`, `main.rs`).
- D78 rules that these are word-group switches and must not be called a
  sandbox. RFC-0006 §B3a lists what each flag gates and leaves ungated, by
  name (`docs/rfc/RFC-0006-ahead-of-time-output.md:905-1447`).
- `vm.spawn` is registered as eight instances, one per combination of
  `--noio`, `--noeval` and `--nocolor`, because a native is a plain `fn`
  and cannot read its VM's options. A child inherits all three (D249 R7;
  the module comment "What a child inherits", and
  `crates/bund2-runtime/src/vms.rs`, `spawn_for`).
- SMYSL's provider runs `api_key_cmd` with `std::process::Command`, in the
  process's directory and environment, and reads `api_key_env` with
  `std::env::var` (`smysl-provider-1.22.0/src/map/auth.rs:54,72-85`).
  Under `--noio`, every SMYSL word that touches disk is a stub answering
  SM06 (the module comment, and
  `crates/bund2-stdlib/src/smysl/words.rs`, `NOIO`).

### Stacks, lists and the marker

- `|` is an alias of `nodata`
  (`crates/bund2-stdlib/src/values.rs`, `register_words`).
- `fold` stops at a NODATA and consumes it
  (`reference/rust_multistack/src/ts_list.rs:8-24`; `fold` in `stack.rs`).
- `*loop` walks the current stack down to a NODATA
  (`loop_over_base` in `crates/bund2-stdlib/src/seq.rs`).
- `loop` and `map` take a LIST and a lambda (`loop_word` and `map_word` in
  `seq.rs`).
- **One-operand LIST → LIST words:** `sort` and `unique`. Measured: `len`
  answers an INTEGER, and `head` and `tail` take a count beneath the LIST:
  `2 [ 3 1 2 ] head` answers `[ 3 1 ]` (`head_tail_at` in `singles.rs`,
  "The list is on top and the count beneath it").
- There is no `filter` word.

### Output

- `print`, `println`, `nl` and `space`
  (`crates/bund2-stdlib/src/console.rs`, `register`).
- `console.text.*`, `console.box`, `console.title` and `console.clear`
  write the reference crate's escapes, unconditionally (D214; the module
  comment of `crates/bund2-stdlib/src/console_text.rs`, `bund/console`'s
  "text and colour half", before `register`).
- `display` prints a `fmt` conditional through termimad
  (`reference/Bund/src/stdlib/functions/system/display.rs:15-77`;
  `display` in `singles.rs`). Measured: markdown tables render.
- **The reporter's colour rule** has two layers, judged per stream (D173):
  1. **The `console` crate's own detection**, at the version `bund2-cli`
     pins (the `console` dependency in `crates/bund2-cli/Cargo.toml`,
     pinned at `=0.15.11`).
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
     nor `"0"` (`configure_colors` in `crates/bund2-cli/src/ui.rs`, the
     `env_off` reading). This layer reads with `var_os`, so a value that
     is not UTF-8 counts as set, and turns colour off. Measured by the
     fourth review: a
     non-UTF-8 `NO_COLOR` at a terminal leaves the reporter plain.

  **Which report shows it.** The fatal report judges standard output
  (`render` in `crates/bund2-cli/src/trace.rs`, `colors_enabled`), and
  caught reports and warnings judge standard error (`render_caught`,
  `colors_enabled_stderr`). Under the default `--report auto`, the
  fatal report draws its traceback only on an attended terminal. Anywhere
  else it hands the diagnostic to D173's table, which is never styled
  (`Mode::traces` in `trace.rs`; `decisions.md:7555-7557`). So on a pipe,
  `CLICOLOR_FORCE` colours the fatal report only under `--report trace`.
  It colours a warning on standard error in either mode. The fourth review
  measured both.

  Measured by the second review under a pseudo-terminal: the reporter is
  plain under `NO_COLOR=0`, an empty `NO_COLOR`, `CLICOLOR=0`, `TERM=dumb`
  and an unset `TERM`, and coloured under `BUND2_NOCOLOR=0`. So the
  empty-or-`"0"` reading belongs to `BUND2_NOCOLOR` alone; `NO_COLOR` is
  off at any value through layer 1. The reporter reads the **process's**
  environment, once, at start (`ui::configure_colors`, called in
  `run_cli` and `run_with_prelude`, `crates/bund2-cli/src/main.rs`;
  `console` caches its own answer
  per stream, `console-0.15.11/src/utils.rs:25-28`). The `console` crate is a dependency of
  `bund2-cli` only.
- Tables in reports are drawn with `comfy-table` (the module comment of
  `crates/bund2-stdlib/src/report.rs`, "a `comfy_table` report").
- Words write through `bund2_api::out`, never `println!` (the module
  comment of `crates/bund2-api/src/out.rs`, above `stdout`: "Writing to
  the terminal without aborting"), and `out::stdout` is line-buffered (the
  same comment, "Buffering is unchanged").

### The audits a new word meets

In `crates/bund2-stdlib/src/lib.rs`:

- **`ACTS_ON_HOST`** (in `honesty_tests`, rationale in the comment above
  it) lists the words the palette must never run, because they write to
  the host or start a process.
- **The promotable palette**
  (`every_fixed_effect_native_keeps_its_pair_over_the_promotable_palette`)
  runs every other fixed-effect
  native against its operand palette. It requires the set that reaches
  `Ok` to equal `tests/golden/PROMOTABLE.txt`. That file is written by
  `BUND2_UPDATE_PROMOTABLE=1 cargo test -p bund2-stdlib promotable` and is
  never edited by hand (its header). RFC-0024 M1 regenerated it for its new
  words (`b3ac428`).
- **`HOST_DECIDED`** (in the promotable-palette test) names the natives
  whose `Ok` depends on the host (`system.ipv6`, `system.locale`). They
  **are** listed in `PROMOTABLE.txt`, "from a host that has both" (the
  comment above `HOST_DECIDED`;
  `tests/golden/PROMOTABLE.txt:529-530`), and a host where one fails is not
  shown a stale list. `fs.cwd`, `fs.is_file` and `fs.ls` with its forms are
  in the file too (`PROMOTABLE.txt:211-218`).
- **`every_reentering_function_is_named`** names every function that runs
  a lambda: `seq.rs: map_base` and its siblings.
- **`no_fixed_effect_native_runs_a_body`**.
- **`every_terminal_read_goes_through_the_two_helpers`** scans the crate's
  source for the spellings `.readline(`, `read_password` and `stdin()`
  (its `READS_AT`).
- **`bund2 check`** has arms for `map` and `*loop` (the `"map"` and
  `"*loop"` arms of `Walker` in `crates/bund2-stdlib/src/check.rs`). An
  opaque word without an arm ends its walk.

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
  capitals, as `file.write` does (`file_write` in `host.rs`) **[R2]**; a
  stack too shallow for the word's effect is checked before anything is
  pulled and reported in the existing words' shape, `Stack is too
  shallow for inline <NAME>` (F18), spelled as `file_write` in `host.rs`
  spells it: the name in capitals as in R2's prefix, with no `()`.
  Existing words vary (`inline len` in lower case; `<word>()` in
  `stack.rs`'s and `wb.rs`'s `shallow`); the new words do not. Every
  stub, `--noio`'s and `--noexec`'s, answers its text at any depth,
  ignoring the stack as today's stubs do (the `stub!` closure in
  `register`, `host.rs`; `noio` in `smysl/words.rs`). `stub!` writes the
  `--noio` text only, so it gains the flag's name as an argument for
  `--noexec`'s stubs. So `"x" file.append` on an otherwise
  empty stack is `Stack is too shallow for inline FILE.APPEND`; an
  operand still missing when pulled behind that check is `<NAME>
  returns: NO DATA #<n>`, `n` counted from the top (`operand` in
  `crates/bund2-stdlib/src/pull.rs`) (D312, 2026-12-14);
- **never panics** (D37).

No existing word is renamed, removed or given a new meaning **[Q1, Z0]**.

### S2. The VM's working directory and environment **[Q7]**

**A new seam, `bund2_api::os::Context`.** It holds four things:

- `cwd`: `Inherited` or `Moved(PathBuf)`;
- `env`: `Inherited` or `Owned(BTreeMap<OsString, OsString>)`. Ordered by
  bytes, so a child's environment is always given in the same order
  **[R19]**. `env.all`'s order is byte order whatever the context holds,
  because a MAP is a `BTreeMap`
  (`crates/bund2-value/src/lib.rs`, `Payload::Map`);
- `pipe_bound`: §S5's bound;
- `nocolor`: the `--nocolor` flag, so §S7's words can read it **[R26]**.
  It always comes from the VM's own `HostOptions`. A `vm.spawn` child takes
  it from its instance's `HostOptions` (the module comment, and `spawn`,
  in `crates/bund2-runtime/src/vms.rs`), which D249 R7 already makes the
  parent's. `with_options_and_context`
  overwrites the passed context's `nocolor` from the options and keeps its
  `cwd`, `env` and `pipe_bound`. So it has one source per VM.

**`Context::resolve<'a>(&self, p: &'a Path) -> Cow<'a, Path>`** is the one way a
word turns a path operand into the path it hands the system. It answers
`p` unchanged when `cwd` is `Inherited`, when `p` is absolute, and when
`p` is `""`. Otherwise it answers `cwd.join(p)`. A word keeps `p` for
anything it composes itself (R23), and re-roots an answer it builds from
the resolved path (D309, below). `filename_word` calls `resolve` for a
non-empty operand, then `absolutize_from` with `cwd` once moved. For `""`
in a moved VM it reads `cwd` itself, because D305 joins `""` where
`resolve` passes it through. `fs.glob` calls `resolve` on `.` only, the
start of a relative pattern's walk; each later component is found by name
(§S6, D311 row 1).

**It is inherited until the program moves it.** A new context is
`Inherited` on both axes and costs nothing to make: no `current_dir()` and
no `vars_os()`. `fs.cd` makes `cwd` `Moved`. The first `env.set` or
`env.unset` copies `vars_os()` once into `Owned` and edits the copy. This
is what keeps every existing behaviour exact (review B2, M1):

| | `Inherited` (every program today) | `Moved` / `Owned` (after `fs.cd`, `env.set`, `env.unset`) |
|---|---|---|
| A path operand | passed to the system **as given**, as today | **relative and not empty**: the system call gets `cwd.join(p)`. Every answer and message the word composes keeps `p` as given **[R23]**. An answer built from the resolved path whose structure the word knows, a walk's entries, is re-rooted at `p` by path components **[D309]**; `fs.glob` builds its answers from the pattern as written **[D310]**. Text composed by code the word hands the path to, an answer or an error, names `cwd.join(p)` **[D307, D308]**. **Absolute**: as given. **`""`**: passed through as given, never joined, so it fails as it does today (`"" fs.ls` answers `[]`, `"" io.textfile` fails, measured by the second review). `filename` is the exception: it is not a system call, and its row follows |
| `filename`, `filename.` | `absolutize()` against the process's directory, as today; `""` answers that directory (measured) | `absolutize_from(cwd)` (`path-absolutize-3.1.1/src/lib.rs:454`): lexical, against the VM's directory, `""` included. Its answer is the joined path, an exception to R23 **[D305, D306]** |
| `smysl.open`, `smysl.create` | a handle whose `root` is the canonical path, as today (`smysl_open` and `smysl_create` in `smysl/words.rs`; `canonical` in `smysl/handle.rs`) | the same, with a relative root canonicalised in the VM's directory. Every SMYSL word refuses a relative root (`Handle::from_value` in `handle.rs`), so the operand cannot be echoed; an exception to R23 **[D306]** |
| `fs.cwd` | `current_dir()` at the call, and its error, as today | the moved path. Once it no longer exists, the reference's text from the system's error, `FS.CWD returned: No such file or directory (os error 2)`, as `current_dir()` reports it |
| A child process (`system.shell`, `proc.*`) | no `dir`, no `full_env`: duct and `Command` inherit, as today | `dir(cwd)` and/or `full_env(env)` (duct, `duct-0.13.7/src/lib.rs:763,847`; `Command::current_dir`, `std/src/process.rs:953`, its caveat at `:930-938`, and `env_clear().envs()`, `:925`) |
| The colour rule's variables | the process's | the VM's `env` **[R14]** |

**Answers that echo a path.** R23 governs echoes of an operand. The three
exceptions above answer a path by nature. So do the new `fs.realpath`,
`fs.tempdir` and `proc.which` for a bare name, and `fs.cwd`, an existing
word, once moved. Their rows define them (D306). After `fs.cd`, `"sub" fs.ls` walks
`cwd/sub` and answers `[ sub/a.txt ]`, as it does today in that directory.
Each entry is the resolved operand joined to a relative part, so the word
strips the resolved operand with `Path::strip_prefix` and joins the
operand as given **[D309]**. This works on path components, never on
strings. It strips the resolved operand, not `cwd`, so `"./sub" fs.ls`
keeps its `./`. `fs.glob` cannot do this, because its operand is a pattern
and no match is prefixed by it, and because a `cwd` joined into a pattern
reads its own `[`, `*` and `?` as metacharacters (the seventh review's M1,
measured). So `fs.glob` walks for itself and never strips **[D310]**: it
resolves only `.`, finds each component by name **[D311]**, and builds
each answer from the pattern as written (§S6). An error the word
composes quotes the operand. The `csv` and `sqlite` conditionals store the
name as given **[R23]**.

That includes SMYSL's own refusals, which Bund2 composes. `handle::canonical`
composes `no SMYSL library at <root>` and `cannot reach <root>: <e>` from
the path it is handed (`canonical` in `smysl/handle.rs`).
`smysl.create`'s `create_dir_all` arm composes `cannot reach <root>`
(`smysl_create` in `smysl/words.rs`).
`smysl.open` and `smysl.create` pass the operand as given beside the
resolved root, and these texts name the operand. Only the handle's `root`
answers the resolved path **[D306]**. `text::spec` takes the context and
resolves the spec's `path` itself, so `spec path {p} cannot be read` keeps
`p` (`spec` in `smysl/text.rs`).

**Text another component composes [D307, D308].** Some error text, and
one answer, is composed by code the word hands a path to, not by the word,
and the word does not know its structure.
After `fs.cd` that text names the path it was handed, `cwd.join(p)`, and
nothing is rewritten. While `Inherited` it is handed `p` and names `p`, exactly as
today. The cases are:

- **`fs_extra`**, for `fs.cp`, `fs.mv` and `file.write`. It quotes the
  path it checks: `Path "<path>" exists` and the does-not-exist texts
  (`fs_extra-1.3.0/src/file.rs:97-123`; `fs_copy_base` in `host.rs`), and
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
  before the open (`run_sqlite` in `data.rs`). So it is reachable only if the file
  is removed between the two. Every other failure is `Error::Io` with no
  path (`std_file.rs:201-203,217`). Measured by the fourth review: an
  unreadable database reports `disk I/O error: Permission denied (os
  error 13)`. **One answer, too:** `graphitesql` keeps the path it was
  opened with (`graphitesql-0.1.7/src/exec/mod.rs:796`) and answers it as
  the `file` column of `PRAGMA database_list` (`:4178`, `:4569-4573`),
  and of the table-valued `pragma_database_list` (`:30781-30800`;
  `database_list` is in `TVF_PRAGMAS`, `:40347-40359`). Measured by the
  fifth and sixth reviews: both queries answer `file=s.db` today. After
  `fs.cd` they answer the joined path **[D308]**. Nothing else reaches
  that path: `query` runs only `SELECT`, `PRAGMA` and `EXPLAIN`
  (`:4063-4079`), so `ATTACH` is refused.
- **The host behind `Vm::debugging`**, for `debug.profile`. `place_text`
  composes its texts from `<joined base>.profile.dot` or `.md`:
  `writing <path>: …`, `moving the file to <path>: …` and
  `<path> names no file`
  (`crates/bund2-cli/src/profile.rs`, `place_text`, called by
  `write_both`).

A `std::io::Error` names no path. So neither do `csv`'s I/O errors, which
display it (`csv-1.4.0/src/error.rs:132`), nor `redb`'s (4.2.0 in the
lock), which wrap it. A world file's name is a bare file name in any case
(`world_file` in `world.rs`). Criterion 4 tests the `fs_extra`,
`debug.profile` and `PRAGMA database_list` texts after `fs.cd`.

**When `csv` and `sqlite` resolve.** They resolve when they *run*, against
the context at that moment, because that is when they open the file today
(`read_frame` and `run_sqlite` in `data.rs`). Their `is_file` check at
creation uses the context at creation, and their second check when they
run (in `run_csv`, and `sqlite`'s in `run_sqlite`) uses the context at
run time, as the open
does. A program that runs `fs.cd` between making the conditional and
running it gets the second directory's file. That is the same thing a
process-wide `cd` would give it.

**The `Vm` trait** gains `fn context(&self) -> &os::Context` and
`fn context_mut(&mut self) -> &mut os::Context`. Both are **required**, as
`cells` is (`Vm::cells` in `crates/bund2-api/src/lib.rs`). A default is
impossible for `context_mut`, which must hand out a `&mut` the implementor
owns. `Console` is different: an embedder implements it to attach a
debugger, so its new method is defaulted. An embedder **calls** `Vm`
through `Interp` and has no reason to implement it; one that did gains
two methods that return a field. That break is stated in the release
notes. The three implementors
are `Interp` (`impl Vm for Interp` in `crates/bund2-interp/src/lib.rs`),
`NoVm` (`impl Vm for NoVm` in `crates/bund2-api/src/lib.rs`) and `Broken`
(its `Vm` impl in `crates/bund2-stdlib/src/kb/bridge.rs`). Every
`Interp`, whether made by `Runtime` or by `Interp::new()` (the CLI's
`infer` and `check`, in `run_infer`, `observe`, `run_check` and
`underflow_over` in `main.rs`, and the tests), starts `Inherited`. The
palette audit builds an `Interp` per run (`honesty_tests`,
`crates/bund2-stdlib/src/lib.rs`, `run_one`). It copies nothing unless
the run calls `env.set` or `env.unset`. Those words have fixed effects
and do not act
on the host, so the palette runs them on its strings (`KINDS` in
`honesty_tests`), and each such run copies `vars_os()` once into that run's
own VM. This is harmless and stays inside the run.

**Children of the VM.**

- **`vm.spawn`** reads `vm.context()` at the call and sends it with the
  program. The child is a thread in the same process (the `vm_thread`
  call in `spawn`, `vms.rs`),
  and `PathBuf` and `OsString` are `Send`, so the context is moved into it
  as it is, with no encoding. A child of an `Inherited` parent starts
  `Inherited`. This
  extends D249 R7 with "the parent's directory and environment, as they
  are when `vm.spawn` runs". The context needs no instance of its own,
  because it is read at the call. Only `--noexec` doubles the instances
  (§S4).
- **The condition VM of `debug.break.if` and of a watch [R3].** Its
  child is built by the CLI's console from a process-wide `RESTRICTIONS`
  (`RESTRICTIONS`, and `crates/bund2-cli/src/debugger.rs`,
  `evaluate_in_child`, the child made by
  `Runtime::with_options(&opts)`), through
  `Console::evaluate_condition(source, operands)`, which is given no VM
  (`Console::evaluate_condition` in `crates/bund2-interp/src/debug.rs`).
  Its caller, `Debug::condition_holds` (`debug.rs`), is a method of `Debug`
  and uses only the console and its said-once set. `Debug` has many other
  fields, and none of them is a context. Its two callers in the interpreter do: the break condition
  (`breakpoint_hit` in `crates/bund2-interp/src/lib.rs`) and the watch
  condition, D191 (`push` in `impl Vm for Interp`, `lib.rs`).
  - `Console` gains a **defaulted** method,
    `evaluate_condition_in(&mut self, source, operands, ctx: &os::Context)`,
    whose default calls `evaluate_condition`.
  - `condition_holds` gains a `ctx: &os::Context` parameter and calls the
    new method. Both callers pass `self.context()`.
  - `Runtime` gains `with_options_and_context(&HostOptions, os::Context)`.
    The CLI's `evaluate_in_child` (`debugger.rs`) takes the context
    and builds the child with it, and so does `vm.spawn`.
  - The CLI has two consoles, `OverInput` and `Stdio`, each with its own
    `evaluate_condition` (`impl Console for OverInput` and
    `impl Console for Stdio` in `debugger.rs`). Both override the
    new method with the same one line into `evaluate_in_child`, and
    criterion 9 runs the condition test under each, because a console that
    forgot the override would still compile and evaluate in the process's
    directory.
  - The existing signature is untouched, so the five test consoles in
    `debug.rs` (`Scripted`, `Always`, two named `Nosy`, and `Watcher` in
    `watch_tests`) and any embedder keep compiling.

**What reads which environment.** These keep reading the **process's**
environment and directory as they do today. `env.set` does not reach them,
and their doc comments will say so:

- `url`, `use` and `file`'s proxy variables (`fetch_uri` in `host.rs`);
- `BUND_LOG_LEVEL`, read once (`threshold` in `logging.rs`);
- `COLUMNS` (`terminal_width` in `report.rs`);
- `BUND2_JIT_THRESHOLD`
  (`crates/bund2-runtime/src/lib.rs`, `threshold_from_env`);
- the history file's `XDG_CONFIG_HOME`, `HOME` and `APPDATA`
  (`history_path` in `terminal.rs`; F10);
- SMYSL's `api_key_env` and `api_key_cmd`, which run in the process's
  directory (`auth.rs:54,72-85`);
- the reporter's colour: `NO_COLOR`, `BUND2_NOCOLOR` (`configure_colors`
  in `ui.rs`), and the
  `console` crate's `NO_COLOR`, `TERM`, `CLICOLOR` and `CLICOLOR_FORCE`
  (§"Output"). So after `"NO_COLOR" "1" env.set`, `string.style` is plain
  and the program's own diagnostics stay coloured. That is R14 and R27
  together, and the doc comments of `env.set` and `string.style` say so;
- the locale: `system.locale` (`system_locale` in `host.rs`) and the
  conditional's localised keys (`locale` in `conditional.rs`) call
  `sys_locale::get_locale`
  (`sys-locale` 0.3.2 in the lock). On Linux it reads `LANGUAGE`,
  `LC_ALL`, `LC_MESSAGES` and `LANG` from the process
  (`sys-locale-0.3.2/src/unix.rs:3-6`). So `"LANG" "de_DE.UTF-8" env.set`
  reaches a child but not these two. The owner confirmed R27 covers them
  (2026-12-11).

These are examples of one rule, with a stated scope: **the environment
reads that exist today, Bund2's own and those of the crates the existing
words call, stay on the process (R27)**. D309 row 2 confirmed this for
the locale reads, and D311 row 7 for the general form. The new words are
outside the rule:
they read the VM's `env`, and the list below names them. Other existing
reads follow the rule too: `rustyline`'s `TERM`, read for `input`, `input*`
and `debug.shell` (`is_unsupported_term`,
`rustyline-14.0.0/src/tty/unix.rs:79-80`), and `crossterm`'s `COLORTERM`
and `TERM` (`crossterm-0.29.0/src/style.rs:174-175`) and `NO_COLOR`
(`ansi_color_disabled`, `src/style/types/colored.rs:75-77`), read for
`display` through `termimad`, which depends on `crossterm` through
`coolor` and `crokey` (`termimad-0.31.3/Cargo.toml:122-127`; `Cargo.lock`,
`termimad`, `coolor` and `crokey`). A word's doc comment names the reads
it knows of.

The CLI's own variables (`BUND2_VERBOSE`, `level_from_env` in `ui.rs`;
`BUND2_REPORT`, `Mode::from_env` in `trace.rs`; `BUND2_PROFILE` and
`BUND2_TRACE`, in `run_carried` in `main.rs`;
`BUND2_NO_DUMP_STACK`, `BUND2_RAW_VALUES`, `BUND2_STATS` and a bundle's
`BUND2_NOCOLOR`, in `run_carried`; `BUND2_OOM_GUARD_GB` and
`BUND2_OOM_GUARD_SUSTAINED`, in
`crates/bund2-host/src/memwatch.rs`, `Policy::from_env`; the restriction
variables) are read before any program runs, so no program can set them.

The VM's `env` is read by the new words and by the children: `env.*`,
`system.path.expand`, `proc.which`'s `PATH`, `fs.tempdir`'s `TMPDIR`,
§S7's colour rule, and every child process. While `env` is `Inherited`,
"the VM's `env`" is the process's, read at the call.

**Why per VM, and not the process.** `set_current_dir` and `set_var` are
process-wide, and `vm.spawn` puts VMs on threads in one process. RFC-0007's
process-global row (`docs/rfc/RFC-0007-concurrency-and-the-two-buses.md:686`)
gains a sentence: the directory and environment a program sees are its
VM's. Bund2 never calls `set_var`, which Rust 2024 marks `unsafe`
(the repository says why in a test,
`the_threshold_takes_the_flag_then_the_environment_then_the_default`,
whose `SAFETY` comment is in `crates/bund2-runtime/src/tier.rs`).

**At start, `PWD` may disagree with `fs.cwd`.** `PWD` is whatever the
parent shell exported, often a logical path, while `fs.cwd` answers the
physical `current_dir()`. They agree after the first `fs.cd`, which sets
both (R4).

**The words** (all gated by `--noio`; effects as `consumes → produces`):

| Word | Effect | Does |
|---|---|---|
| `fs.cd` | 1 → 0 | `"dir" fs.cd`. A relative path resolves against the current `cwd`, or against `current_dir()` while `Inherited`. It requires an existing directory and stores it canonicalised: physical, with links resolved. It also sets `PWD` to the new directory and `OLDPWD` to the old one in the VM's `env`, making `env` `Owned` **[R4]**. The old one is the moved `cwd`, or `current_dir()` while `Inherited`, never the process's `PWD`. If `current_dir()` fails, because the program removed its own directory, `fs.cd` still moves when its target resolves, and `OLDPWD` is unset in the VM's `env`. A missing directory is `FS.CD returns: <path>: <io error>`, with the operand as given. `""` is passed through by §S2's rule, so `"" fs.cd` is refused with the system's error, and is not a no-op as `cd ""` is in some shells. No `~` expansion. |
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
| `proc.exec` | 1 → 1 | argv as for `proc.run`. Standard output and error are **inherited**, so `vi` and `less` can draw. Standard input is inherited **only when it is a terminal**, and is empty otherwise **[R22]**. Answers the status as an INTEGER. Before the child starts, Bund2's standard output is flushed with `std::io::stdout().flush()`, the handle `out::stdout` locks (`stdout` in `out.rs`). |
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
    and then joined as a relative entry is. It is not `""`, so §S2's `""`
    rule does not apply to it. A `PATH` set to the empty string is one
    empty entry, so it searches the VM's directory;
  - an **unset** `PATH` in the VM's `env` means no search. `proc.which`
    answers `[ ]`, and a bare `argv[0]` is refused as not found. Bund2
    applies no default path of its own;
  - a candidate is **executable** when it is a regular file, links
    followed, with at least one execute bit. A directory of the
    program's name is skipped. This is not `access(X_OK)`, which shells
    test: a file whose only execute bit belongs to another class is found
    by `proc.which`, and `proc.run` then fails to start it rather than
    searching on. `bund2-stdlib` has no `libc` dependency to make the
    `access` call.

  A bare name found nowhere is `PROC.RUN returns: <name>: not found on
  PATH` (and `PROC.EXEC returns: …`). An empty program name is refused
  before any search (below), and `"" proc.which` answers `[ ]`.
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
  child and bund2 share the terminal's foreground process group, and
  Ctrl-C sends `SIGINT` to every process in it
  (`std/src/os/unix/process.rs:183-185`). So Ctrl-C ends both, and a `bundsh` session with them. Keeping bund2 alive while
  a child runs belongs with job control (§S9). `bundsh`'s README states
  the limit.
- **`stdin` is written from a second thread**, so a program that fills its
  output pipe before it finishes reading cannot deadlock the call.
- **Refusals:**
  - an operand that is not a LIST or MAP;
  - an empty argv, or an empty program name;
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
  (`parse_args` and `build_request` in `main.rs`). `HostOptions` gains
  `noexec`, and the floor's literal gains it by name (`run_carried` in
  `main.rs`).
- **The bundle.** It gains `FLAG_NOEXEC = 1 << 2`, in `FLAGS_KNOWN`, and
  `Inspected.noexec` (`FLAGS_KNOWN`, `Inspected` and `inspect` in
  `bundle.rs`). `bund2 build --inspect` prints it in its restrictions line
  and floor sentence (`inspect` in `main.rs`).
  - **Compatibility.** A runtime older than this RFC refuses a bundle with
    the bit set, rather than ignoring it (`carried` in `bundle.rs`). A
    bundle is a copy of the binary that built it ("The runtime is this
    binary", in `build_request`, `main.rs`), so a
    `--noexec` bundle never runs unrestricted.
- **`BUND2_NOEXEC`** may add the restriction to a **bundle** at start-up
  and never remove it, as `BUND2_NOIO` does, and only there (D78). Under
  `bund2 script` only the flag works.
- **Help.** Both help texts list the flag (`USAGE`, `SCRIPT` and
  `BUILD` in `crates/bund2-cli/src/help.rs`). The help test checks two hand-kept
  arrays against the text, "kept by hand"
  (`the_text_names_the_flags_the_parsers_take` in `help.rs`), so
  `--noexec` is added to both arrays in M3;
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
    with --noexec`. That is every name `register`'s `noio` branch stubs in
    `smysl/words.rs`, the four `MODEL_WORDS` under `smysl-model`, which
    alone link `smysl-provider` and so can reach `api_key_cmd`, and the
    `smysl` CONDITIONAL's handler included. SMYSL's `noio` gains a
    `--noexec` sibling with this text, carrying SM06 as `noio` does
    **[D312, 2026-12-14]**.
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
    (`url`, `use`, `bund.eval-file`), **and read and write files**,
    through every word but SMYSL's, which R9 stubs under `--noexec` as
    `--noio` does. It cannot start a process through any word.
  - **Under `--noio` alone, no word can start a process either.**
    `system.shell` is under `--noio` already, and `proc.*` are gated by
    `--noio` too [Q6, A inside B]. So `--noexec` is the narrower switch:
    processes off, files on, SMYSL's library aside.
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
| `filter` | opaque(2) | `[ … ] { pred } filter` keeps the elements for which the lambda leaves `true`, in order. The same operand shape as `map` (`map_word` in `seq.rs`). A body that leaves anything other than a BOOL is `FILTER returns: the lambda left <type>, not a BOOL`. |
| `pipe` | opaque(2) | `<LIST> [ stage₁ stage₂ … ] pipe` runs each stage with the current LIST on top of the **current stack**. Other stacks and the workbench are not counted. A stage must leave exactly one value more than it found beneath it, and that value must be a LIST: `PIPE returns: stage 2 left no LIST`. A LIST longer than the bound **fails**: `PIPE returns: stage 2 left 120000 values, over the bound of 100000` **[Q4 C]**. The input LIST is checked before stage 1. A stage is a LAMBDA, or a STRING naming a word **[R10]**, which is dispatched exactly as a CALL of that name is, through `Vm::apply`, in RFC-0002's order: command, `autoadd`, `$`, alias, lambda, native (`docs/rfc/RFC-0002-symbols-and-words.md:206-222`; `Interp::dispatch` in `crates/bund2-interp/src/lib.rs`). An unknown name is `PIPE returns: stage 2: <name> not registered` **[R18, D305]**. Under `autoadd`, a CALL is appended into the value beneath (the `autoadd` arm of `dispatch`, `crates/bund2-interp/src/lib.rs`), so a STRING stage appends a CALL to the LIST, which passes the stage check; that follows from "exactly as a CALL", and criterion 13 pins it. |
| `pipe.bound` | 1 → 0 | Sets the VM's bound, a positive INTEGER. Anything else is `PIPE.BOUND returns: the bound must be a positive INTEGER`. The default is 1 048 576 values **[R11]**. It lives in the context, so a `vm.spawn` child inherits it (criterion 13). |

**The order is the LIST's**, so nothing is reversed. A producer is any word
that answers a LIST: `"cmd" sh lines`, `proc.run`'s `stdout` through
`lines`, `fs.list`, `fs.glob`.

**Why count values and not bytes.** A count can be checked at each stage
for the cost of one `len`. A byte measure of a value graph cannot. The
bound guards the pipe's own growth, not the process's memory, and
`proc.run`'s output is unbounded (§S3).

**`bund2 check`.** `filter` gets `map`'s arm (in `Walker`, `check.rs`): one LIST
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
`FS.LIST returns: a name in <dir> is not UTF-8` **[R20]**. `fs.glob`
refuses only where its walk below says, where an answer could be lost
**[D312]**. `filename`
stays lossy as it is (`filename_word`'s doc comment, `host.rs`). Such a
name cannot be made on APFS: creating `bad\xff.txt` fails with `EILSEQ`,
"Illegal byte sequence"
(measured by the second review, 2026-12-11). R20's tests are therefore
`#[cfg(target_os = "linux")]` and run in CI only.

| Word | Effect | Does |
|---|---|---|
| `fs.list` | 1 → 1 | One directory level: a LIST of entry **names** in byte order, hidden entries included **[R12]**. |
| `fs.glob` | 1 → 1 | A LIST of matching paths, sorted by path component in byte order, always case-sensitive **[R12]**. `fs.glob` walks for itself; the `glob` crate only matches names **[D310]**, as the next paragraph defines. A relative pattern gives relative paths, the same before and after `fs.cd` into the same directory. `glob` becomes a direct dependency of `bund2-stdlib`. It is in the lock at 0.3.4 (`Cargo.lock:2015-2016`) only as a dependency of `grok` (`Cargo.lock:2027-2032`), which is an optional feature, off by default (the `grok` dependency and feature in `crates/bund2-stdlib/Cargo.toml`). So this adds a crate to the default build. It is pure Rust, so D10 and D40 are not touched. |
| `fs.stat` | 1 → 1 | A MAP `{kind, size, modified, mode}`. `kind` is `"file"`, `"dir"`, `"symlink"` or `"other"`. A link is described, not followed (`symlink_metadata`). `modified` is whole seconds since the Unix epoch. `mode` is the permission bits as an INTEGER **[R13]**. |
| `fs.exists` | 1 → 1 | BOOL. Follows links. |
| `fs.is_dir` | 1 → 1 | BOOL. Follows links. |
| `fs.mkdir` | 1 → 0 | Creates the directory and any missing parents. An existing directory is not an error. |
| `fs.rmdir` | 1 → 0 | Removes an **empty** directory. Recursive removal stays `fs.rm`'s. |
| `fs.touch` | 1 → 0 | Creates the file if it is missing, else sets its modification time to now. |
| `file.read` | 1 → 1 | The whole file as a STRING, from a plain path, relative paths included, unlike `file`. A file that is not UTF-8 is a refusal. |
| `file.append` | 2 → 0 | `"text" "name" file.append`: the operand order of `file.write`, with the name on top (`file_write`'s doc comment, `host.rs`). Creates the file if it is missing. |
| `fs.symlink` | 2 → 0 | `"target" "link" fs.symlink`: the link on top, as `file.write`'s name is. |
| `fs.readlink` | 1 → 1 | The link's target as stored. |
| `fs.realpath` | 1 → 1 | Canonical and physical, and the path must exist. `filename` stays lexical. |
| `fs.chmod` | 2 → 0 | `"path" mode fs.chmod`: the mode on top, so that `"path"` reads first. The mode is an INTEGER, or a STRING of octal digits such as `"755"` **[R13, R25]**. |
| `fs.tempdir` | 0 → 1 | Creates a new directory with an unpredictable name and mode `0700`, under the VM's `TMPDIR`, or `/tmp` when that is unset or empty. A relative `TMPDIR` resolves by §S2's rule. It does not call `std::env::temp_dir()`, which reads the process's `TMPDIR` and, on macOS, falls back to `confstr` (`std/src/sys/pal/unix/os.rs:462-478`); `bund2-stdlib` has no `libc` dependency for that call. The answer is always the created directory's canonical path, so it is absolute. Answers its path. It is not removed automatically **[R21]**. |
| `system.path.join` | 1 → 1 | A LIST of STRINGs joined as one path. Lexical and ungated. |
| `system.path.parent` | 1 → 1 | The path without its last component. `""` when there is none. Lexical and ungated. |
| `system.path.ext` | 1 → 1 | The extension without its dot. `""` when there is none. Lexical and ungated. |
| `system.path.expand` | 1 → 1 | A leading `~` or `~/` becomes the VM's `HOME`. Nothing else is expanded. Gated. |

**How `fs.glob` walks [D310, D311].** The `glob` crate's own walk skips
a name that is not UTF-8 without a word (`glob-0.3.4/src/lib.rs:467-471`),
which R20 forbids. It joins a literal component and tests whether the path
exists (`:935-936`), which a case-insensitive volume answers for any case
(measured by the eighth review), and R12 rules `fs.glob` case-sensitive.
And a `cwd` joined into a pattern turns its `[`, `*` and `?` into
metacharacters. So `fs.glob` does not call `glob::glob`:

- **Compiling.** Every component is compiled before the walk reads
  anything, so a pattern that cannot compile is refused even where its
  first directory is missing. The whole operand is compiled first with
  `glob::Pattern::new`, so a pattern the crate rejects is
  `FS.GLOB returns: <pattern>: <the crate's error>`, its position counted
  in the operand. It is then split at every `/`, as the crate's walk splits
  (`split_terminator`, `glob-0.3.4/src/lib.rs:248`), so a `/` inside
  `[…]` splits it too, as in the crate; a component that then fails to
  compile is refused the same way, its position offset to count in the
  operand (`"x/a[/]b"` fails at 3, where the crate says 1). Positions are
  in characters, as the crate counts them (`pattern.chars()`,
  `glob-0.3.4/src/lib.rs:613`), so the offset is the component's
  character offset, not its byte offset: `"é/a[/]b"` compiles whole, and
  its component `a[` fails at 3, not 4. (`"é/a["` fails at 3 too, but
  in the whole-operand compile, before any component exists.) Empty
  components, from a doubled `/`, are dropped.
- **Literal and pattern components.** A component holding none of `*`,
  `?` and `[` is **literal**, the crate's own test (`has_metachars`,
  `:612-735`). Every other component is a `glob::Pattern`, matched with
  `matches_with`, case-sensitive, against one name at a time.
- **Every name is matched exactly [D311 row 1].** A literal component
  other than `.` and `..` is found by reading its directory and comparing
  names byte for byte, as a pattern component is; it is never joined and
  tested for existence. So on a case-insensitive volume `"SUB/*.txt"` and
  `"A.TXT"` answer `[ ]` where only `sub/` and `a.txt` exist. This costs
  one `read_dir` per literal component, and a directory with search but
  no read permission is refused where the crate would join through it.
  `.` and `..` are joined, never read. Names are compared as bytes, not
  as the volume compares them: on APFS, which matches names in either
  normal form, an NFC
  `"café/*.txt"` does not find a directory stored as NFD, where
  `fs.exists` and the crate do (measured by the ninth review).
- **Where the walk starts.** A relative pattern starts at `.`, resolved
  by §S2's rule: `cwd` once moved, and the process's directory, through
  the kernel, while `Inherited`. An absolute pattern starts at `/`. `cwd`
  is never part of a pattern, so its characters and its encoding do not
  matter.
- **No match is a value [D311 row 3].** A component whose parent is
  missing or is not a directory matches nothing, so `"nope/*.txt"` and
  `"a.txt/*"` answer `[ ]`, as the crate does (`:933-939`, `:358-359`,
  `:990-992`). Whether a directory is missing is decided by its
  `metadata`, a link followed, before it is opened, as the crate's
  `from_path` does for a joined path (`glob-0.3.4/src/lib.rs:358-359`).
  Only `ENOENT` and `ENOTDIR` from that `metadata` mean missing; any other
  error, such as `EACCES` under a directory without search permission or
  `ELOOP` from a self-link, is `FS.GLOB returns: <path>: <io error>`,
  `<path>` spelled as `<dir>` is below (`.` or `/` at the walk's start,
  otherwise as an answer would name it), where the crate answers nothing:
  for a joined path through `from_path` (`:359`, `unwrap_or(false)`), and
  for an entry it lists through `from_dir_entry`, from its `d_type`, or
  for a link from `metadata` with its error dropped (`:341-355`), the
  next literal then dropped (`:934-936`) (D312, 2026-12-13, which
  narrows D311 row 3's "only"). A non-UTF-8 name whose `metadata` fails gets the
  "not UTF-8" text, which names only its directory. A `**`
  follows a link, reading its target's `metadata`, only where it would
  answer it, a final `**` or one followed only by a trailing `/`, and
  never enters one (D312 reading 30), so not in `"**/x/"`. So `"**"`
  over a tree holding a self-link is refused, and `"**/a.txt"` there
  answers as if the link were absent, since a non-final `**` tells a
  link from its `d_type` or `symlink_metadata` without following it.
  Once `metadata` says a directory, any
  error from opening or reading it is a refusal. Besides a `metadata`
  error, a failure to read an existing directory is a refusal:
  `FS.GLOB returns: <dir>: <io error>`, where `<dir>` is `.` for the start
  of any relative pattern, `/` for an absolute one, and otherwise the
  directory as an answer would name it; `<dir>` is spelled so in every
  `FS.GLOB` text, the not-UTF-8 text's included. In a `cwd` the program removed,
  `.` reads as the system answers it: the crate's `"*"` answers `[ ]` and
  `"./"` answers `[ . ]` there on macOS (measured by the ninth and tenth
  reviews), so `fs.glob` answers values where `fs.cwd` refuses. After
  `fs.cd` into a directory the program then removed, the start is
  `cwd.join(".")`, which is missing, so by the rule above `"*"`, `"./"`,
  `"."` and `".."` all answer `[ ]`. A final `.` or `..` is joined and
  answered only where its parent is a directory, a link followed, as the
  crate's (`glob-0.3.4/src/lib.rs:926`, `:933`, the parent's
  `is_directory` from `:908` and `:359`), so in a removed `Inherited`
  directory `"."` answers `[ . ]`, as `"./"` does, and `".."` answers
  `[ .. ]` (measured on macOS by the twelfth review; D312 readings 7
  and 13). Linux was not measured, for `metadata(".")` in a removed
  directory nor for reading it. Rust's `read_dir` there ends when
  `readdir64` returns null with `errno` 0 and fails on any other `errno`
  (`std/src/sys/fs/unix.rs:866-878`, toolchain 1.95.0); CI's runner is
  `ubuntu-26.04` (`.github/workflows/ci.yml:25`), x86-64 as `bench-reading.yml`
  states (`.github/workflows/bench-reading.yml:9,36,58`). That its
  host target is `x86_64-unknown-linux-gnu`, so its C library glibc,
  whether glibc sets an `errno` on a removed directory, and whether
  `metadata(".")` there answers a directory as on macOS, were not read
  **[UNGROUNDED]**
  (`docs/registers/open-questions.md`, Q74). This RFC predicts `[ ]` for `"*"` and
  `[ . ]` and `[ .. ]` for `"."` and `".."`; criterion 14 asserts them on
  every platform, and since an error reading an opened directory is a
  refusal, Q74 closes when that test passes or fails on CI; this passage is corrected if Linux
  differs.
- **Dot names [D310 row 2, D311 row 2].** A name that starts with `.`
  matches only a component that itself starts with a literal `.`. So `*`,
  `?`, `[…]` and `**` skip dot files and do not descend into dot
  directories, as in a POSIX shell. `.` and `..` are never answered by a
  pattern component, because `read_dir` yields neither, so `".*"`
  answers the dot names and not `.` or `..`, unlike the crate
  (`:974-980`). `fs.list` still lists dot names (R12). The crate's
  `require_literal_leading_dot` is not used: it calls
  `to_str().unwrap()` on each name (`:963-964`).
- **`**` [D311 rows 4 and 5].** A component that is exactly `**` matches
  zero or more directories. It does not descend into a linked directory,
  so a link cycle cannot loop it. A link to a directory is otherwise a
  directory: a final `**`, or one followed only by `/`, answers it as a
  match without entering it, and a non-final `**` passes it over (D312
  reading 30); a later component matching the link's own name matches
  it, a pattern ending in `/` answers it, and a base
  the program names literally (`"linkdir/**"`) is entered, since the
  program asked for it; only `**`'s own descent stops at a link.
  Consecutive `**` count as one, as the crate collapses them (`:427-432`). A trailing `**` answers the directories below its
  base and not the base, as the crate does (`:446-457`).
- **Not UTF-8 [R20, D312 row 1].** A name that is not UTF-8 is
  `FS.GLOB returns: a name in <dir> is not UTF-8` where an answer could
  be lost: when a pattern component is matched against `<dir>`'s names,
  or when `**` would answer it or descend into it, a link to a directory
  included (D312's confirmed reading 5). A literal lookup passes over it,
  since a STRING literal cannot equal it, and so does `**` for a name it
  would neither answer nor descend into. A pattern component also passes
  over a name it could not answer, decided without matching the name
  (D312's confirmed reading 6): one whose first byte is `.` under a
  component that does not start with a literal `.`, and one that is not a
  directory, a link followed, where the component is followed by another
  or by a trailing `/`. So on Linux `"a.txt"` is not refused because of a
  non-UTF-8 sibling, nor `"*"` because of a hidden `.\xff` file.
- **Answers.** Each answer is the literal prefix as the program wrote it,
  joined to the names matched after it, with doubled `/`s dropped and
  `.` and `..` kept where written. Nothing is stripped or re-rooted. So
  `"./sub/*.txt"` answers `./sub/a.txt`, `"sub/./*.txt"` answers
  `sub/./a.txt`, `"sub//a.txt"` answers `sub/a.txt`, `"sub/../*.txt"`
  answers `sub/../a.txt`, and after `"br[1]" fs.cd`, `"*.txt"` answers
  `in.txt` from `br[1]`, never `br1`'s `decoy.txt`. A pattern ending in
  `/` answers directories only, without the `/`, and `"./"` answers
  `[ . ]`, as the crate does. `"sub//"` answers `sub`, where the crate
  answers `sub/`. `"/"` answers `[ / ]` and `"."` answers `[ . ]`, as the
  crate's do. The crate drops a leading `./` (`fill_todo`,
  `:927-931`) and `fs.glob` keeps it; `fs.glob` is new, so nothing that
  runs today changes. A path matched is answered whether or not it is a
  broken link, as the crate's (`:935-936`).
- An absolute pattern answers absolute paths, and `""` answers `[ ]`.
- The answer is sorted by path component in byte order (R12).

**Where macOS and Linux differ.** Each word's tests pin both:

- Case. Measured on the owner's machine, 2026-12-11: the boot volume
  (`/private/tmp`) is case-insensitive APFS, where `ls caseprobe.txt`
  finds `CaseProbe.txt`, and `/Volumes/HOME` is case-sensitive APFS
  (`diskutil info`). So `fs.exists` on a wrong-case name depends on the
  volume, not only the OS, and its test does not assume either. `fs.glob`
  stays case-sensitive everywhere, because it compares every name itself
  (D311 row 1).
- Unicode normalisation. APFS finds a name in either normal form;
  `fs.glob` compares bytes, so on macOS an NFC literal does not match an
  NFD name (§S6). Linux filesystems store bytes, so the two agree there.
- `TMPDIR`. On the owner's macOS it is a per-user `/var/folders/…` path
  (measured, 2026-12-11). `fs.tempdir`'s tests run with it set and with it
  unset on both systems, rather than assume either. Unset, the answer is
  under `/tmp` on both; on macOS that is the canonical `/private/tmp`.
- `io.textfile` on a directory already differs (`io_textfile`'s doc
  comment, "`EasyReader::new` seeks to its end", `host.rs`).

### S7. Decoration **[Q8]**

`console.text.*`, `console.box`, `display` and `io.banner` are unchanged.
The new words follow the reporter's rule, both layers (§"Output"), judged
on **standard output**. It is reimplemented in `bund2-api` as one pure
function, `os::colour(is_tty, nocolor, lookup)`. `console` is not a direct
dependency of `bund2-stdlib`, and its reads go to the process, where R14
needs the VM's `env`. `lookup` reads the VM's `env` **[R14]** and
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
| `string.style` | 2 → 1 | `"text" "bold red" string.style` answers the text wrapped in escapes, or unchanged when colour is off. A style is names separated by whitespace: `bold`, `dim`, `italic`, `underline`; the eight colours `black`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan`, `white`; `bright-` forms of each colour; and `on-` and `on-bright-` forms for backgrounds. **The escapes [D312, 2026-12-12]** are 16-colour SGR codes, one `ESC [ n m` per name in the order written: `bold` 1, `dim` 2, `italic` 3, `underline` 4; the colours 30-37 in the order listed, `bright-` 90-97, `on-` 40-47, `on-bright-` 100-107. After the text each is closed by its own reset, in reverse order: 22 for `bold` and `dim`, 23, 24, 39 for a colour, 49 for a background. So `"hi" "bold red" string.style` answers `ESC[1m ESC[31m hi ESC[39m ESC[22m`, without the spaces; SGR 0 is never written. **A reset returns to the terminal's default, not to an outer style [D312, 2026-12-13]**, so a styled piece inside another leaves the outer style in place only where the two share no reset: the groups are `bold` and `dim` (22), `italic` (23), `underline` (24), a colour (39) and a background (49). `red` inside `bold` keeps the bold; `red` inside `blue`, or `bold` inside `bold`, ends the outer one at its close. `console.text.*` writes 24-bit colour and closes with SGR 0 (`colored` in `console_text.rs`), so its red is not `string.style`'s SGR 31, the terminal's palette red. `console.text.*` prints a line and answers nothing, so it can only print a `string.style` piece, never be inside one: the piece's own close (39, say) returns to the default colour, not to `console.text.*`'s, so text after it on that line loses the outer colour; and on a pipe only `console.text.*`'s escapes appear. How SGR 2 beside 1 (`"bold dim"`), and the bright codes, show depends on the terminal. A style is split on runs of ASCII whitespace, so a style of only whitespace is empty, and its names are lower case. In a refusal, `<style>` is the style as the program wrote it. Its refusals, checked left to right with the first reported, a repeat before a second colour at the same name (`"red red"` repeats), and whether colour is on or off (D312 reading 18 and its 2026-12-13 ruling): an unknown name is `STRING.STYLE returns: unknown style <name>`, a name given twice is `STRING.STYLE returns: style <style> repeats <name>`, and a second colour or a second background, `red bright-red` included, is `STRING.STYLE returns: style <style> names two colours`. A text or style that is not a STRING is `STRING.STYLE returns: the text is <type>, not a STRING` or `the style is <type>, not a STRING`, the style checked first. An empty style, or an empty text under a valid style, answers the text unchanged; the style is checked first, so `"" "bogus"` is refused (D312, 2026-12-13). The whole order (D312 reading 27): the style's type, then its names left to right, then the text's type, then the empty-style and empty-text answers; so `5 "bogus"` is `unknown style bogus` and `5 ""` is `the text is INTEGER, not a STRING`. Existing STRING words act on an answer's escape bytes as on any others (`len` counts them; the case words through `case_word` in `library.rs` rewrite them, `string.lower` included, since `convert_case` 0.7.1, the version `bund2-stdlib` asks for (`convert_case = "0.7"` in `crates/bund2-stdlib/Cargo.toml`; `Cargo.lock:1088-1089`), splits a digit from a following letter by default, so `ESC[1m` becomes `ESC[1 m`: `DIGIT_LOWER`, `convert_case-0.7.1/src/boundary.rs:219-228`, among `defaults()`, `:289-301`, reached from `src/converter.rs:72`), so a program styles last. Colour is judged on standard output, as for every new word (§S7), whatever stream the answer is later written to: `"err" "red" string.style eprintln` writes escapes into a redirected standard error when standard output is a terminal, where the reporter judges each stream for itself (§"Output"). It writes its escapes itself, as `console.table` does, and never styles through `crossterm`, whose colour state is process-wide (R14, D311 row 8). Ungated **[D303]**. |
| `console.table` | 1 → 1 | A LIST of MAPs, or a LIST of LISTs, answered as a STRING **[R15]**, drawn with `comfy-table`. For MAPs the columns are the first MAP's keys, then each later MAP's new keys, appended; a MAP is a `BTreeMap` (`Payload::Map` in `crates/bund2-value/src/lib.rs`), so within one MAP its keys come in byte order, not the order the program wrote them. A cell is the value's text as `print` writes it (`as_text` in `console.rs`), a STRING without quotes; a value `print` refuses is refused the same way, with `CONSOLE.TABLE` as the prefix. A MAP without one of the columns' keys, and a LIST shorter than the longest, gets empty cells. An operand that is not a LIST is `CONSOLE.TABLE returns: the operand is <type>, not a LIST`; an element that is neither a MAP nor a LIST, a VALUEMAP included, is `CONSOLE.TABLE returns: element <n> is <type>, not a MAP or a LIST`; a LIST mixing the two is `CONSOLE.TABLE returns: element <n> is <type>, where element 1 is <type>`, counting from 1. Elements are checked in order and the first refusal is reported; an element's kind is checked before its cells, and element 1's kind sets what the others must be. "Neither a MAP nor a LIST" is checked before agreement with element 1 (D312 reading 17), so `[ {} 5 ]` is `element 2 is INTEGER, not a MAP or a LIST` and `[ {} [ ] ]` is `element 2 is LIST, where element 1 is MAP`. **A cell's escapes are text [D312, 2026-12-13]:** a cell holding `string.style`'s output passes through unchanged, and `comfy-table` measures its escape bytes as columns (`UnicodeWidthStr::width`, `unicode-width-0.2.2/src/lib.rs:250-252`, by the crate's rule 7, `:122`; `width_in_str`, `src/tables.rs:258-263`, counts every character up to U+00A0 as one column, ESC included), so wherever colour is on its column is drawn wider than it shows. At a terminal's width wrapping may cut inside an escape, or between two, leaving the cell's colour running through the right border, the newline and the next left border. Stripping them, or `comfy-table`'s `custom_styling` feature, which would change every table in the workspace, are not taken by this RFC. `[ ]`, and an operand with no columns, such as `[ {} ]` or `[ [ ] ]`, answers `""`. When standard output is a terminal, the table is bounded by its width from `terminal_size_of(stdout)`, as `term.size` reads it, and not by `COLUMNS`, which the reporter uses for its own tables (`terminal_width` in `report.rs`); off a terminal it is not bounded. Without colour it keeps its borders and adds no escapes; a cell's own escapes pass through whatever colour says. **It uses no `comfy-table` styling and no `comfy-table` terminal check [D311 row 8]:** `comfy-table` styles through `crossterm`, which reads the process's `NO_COLOR` once for the whole process (`crossterm-0.29.0/src/style/types/colored.rs:75-101`), and checks the process's standard output itself (`is_tty`, `comfy-table-7.2.2/src/table.rs:360-375`). So `console.table` calls `force_no_tty`, `set_content_arrangement(ContentArrangement::Dynamic)` and `set_width` itself (`table.rs:339`, `:297`, `:255`); under the default, `Disabled` (`:66`), the width is ignored (`src/utils/arrangement/mod.rs:46-53`). It renders plain text. **The header [D312 row 2]:** a LIST of MAPs has a header row, its keys; a LIST of LISTs has none, and so no escapes. The preset is `UTF8_FULL` with the `UTF8_ROUND_CORNERS` modifier, as Bund2's other tables are drawn (`draw_box_rows` in `console.rs`, `report.rs`, `terminal.rs`). When `os::colour` says on, the text of each header cell, on each line it is rendered on, is wrapped in SGR `1` (bold) and SGR `22`; borders, padding and fill are not, so with its SGR `1` and `22` removed the output equals the plain output byte for byte, and `comfy-table` measures only plain text. `comfy-table` exposes no arranged column widths (its `utils` module is private, and `column_max_content_widths`, `table.rs:732`, gives unwrapped widths), so the cells are found in the rendered STRING: each column's span is read from the top border, between its corner and junction characters, in display columns (`UnicodeWidthStr::width` from `unicode-width` 0.2.2, as `comfy-table` measures, `comfy-table-7.2.2/src/utils/formatting/content_split/normal.rs:7-9`; it is the version `comfy-table` locks, `Cargo.lock:1046-1054,5075-5076`, and `bund2-stdlib` already uses, `Cargo.lock:724`; never `width_cjk`, which counts `─` as two). A header line is any line between the top border and the line the preset draws under the header. On each, a cell's text is its span without the padding space at each side and with the trailing fill removed; a cell with no text on a line gets no escapes there. Reading spans by column, not by splitting on a border character (`UTF8_FULL` draws `│` at the outer borders and `┆` between cells, `comfy-table-7.2.2/src/style/presets.rs:96`), keeps a key that holds `│` or a wide character right. Ungated **[D303]**. |
| `term.is_tty` | 0 → 1 | BOOL: is standard output a terminal. Gated. |
| `term.size` | 0 → 1 | A MAP `{columns, rows}` of **standard output's** terminal, through `terminal_size_of(stdout)`, because the size wanted is that of the stream the program is printing to. Not `terminal_size()`, which falls back to stderr and then stdin (`terminal_size-0.4.4/src/unix.rs:4-19`), and so answers a size when stdout is a pipe. Off a terminal it is `TERM.SIZE returns: standard output is not a terminal`. Gated. |
| `eprint`, `eprintln` | 1 → 0 | Write a value's text to standard error through `out::stderr`. This is the program's own output, as `print`'s is. Unlike `print`, a failed write is silent: `out::stderr` drops it, "there is no stream left to report it on" (`stderr` in `crates/bund2-api/src/out.rs`; `print`'s, through `stdout`, reports). It is not a diagnostic, which still goes through `Vm::report` (D36). Ungated **[R16]**. |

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
- **`stdin.lines`** (`docs/research/08-os-shell.md:193`, a placeholder
  name, `:170-171`): `input` already reads a piped standard input line
  by line (§"The reading loop").

## Preservation analysis

| Behaviour | Disposition |
|---|---|
| `system.shell`: `/bin/sh -c`, stdout only, trailing `\n`/`\r` trimmed, its error texts, stderr passed through, its `--noio` stub | **Preserved exactly.** |
| `system.shell`'s child directory and environment | **Preserved** while the context is `Inherited`, which is always so for a program that runs today. This includes running after the program removed its own directory (measured). After `fs.cd`/`env.set` it runs in the VM's. **Changed for a moved VM only:** after `fs.cd` into a directory that has since been removed, the child cannot start, and the word fails with `SYSTEM.SHELL returns: <duct's error>` (the `map_err` in `system_shell`, `host.rs`), where an `Inherited` VM still runs the command (A3). Criterion 5 pins the text. |
| `system.shell` under `--noexec` | **New**, under a flag the reference does not have. |
| Relative paths in the path words of "Current behaviour", their answers (`fs.ls`'s rooted paths), the `csv`/`sqlite` stored `name`, and the messages that echo a path | **Preserved exactly** while `Inherited`. After `fs.cd` the system call resolves against the VM's directory. Answers and messages the word composes still show the operand as given **[R23]**, and `fs.ls`'s walk is re-rooted at it **[D309]** (SMYSL's SM01 texts and `smysl.text.add`'s spec refusal included, §S2). |
| `use`, `bund.eval-file`, `file` on a relative path | **Preserved**: refused as today. Not resolved. |
| `fs.cwd`: its answer, its failure text, and its failure after the program removed its directory | **Preserved exactly** while `Inherited`: `current_dir()` at the call. After `fs.cd`, the same text when the moved directory has gone. |
| World files landing in the working directory | **Preserved** while `Inherited`. After `fs.cd`, the VM's directory. |
| `fs.ls` recursion and order, `filename` lexical and lossy, `io.textfile`'s F159 | **Preserved.** |
| `filename`'s answer after `fs.cd`, `""` included | **Changed for a moved VM only**: it joins the VM's directory, and its answer is that path, an exception to R23 **[D305, D306]**. Today it joins the process's, which is the same directory while `Inherited`. |
| `smysl.open`/`smysl.create`'s handle root after `fs.cd` | **Changed for a moved VM only**: the canonical path in the VM's directory, an exception to R23 **[D306]**. While `Inherited`, unchanged. |
| `debug.profile`'s two files after `fs.cd` | **Changed for a moved VM only**: `debug_profile` resolves its base by §S2's rule before `Vm::debugging`, so the CLI writes `<base>.profile.md` and `.dot` in the VM's directory, and its write error names the joined path **[D307]**. While `Inherited`, unchanged. `--profile <base>`'s end-of-run report is a command-line file and stays in the process's directory, so after `fs.cd` the two can land in different directories. |
| `""` as a path operand | **Preserved**: passed through, never joined, in both columns of §S2's table. |
| Text composed by code a word hands a path to (`fs_extra` for `fs.cp`, `fs.mv` and `file.write`; `graphitesql` for `sqlite`, its errors and `PRAGMA database_list`'s `file` column; `place_text` for `debug.profile`) | **Preserved exactly** while `Inherited`, since they are handed the operand. **Changed for a moved VM only**: after `fs.cd` they name the path they were handed, `cwd.join(p)`, or a path the crate built from it, such as `Path "/w/d/a.txt" exists` **[D307, D308]**. |
| `system.locale` and a conditional's localised keys after `env.set` of `LANG` or `LC_ALL` | **Preserved**: they read the process's locale, as today (R27, §S2). |
| A `csv` or `sqlite` CONDITIONAL sent on the bus, or as a `vm.spawn` argument | **Stated**: its stored name is as given, so a relative one resolves in the receiving VM's directory when it runs (§S2, "When `csv` and `sqlite` resolve"). While every VM is `Inherited`, that is the process's directory, as today. |
| A bare name under `proc.*` with an empty, relative or missing `PATH` entry, or with `PATH` unset | **New words only**: an empty entry is `.`, relative entries join the VM's directory, and an unset `PATH` finds nothing (§S3). `system.shell`'s `/bin/sh` searches as it does today. |
| Ctrl-C while a child of `proc.exec` or `proc.run` runs | **As `system.shell` today**: no handler, so bund2 ends with the child (§S3). |
| `fs.cd ""` | **New word**: refused with the system's error (§S2). |
| `fs.cd` while `Inherited` after the program removed its own directory | **New word**: `OLDPWD` is unset in the VM's `env`, and the move happens when the target resolves (§S2). |
| `fs.glob` over a name that is not UTF-8, a directory it cannot read, a dot name, or after `fs.cd` into a directory whose name holds `[`, `*` or `?` | **New word**: refused, refused, not matched by a component that does not start with a literal `.`, and matched in the VM's directory with its name never read as a pattern (§S6, D310). |
| `fs.glob` with a wrong-case literal on a case-insensitive volume; `".*"`; a missing or non-directory prefix; `**` over a linked directory or a link cycle; a trailing `**` | **New word**: no match; the dot names without `.` and `..`; `[ ]`; not descended; the directories below, not the base (§S6, D311). |
| `fs.glob` with a non-UTF-8 name beside a literal it looks up (Linux); an NFC literal for an NFD name (APFS); a final `**` meeting a linked directory; in a removed `cwd`, `"."` and `".."` included; `"sub//"`, `"/"`, `"."` | **New word**: not refused; no match; answered, not entered; `.` read as the system answers, and `[ ]` after `fs.cd` into a directory since removed; `sub`, `/`, `.` (§S6, D311, D312). |
| `fs.glob` with a non-UTF-8 dot name under a component without a leading literal `.`, or a non-UTF-8 non-directory where a directory is needed (Linux) | **New word**: passed over, not refused (§S6, D312's confirmed reading 6). |
| `console.table` over a VALUEMAP, a non-LIST, a LIST mixing MAPs and LISTs, a MAP missing a key, a short LIST, `[ ]` | **New word**: refused, refused, refused, an empty cell, empty cells, `""` (§S7). |
| `console.table` with more than one refusal, as `[ {} 5 ]`; a cell holding `string.style`'s escapes | **New word**: the first in element order, "neither" before agreement; passed through, measured as text, so misaligned wherever colour is on (§S7, D312 readings 14 and 17, and its 2026-12-13 ruling on cells). |
| `string.style` with an unknown or repeated name, two colours or two backgrounds, with colour on or off; an empty style; one styled piece inside another | **New word**: refused in each case; the text unchanged; the outer style kept only across reset groups (§S7, D312 readings 15, 16, 18, 20-22, and its 2026-12-13 rulings). |
| `string.style` with `"Red"`, a whitespace-only style, a non-STRING text or style, an empty text; its answer printed by `console.text.*` or written by `eprintln` | **New word**: unknown; empty; refused, the style first; unchanged under a valid style, refused under a bad one; the piece's close ends `console.text.*`'s colour; colour judged on standard output (§S7, D312 readings 19, 23-25, 27, and its 2026-12-13 ruling on an empty text). |
| A `string.style` refusal for `"bold  bold"`; a new word on a stack too shallow for its effect | **New words**: the style echoed as written (D312 reading 26); `Stack is too shallow for inline <NAME>`, the value left in place (§S1, D312, 2026-12-14). |
| `string.style`'s answer under `len` or the case words; a styled `console.table` cell wrapped at a terminal's width | **New word**: the escape bytes counted and rewritten, `string.lower` included; the cell's colour running through the borders (§S7). |
| `fs.glob` `"*"` over a self-link; a non-UTF-8 name whose `metadata` fails (Linux); `"**"` or `"**/"` over a self-link; `"**/a.txt"` beside a self-link | **New word**: answered; the not-UTF-8 text; refused; answered as if the link were absent (§S6, D312 readings 28-30). |
| A new word stubbed under `--noio` or `--noexec`, on a stack too shallow for it | **New words**: the stub's text, at any depth (§S1). |
| `fs.glob` meeting a `metadata` error other than `ENOENT` or `ENOTDIR`, as `EACCES` or `ELOOP` | **New word**: refused, where the crate answers nothing (§S6, D312, 2026-12-13). |
| `console.table` over a LIST of LISTs with colour on | **New word**: no header, no escapes (§S7, D312). |
| `fs.tempdir` with the VM's `TMPDIR` unset or empty and the process's set | **New word**: under `/tmp`, never the process's `TMPDIR` (§S6). |
| `console.table` with the process's `NO_COLOR` set and the VM's unset | **New word**: coloured as `os::colour` decides from the VM's `env`; `crossterm`'s process-wide read does not reach it (§S7, D311 row 8). |
| A child's `argv[0]` under `proc.*` | **New words only**: for a binary, the operand as given, through `CommandExt::arg0`; for a `#!` script, `$0` is the resolved path (§S3). `system.shell` is unchanged. |
| `input`, `input*`, `bund.prompt` | **Preserved.** |
| `input`, `input*` and `debug.shell` after `"TERM" … env.set`; `display` after `"NO_COLOR" … env.set` | **Preserved**: `rustyline` reads the process's `TERM`, and `crossterm` the process's `NO_COLOR`, `COLORTERM` and `TERM`, as today (R27, §S2). `env.set` does not reach them. |
| `|`, `fold`, `*loop`, `ensure_stack_with_capacity`, `sort`, `unique`, `head`, `tail`, `len`, `map` | **Preserved.** |
| `console.text.*`, `console.box`, `display`, `io.banner` | **Preserved**, colour included **[Q8]**. |
| Proxies, `BUND_LOG_LEVEL`, `COLUMNS`, `BUND2_JIT_THRESHOLD`, the history path, SMYSL's key variables and command, `rustyline`'s and `crossterm`'s reads | **Preserved**: they read the process, and `env.set` does not reach them. Stated in each word's documentation. |
| `--noio`, `--noeval`: their groups, texts and bundle bits | **Preserved.** `--noio` gains 30 new words, none of which a reference program can call. |
| `bund2 build --inspect` | **Extended**: a third restriction name in its restrictions line, and `BUND2_NOEXEC` in its floor sentence, which today names `BUND2_NOIO` and `BUND2_NOEVAL` (`inspect` in `main.rs`). Older binaries print the bit as `unknown (flag bits 0x04 …)` (the same function). |
| `HostOptions`' struct literals | **Extended** by a `noexec` field. It derives `Default` (`HostOptions` in `crates/bund2-stdlib/src/host.rs`). Only the literals that name every field break: the one in `spawn` in `vms.rs` and the CLI's floor (`run_carried` in `main.rs`). `bund2-async/src/host.rs`'s `a_spawned_vm_runs_under_the_hosts_options` and the tests use a `..default()` update and do not. Both break in M3 and gain the field; an embedder's full literal would too, stated in the release notes. |
| The reporter's colour beside the new words' | **Agree** on every case of §"Output" while the VM's `env` is `Inherited`. After `env.set` of a colour variable they may differ, because the reporter reads the process (R14, R27; §S2). |
| A LAMBDA on the bus; an embedder's `bund2-async` `Host` VMs | **Stated**: a LAMBDA runs with the receiving VM's context. A VM an embedder builds starts `Inherited` and never sees another VM's `fs.cd`. RFC-0007's rows (`docs/rfc/RFC-0007-concurrency-and-the-two-buses.md:685-686`) both gain the sentence. |
| RFC-0006 §B3a's by-name lists | **Amended** (§S4). |
| RFC-0007's rows for a LAMBDA on the bus and process-global state | **Amended**: one sentence each (§S2; criterion 20). |
| `vm.spawn` inheritance | **Extended**: the context and `--noexec` (D249 R7). |
| `Console` (`bund2-interp`) | **Extended** by a defaulted method. The existing method and its implementors are unchanged. An embedder's console that keeps the default evaluates `debug.break.if` and watch conditions in the process's directory and environment after `fs.cd`. That is stated in the method's documentation (A14). |
| The `Vm` trait | **Extended** by two required methods. Its three implementors gain them. |
| SMYSL words | **Preserved**, plus `--noexec` stubs **[R9]**. |
| `tests/golden/PROMOTABLE.txt` | **Regenerated** by its own route, per milestone (criterion 10). Its existing entries, `fs.cwd`, `fs.is_file` and `fs.ls` with its forms among them (`:211-218`), stay. Reading the context does not bar promotion: a promoted native is still called with the real `Interp` (A6), and the context is not a stack value promotion holds. New words enter it as the palette decides, with host-dependent ones in `HOST_DECIDED`. |
| `bund2 check` over a program using `filter` or `pipe` | `filter` is walked as `map`. The walk ends at `pipe` (§S5). |
| `bund2 check` over a program that binds one of the forty names where the walk cannot see the binding (a name built at run time, or a word loaded by `use` or `bund.eval`) | **Changed**: the walk applies the new native's effect, `map`'s arm for `filter`, where today it stops at a word that declares no effect (`Walker::is_native` in `crates/bund2-stdlib/src/check.rs` counts only the lambdas the walk saw); D16's open world, as for any native added. At run time the program's own word still wins (RFC-0002's order). Criterion 1's numbers are unaffected. |
| `bund2 infer` | Runs a program's own words, as today. A user word that calls a new host word runs it, as one that calls `system.shell` does now (`run_infer` in `main.rs`). |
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
  (`the_threshold_takes_the_flag_then_the_environment_then_the_default`,
  its `SAFETY` comment, in `crates/bund2-runtime/src/tier.rs`). If an
  embedder does, an
  `Inherited` context sees the change and an `Owned` one does not. That is
  stated in the seam's documentation.
- **A3.** A program may remove or rename its own directory. While
  `Inherited`, the kernel decides, as today. After `fs.cd`, the stored path
  is a string. `fs.cwd` reports the system's error once it has gone, and a
  child is refused a directory that no longer exists.
- **A4.** Only the current stack is counted by `pipe`'s rule (§S5).
- **A5.** `--nocolor` reaches §S7's words through the context, because a
  native cannot read `HostOptions` (the module comment of `vms.rs`, "What
  a child inherits") **[R26]**. The context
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
- **A10.** Withdrawn in revision 6. Criterion 15's tests first unset
  `CLICOLOR_FORCE`, `NO_COLOR` and `BUND2_NOCOLOR` in the VM's `env`, so
  the runner's environment cannot reach `os::colour` (R14). The
  reporter's half is the owner's terminal run.
- **A11.** Ctrl-C reaching bund2 while a child runs is accepted for this
  RFC, as it is under `system.shell` today (§S3, §S9).
- **A12.** Every SMYSL refusal that names a root a program gave is
  composed in `bund2-stdlib`, so it can be given the operand (§S2). The
  roots SMYSL's own crates handle afterwards are the canonical ones the
  handle holds.
- **A13.** None of the palette's strings (`"zz_nofile"`, `"A"`, `"C1"`,
  `"main"`, `KINDS` in `lib.rs`) names a variable set on the host that
  regenerates `PROMOTABLE.txt`. `env.get` has a fixed effect and does not
  act on the host, so the palette runs it, and on such a host it would
  reach `Ok`. Criterion 10's reviewed diff would show it. Likewise none
  of them names a file or directory in the directory the palette runs
  in, cargo's working directory for the crate: the palette runs the new
  path words with fixed effects (`fs.cd`, `fs.list`, `fs.stat`,
  `fs.readlink`, `fs.realpath`, `file.read` among them) on those strings,
  so every host gets `Err`. If such a file were ever created there,
  `PROMOTABLE.txt` would change on that host, and criterion 10's reviewed
  diff would show it.
- **A14.** An embedder's console that does not override
  `evaluate_condition_in` evaluating conditions in the process's
  directory is acceptable. The CLI's two consoles override it (§S2).
- **A15.** `cargo test` run at a terminal leaves the test binary's
  standard output a terminal, so `term.size` answers `Ok` for criterion
  10's regeneration. libtest captures output per thread and does not
  redirect the descriptor (`test/src/lib.rs:681-683`, toolchain 1.95.0;
  measured by the sixth review). The same fact is why criteria 7 and 15
  set their streams in a subprocess.
- **A16.** The `glob` crate's `Pattern` matches one name as the crate's
  own walk would. So `fs.glob`'s walk (§S6) differs from `glob::glob` only
  where D310, D311 and D312 rule it should, or where §S6 states it: names
  that are not UTF-8; dot names, and `.` and `..`; an unreadable
  directory; a kept leading `./`; a literal component's case and its
  Unicode normal form; `**` over a linked directory; `"sub//"`, which
  answers `sub`; a component's error position, counted in the whole
  operand; a `metadata` error other than `ENOENT` or `ENOTDIR`, refused
  where the crate answers `[ ]`; and a removed directory after `fs.cd`,
  which answers `[ ]` for `"./"`, `"."` and `".."`. Criterion 14 compares the two on
  patterns that avoid those cases, which name only existing case, so the
  comparison holds on a case-insensitive volume as on a case-sensitive
  one. Reading a directory to find a
  literal also meets every sibling's name and needs read permission on
  every directory of the path; §S6 states both.
- **A17.** CI's tests do not run as root, so a mode-`000` directory is
  unreadable there. Criterion 14's unreadable-directory test skips, and
  says so, when the directory turns out readable.
- **A18.** `reference/`'s submodule pins never move. CLAUDE.md treats
  them as fixed (pinned submodules, never edited, `git status` empty);
  it does not say the superproject never re-pins them. `cite`
  fails a register citation into `reference/` on that ground (D311 row
  6); a re-pin would turn a stale one into a failure no register edit can
  fix.
- **A19.** Stage B's prompt, coloured by `string.style` and read by
  `input`, lines up because `rustyline` measures a CSI sequence as zero
  width (`width` in `rustyline-14.0.0/src/tty/mod.rs:183-205`, called
  from `calculate_position` in `tty/unix.rs`).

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

In an operand or an answer, `[ … ]` and `{ … }` are value notation: a
LIST and a MAP, `[ ]` and `{}` empty. They are not Bund source. In Bund
`[ ]` does not parse (measured on 0.61.0 by the eighteenth review),
`{ … }` is a lambda, and a `( … )` inside a list literal is not run
(`lower_into`'s `Term::Ctx` arm in `crates/bund2-syntax/src/lib.rs`). A
test given as a Bund program builds its operands at run time, empty ones
with `list` and `dict`. `fold` answers the values above its marker top
first (`fold` in `crates/bund2-stdlib/src/stack.rs`), so the value
`[ a b ]` is built as `| b a fold`, and `[ {} 5 ]` as `| 5 dict fold`.

1. **Numbers unchanged** *(per milestone)*. `cargo xtask conform` reads
   143/159, CEILING 143/159, and `cargo xtask coverage` reads
   `IMPLEMENTED` 597/602 and `COVERAGE` 577/602.
2. **Names and effects** *(per milestone)*. `bund2 words` gains exactly the
   milestone's names, 40 after M6. A unit test asserts each new word's
   declared effect against §S2–§S7's tables. A sweep runs each new word
   whose declared effect consumes `n ≥ 1` values with `n − 1` on the
   stack and asserts `Stack is too shallow for inline <NAME>` and an
   unchanged depth, and runs every stub under each flag alone, `--noio`
   then, from M3, `--noexec`, on an empty stack, the new words' and
   `system.shell`'s, and asserts its stub text (§S1); the SMYSL stubs are
   swept in criterion 11. For `filter` and `pipe` the consumption is the
   floor `StackEffect::opaque` stores in `consumes`
   (`crates/bund2-api/src/lib.rs`). `cargo xtask effects` has no oracle
   row for a Bund2-only word, so it checks nothing here.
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
     directory and shows the relative path resolving there. Any answer
     or message the word composes echoes the operand as given, and
     `fs.ls`'s walk is re-rooted at it, `"./sub"` keeping its `./`
     **[D309]**.
     Text a crate composes is the next bullets' subject. The exceptions are tested for what they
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
   - Text composed by code a word hands a path to names the joined path
     after `fs.cd` **[D307, D308]**, and is unchanged while `Inherited`.
     `<scratch>` below is the canonical path that `fs.cd` stores, which
     on macOS turns `/var/folders` into `/private/var/folders`, and not
     the path the test created.
     Tests after `"<scratch>" fs.cd`: `"d" "a.txt" fs.cp` onto an existing
     `d/a.txt` reports `Path "<scratch>/d/a.txt" exists`; `fs.mv` onto an
     existing target reports its `fs_extra` text with the joined path;
     `file.write` onto a directory reports `Path "<scratch>/<name>" is not
     a file!`; and `debug.profile`'s write error names
     `<scratch>/<base>.profile.dot` or `.md`, in `writing <path>` (an
     unwritable directory) and `moving the file to <path>` (a directory
     at the destination). `<path> names no file` is not reachable from
     `debug.profile`, whose paths always name a file. `"s.db" sqlite` with
     `PRAGMA database_list` answers `file=<scratch>/s.db`, through both routes **[D308]**, and
     `file=s.db` in a subprocess test with no `fs.cd` (A9). `graphitesql`'s
     `CantOpen(path)` is not tested: it is reachable only through a race
     (§S2).
   - **A reviewer's aid, not a completeness proof:** a source scan, in
     the manner of `every_terminal_read_goes_through_the_two_helpers`,
     over the shipped source of `bund2-stdlib`, `bund2-runtime`,
     `bund2-interp` and `bund2-cli`.
     - **What it reads.** Each file is split at its test module,
       `"#[cfg(test)]\nmod "`, as the existing scan splits
       (`every_terminal_read_goes_through_the_two_helpers` in
       `crates/bund2-stdlib/src/lib.rs`, its `shipped` split), not at its
       first `#[cfg(test)]`. That matters because `terminal.rs` has a
       `#[cfg(test)]` statement in `Session::open`, long before its test
       module. A file is skipped whole when its parent declares it under
       `#[cfg(test)]`, as `smysl/mod.rs` declares `text_tests`,
       `model_tests` and their siblings. The `tests.rs` files under
       `biomath/` are declared the same way. Comments are skipped.
     - **The rule.** It works **per function**. It fails on a function
       whose body names `std::fs`, `File::`, `OpenOptions`, `fs_extra::`,
       `scan_dir`, `from_path(`, `Database::`, `.is_file(`, `.is_dir(`,
       `.exists(`, `.metadata(`, `canonicalize`, `absolutize` or
       `read_dir`, and does not call `Context::resolve`, unless the
       function is on the allow-list below. Each entry carries its reason.
       A call is matched as text: `.resolve(` or `Context::resolve`. A
       text scan cannot see a receiver's type. Other `resolve`s
       exist: `fn resolve` in `smysl/form.rs` and in `kb/solve.rs`, each
       called as `self.resolve(`, and `Registry::resolve`, called as
       `.resolve(` from test code today. `smysl/map.rs` has only a
       closure parameter of that name, called as `resolve(`, which the
       match does not take. None of their callers names a token today.
     - **Helpers handed a path their caller already resolved**, named with
       that caller:
       - `read_frame` (`data.rs`; `run_csv`);
       - `fetch_uri_in` (`host.rs`; `use`, `file`, `url` and
         `bund.eval-file`, absolute only, because `Target::of` refuses
         `file://relative`, in `host.rs`);
       - `handle::canonical` and `handle::open` (`smysl/handle.rs`),
         `write::length` and `write::read` (`smysl/write.rs`), and
         `model::configuration` (`smysl/model.rs`): `smysl.open`,
         `smysl.create` and the words that use a handle's canonical root;
       - `open_world` (`world.rs`): the world words. Today `open_world`
         takes the raw name and calls `world_file` itself, which sanitises
         path separators away, so it cannot be handed a resolved path. M2
         changes it: each of its callers calls `world_file`, resolves the
         sanitised name by §S2's rule, and hands `open_world` that path;
       - `place_text` (`crates/bund2-cli/src/profile.rs`):
         `debug.profile`, and `--profile`'s report.
     - **Test probes**, compiled only under test features, whose flag files
       are named by the test harness and never by a program:
       `probe::at_pause` (`smysl/probe.rs`, `smysl-panic-probe`) and
       `script::complete` (`impl Provider for Script` in
       `smysl/script.rs`, `smysl-model-probe`).
     - **Files the process opens before any VM exists, or for the command
       line rather than a program:**
       - in `bund2-cli/src/main.rs`, `run_cli`: the `script`, `infer` and
         `check` files, and the `bund2 p.bund` shortcut;
       - `build`: `build`'s `--file`, D176's `--include`s, its
         output's identity, and the running executable `bundle.rs` reads;
       - `place` and `destination`: `build`'s output,
         staged and renamed;
       - `inspect`: `--inspect`'s artefact;
       - `make_executable`: the output's mode;
       - `run_with_prelude`: the `--trace` file (its `File::create`);
       - in `bund2-stdlib/src/smysl/unlock.rs`, `unlock`: `bund2 smysl
         unlock`'s root, from its command line;
       - in `bund2-stdlib/src/terminal.rs`, `Session::save`: the history
         file (`history_path`).
     - **When it is met.** The scan passes on the M2 tree with exactly
       this list. `text::spec` is not on it, because it takes the context
       and resolves (§S2). A later milestone that adds an entry names it
       and its reason in its commit. `filename_word` calls `resolve`
       (§S2), so it is not on the list.

     `graphitesql` is not a token, because it also names types
     (`sql_cell` and `sql_err` in `data.rs`). The scan cannot see a path handed to
     another crate through a `Vm` method; each such word has its own test,
     as `debug.profile` does above.
5. **`system.shell` unchanged.** Its existing tests
   (`system_shell_runs_a_command_and_reports_a_non_zero_exit` in
   `host.rs`, and the rest) pass unmodified. New tests show:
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
     and the script's `$0` is the resolved path, `<scratch>/./x.sh`,
     because `Path::join` keeps the `.` (§S3). On Linux this test answers
     Q73;
   - `[ "sh" "-c" "echo $0" ]` prints `sh`, the operand as given, through
     `arg0`;
   - a bare name is found through a relative `PATH` entry, resolved in
     the VM's directory;
   - each refusal of §S3, an empty program name among them.
7. **`proc.exec`.** A unit test with `sh -c 'exit 7'` answers 7. A CLI
   subprocess test with standard input set to a pipe shows the child
   reading nothing (R22). R22's other branch, a terminal standard input
   reaching the child, needs a terminal, which CI lacks, so it is part of
   the owner's terminal run (criterion 18), as criterion 15's terminal
   half is. A CLI test shows a child's standard output and standard error
   reaching the process's own, after a `print` made before the call (the
   flush).
8. **`proc.which` and `proc.pid`.** `PATH` order, an empty LIST for an
   absent name, and a name with `/`. Each `PATH` case of §S3, with absolute
   answers in every one: an empty entry and a leading `:` (the VM's
   directory); a relative entry while `Inherited` (a subprocess test, A9)
   and after `fs.cd`; `PATH` unset by `env.unset` (`[ ]`, and `proc.run`
   refused as not found); `PATH=""` (the VM's directory); a directory
   on `PATH` with the program's name, skipped; `"" proc.which` (`[ ]`).
   `proc.pid` equals `std::process::id()`.
9. **`env.*` and `fs.cd`.** Unit tests show:
   - every refusal of §S2's table;
   - `env.all` omitting a non-UTF-8 pair that a child still receives (R5);
   - `env.home` and `env.user` failing as stated;
   - `fs.cd` storing a canonical path and setting `PWD` and `OLDPWD` (R4),
     and, in a subprocess test (A9) whose program removed its own
     directory, moving to an absolute target with `OLDPWD` unset;
   - `fs.cd` refusing a missing directory, and `""`;
   - `env.has` and `env.unset`, including unsetting an absent name;
   - `debug.break.if`'s condition, and a watch condition, each seeing the
     `fs.cwd` that `fs.cd` set (R3), under each of the CLI's two consoles.
     These are `bund2-cli` tests, because the default `evaluate_condition`
     declines (`Console::evaluate_condition` in `debug.rs`).
10. **The audits** *(per milestone)*:
    - every new word that writes to the host or starts a process is in
      `ACTS_ON_HOST`, asserted by a hand list as
      `the_smysl_family_is_gated_and_its_writers_act_on_the_host` does
      (in `honesty_tests`, `lib.rs`): `fs.mkdir`, `fs.rmdir`, `fs.touch`,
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
      (`crates/bund2-stdlib/src/lib.rs`, the `BUND2_UPDATE_PROMOTABLE`
      branch of the promotable-palette test), and `term.size`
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
    - the SMYSL words are stubbed under it, in a `bund2-stdlib` test
      beside `under_noio_every_word_that_touches_disk_is_sm06` in
      `smysl/words.rs`: every name `--noio` stubs under the build's
      features, the four `MODEL_WORDS` under `smysl-model` included, and
      the `smysl` CONDITIONAL's handler, each under each flag alone with
      the `--noexec` text: each name on an empty stack, and the handler
      through a CONDITIONAL built with `conditional`, as the `--noio`
      test reaches it. SM06 is not visible in the answer
      (`Refusal::for_word` in `smysl/mod.rs` drops the code for SM06),
      so it is held by the stub's construction, `Refusal::new(Code::Sm06,
      …)`, which the test checks by building the refusal itself.
      `release.yml` runs it under `smysl` and under `smysl-model`
      (`.github/workflows/release.yml:82`, `:100`). Before M3 is
      committed the owner runs those two commands on macOS, `cargo
      nextest run -p bund2-stdlib --features smysl` and `--features
      smysl-model,smysl-model-probe,smysl-panic-probe`, and the commit
      states their result; `release.yml`, dispatched by hand
      (`workflow_dispatch`, `:10`) once M3 is pushed, is the backstop. A
      dispatched run uses the pushed ref's copy of the workflow;
    - both help texts list it, checked by
      `the_text_names_the_flags_the_parsers_take` once `--noexec` is in its
      two arrays (in `help.rs`);
    - `bund2 build --inspect`'s floor sentence names `BUND2_NOEXEC`.
12. **`--noio`.** A registry sweep under `--noio` finds every new word a
    stub except exactly the ten of §S4, each with its GROUP text. Its
    output, with the same sweep under `--noexec` from M3, is what amends RFC-0006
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
    R20's non-UTF-8 name is tested on Linux only (§S6), for `fs.glob` as
    for `fs.list`. They resolve after `fs.cd` as criterion 4 requires. The
    `TMPDIR` cases are tested on both systems, with `TMPDIR` unset, and
    set empty, in the VM's `env` answering under `/tmp` (canonically
    `/private/tmp` on macOS), and `fs.exists`'s case test asks the volume rather than
    assume it (§S6). `fs.glob` **[D310]**, in a scratch tree holding
    `a.txt`, `.hidden.txt`, `sub/a.txt`, `sub/deep/b.txt`, `a/b/x`,
    `br[1]/in.txt`, `br1/decoy.txt` and `d/up`, a link to `..`, answers
    the same before and after `fs.cd` into it. The "before" half is a
    subprocess test run in the tree (A9). The `glob::glob` comparison
    needs the process's directory to be the tree, so `bund2-stdlib`'s test
    binary, the one crate with `glob` as a dependency, runs itself again
    as a child: `std::env::current_exe()`, with `--exact` and this test's
    name so that only it runs, `current_dir` set to the tree, and an
    environment variable selecting the child half, which computes both
    answers and compares them. The test's name is
    `module_path!()`'s segments after the first, the crate's name, which
    libtest's names omit, and the function's name, joined by `::` with
    no leading `::` (at a crate's root, the function's name alone). The
    parent fails unless the child exits 0 and its summary reads
    `test result: ok. 1 passed;` (`test/src/formatters/pretty.rs:281-292`),
    since libtest exits 0 when its filter matches nothing (`:270`,
    `test/src/lib.rs:165-166`), counts an ignored test in `running 1
    test` (`pretty.rs:216`, `test/src/lib.rs:550`,
    `test/src/console.rs:223-226`), and shows a passing test's output only under
    `--show-output` (`:266-270`, set at `test/src/cli.rs:286`). CI runs
    the parent under `cargo nextest run` (`.github/workflows/ci.yml:40`);
    the child is a direct run of the libtest binary either way, its
    standard output captured by the parent, so libtest writes `ok`
    without colour (`pretty.rs:285`, `test/src/cli.rs:39`). Without the filter the child would run the
    whole suite in the tree, where the palette's `"A"` (A13) names `a/`
    on a case-insensitive volume:
    `"*.txt"` → `[ a.txt ]`; `".*.txt"` → `[ .hidden.txt ]`;
    `"./sub/*.txt"` → `[ ./sub/a.txt ]`; `"sub*/a.txt"` →
    `[ sub/a.txt ]`; `"sub/../*.txt"` → `[ sub/../a.txt ]`;
    `"br[[]1[]]/*.txt"` → `[ br[1]/in.txt ]`. After `"br[1]" fs.cd`,
    `"*.txt"` → `[ in.txt ]`. Over the same tree without `.hidden.txt`,
    each answer equals `glob::glob`'s, a leading `./` aside (A16). An
    unreadable subdirectory and an invalid pattern are refused (A17).
    **The `metadata` ruling (D312, 2026-12-13)**, each case in a
    directory of its own: `locked/` at mode `0644` holding `sub/`, where
    `"locked/*/x"` is `FS.GLOB returns: locked/sub: <EACCES text>`, which
    the crate answers `[ ]`, skipped, saying so, when
    `metadata("locked/sub")` succeeds, as A17 skips, and the mode
    restored by a guard that runs when the test fails too, before the
    scratch directory is removed; and a self-link
    `loop -> loop`, never skipped, where `"*/x"` is refused with
    `ELOOP`'s text, `"*"` answers `[ loop ]`, a final pattern component
    needing no `metadata` (D312 reading 29), and `"**"` and `"**/"` are
    `FS.GLOB returns: loop: <ELOOP text>`; and in a third directory
    holding `loop -> loop` and `a.txt`, `"**/a.txt"` answers
    `[ a.txt ]` (reading 30). On Linux, a non-UTF-8 self-link alone in a directory under `"*/x"` is
    `FS.GLOB returns: a name in . is not UTF-8` (reading 28).
    **D311's and D312's cases:** on a case-insensitive volume, asked as
    `fs.exists`'s test asks, `"SUB/*.txt"` and `"A.TXT"` answer `[ ]`
    (on a case-sensitive volume, CI's, the test skips and says so); on
    APFS an NFC `"café/*.txt"` answers `[ ]` for an NFD directory;
    on Linux, each in a directory of its own outside the tree,
    `"a.txt"` beside a non-UTF-8 sibling answers `[ a.txt ]`, and `"*"`
    there is refused, as `"**"` is over a non-UTF-8 link to a directory,
    while `"*"` beside only a non-UTF-8 dot file, and `"*/x"` beside only
    a non-UTF-8 file, answer `[ ]`; `".*"` answers
    the dot names without `.` and `..`; `"nope/*.txt"` and `"a.txt/*"`
    answer `[ ]`; `"**/a.txt"` answers exactly `[ a.txt sub/a.txt ]`,
    never `d/up/…`; `"d/**"` answers `[ d/up ]`, the link answered and
    not entered; `"d/up/*.txt"` answers `[ d/up/a.txt ]`, a linked base
    named literally being entered; `"x/a[/]b"` is refused at position 3
    though `x/` is missing, `"é/a[/]b"` at 3 (a byte offset would say 4),
    and `"é/a["` at 3; in a subprocess whose directory the program
    removed (A9), on every platform, `"*"` answers `[ ]`, `"./"` and
    `"."` `[ . ]`, and `".."` `[ .. ]`, so that a Linux refusal fails
    the test and its message answers Q74; after `fs.cd` into a directory
    it then removes, `"*"`, `"./"`, `"."` and `".."` answer `[ ]`; `"sub/**"` answers the
    directories below `sub` (`[ sub/deep ]`), not `sub`; `"a/**/**/x"`
    answers `[ a/b/x ]` once; `"sub//"`, `"/"` and `"."` answer `[ sub ]`,
    `[ / ]` and `[ . ]`.
15. **Decoration.** Tests show:
    - `os::colour` agrees with the reporter's **fatal report under
      `--report trace`**, which judges standard output as §S7 does
      (`render` in `crates/bund2-cli/src/trace.rs`). `--report trace` is needed
      because under the default `auto` the fatal report off a terminal is
      the unstyled table, whatever the variables say (§"Output"). The
      table of cases, with the expected answer:

      | Case | Answer | Measured |
      |---|---|---|
      | a terminal, `TERM=xterm-256color`, nothing else set | on | fourth review |
      | a pipe | off | second review |
      | a terminal, `NO_COLOR` set to `1`, to `0`, or empty | off | fourth review |
      | a terminal, `NO_COLOR` not UTF-8 | **off**, through layer 2's `var_os` (`configure_colors` in `ui.rs`) | fourth review |
      | a terminal, `BUND2_NOCOLOR=1` | off | from `configure_colors` in `ui.rs` |
      | a terminal, `BUND2_NOCOLOR=0` or empty | on | fourth review |
      | a terminal, `CLICOLOR=0` | off | fourth review |
      | a terminal, `TERM` unset or `dumb` | off | second review |
      | a terminal, `TERM` empty | on | fourth review |
      | a pipe, `CLICOLOR_FORCE=1` or empty | on | fourth review |
      | a pipe, `CLICOLOR_FORCE=0` | off | fourth review |
      | a pipe, `CLICOLOR_FORCE=1` with `NO_COLOR=1` | off | fourth review |
      | a pipe, `CLICOLOR_FORCE=1` with `NO_COLOR=` | on | fourth review |
      | a pipe, `CLICOLOR_FORCE` not UTF-8 | off: not forced, through layer 1's `env::var` (`utils.rs:22`) | from the source |
      | a terminal, `TERM` not UTF-8 | off, through layer 1's `env::var` (`unix_term.rs:33-36`) | fifth review |
      | a terminal, `CLICOLOR` not UTF-8, or empty | on (`utils.rs:21`) | fifth review |
      | a terminal, `BUND2_NOCOLOR` not UTF-8 | off, through layer 2's `var_os` (`configure_colors` in `ui.rs`) | fifth review |
      | `nocolor` in the context, or `--nocolor` | off | from `configure_colors` in `ui.rs` |

      The owner's terminal run measures every row on both the reporter
      and `os::colour` (criterion 18);
    - every test below whose subject is a stream's kind is a CLI
      subprocess test with that stream set to a pipe, because libtest
      leaves a test's own standard streams on the terminal (A15). Each,
      and every test below that expects escapes, first runs `"CLICOLOR_FORCE" env.unset`, `"NO_COLOR" env.unset` and
      `"BUND2_NOCOLOR" env.unset`, so no variable of the runner's reaches
      `os::colour` (R14);
    - `string.style` and `console.table` emit no escapes on a pipe; with
      `CLICOLOR_FORCE=1` set by `env.set` they emit escapes on a pipe, and
      a `NO_COLOR=1` set by `env.set` after it removes them.
      `console.table`'s operand is a LIST of MAPs, one of whose keys holds
      `\n` so that the header spans two lines and another key is blank
      on the second: its output equals the plain output with SGR `1` and
      `22` around each header cell's text and nowhere else (D312 row 2),
      the expected header lines, escapes included, written in the test as
      literals and not derived by the word's own span routine; over a
      LIST of LISTs it has no escapes;
    - `console.table`'s refusals: a non-LIST, a VALUEMAP element, a LIST
      mixing MAPs and LISTs, and a cell `print` refuses; its empty cells
      for a missing key and a short LIST; its `""` for `[ ]`,
      `[ {} ]` and `[ [ ] ]`; the first refusal reported, `element 1 is
      INTEGER, not a MAP or a LIST` for `[ 5 [ ] ]`, `element 2 is
      INTEGER, not a MAP or a LIST` for `[ {} 5 ]` and `element 2 is
      LIST, where element 1 is MAP` for `[ {} [ ] ]`; with `CLICOLOR_FORCE=1` set
      by `env.set`, the whole table for a LIST of LISTs built at run
      time, `| | "abcdefghijkl" fold | "hi" "red" string.style fold fold`,
      whose value is `[ [ "ESC[31mhiESC[39m" ] [ "abcdefghijkl" ] ]`, written as a literal by hand
      from `width_in_str`: the styled cell passes through byte for byte
      and measures 12 columns, so both rows are sixteen characters,
      `"╭──────────────╮\n│ \x1b[31mhi\x1b[39m │\n├╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤\n│ abcdefghijkl │\n╰──────────────╯"`
      (measured on `comfy-table` 7.2.2 by the fifteenth review), though a
      terminal shows row 1's right border ten columns left of row 2's;
      and its column order for MAPs written in
      different key orders;
    - `string.style`'s bytes, as literals in the test, under
      `CLICOLOR_FORCE=1`: `"hi" "bold red"` →
      `"\x1b[1m\x1b[31mhi\x1b[39m\x1b[22m"`, `"bright-green"` → SGR 92 and
      39, `"on-blue underline"` → SGR 44 and 4, closed by 24 and 49,
      `"dim italic"` → SGR 2 and 3, closed by 23 and 22, `"bold dim"` →
      SGR 1 and 2, closed by 22 and 22, `"on-bright-cyan"` → SGR 106 and
      49; `""` as a style and as a text answering the text unchanged; and
      its refusals for an unknown name, `"Red"`, `"bold bold"`, `"red
      red"` (a repeat), `"red blue"`, `"red bright-red"`, `"on-red
      on-blue"` and `"" "bogus"`, each also with colour off; a
      whitespace-only style answering the text unchanged; a style holding a raw tab
      (U+0009 typed into the program text, since Bund does not translate
      `\t` in a string; `string` in `crates/bund2-syntax/src/lib.rs`) equal to
      `"bold red"`, and `"bold\tred"` with a backslash and `t` refused as
      `unknown style bold\tred`; `"red blue bogus"` → `style red blue bogus
      names two colours` (left to right); `"bold  bold"`, two spaces, →
      `style bold  bold repeats bold` (echoed as written); and `5 "red"`
      (`the text is INTEGER, not a STRING`), `5 6` (`the style is
      INTEGER, not a STRING`, the style first), `5 "bogus"` (`unknown
      style bogus`) and `5 ""` (`the text is INTEGER, not a STRING`);
    - with one value on the stack, `string.style`, `file.append` and
      `fs.symlink` report `Stack is too shallow for inline STRING.STYLE`,
      `… FILE.APPEND` and `… FS.SYMLINK`, and the value is still there;
    - with `NO_COLOR=1` in the subprocess's own environment, unset in the
      VM's and `CLICOLOR_FORCE=1` set by `env.set`, `"bold red"
      string.style`'s output equals, byte for byte, the same call's
      output with the process's `NO_COLOR` unset. `crossterm` suppresses
      colours under `NO_COLOR` and nothing else (`Colored`'s `Display`,
      `crossterm-0.29.0/src/style/types/colored.rs:96-101`), so only a
      style with a colour can show its read. `console.table`'s bold
      header shows nothing here; the byte comparison above is what holds
      it to D311 row 8;
    - `term.size` refuses when standard output is a pipe;
    - `eprintln`'s text reaches standard error and not standard output;
    - `console.text.green`'s bytes on a pipe are unchanged.

    The terminal half, that escapes appear on a terminal, is checked on the
    owner's machine (criterion 18). CI has no terminal.
16. **`bundsh`.** Stage A and Stage B each build with `make`, and each
    passes its CLI test (§S8), whose session has no line that reads
    standard input. Both are listed in `bund_examples/README.md`.
17. **Q72** is closed by §"Running a command"'s reading of duct
    (`duct-0.13.7/src/lib.rs:351-363`). The register entry
    (Q72 in `docs/registers/open-questions.md`) is updated on acceptance, and
    its pointer to "RFC-0025 A3" becomes this criterion.
18. **Platforms** *(per milestone)*. CI (Linux) runs every default-feature
    test on a push, under `cargo nextest run`, and the doc tests under
    `cargo test --doc` (`.github/workflows/ci.yml:40-42`); the
    feature-gated tests, SMYSL's among them, run in `release.yml`, on
    `main`, a tag, or by hand (`.github/workflows/release.yml:6-10,82,87`).
    Both use toolchain 1.95.0, `rust-toolchain.toml:2` overriding the
    `stable` the workflows install. Before each
    milestone is committed, `cargo test` passes on the owner's macOS
    machine for the crates the milestone touches: `bund2-api`,
    `bund2-interp`, `bund2-stdlib`, `bund2-runtime` and `bund2-cli` as
    applicable. The owner's run may be at a terminal: every test that
    depends on a stream's kind sets that stream itself (criteria 7 and
    15). Each new word's doc comment names the systems it was measured
    on. **The owner's terminal run** is the part CI cannot do: at a
    terminal on the owner's macOS machine, R22's terminal branch (criterion
    7), every row of criterion 15's table on both the reporter and
    `os::colour`, escapes appearing on a terminal, and a LIST of MAPs
    wider than the terminal, which `console.table` wraps to its width
    with the header bold on each wrapped line. Its result is
    stated in the milestone's commit message.
19. **No panic, and citations hold** *(per milestone)*. `cargo clippy
    --workspace --all-features -- -D warnings` passes under the
    workspace's denied lints, and `cargo xtask cite` reports no defect.
    `cite` reads `reference/`, `crates/`, `xtask/`, `docs/`,
    `tests/golden/` and `tests/probes/` citations only. Those into
    registry crates, the toolchain, `Cargo.lock` and `bund_examples/` are
    checked by a reader, as criterion 20's amendments are.
20. **The amendments.** On acceptance, RFC-0006 §B3a carries criterion 12's
    two lists, and RFC-0007's rows
    (`docs/rfc/RFC-0007-concurrency-and-the-two-buses.md:685-686`) carry §S2's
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
R23's three exceptions, D307 left error text another component composes
naming the path it was handed, D308 extended that to answers, D309 kept
answers whose structure the word knows re-rooted at the operand, and D310
gave `fs.glob` its own walk, kept dot names from `*`, and narrowed
`cite`'s register exemption, and D311 settled `fs.glob`'s case and edges,
`console.table`'s colour, `cite`'s register line and R27's general
reading, and D312 read R20 for `fs.glob`'s walk and named
`console.table`'s header style, its fifth confirmed reading covering a
link that `**` answers and its sixth passing over a name no component
could answer; its later readings and rulings settle the removed
directory's `.` and `..`, `console.table`'s cells and refusals,
`string.style`'s bytes and refusals, the new words' shallow-stack text,
and SM06 for SMYSL's `--noexec` stubs. None remains open. Q73 (§S3, Linux's `$0`
for a script) and Q74 (§S6, reading a removed directory on Linux, and `metadata(".")`
there) are
ungrounded facts, not decisions; criteria 6 and 14 answer them. R1–R27 are kept here as the index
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
  messages a word composes. Error text composed by code the word hands a
  path to names the path it was handed, and **D308** extends that to
  answers such code composes. **D309** re-roots an answer whose
  structure the word knows (`fs.ls`, `fs.glob`) at the operand.
  **D310** has `fs.glob` build its answers from the pattern as written,
  so nothing is stripped.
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

## Appendix E: the fifth review, finding by finding

`docs/rfc/reviews/RFC-0025-review-2026-12-11-r5.md`.

| Finding | Answered in |
|---|---|
| M1 an answer a crate composes | **D308** (option A); §S2, "Text another component composes", `PRAGMA database_list`; criterion 4; Preservation; R23 |
| N1 criterion 17's line | criterion 17 cites Q72 by its id |
| N2 `Context::resolve` | §S2 defines it, `""` and absolute cases included, and `filename_word`'s use of it; criterion 4 |
| N3 `fs.rm` and `fs.mv`'s missing source | "The working directory and paths" |
| N4 the flush | §S3, `proc.exec`'s row |
| N5 two uncited claims | §S3: both dropped |
| N6 the locale reads | §S2, "What reads which environment", under R27 as the owner confirmed; the CLI's start-up variables; Preservation |
| N7 `proc.*` edge cases | §S3: `PATH=""`, an empty program name, "executable"; criteria 6 and 8 |
| N8 four colour rows | criterion 15's table |
| N9 A10 | A10 withdrawn; criterion 15 unsets `CLICOLOR_FORCE` in the VM |
| N10 criterion 4's per-word bullet | criterion 4 |
| N11 two Preservation rows | Preservation: a CONDITIONAL on the bus; an embedder's `Console`; A14 |
| N12 wording | §S2: `fs.cwd` is existing; `vm.spawn` moves the context with no encoding |
| §7 assumptions | A13 (the palette and `env.get`), A14, A15 (libtest at a terminal) |

## Appendix F: the sixth review, finding by finding

`docs/rfc/reviews/RFC-0025-review-2026-12-11-r6.md`.

| Finding | Answered in |
|---|---|
| M1 D308 and `fs.ls`/`fs.glob` | **D309** (option A); §S2's table and "Answers that echo a path" (re-rooted by `Path::strip_prefix` against the resolved operand); `fs.glob`'s row; criterion 4; Preservation; R23 |
| M2 "not a terminal" under `cargo test` | criteria 7 and 15 as CLI subprocess tests with the stream set; criterion 18; A15 |
| M3 citations into `crates/` (Q30) | every live-code citation in the body cited by file and symbol; the registers' notes under D301, D305, D306, D307 and Q72 (option A, which leaves their original line numbers for `cite` to report) |
| N1 `resolve`'s signature | §S2 |
| N2 `pragma_database_list` | §S2; criterion 4 |
| N3 the R27 confirmation | D309 row 2; the header |
| N4 "What reads which environment" | §S2: the rule stated, `rustyline`'s and `crossterm`'s reads, the CLI's other start-up variables |
| N5 A10's replacement | criterion 15 unsets three variables; A10 |
| N6 two expected texts | criterion 4 (`<scratch>` canonical); criterion 6 (`<scratch>/./x.sh`) |
| N7 "executable" | §S3, the difference from `access(X_OK)` stated |
| N8 the process group | §S3, `std/src/os/unix/process.rs:183-185` |
| N9 the scan's spelling | criterion 4 |
| N10 `console` | §S7 |
| N11 ERRATA | `docs/research/ERRATA.md`, research 08's `:46` |
| N12 a relative `TMPDIR` | §S6, `fs.tempdir`'s row |
| N13 the header's D307 bullet | the header |
| N14 the crate list | the header |

## Appendix G: the seventh review, finding by finding

`docs/rfc/reviews/RFC-0025-review-2026-12-11-r7.md`.

| Finding | Answered in |
|---|---|
| M1 `fs.glob` cannot be re-rooted | **D310** row 1 (option B): §S2 ("Answers that echo a path", `Context::resolve`, the table's path row); §S6, "How `fs.glob` walks"; `fs.glob`'s row; criterion 14 with the `br[1]` case; Preservation; R23 |
| M2 `fs.glob` and R20 | **D310** row 1 (option B): the walk refuses a name that is not UTF-8; criterion 14 |
| The leading dot | **D310** row 2 (no): §S6, "Dot names"; criterion 14 |
| `cite`'s register exemption | **D310** row 3 (option B): `xtask/src/cite/mod.rs` softens only a Q30 line number in `docs/registers/`; its module comment says so |
| N1 the environment rule | §S2: the rule's scope (today's reads), this RFC's reading of R27 extended from D309 row 2, and what "the VM's `env`" is while `Inherited` |
| N2 D301's note | a second dated note under D301 (`ensure_stack_with_capacity`) |
| N3 D306's note | a second dated note under D306 (`canonical`, `smysl_create`, `Handle::from_value`) |
| N4 the appendices' line numbers | the header: the appendices are a record, as of each revision |
| N5 `open_world` | criterion 4's allow-list: M2 moves `world_file` to the callers |
| N6 `OLDPWD` while `Inherited` | §S2, `fs.cd`'s row; criterion 9; Preservation |
| N7 `fs.tempdir`'s default | §S6: `/tmp`, never `std::env::temp_dir()`; criterion 14; Preservation |
| N8 two crate citations | §S2: `rustyline-14.0.0/src/tty/unix.rs:78-79`; `crossterm-0.29.0/src/style.rs:174-175` and `colored.rs:75-77` |
| N9 the other `resolve`s | criterion 4 |
| N10 "holds only" | §S2: "uses only" |
| N11 two Preservation rows | Preservation: `input`, `input*` and `debug.shell` after `TERM`; `display` after `NO_COLOR` |
| N12 the palette's path words | A13 |
| N13 R22's terminal branch | criterion 7, in the owner's terminal run |
| N14 `place_text`'s texts | §S2; criterion 4 |
| N15 the citation gate | criterion 19 |
| N16 the header's crate sentence | the header, `termimad` and `redb` added |
| §1.3 `display` through `termimad` | §S2, `termimad-0.31.3/Cargo.toml:122-124` and the lock |
| §7 assumptions | 1-4 by D310 and A16; 5 by N7; 6 by N5; 7 by N6; 8 by A13; 9 by D310 row 3 |

## Appendix H: the eighth review, finding by finding

`docs/rfc/reviews/RFC-0025-review-2026-12-11-r8.md`.

| Finding | Answered in |
|---|---|
| M1 literal components and case | **D311** row 1 (A): §S6, "Every name is matched exactly"; "Where macOS and Linux differ"; criterion 14; Preservation |
| M2 A16 and four edges | **D311** rows 2-5 (each A): §S6's walk; A16 restated; criterion 14's cases; Preservation |
| M3 `console.table` and `crossterm` | **D311** row 8: `console.table`'s row; criterion 15's case; Preservation; `comfy-table` in the header |
| M4 `cite` in the registers | **D311** row 6 (B): `xtask/src/cite/mod.rs` fails a register citation only when it is into `reference/`; the `live_line` field is gone |
| N1 `rustyline` | §S2: `:79-80`. Appendix G's N8 row, a record, keeps `:78-79` |
| N2 `termimad` | §S2: `:122-127` |
| N3 RFC-0007's rows | Preservation and criterion 20 carry the full path |
| N4 the split | §S6, "Compiling" and "Answers" |
| N5 `]` | §S6: the literal test is the crate's, `*`, `?` and `[` |
| N6 the error's position | §S6, "Compiling" |
| N7 `<dir>` with no prefix | §S6: `.`; the walk starts at `.`, so no `current_dir()` call |
| N8 criterion 14's "before" | criterion 14: a subprocess in the tree |
| N9 the owner's terminal run | criterion 18 |
| N10 what `cite` reads | criterion 19 |
| N11 "a line past the end" | D311's closing note |
| N12 `place_text`'s texts | criterion 4 |
| N13 an empty `TMPDIR` | criterion 14; Preservation |
| N14 R27's general reading | **D311** row 7, confirmed; §S2 |
| N15 the dot-name row | Preservation |
| §7 6 a root CI | A17 |

## Appendix I: the ninth review, finding by finding

`docs/rfc/reviews/RFC-0025-review-2026-12-12.md`.

| Finding | Answered in |
|---|---|
| M1 §S2's literal prefix | §S2: `fs.glob` resolves `.` only and finds each component by name; a dated note under D310 |
| M2 `console.table`'s escapes | **D312** row 2 (A): `console.table`'s row (bold header text for MAPs, none for LISTs, `ContentArrangement::Dynamic`); criterion 15 |
| M3 R20 and the literal lookup | **D312** row 1 (B): §S6, "Not UTF-8"; criterion 14; Preservation |
| N1 the header's D311 summary | the header |
| N2 `:963` | §S6, `:963-964`; the note under D310 |
| N3 `"nope/*.txt"` | §S6, `:933-939` added |
| N4 `<dir>` and a removed `cwd` | §S6, "No match is a value" |
| N5 linked directories | §S6, `**` |
| N6 A16, normalisation | A16; §S6; "Where macOS and Linux differ"; criterion 14 |
| N7 `"/"` and `"."` | §S6, "Answers"; criterion 14 |
| N8 a component's error position | §S6, "Compiling" |
| N9 criterion 14's tree | criterion 14 |
| N10 the case test on CI | criterion 14 skips on a case-sensitive volume |
| N11 the comparison's mechanism | criterion 14: the test binary re-runs itself in the tree |
| N12 `string.style` and `crossterm` | criterion 15 |
| N13 F79 | a dated note under F79 in `docs/registers/defects.md` |
| N14, N15 two quotations | "What exists today"; Preservation |
| N16 `confstr` | §S6, `os.rs:462-478` |
| criterion 19's list | criterion 19 |
| §7 5 the pins | A18 |
| Appendix H's "`live_line` is gone" | a record: the field existed only in revision 8, which was never committed alone |

## Appendix J: the tenth review, finding by finding

`docs/rfc/reviews/RFC-0025-review-2026-12-12-r2.md`.

| Finding | Answered in |
|---|---|
| M1 criterion 15's `crossterm` case | criterion 15: `"bold red" string.style` compared byte for byte; `console.table` held by the byte comparison |
| N1 the header's D311 summary | the header: "for a pattern component" |
| N2 §S6's opening R20 paragraph | §S6: `fs.glob` refuses only as its walk says (D312) |
| N3 a non-UTF-8 link under `**` | D312's confirmed reading 5 (A): refused; §S6, "Not UTF-8"; criterion 14 |
| N4 the unit of an error position | §S6, "Compiling": characters; criterion 14 (`"é/a["`) |
| N5 the header cells | `console.table`'s row: `UTF8_FULL`, spans from the top border in display columns, text without padding or fill, no escapes on a blank line |
| N6 a multi-line header | criterion 15: a key holding `\n` |
| N7 a removed `cwd` after `fs.cd` | §S6, "No match is a value"; criterion 14; A16 |
| N8 criterion 14's missing cases | criterion 14: `"d/up/*.txt"`, `"d/**"`, `"x/a[/]b"`, `"**/a.txt"` exactly |
| N9 the child half | criterion 14: `current_exe()`, `--exact`, `bund2-stdlib`'s test binary |
| N10 A16's list | A16 |
| N11 A18 and CLAUDE.md | A18; `cite`'s comment in `run` (`xtask/src/cite/mod.rs`) |
| N12 "normalises" | §S6 |
| N13 criterion 19's list | criterion 19 |

## Appendix K: the eleventh review, finding by finding

`docs/rfc/reviews/RFC-0025-review-2026-12-12-r3.md`.

| Finding | Answered in |
|---|---|
| M1 the character offset's test | §S6, "Compiling": `"é/a[/]b"` at 3, not 4; criterion 14 |
| N1 the header | the status line, the review list, "A to K", D311's "for a pattern component", D312's summary |
| N2 the fifth reading's date | a dated note under D312 (owner, 2026-12-12): ruled 2026-12-12 |
| N3 a name no component could answer | D312's confirmed reading 6 (B): passed over; §S6, "Not UTF-8"; Preservation; criterion 14 |
| N4 Linux in a removed `cwd`, and `"."` | §S6, "No match is a value": `[UNGROUNDED]`, Q74, `"."` in both cases (owner, D312 reading 7); criterion 14 |
| N5 compile order | §S6, "Compiling": every component before the walk; criterion 14 (`x/` missing) |
| N6 a child that runs nothing | criterion 14: `module_path!()`, `running 1 test` |
| N7 literal header bytes | criterion 15 |
| N8 the preset and the separator | `console.table`'s row: `UTF8_ROUND_CORNERS` (owner, 2026-12-12), `┆` |
| N9 cells, order, refusals | `console.table`'s row; Preservation; criterion 15; confirmed by the owner under D312, readings 8-12 |
| N10 A16's phrases | A16 |
| N11 Preservation's removed `cwd` | Preservation |
| N12 the terminal bound | criterion 18 |
| N13 RFC-0002's range | `pipe`'s row: `:206-222` |
| N14 indentation | §S6 |
| §7 4 `string.style` and `crossterm` | `string.style`'s row: it writes its escapes itself |
| §7 6 `unicode-width` | `console.table`'s row: 0.2.2 |

## Appendix L: the twelfth review, finding by finding

`docs/rfc/reviews/RFC-0025-review-2026-12-12-r4.md`.

| Finding | Answered in |
|---|---|
| M1 the Linux removed-`cwd` case | §S6: Rust's half cited, glibc on CI named, `[ ]` predicted; criterion 14 asserts it on every platform; Q74 |
| M2 `string.style`'s bytes | D312, owner 2026-12-12 (A): 16-colour SGR, each closed by its own reset; two colours refused and an empty style unchanged (D312 readings 15, 16); `string.style`'s row; criterion 15's literal bytes |
| N1 a final `.`'s citation | §S6: `glob-0.3.4/src/lib.rs:926`, `:933`, "where its parent is a directory" |
| N2 a final `..` | D312 reading 13 (owner, 2026-12-12); §S6; A16; criterion 14 |
| N3 `module_path!()` | criterion 14: without the crate's name |
| N4 the non-UTF-8 cases | criterion 14: answers `[ ]`, each in its own directory |
| N5 `bund2-stdlib`'s `unicode-width` | `console.table`'s row: `Cargo.lock:724` |
| N6 `UTF8_ROUND_CORNERS` | a dated note under D312 records the owner's choice |
| N7 Q74 in Open questions | Open questions |
| N8 research 08 on a pipe | `docs/research/ERRATA.md`, `08-os-shell.md:249-251` |
| N9 "`**` for a file" | §S6, "Not UTF-8": "for a name" |
| N10 libtest uncited | criterion 14: `pretty.rs:216`, `:266-270` |
| N11 refusal order, `[ [ ] ]` | `console.table`'s row; criterion 15; confirmed by the owner, D312 reading 14 |
| N12 the width function | `console.table`'s row: `UnicodeWidthStr::width` |

## Appendix M: the thirteenth review, finding by finding

`docs/rfc/reviews/RFC-0025-review-2026-12-13.md`.

| Finding | Answered in |
|---|---|
| M1 the nesting claim | D312, owner 2026-12-13 (A): bytes kept, the claim corrected to across reset groups; `string.style`'s row |
| M2 a cell holding escapes | D312, owner 2026-12-13 (A): measured as text; `console.table`'s row; Preservation; criterion 15 |
| N1 readings 7 and 13 | a dated note under D312: reading 13's rule replaces reading 7's last sentence |
| N2 `[ {} 5 ]`'s text | D312 reading 17 (owner); `console.table`'s row; criterion 15 |
| N3 untested rules | criterion 15 |
| N4 `string.style`'s edges | `string.style`'s row; D312 reading 18 (owner) for refusals with colour off, readings 19-24 (owner) for the rest |
| N5 the child's result | criterion 14: exit 0 and `1 passed`; the name at a crate's root |
| N6 missing or failed | §S6, "No match is a value": `metadata` before opening; any error after is a refusal |
| N7 CI's facts | §S6: the `-gnu` host target; criteria 14 and 18: `cargo nextest`, `rust-toolchain.toml:2` |
| N8 Preservation | Preservation: three rows |
| N9 D312's status and Open questions | D312's Status line; Open questions |
| N10 ERRATA's bound | a dated correction beneath the entry in `docs/research/ERRATA.md` |
| N11 two reds | `string.style`'s row |
| N12 A16's wrap | A16 |
| N13 neighbouring citations | §S6: the parent's `is_directory` (`glob-0.3.4/src/lib.rs:908`, `:359`); criterion 14: `test/src/cli.rs:286` |
| N14 Linux's `.` and `..` | §S6: `[UNGROUNDED]` covers `metadata(".")`; Q74 widened by a dated note |

## Appendix N: the fourteenth review, finding by finding

`docs/rfc/reviews/RFC-0025-review-2026-12-13-r2.md`.

| Finding | Answered in |
|---|---|
| M1 the styled-cell test | criterion 15: `CLICOLOR_FORCE=1`, a whole LIST of LISTs table written by hand, the styled cell measuring 12 |
| N1 the two-reds composition | `string.style`'s row: a piece printed by `console.text.*`, and a pipe |
| N2 a `metadata` error | D312, owner 2026-12-13 (B): refused; §S6; Preservation |
| N3 `"red red"` | D312, owner 2026-12-13 (A): a repeat; `string.style`'s row; criterion 15 |
| N4 empty text, whitespace, `<style>` | D312, owner 2026-12-13 (A): a bad style refused on an empty text; readings 25 and 26 (owner): whitespace-only is empty, `<style>` as written; `string.style`'s row; criterion 15 |
| N5 CI's facts | §S6: x86-64 cited, `-gnu` inside `[UNGROUNDED]`; criterion 18: `cargo test --doc`; Open questions |
| N6 `is_directory` | §S6: "as the crate's `from_path` does for a joined path" |
| N7 libtest citations | criterion 14: `test result: ok. 1 passed;`, `:270`, `lib.rs:165-166`, `lib.rs:550`, `console.rs:205` |
| N8 `unicode-width` | `console.table`'s row: `tables.rs:258-263`; the header's crates |
| N9 Preservation's authorities and rows | Preservation |
| N10 the stream `string.style` judges | `string.style`'s row; Preservation |
| N11 criterion 15's unsets | criterion 15: every test that expects escapes |
| N12 reading 23 untested | criterion 15: `5 "red"`, `5 6` |
| N13 "at a terminal", "the escapes removed" | `console.table`'s row |
| N14 `cargo xtask lint` | `docs/rfc/RFC-0000-architecture.md`: 312 entries |
| N15 a missing operand | §S1: `NO DATA #<n>` |
| N16 terminal-dependent codes | `string.style`'s row |
| N17 Appendix M's N11 | this appendix's N1 row |

## Appendix O: the fifteenth review, finding by finding

`docs/rfc/reviews/RFC-0025-review-2026-12-13-r3.md`.

| Finding | Answered in |
|---|---|
| M1 the missing-operand text | D312, owner 2026-12-14 (A): `Stack is too shallow for inline <NAME>`; §S1; Preservation; criterion 15 |
| M2 the `metadata` ruling untested | criterion 14: `locked/` at `0644`, `loop -> loop`; D312 reading 29 (owner) |
| N1 "Only" and D311 row 3 | §S6: "Besides a `metadata` error"; a dated note under D312 |
| N2 `<path>`, non-UTF-8, `"**"` | §S6; D312 reading 28 (owner) |
| N3 `console.rs:205`, colour | criterion 14: `:223-226`; captured output, `pretty.rs:285`, `cli.rs:39` |
| N4 the aarch64 line | §S6: `bench-reading.yml:9,36,58`, "as `bench-reading.yml` states" |
| N5 what CI runs | criterion 18: `release.yml`; criterion 11: `--features smysl` |
| N6 `string.style`'s order | D312 reading 27 (owner, 2026-12-14); `string.style`'s row; criterion 15 |
| N7 untested readings | criterion 15: `"bold\tred"`, `"red blue bogus"`, `"bold  bold"` |
| N8 one border position | criterion 15: sixteen characters, the literal quoted |
| N9 `width_in_str`'s range | `console.table`'s row: "up to U+00A0" |
| N10 "has no escapes", the wrap | `console.table`'s row; a dated correction in `docs/research/ERRATA.md` |
| N11 Preservation | Preservation |
| N12 escapes in STRINGs; the prompt | `string.style`'s row: style last; A19 |
| N13 the crate's listed entries | §S6: `glob-0.3.4/src/lib.rs:354-355`, `glob-0.3.4/src/lib.rs:934-936` |

## Appendix P: the sixteenth review, finding by finding

`docs/rfc/reviews/RFC-0025-review-2026-12-14.md`.

| Finding | Answered in |
|---|---|
| M1 `"*"` in a shared directory | criterion 14: each case in a directory of its own |
| M2 `"bold\tred"` in Bund notation | criterion 15: a raw tab; the backslash form refused |
| N1 the case words | `string.style`'s row: `string.lower` included; `convert_case` 0.7.1 in the header |
| N2 a non-final `**` over a self-link | D312 reading 30 (owner, 2026-12-14); §S6; criterion 14; Preservation |
| N3 the skip and the cleanup | criterion 14: skip as A17, self-link never skipped, mode restored |
| N4 the depth rule on three words | criterion 2: a sweep over every new word and every stub |
| N5 shape and spelling | §S1: F18 for the shape, `file_write` for the spelling, no `()` |
| N6 the ruling narrows R2 | a dated note under D312 |
| N7 reading 28 untested | criterion 14: a non-UTF-8 self-link on Linux |
| N8 A16 | A16: the `metadata` refusal |
| N9 `:354-355` | §S6: `:341-355`, `d_type` or a link's `metadata` |
| N10 Preservation | Preservation: three rows; §S1: a stub at any depth |
| N11 criterion 11's crate | criterion 11: a `bund2-stdlib` test |

## Appendix Q: the seventeenth review, finding by finding

`docs/rfc/reviews/RFC-0025-review-2026-12-14-r2.md`.

| Finding | Answered in |
|---|---|
| M1 `"*"` beside `a.txt` | criterion 14: `"**/a.txt"` in a third directory |
| N1 reading 30 in the `**` bullet; `"**/"` | §S6, "`**`" and "No match is a value": "followed only by a trailing `/`"; criterion 14; Preservation; a dated note under D312 |
| N2 the stub rule and `stub!` | §S1: every stub ignores the stack; `stub!` gains the flag's name |
| N3 criterion 2's stub sweep | criterion 2: each flag alone; the new words' and `system.shell`'s; SMYSL's in criterion 11; `StackEffect::opaque` |
| N4 `<dir>` at the start | §S6: one spelling in every `FS.GLOB` text |
| N5 the case-word citation | `string.style`'s row: `convert_case-0.7.1/src/boundary.rs:219-228`, `:289-301` |
| N6 "slicing" | Preservation |
| N7 the mode restore | criterion 14: a guard |

## Appendix R: the eighteenth review, finding by finding

`docs/rfc/reviews/RFC-0025-review-2026-12-14-r3.md`.

| Finding | Answered in |
|---|---|
| M1 `console.table`'s operands are not Bund | the criteria's head: value notation; criterion 15: the row built with `fold` |
| M2 SMYSL's `--noexec` stubs untested where they matter | §S4: every name `noio` stubs, `MODEL_WORDS` and the CONDITIONAL; criterion 11: `smysl-model`, `release.yml:100`, a hand run at M3 |
| N1 `<path>` at the start | §S6: spelled as `<dir>` |
| N2 "follow" | the header: "descend into", "reads a link's target"; §S6; Preservation; a dated note under D312 |
| N3 `--noexec` at M2 | criteria 2 and 12: "from M3"; criterion 11 carries the conditions |
| N4 which `convert_case` | `string.style`'s row: `convert_case = "0.7"`, `Cargo.lock:1088-1089` |
| N5 two ranges | §S6: `glob-0.3.4/src/lib.rs:446-457`; §S2: `graphitesql-0.1.7/src/exec/mod.rs:4569-4573` |
| N6 the self-link texts | criterion 14: `FS.GLOB returns: loop: <ELOOP text>` |
| N7 two colons and the wrap | §S6; criterion 14 |

## Appendix S: the nineteenth review, finding by finding

`docs/rfc/reviews/RFC-0025-review-2026-12-14-r4.md`.

| Finding | Answered in |
|---|---|
| N1 "files on" under `--noexec` | §S4: "through every word but SMYSL's"; "SMYSL's library aside" |
| N2 SM06 and the handler in criterion 11 | criterion 11: SM06 held by the stub's construction; the handler reached through `conditional` |
| N3 the hand run reported in its own commit | criterion 11: the owner runs both `release.yml` commands before M3's commit; the dispatched run is the backstop |
| N4 `fold`'s order | the criteria's head: `fold` answers top first; criterion 15: both STRINGs quoted |
| N5 the SM06 confirmation | the header; §S4 marked **[D312, 2026-12-14]**; Open questions |
| N6 `bund2 check` over an unseen binding | Preservation: a **Changed** row |
| N7 `UnicodeWidthStr::width`'s line | `console.table`'s row: `:250-252`, rule 7 at `:122` |
| N8 `string` by crate | criterion 15: `crates/bund2-syntax/src/lib.rs` |
| N9 two unattributed facts | the criteria's head: "measured on 0.61.0 by the eighteenth review"; §S9: `stdin.lines` |
