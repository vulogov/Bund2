# bundsh manual

bundsh, stage A. A shell whose language is Bund, written in Bund
(`bundsh.bund`), on the words Bund2 has today. `README.md` says how it is
built and why it stops where it does; this is the reference for using it.

## Synopsis

    bundsh                      # a built binary (make)
    bund2 bundsh.bund           # from the source
    printf '…\n' | bundsh       # a scripted session

bundsh takes no arguments and no options. It runs in the directory it was
started in, and stays there: see [Limits](#limits).

## Starting and leaving

On start bundsh prints a banner and a welcome line, then reads lines at the
`[BUND> ` prompt until one of these ends the session:

| Input | Prints | Exit status |
|---|---|---|
| `quit` or `exit` | `bye` | 0 |
| Ctrl-D (end of input) | an empty line, then `bye` | 0 |
| Ctrl-C at the prompt | an empty line, then `bye` | 0 |

When standard input is not a terminal, no prompt is shown, and the session
ends at the end of the input.

## Lines

Every line is trimmed of leading and trailing whitespace before it is
looked at. Then it is exactly one of these, tried in this order:

1. **Empty**: nothing happens.
2. **Starts with `!`**: a shell command, or a pipeline (below).
3. **Exactly a command's name**: that command runs ([Commands](#commands)).
4. **Anything else**: Bund.

So `ls` is the command, while `ls x` or `"ls"` is Bund. A word you
`register` under a command's name is reached only from inside a longer
line.

## Bund lines

A Bund line is evaluated by `bund.eval` in bundsh's own VM:

- **The stack carries over.** What one line leaves, the next line sees.
- **Words carry over.** `:sq { dup * } register` defines `sq` for every
  later line.
- **The top is shown.** After each Bund line, if the stack is not empty,
  its top value is printed as `=> value`. Nothing is removed.

```
[BUND> 1 2 +
=> 3
[BUND> :sq { dup * } register
=> 3
[BUND> 7 sq
=> 49
```

`:sq { … } register` leaves the stack as it was, so `=> 3` shows the value
from the line before.

**A line that fails** prints `error: <reason>` and the session goes on.
Whatever the line pushed before it failed stays on the stack:

```
[BUND> 1 2 foo
error: i(foo) for stack returned: Inline foo not registered
=> 2
```

## Shell lines

### `!cmd`

Runs `cmd` with `/bin/sh -c`, through Bund's `sh`, and prints its standard
output with the trailing newline removed. Standard error goes straight to
the terminal.

```
[BUND> !echo hello from sh
hello from sh
```

A command that exits with any status but 0 is an error:

```
[BUND> !false
error: SYSTEM.SHELL returns: command ["/bin/sh", "-c", "false"] exited with code 1
```

Neither form changes the stack, and no `=>` line follows. `!cmd` inherits
bundsh's standard input, so in a scripted session a command that reads
standard input reads the script's later lines.

### `!cmd | words`

A pipeline from the shell into Bund. `cmd` runs as above; its output is
split into lines; and `words`, which is Bund, runs once per line, with the
line pushed on top as a STRING. After each run the top of the stack is
printed and removed.

```
[BUND> !ls | string.upper
NOTES.TXT
PLAN.MD
[BUND> !printf "3\n4\n" | string.lower "line " +
line 3
line 4
```

Bund's `+` on two STRINGs puts the top one first, so `"line " +` prefixes.

- **Splitting.** The line after `!` is split at every `|` with whitespace
  on both sides. The first piece is the command and the second the Bund; a
  third piece is ignored, so a ` | ` cannot be part of the command. A `|`
  without spaces, as in `!ls|wc -l`, belongs to the shell.
- **The stage is a word.** `words` is registered as the word `sh.stage`
  before the lines are run, and stays registered afterwards. A `}` in
  `words` breaks that registration.
- **Leftovers stay.** Only the top value is removed after each line, so a
  stage that leaves more behind, such as `len`, which keeps its operand,
  leaves those values on the stack.
- **Errors.** A failing command, or a failing stage, prints `error: …` and
  stops the pipeline. The line the stage failed on stays on the stack.

## Commands

| Command | Alias | Does |
|---|---|---|
| `help` | `?` | Prints the command summary. |
| `stack` | `.s` | Prints the stack as a LIST, top first, `[]` when empty. The stack is left as it was. |
| `clear` | | Empties the stack. |
| `ls` | | Draws the current directory's files, sorted by name, as a one-column table. Directories are not listed. |
| `quit` | `exit` | Prints `bye` and ends the session with status 0. |

```
[BUND> 1 "two" 3
=> 3
[BUND> stack
[ 3 ::  two ::  1 :: ]
```

`ls` renders a markdown table through `display`. Its escapes are written
even when `NO_COLOR` is set or the output is a pipe.

## Errors

Every error bundsh catches is printed as one line, `error: <reason>`, where
`<reason>` is the innermost part of the failure's text: the part after its
last `returned error: `. The outer parts only say which layer the failure
passed through, and one of them names the evaluated value with its id and
timestamp.

An error never ends the session. A failure bundsh does not catch, which
only a fault in bundsh itself could cause, ends it with Bund2's error
report.

## Environment

bundsh reads no variable of its own. What it uses comes through Bund2:

| Variable | Effect |
|---|---|
| `NO_COLOR` | Turns off colour in Bund2's error reports. `display`'s escapes in `ls` and the welcome are written anyway. |
| `COLUMNS` | The width `display` uses for `ls` and the welcome when there is no terminal to ask. The banner does not read it: it asks the terminal, and takes 80 columns when there is none. |

Commands run by `!` see the environment bundsh was started with.

## Limits

Stage A runs on today's words, and these are the walls it hits. Each one
comes down in a later milestone of RFC-0025; `README.md` says which.

- **No `cd`.** `!cd /tmp` changes the directory of a `/bin/sh` that exits
  at once. bundsh, `ls` and every later command stay where bundsh started.
- **No environment.** `!export X=1` is lost with its shell, and Bund
  cannot read or set a variable.
- **No exit status.** A command either succeeds and prints its output, or
  fails. `!grep x file` that finds nothing is an error, not a status of 1.
- **No interactive programs.** `!vi`, `!less` and `!top` get the terminal
  for input but a pipe for output, because `sh` captures standard output.
- **`ls` lists files only**, with no sizes, kinds or times.
- **No line editing beyond the prompt's own**, no completion, no history
  kept between sessions.

## See also

- `README.md`: building, how the program works, and the walls with their
  milestones.
- `bund_examples/bund_repl/`: the read–eval–print loop bundsh's loop comes
  from.
- `docs/rfc/RFC-0025-os-shell.md`, §S8: stage A and stage B.
