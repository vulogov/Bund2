# 08 — Bund as an operating-system shell

*Research, 2026-12-10, on the owner's request: "Add OS shell capabilities
for Bund and full-featured ./bund_examples/bundsh. 1. Demonstrate how to use
Bund as an operating system shell. 2. Pipe is implemented through use of
stacks (yes, I am aware of memory bounding). 3. Find the gap in the bund
words that cross-OS, at least OSX/Linux that provide interface with OS.
4. How to decorate output." Nothing here is decided. Every choice below is a
question for an RFC and its D-entry, not a default to be adopted (CLAUDE.md,
"Registers are append-only").*

The rules that framed research 06 and 07 frame this one too:

- **D72.** Every new word here would be Bund2's own. `conform` (143/159,
  CEILING 143/159) and `IMPLEMENTED`/`COVERAGE` (597/602, 577/602) do not
  move, whatever is added.
- **D21.** No golden can hold a Bund2-only word, and most of these could not
  hold one anyway: a directory listing, an environment or a process table
  names the machine. Unit tests and an example's `expected.txt` over a
  scratch directory are the pins.
- **Z0, extend, don't redefine.** Every existing word below keeps its
  behaviour exactly. `system.shell`'s failure text, `fs.ls`'s recursion and
  `|`'s meaning as the fold marker are the reference's, and a shell is built
  beside them, not by changing them.

Measurements are from `target/release/bund2` 0.61.0 (`bund2 --version`,
conformed to `Bund:21b40b0213a7`) on macOS, 2026-12-10. Scratch programs
are not committed.

## 1. The question

A shell does four things: it reads a line, runs programs and builtins, moves
data between them, and shows the result. Bund already has the reading loop
and a way to run one command. What is missing for the other three, on macOS
and Linux, and what would `bund_examples/bundsh` look like?

## 2. What Bund2 has today

Taken from `bund2 words` (1350 names) and the source that registers them.

