# Development plan

Work the owner has asked to keep, not yet drafted as an RFC. An entry
names where it came from and what it needs before drafting. When an RFC
takes an entry, the entry gains the RFC's number and stays; when the RFC
ships, the entry gains the release.

`docs/research/05-rfc-roadmap.md` is the original roadmap and is
immutable, like every research document; this file carries what came
after it.

## Planned

### Streaming pipes

- **Source:** D301 Q4, ruled "C now, B later"
  (`docs/registers/decisions.md`, D301). RFC-0025 built C, a bound that
  fails when hit (`pipe.bound`), and left B out:
  "Later, and not built here: D301's Q4 B"
  (`docs/rfc/RFC-0025-os-shell.md`, §S5).
- **Added:** 2026-12-17, at the owner's request, during 0.63.0.
- **Status:** not drafted.

**What it is.** Stages of a pipe run as VMs on their own threads, joined
by bounded bus channels; a writer blocks when its channel is full, as a
Unix pipe's writer does. A streaming producer reads a child process's
output as it arrives.

**What it gives over RFC-0025's `pipe`.** Today every stage runs to
completion on the whole LIST before the next starts, so the whole stream
sits on the stack at once (`docs/research/08-os-shell.md`, §3.3), and a
LIST past `pipe.bound` fails rather than waits.

- Constant memory over a large input: a whole-disk `find` or a large log
  flows through a few values at a time.
- Back-pressure: a slow consumer slows the producer; nothing is dropped
  (unlike a capped stack, which discards the newest value) and nothing
  fails (unlike `pipe.bound`).
- Endless and live sources: `tail -f`, a socket, a feed, with the first
  result as soon as the first value arrives.
- Early exit: a stage taking the first n values can stop its producer.
- Stages overlap on separate threads.

**What exists.** `vm.spawn` runs a VM on a thread; the local bus passes
values between VMs (`crates/bund2-stdlib/src/bus.rs`, D87). Its channels
are `crossbeam_channel::unbounded`.

**What an RFC must settle.**

- Bounded channels beside, or in place of, the bus's unbounded ones.
- The streaming producer over a child's stdout, and its interaction with
  `--noexec` and `--noio`.
- End of stream: how a stage learns its input is closed, and how closing
  travels downstream and an early exit travels upstream.
- Errors: how a failure in one stage's VM reaches the caller, and what
  the other stages do.
- What a stage sees: a stage in its own VM does not share the current
  stack, the session's words or the workbench. Whether today's stages run
  unchanged, and the word's name if not (`pipe` is RFC-0025's, not the
  reference's, but changing its meaning is still a decision).
- Whether `bundsh` stage B's `pipe` command uses it.
- Measurements: memory and throughput against `pipe` on a large input,
  macOS and Linux (D301 Q9).

### Business calendars

- **Source:** D313 Q14, ruled "later"
  (`docs/research/09-time-and-calendar.md` §4.5, §7 Q14).
- **Added:** 2026-12-17, by that ruling, during 0.63.0.
- **Status:** not drafted; waits on RFC-0026 (Accepted 2026-12-19)
  being built.

**What it is.** Working days and holidays over RFC-0026's date MAPs:
counting working days between two dates, adding n working days, the next
working day. Holidays are data the program supplies (a LIST of dates), not
a table Bund2 ships: they are national and change by decree.

**What an RFC must settle.** Which days are the weekend (Saturday and
Sunday, or a set the program gives); whether a holiday list is an operand
or a value kept in the VM's context, as `pipe.bound` is; and the rule
when a date added to lands on a non-working day.

## Out of scope, recorded

- **Job control** (background jobs, `fg`/`bg`, signal forwarding). D301
  put it out of scope for RFC-0025; it would need research before an RFC.
