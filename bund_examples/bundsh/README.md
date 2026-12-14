# bundsh: a shell whose language is Bund

`bundsh.bund` is a shell in which a line you type is Bund, and a line that
starts with `!` is handed to `/bin/sh`. This is stage A of RFC-0025's
`bundsh` (§S8): it uses only the words Bund2 has today, and it shows where
those words stop. Stage B, built on the words RFC-0025 adds, comes with its
last milestone. `MANUAL.md` is the reference for using it: every kind of
line, the commands, errors and limits.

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

## Running it without building

    cd somewhere && bund2 /path/to/bund_examples/bundsh/bundsh.bund

The program reads its lines from standard input, so a session can also be
scripted:

    printf '1 2 +\nls\n!ls | string.upper\nexit\n' | bund2 bundsh.bund

A scripted session must not run a command that reads standard input: the
command inherits it, and would read the script's later lines.

## Building a standalone binary

    cd bund_examples/bundsh
    make          # ./bundsh
    make run      # start a session
    make try      # drive a scripted session through a pipe
    make clean

As with `bund_repl`, `bund2 build` compiles nothing: it copies the `bund2`
that runs it and writes the program into a region reserved inside the copy.

## The test

`crates/bund2-cli/tests/bundsh.rs` makes a scratch directory with three
files and a subdirectory, runs `bund2 script --file bundsh.bund` there with
`NO_COLOR=1` and `COLUMNS=80`, feeds it a scripted session, and compares
standard output with `expected.txt`.