| Area | Words | What they do, and their limits |
|---|---|---|
| Run a command | `system.shell`, `sh` (alias), `.` forms | The string goes to `/bin/sh -c` through `duct_sh::sh_dangerous`, unquoted, and **standard output** comes back as one STRING with all trailing newlines trimmed (`crates/bund2-stdlib/src/host.rs:583-622`; the reference's `reference/Bund/src/stdlib/functions/system/shell.rs:42-52`). Standard error is not captured and goes to the terminal. A non-zero exit is an error, `SYSTEM.SHELL returns: command [...] exited with code 3` (`host.rs:598-602`). Nothing can be fed to the command's standard input. |
| Working directory | `fs.cwd`, `cwd` | Read only (`host.rs:143-149`). No word changes directory, and nothing in `bund2-stdlib` calls `set_current_dir`. Measured: `"cd /tmp" sh drop "pwd" sh` answers the directory bund2 was started in, because each `sh` is its own `/bin/sh`. |
| Filesystem | `fs.ls`, `fs.ls.files`, `fs.ls.dir`, `fs.cp`, `fs.mv`, `fs.rm`, `fs.is_file`, `file.write`, `filename`, `io.textfile`, `file` | `fs.ls` **walks recursively** and swallows unreadable directories (`host.rs:160-205`, from `reference/Bund/src/stdlib/functions/filesystem/ls.rs:19-68`). `filename` is lexical, not `realpath` (`host.rs:328-336`). `io.textfile` keeps the reference's last-line defect F159 (`host.rs:410-416`). No `mkdir`, `stat`, `glob`, append or `is_dir`. |
| Environment | none | No word reads or sets an environment variable. The crate reads three for itself: proxies (`host.rs:847`), `BUND_LOG_LEVEL` (`logging.rs:137`) and `COLUMNS` (`report.rs:79`). |
| Script I/O | `args`, `args.parse`, `bund.exit`/`exit` | Arguments after `--` (`host.rs:76-130`); exit code from the top of the stack (`host.rs:53-71`, D52). |
| Interactive input | `input`, `input*`, `password`, `bund.prompt` | `input*` is the readline loop: it pushes each line, trimmed, and runs a lambda (`crates/bund2-stdlib/src/terminal.rs:338`, registered `:1035-1038`). Since D112, where the line comes from is the embedder's choice. |
| Host facts | `sysinfo.*` (19), `system.ip`, `system.ipv6`, `system.locale`, `system.setproctitle`, `system.path.split`, `system.path.filename`, `time.now`, `sleep.seconds` | `host.rs:541-790` and `crates/bund2-stdlib/src/sysinfo.rs`. |
| Gate | `--noio` | Each I/O word is registered as a stub that fails, as the reference does at registration (`host.rs:4-11`; `reference/Bund/src/stdlib/functions/system/shell.rs:77-83`). |

There is already a shell written in Bund: the reference's
`reference/Bund/examples/code_snippets/bund_shell.bund:1-30`, a banner, a
`fmt` welcome through `display`, and `bund.prompt { ?try ... bund.eval ... }
input*`. `bund_examples/bund_repl/repl.bund` is Bund2's fuller version, with a
dictionary of the loop's own commands looked up and run with `!`. Both
evaluate Bund only. Neither runs a program unless the line is Bund that calls
`sh`.

## 3. Bund as a shell, today

### 3.1 The loop

`bund_repl` already has the shape: `bund.prompt { repl.line } input*`, with
`repl.line` choosing between a builtin and `bund.eval`
(`bund_examples/bund_repl/repl.bund`). A shell adds one more branch: a line
that is a command rather than Bund. Two dispatch rules are possible, and the
choice is the owner's (§7, Q2):

- **Bund first.** A line is Bund, and a prefix (`!ls -l`) sends the rest to
  `sh`. Nothing that runs in `bund_repl` changes meaning.
- **Command first.** A line is a command, and a prefix or a known word sends
  it to Bund. This is what a user expects of a shell, and it makes every
  Bund word that looks like a command (`ls`, `cp`, `mv`, `rm`, `cwd`, `sh`,
  all aliases at `host.rs:2159-2171`) ambiguous.

### 3.2 A pipeline on the stack, measured

Measured on 0.61.0:

```
| "ls -1 /Volumes/HOME/Src/Bund2/crates" sh lines { noop } loop
{ string.upper println } *loop
```

prints the thirteen crate names in upper case, **last first**: `BUND 2 VALUE`,
`BUND 2 SYNTAX`, …, `BUND 2 API`, `BUND 2`. Three existing words make the
pipe:

- **`|` is the end-of-stream marker.** It is an alias of `nodata`
  (`crates/bund2-stdlib/src/values.rs:824`), and `fold` stops at a NODATA and
  consumes it (`crates/bund2-stdlib/src/stack.rs:586-605`, from
  `reference/rust_multistack/src/ts_list.rs:13-15`). In Bund it already
  delimits a run of values on the stack, which is what a pipe's contents are.
- **`loop` is the producer.** It pushes each element of a LIST and runs the
  body (`crates/bund2-stdlib/src/seq.rs:156-162`).
- **`*loop` is the consumer.** It walks the current stack down to the NODATA
  (`seq.rs:178-181`).

The thing that flows is a **value**, not a byte stream: a line is a STRING, and
a stage could pass a MAP, a LIST or a frame unchanged. That is the model of
PowerShell and Nushell rather than of `/bin/sh`, and it is what Bund's typed
stack offers that a Unix pipe does not.

### 3.3 What the measurement shows about stacks as pipes

**The order is reversed.** A stack is LIFO, so a consumer walking it sees the
producer's last value first. A pipe is FIFO. Three ways out, each a different
language (§7, Q3):

1. **Stage over a LIST, not over the stack.** Each stage takes one LIST and
   leaves one (`map`, a filter, `sort`), so order is the list's and nothing is
   reversed. The stack carries one value between stages. It is the simplest
   design, and it materialises the whole stream.
2. **Producers push in reverse**, so the consumer's walk reads in source
   order. Nothing new is needed, but every producer must know it.
3. **A FIFO stack.** The stack layer has a FIFO notion, `add_named_fifo`, that
   nothing calls (open-questions, F27,
   `reference/rust_multistack/src/ts_add.rs:20-27`). Reviving it would be a
   language decision, and touches D29's territory.

**Memory bounding exists, and it is lossy.** `ensure_stack_with_capacity`
gives a named stack a depth bound, and a push onto a full stack **drops the
value most recently pushed** before adding the new one: capped at 2, `1 2 3 4`
holds `1` and `4` (`stack.rs:378-391`, from
`reference/rust_multistack/src/stdlib/ensure_stack.rs:32-61` and
`ts_push.rs:52-57`). This is not back-pressure. A Unix pipe blocks the
writer when it is full. A capped stack silently discards data. In a pipeline
that would lose lines without saying so.

**Back-pressure needs concurrency, and a VM runs one stage at a time.** In
one VM the producer runs to completion before the consumer starts, so the
whole stream sits on the stack at once, whatever the bound. Real
back-pressure needs the stages in different VMs, and Bund2 has the pieces:
`vm.spawn` runs a VM on a thread, and the local bus passes values between VMs
(`crates/bund2-stdlib/src/bus.rs:1-20`, D87). Its channels are
`crossbeam_channel::unbounded` (`bus.rs:25`). A bounded channel would block
the sender when full, which is a Unix pipe's behaviour. Whether a pipe stage
is a VM is an RFC's design question (§7, Q4).

**Named stacks are named pipes.** `to_stack` creates and switches,
`to_current` switches, `move` drains the current stack into a named one,
`move_from` drains named into named (`stack.rs:334-460`). A pipeline whose
stages each read one named stack and write the next needs no new word, only
the ordering decision above.

### 3.4 What a stage cannot do today

- **Feed an external program.** `sh` takes a command string and answers
  standard output. It cannot take the stack's contents as standard input, so
  `... | sort` must be written as Bund (`sort`) or by building a shell
  string. The second is quoting by hand into `sh_dangerous`, the injection
  route the crate's name warns about (`host.rs:587-591`).
- **See failure as data.** A non-zero exit is an error, so `grep` finding
  nothing (exit 1) stops the pipe unless the stage sits in `?try`. Standard
  error and the exit code are never values.
- **Stream.** `read()` returns when the command ends, so `tail -f` never
  yields a line and a long command shows nothing until it finishes.
- **Use the terminal.** Measured with bund2's own output on a pipe,
  `"test -t 1 && echo tty || echo notty" sh` answers `notty`: the command's
  standard output is the pipe `read()` captures. Whether an interactive
  program (`vi`, `less`, `top`) can work under `sh` when bund2 runs on a
  terminal is not measured here **[UNGROUNDED]** (Q72). By the same capture it
  should not, and a shell needs a word that runs a command attached to the
  terminal.

## 4. The gaps, macOS and Linux

Every candidate below is portable across the two with Rust's `std` alone
unless the last column says otherwise. Names are placeholders, not proposals
(§7, Q1).

| Need | Today | Candidate | Cross-OS note |
|---|---|---|---|
| Run without a shell, argv as a LIST | none | `proc.run` → MAP `{status, stdout, stderr}` | `std::process::Command`. No quoting, so no injection. |
| Feed standard input from a value | none | an `stdin` key in `proc.run`'s options | `Stdio::piped`. |
| Exit status as data, not as an error | `sh` fails on non-zero | `proc.run`'s `status` | A signal-killed child has no code on Unix; `ExitStatusExt::signal` answers it on both. |
| Attach to the terminal (`vi`, `less`) | none | `proc.exec` (inherits stdio) | `Stdio::inherit`. |
| Stream lines as they come | none | a generator over a child's stdout | Needs §3.3's stage model. |
| Background jobs, wait, kill | none | `proc.spawn`, `proc.wait`, `proc.kill`, `proc.pid` | Signals other than kill need `libc`/`nix`, which cover macOS and Linux alike. Job control (`fg`, Ctrl-Z) needs process groups and terminal ownership: Unix-only, and the hardest part of any shell. |
| Find a program | none | `proc.which` | Walk `PATH`. Both OSes use `:`. |
| Change directory | read only | `fs.cd` | `set_current_dir` is **process-wide**: a `vm.spawn` thread sees the change too (§7, Q7). |
| Environment | none | `env.get`, `env.set`, `env.unset`, `env.all` → MAP | `std::env::set_var` is `unsafe` in Rust 2024 because another thread may read the environment at the same time. `vm.spawn` makes that real here. |
| Home, user, pid | `sysinfo.hostname` only | `env.home`, `env.user`, `proc.self` | `std::env::home_dir`; user from `HOME`/`USER` or `libc::getuid`. |
| List one directory | `fs.ls` recursive | `fs.list` (one level), with hidden-file choice | `std::fs::read_dir`. |
| Glob | `string.wildcard` matches a string | `fs.glob` | the `glob` crate. Case sensitivity differs: APFS is case-insensitive by default, Linux filesystems are not. |
| File metadata | `fs.is_file` | `fs.stat` → MAP `{kind, size, modified, mode, …}`, `fs.exists`, `fs.is_dir` | `std::fs::metadata`. `mode` via `PermissionsExt`. macOS's creation time exists and Linux's may not. |
| Make, remove, touch | `fs.rm` | `fs.mkdir` (with parents), `fs.rmdir`, `fs.touch` | `std::fs`. |
| Append, read whole | `file.write` truncates; `file` via `file://` | `file.append`, `file.read` (a plain path) | `file` needs an absolute path because it builds a URL (`host.rs:1475-1483`). |
| Links, permissions | none | `fs.symlink`, `fs.readlink`, `fs.chmod`, `fs.realpath` | `std::os::unix::fs`, the same on both. |
| Temporary files | none | `fs.tempdir` | `std::env::temp_dir`: macOS's is per-user under `/var/folders`, Linux's is `/tmp`. |
| Paths | `system.path.split`, `.filename`, `filename` | `path.join`, `path.parent`, `path.ext`, `path.expand` (`~`) | `std::path`. |
| Standard error, non-tty stdin | none | `eprint`, `eprintln`, `stdin.lines` | `input` reads through the VM's `Input` (D112), so reading a piped stdin is a question for that seam. |
| Is a terminal, its size | `COLUMNS` read privately (`report.rs:79`) | `term.is_tty`, `term.size` | `std::io::IsTerminal`; the size needs `libc` ioctl or the `terminal_size` crate. |
| Exit from the shell | `bund.exit` | — | Already there. |

Two existing behaviours already differ between the OSes and are recorded:
`io.textfile` on a directory answers an empty list on macOS and fails with
EINVAL on Linux (`host.rs:452-456`). The `sysinfo.mem.*` fields are whatever
the `sysinfo` crate reports per OS. Any new word that touches the filesystem
should say in its doc comment which of the two it was measured on.

**Every new word joins `--noio`.** The reference gates `system.shell` and the
filesystem (`host.rs:4-11`). A `proc.*` or `env.set` that escaped the gate
would make `bund2 build --noio` a weaker promise than it is today (RFC-0006).
Whether `env.get` and `fs.stat` are "I/O" in that sense, as `system.ip` is
not (`host.rs:547-549`), is §7, Q6.

## 5. Decorating output

### 5.1 What exists

Three layers, all measured working on 0.61.0:

- **Plain text.** `print`, `println`, `nl`, `space`
  (`crates/bund2-stdlib/src/console.rs:148-180`), `format` with `{0}`-style
  holes (`control.rs:472`).
- **Colour and boxes.** `console.text` in white and six colours, a random
  colour, three two-colour fades, `console.box`, `console.title`,
  `console.clear` (D214, `crates/bund2-stdlib/src/console_text.rs:1-20`). The
  spinners and typewriter effects (`console_effects.rs:273-311`). `io.banner`
  and `io.graph`.
- **Markdown.** `display` on a `fmt` conditional runs it and prints the text
  through termimad (`crates/bund2-stdlib/src/singles.rs:897-912`, from
  `reference/Bund/src/stdlib/functions/system/display.rs:15-77`). Measured: a
  markdown heading, **bold**, *italic* and a pipe table all render, the table
  with box-drawing rules. This is the richest decoration Bund has, and the
  reference's shell already greets with it (`bund_shell.bund:5-17`).

So a table of a directory can be drawn today by building a markdown table as a
string in Bund and handing it to `display`. That is the decoration stage a
`bundsh` pipeline could end with: `... | to-table display`.

### 5.2 What is missing

- **Colour is unconditional in the words a program calls.** Measured with
  stdout on a pipe: `"ok" console.text.green` writes `ESC[38;2;0;255;0mok
  ESC[0m`, and `display` writes its table's escapes too. The *reporter* turns
  colour off on a pipe and under `NO_COLOR` (D173, the command line's
  voice: "Off on a pipe by the crate's own detection, and off on a
  terminal under `--nocolor`, `NO_COLOR` or `BUND2_NOCOLOR`"). The console
  words do not, because they reproduce the reference's crate, which never
  turns colour off (`terminal.rs:10-12`). A shell's output is piped
  constantly, so a shell needs the reporter's rule for the words it prints
  with. Changing `console.text.*` would redefine them (Z0). A new word, or a
  new mode the existing words consult, is §7, Q8.
- **No value-to-table word.** `debug.display_stack` draws a table of the
  stack, and the error report draws one of a failure, but a program cannot
  ask for a LIST of MAPs as a table. Candidate: `console.table`, the columns
  from the union of keys, drawn with the same crate the reporter uses and
  falling back to plain columns on a pipe.
- **No inline styling of part of a line.** `console.text.*` prints a whole
  line and returns nothing. A prompt like `bund ~/src (main) >` in three
  colours needs a word that answers a styled STRING (`string.style`, say)
  rather than printing one. `console.box` already answers a string
  (`console_text.rs:102`), so there is precedent.
- **A prompt computed per line.** `input*` takes its prompt once
  (`terminal.rs:27-31`). A prompt showing the current directory, the last
  status or a clock needs a prompt *lambda*, or a loop built on `input`
  instead of `input*`.
- **Width.** Nothing tells a program the terminal width, so it cannot wrap or
  truncate a column (`string.wrap.english` takes a width it must be given).

## 6. What `bund_examples/bundsh` could be

In two stages, so the first can be written now and shows what the second adds.

**Stage A, today's words only.** A loop on `bundsh.line`, as `bund_repl`'s:
a banner; a `fmt` welcome through `display`; a dictionary of builtins (`help`,
`stack`, `clear`, `exit`); `!cmd` sent to `sh` under `?try`, so a failing
command reports and the loop goes on; any other line `bund.eval`'d; a `|`
pipeline of Bund words over `sh`'s lines as in §3.2; a `ls`-like builtin that
draws `fs.ls.files` as a markdown table through `display`. It cannot `cd`,
read or set the environment, show an exit status, or run `vi`. It would make
those gaps visible.

**Stage B, after an RFC lands the §4 words.** `cd` with `~` and `-`, a prompt
with the directory and the last status, `env`, `which`, `proc.run` pipelines
that feed one program's output to the next as values, `proc.exec` for
interactive programs, `fs.stat`-backed `ls -l` as a `console.table`, colour
that turns off on a pipe, and history (the readline editor is already kept per
history, `terminal.rs:34-60`). Job control is the item to scope out
explicitly, or into a later milestone: it is where every shell's complexity
lives.

Its test would be an `expected.txt` over a scratch directory the test
creates, with `NO_COLOR` set, as `bund_examples/epistemic_ledger` and the
CLI's example tests do.

## 7. Questions an RFC must put to the owner

- **Q1. Names.** `proc.*`, `env.*`, `term.*`, and extending `fs.*`,
  `file.*` and `system.*`? Or one `os.*` namespace? Z0 rules out renaming
  anything that exists.
- **Q2. Dispatch in `bundsh`.** Bund first with a `!` escape, or command
  first with a Bund escape (§3.1)?
- **Q3. Pipe order.** LIST-at-a-time stages, producers that push in reverse,
  or a FIFO stack (§3.3)? The last touches F27 and D29's dead stack words.
- **Q4. Bounding.** Keep the one bound Bund has (drop newest, lossy), add a
  blocking bound through bounded bus channels between VMs, or fail when a
  bound is hit? The owner has said they are aware of memory bounding, so
  which of the three is meant is the question.
- **Q5. `sh` and failure.** Keep `system.shell` exactly (it is Preserve), and
  add `proc.run` answering `{status, stdout, stderr}` without raising?
- **Q6. The gate.** Do all new words join `--noio`? Does running a process
  deserve its own gate (`--noexec`) beside `--noio` and `--noeval`?
- **Q7. The working directory and threads.** `cd` changes the process's
  directory, shared by every `vm.spawn` thread. Accept that, or keep a
  per-VM directory that every path-taking word resolves against?
- **Q8. Colour on a pipe.** Give the console words the reporter's rule
  under a new switch, or add new words that follow it and leave
  `console.text.*` exactly as the reference has them?
- **Q9. Windows.** Out of scope, as the request says "at least OSX/Linux"?
  `std::process` and `std::fs` would carry most of §4 there. Signals, modes
  and links would not.

## 8. What would make the work tractable

- **Stage A first, as an example.** It needs no new word, so it can land
  before any RFC, and it is the demonstration point 1 asks for. Its README
  can list the walls it hits, which are §4's table.
- **`proc.run` and `fs.cd`/`env.*` as the first milestone.** They remove the
  three walls a user meets in the first minute: no `cd`, no exit status, and
  quoting by hand into `sh`.
- **Pipes after the stage model is ruled** (Q3, Q4), because every stage
  word's stack effect depends on it.
- **Decoration last**, since `display` already covers tables in the meantime.
