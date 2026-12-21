# bundsh: a shell whose language is Bund

`bundsh.bund` is a shell in which a line you type is Bund, and a line that
starts with `!` is handed to `/bin/sh`. This is stage A of RFC-0025's
`bundsh` (§S8): it uses only the words Bund2 had before RFC-0025, and it
shows where those words stop. `bundsh_b.bund` is stage B, the same shell
on the words RFC-0025 adds ([Stage B](#stage-b), below). `MANUAL.md` is
stage A's reference and `MANUAL_B.md` stage B's: every kind of line, the
commands, errors and limits.

    $ ./bundsh
     █▄▄ █ █ █▄ █ █▀▄ █▀▀ █ █
     █▄█ █▄█ █ ▀█ █▄▀ ▄▄█ █▀█

    bundsh, stage A: a shell whose language is Bund.
    Type help for the commands, Ctrl-D to leave.
    [BUND> 1 2 +
    => 3
    [BUND> ls
    ┌─────────┐
    │File     │
    ├─────────┤
    │notes.txt│
    ├─────────┤
    │plan.md  │
    └─────────┘
    [BUND> !echo hello from sh
    hello from sh
    [BUND> !ls | string.upper
    NOTES.TXT
    PLAN.MD
    [BUND> !false
    error: SYSTEM.SHELL returns: command ["/bin/sh", "-c", "false"] exited with code 1
    [BUND> exit
    bye

## What a line does

- **Empty**: nothing.
- **`!cmd`**: `cmd` runs in `/bin/sh` through `sh`, and its output is
  printed. It runs under `?try`, so a command that fails, or exits with a
  status other than 0, prints `error: …` and the loop goes on.
- **`!cmd | words`**: a pipeline. `cmd`'s output is split into lines with
  `lines`, and `words`, which is Bund, runs on each line in turn; each answer
  is printed. `!ls | string.upper` shouts the directory. The line is split
  at every ` | `, the first piece the command and the second the Bund, and
  a third piece is ignored, so the command cannot hold a ` | ` of its own;
  `|` without spaces around it, as in `!ls|wc -l`, stays the shell's.
- **One of the shell's commands**: `help` (or `?`), `stack` (or `.s`),
  `clear`, `ls`, and `quit` or `exit`.
- **Anything else** is Bund, run in the shell's own VM by `bund.eval`. The
  stack and every word you `register` carry over from line to line, and
  after each line the top of the stack is shown as `=> value`.

## How it works

The loop is `bund_repl`'s (`bund_examples/bund_repl/repl.bund`):
`bund.prompt { sh.line } input*` reads lines until Ctrl-D, and `sh.line`
decides what each one is. The shell's commands are a dictionary from a
line's text to the lambda that runs it, so adding a command is adding an
entry.

Three pieces are worth reading in `bundsh.bund`:

- **The pipeline builds a word from text.** `!cmd | words` turns `words`
  into a word named `sh.stage` by building `:sh.stage { words } register`
  as a STRING and running it with `bund.eval`, then maps `sh.stage` over the
  lines. That is the work a closure would do elsewhere, done by Bund's
  metaprogramming.
- **`stack` turns the stack over twice.** `fold` drains the stack into a
  LIST, top first, which is printed; `unfold` pushes a LIST back with its
  first value deepest, which turns the stack over, so a second `fold unfold`
  turns it back.
- **An error shows its innermost reason.** A failure caught by `?try`
  carries its text in its `context` slot, wrapped once for every layer it
  came up through, and the outer layers name the evaluated value with its
  id and timestamp. `sh.error` splits the text at `returned error: ` and
  prints the last piece.

`ls` draws the directory's files as a markdown table through `display`,
which renders markdown with `termimad`. `termimad` writes its own escapes
even when `NO_COLOR` is set or the output is a pipe, so `expected.txt`
holds them.

## The walls

Stage A shows what a shell cannot yet do in Bund. Each wall comes down in
a milestone of RFC-0025:

| Wall | Why | Removed by |
|---|---|---|
| **No `cd`.** `!cd /tmp` changes the directory of a `/bin/sh` that then exits; the next line runs where bundsh started. | No word changes the working directory, and each `sh` is its own `/bin/sh`. | M2: `fs.cd`, and every path word resolving against the VM's directory |
| **No environment.** `!export X=1` is gone by the next line, and Bund cannot read `X` either. | No word reads or sets the environment. | M2: `env.get`, `env.set`, `env.unset`, `env.all` |
| **No status.** A command either prints its output or fails; `!grep x file` that finds nothing is an error, not a status of 1. | `sh` answers standard output and fails on any exit but 0. | M3: `proc.run`, which answers `{status, stdout, stderr}` and never fails on an exit |
| **No `vi`.** `!vi` gets a terminal for its input and a pipe for its output. | `sh` captures standard output. | M3: `proc.exec`, which hands the child the terminal |

`ls` here lists files only, as `fs.ls.files` does; M4's `fs.list` and
`fs.stat` give directories, kinds and sizes, and stage B's `ls -l` draws
them with `console.table`.

## Stage B

`bundsh_b.bund` keeps stage A's idea, a line is Bund and `!` goes to the
shell, and takes each wall down with the words the milestone added:

    $ ./bundsh-b
    /tmp/demo ❯ ls -l docs
    ╭──────┬──────┬──────────┬──────╮
    │ kind ┆ mode ┆ name     ┆ size │
    ╞══════╪══════╪══════════╪══════╡
    │ file ┆ 644  ┆ guide.md ┆ 8    │
    ├╌╌╌╌╌╌┼╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌┤
    │ file ┆ 755  ┆ tool.sh  ┆ 5    │
    ╰──────┴──────┴──────────┴──────╯
    /tmp/demo ❯ cd src
    /tmp/demo/src ❯ !exit 3
    /tmp/demo/src [3] ❯ export GREETING=hi there
    /tmp/demo/src ❯ !echo "$GREETING"
    hi there
    /tmp/demo/src ❯ !!vi notes.txt
    /tmp/demo/src ❯ | 3 1 2 fold
    => [ 2 ::  1 ::  3 :: ]
    /tmp/demo/src ❯ pipe sort | { 10 * } map
    => [ 10 ::  20 ::  30 :: ]

| Stage A's wall | Stage B | Words |
|---|---|---|
| No `cd` | `cd dir`, `cd ~`, `cd -`, `pwd`; the prompt shows the directory | M2: `fs.cd`, `fs.cwd`, `system.path.expand` (M4) |
| No environment | `env`, `env NAME`, `export NAME=value`, `unset NAME`; `!` commands see them | M2: `env.get`, `env.set`, `env.unset`, `env.all`, `env.home` |
| No status | `!cmd`'s status is kept, shown in the prompt and by `status`; `which` | M3: `proc.run`, `proc.which` |
| No `vi` | `!!cmd` hands the command the terminal | M3: `proc.exec` |
| `ls` lists files only | `ls` lists every entry, `ls -l` draws kinds, modes and sizes | M4: `fs.list`, `fs.stat`, `fs.is_dir`, `system.path.join`; M6: `console.table` |
| | `pipe w1 \| w2` runs Bund stages over a LIST | M5: `pipe` |
| | a coloured prompt that follows `NO_COLOR` in the shell's own environment | M6: `string.style` |
| | `cal`, `cal YYYY MM`: a month, Monday first | RFC-0026 M4: `cal.month`, `date.format`, `date.today.in` |

Four things in `bundsh_b.bund` are worth reading:

- **The loop reads one line at a time.** The prompt changes with the
  directory and the status, so each line is read by `input` with a fresh
  prompt instead of by `input*`, which takes one prompt for a session.
  `input` pushes nothing at Ctrl-D, so `sh.next` pushes a NODATA first and
  looks at what is on top; `true { sh.next } while` runs it until it
  answers `false`.
- **A command takes the rest of its line.** The commands dictionary is
  keyed by a line's first word, and the lambda finds the rest of the line
  on top of the stack.
- **State lives in the variable table.** The last status is
  `:sh.status var?`, a table name resolution never consults, so it cannot
  shadow a word of yours.
- **`pipe` builds its stages from text**, as stage A's pipeline does: `w1
  | w2` becomes `[ { w1 } { w2 } ] pipe`, evaluated by `bund.eval`.

What stage B still cannot do is in `MANUAL_B.md`'s Limits: no job control,
which RFC-0025 leaves out (§S9), and Ctrl-C ends the session.

## Running it without building

    cd somewhere && bund2 /path/to/bund_examples/bundsh/bundsh.bund
    cd somewhere && bund2 /path/to/bund_examples/bundsh/bundsh_b.bund

The program reads its lines from standard input, so a session can also be
scripted:

    printf '1 2 +\nls\n!ls | string.upper\nexit\n' | bund2 bundsh.bund

A scripted session must not run a command that reads standard input: the
command inherits it, and would read the script's later lines.

## Building a standalone binary

    cd bund_examples/bundsh
    make          # ./bundsh and ./bundsh-b
    make run      # start a stage A session
    make run-b    # start a stage B session
    make try      # drive a scripted stage A session through a pipe
    make try-b    # the same for stage B
    make clean

As with `bund_repl`, `bund2 build` compiles nothing: it copies the `bund2`
that runs it and writes the program into a region reserved inside the copy.

## The tests

`crates/bund2-cli/tests/bundsh.rs` makes a scratch directory with three
files and a subdirectory, runs `bund2 script --file bundsh.bund` there with
`NO_COLOR=1` and `COLUMNS=80`, feeds it a scripted session, and compares
standard output with `expected.txt`.

Stage B's test does the same with `bundsh_b.bund`, a `docs/` directory of
two files with known sizes and modes, and `PATH=/bin`. It compares
standard output with `expected_b.txt`, the scratch directory's real path
written `<dir>`, and standard error with the three errors the session
provokes. A second test runs `!!exit 7` and `!!cat`, which reads nothing
off a terminal, and `exit 5`, and checks the statuses kept and the exit
code. Neither session has a line that reads standard input.
