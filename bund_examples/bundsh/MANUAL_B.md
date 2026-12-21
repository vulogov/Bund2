# bundsh manual, stage B

bundsh, stage B. A shell whose language is Bund, written in Bund
(`bundsh_b.bund`), on the words RFC-0025 adds: `fs.cd`, `env.*`,
`proc.*`, the filesystem words, `pipe`, `string.style` and
`console.table`. `MANUAL.md` is stage A's manual; what is the same in
both, Bund lines and how errors are cut to their innermost reason, is
described there and only summarised here.

## Synopsis

    bundsh-b                    # a built binary (make)
    bund2 bundsh_b.bund         # from the source
    printf '…\n' | bundsh-b     # a scripted session

bundsh takes no arguments and no options. It starts in the directory it
was started in, and `cd` moves it.

## The prompt

    /Users/me/src [1] ❯

The VM's directory in bold blue, then the last status in red when it is
not 0, then `❯` in green. Colour follows the reporter's rule, read from
bundsh's own environment: `export NO_COLOR=1` turns it off for the rest
of the session, and `unset NO_COLOR` turns it back on. When standard input
is not a terminal no prompt is shown.

## Starting and leaving

| Input | Prints | Exit status |
|---|---|---|
| `quit` or `exit` | `bye` | 0 |
| `exit n` or `quit n` | `bye` | `n` |
| Ctrl-D (end of input) | an empty line, then `bye` | 0 |
| Ctrl-C at the prompt | an empty line, then `bye` | 0 |

Ctrl-C ends the session, as in stage A: `input` answers nothing for it,
the same as for Ctrl-D, so the two cannot be told apart.

## Lines

Every line is trimmed, then is exactly one of these, tried in this order:

1. **Empty**: nothing happens.
2. **Starts with `!!`**: a command given the terminal (below).
3. **Starts with `!`**: a shell command, or a pipeline (below).
4. **Its first word is a command's name**: that command runs with the
   rest of the line as its operand ([Commands](#commands)).
5. **Anything else**: Bund, as in stage A. The stack and every word you
   `register` carry over, and the top is shown as `=> value`.

So `ls -l` is the command, while `"ls"` is Bund. A Bund line that starts
with a command's name, such as `pipe` used as the word, is taken by the
command; put anything before it, as `1 drop pipe`, to reach the word.

**Status.** Every line sets the status the prompt shows and `status`
prints: a shell command's exit status; 0 for a command or a Bund line that
ran; 1 for one that failed.

**Errors** go to standard error, as one line, `error: <reason>`, cut to
the innermost reason as in stage A. An error never ends the session.

## Shell lines

### `!cmd`

Runs `/bin/sh -c cmd` through `proc.run`, in bundsh's directory and with
its environment. The command's standard output is printed as it is,
newline included, and its standard error goes to standard error. A
status other than 0 is not an error: it is kept for the prompt and for
`status`.

```
❯ !echo hello from sh
hello from sh
❯ !exit 3
/tmp [3] ❯ status
3
```

The command reads nothing: `proc.run` gives it an empty standard input,
so a scripted session's later lines are never taken.

### `!cmd | words`

As in stage A: `cmd`'s output is split into lines, and `words`, Bund,
runs on each line in turn, its answer printed. The status is `cmd`'s.

### `!!cmd`

Runs `/bin/sh -c cmd` through `proc.exec`, which hands the child the
terminal: its output and errors go straight there, so `!!vi notes.txt`,
`!!less file` and `!!top` work. The status is kept. Standard input is the
terminal only when bundsh's is one; otherwise the child reads nothing.

## Commands

| Command | Alias | Does |
|---|---|---|
| `help` | `?` | Prints the command summary. |
| `stack` | `.s` | Prints the stack as a LIST, top first; the stack is left as it was. |
| `clear` | | Empties the stack. |
| `cd [dir]` | | Moves to `dir`, after expanding a leading `~` to bundsh's `HOME`. No operand is the home directory; `-` is the previous directory, which is printed. `PWD` and `OLDPWD` follow. |
| `pwd` | | Prints the directory. |
| `ls [dir]` | | The entries of `dir`, or of the directory, sorted by name, a directory's ending in `/`. |
| `ls -l [dir]` | | The same entries as a table: kind, mode in octal, name and size in bytes. |
| `env [NAME]` | | Every variable as `NAME=value`, or the value of one. A name that is not set is an error. |
| `export NAME=value` | | Sets a variable. Everything after the first `=` is the value, spaces included. Commands run later see it. |
| `unset NAME` | | Removes a variable. |
| `which NAME` | | The first match for `NAME` on `PATH`, or `NAME: not found` on standard error and status 1. |
| `status` | | Prints the last status. |
| `pipe w1 \| w2 …` | | Runs Bund stages over the LIST on top of the stack through the word `pipe`: each stage gets the whole LIST and must leave one. The answer replaces the LIST and is shown. |
| `cal [YYYY MM]` | | Prints a month from `cal.month`, under its English name and year, Monday first. No operand is this month in the local zone, through `"local" date.today.in` (RFC-0026 §S9). |
| `quit [n]` | `exit [n]` | Prints `bye` and ends the session with status `n`, or 0. |

```
❯ | 3 1 2 fold
=> [ 2 ::  1 ::  3 :: ]
❯ pipe sort | { 10 * } map
=> [ 10 ::  20 ::  30 :: ]
```

`| 3 1 2 fold` builds a LIST top first, which is why it starts at 2.

```
❯ cal 2026 12
December 2026
Mo Tu We Th Fr Sa Su
    1  2  3  4  5  6
 7  8  9 10 11 12 13
14 15 16 17 18 19 20
21 22 23 24 25 26 27
28 29 30 31
```

The environment is bundsh's own copy: `export`, `unset` and `cd` change
what bundsh and its commands see, never the process that started it.

## Limits

- **No jobs.** No `&`, no `fg`, no Ctrl-Z; a command runs to its end.
  Job control is outside RFC-0025 (§S9).
- **Ctrl-C ends the session** rather than cancelling the line.
- **A pipeline is a LIST at a time.** `!cmd | words` reads all of `cmd`'s
  output before `words` runs, and `pipe` holds the whole LIST.
- **`ls -l` shows no times.** `fs.stat` answers a modification time in
  seconds; RFC-0026's `time.from_secs` and `time.format` could draw it,
  and this stage does not.
- **No completion, and no history kept between sessions.**

## See also

- `README.md`: building, how the program works, and what each milestone
  of RFC-0025 did to stage A's walls.
- `MANUAL.md`: stage A.
- `docs/rfc/RFC-0025-os-shell.md`, §S8.
