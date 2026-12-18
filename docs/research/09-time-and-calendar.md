# 09 — Time, dates and the calendar

*Research, 2026-12-17, on the owner's request: "review current Bund stdlib
words related to time, date and calendar features, research missing
features and words for comprehensive time/date/calendar functionality and
arithmetic." Nothing here is decided. Every choice below is a question for
an RFC and its D-entry, not a default to be adopted (CLAUDE.md, "Registers
are append-only").*

The rules that framed research 06, 07 and 08 frame this one too:

- **D72.** Every new word here would be Bund2's own. `conform` (143/159,
  CEILING 143/159) and `IMPLEMENTED`/`COVERAGE` (597/602, 577/602) do not
  move, whatever is added.
- **D21.** No golden can hold a Bund2-only word, and a clock reading could
  not be held by one anyway. Unit tests over fixed instants are the pins.
- **Z0, extend, don't redefine.** `time.now`, `time.timestamp`,
  `sleep.seconds` and `sleep` keep their behaviour exactly, refusals
  included, unless the owner rules otherwise for a named one (§7 Q2, Q3).

Measurements are from `target/debug/bund2` 0.63.0 (`bund2 --version`,
conformed to `Bund:21b40b0213a7`) on macOS, 2026-12-17. Scratch programs
are not committed.

## 1. The question

A program that deals with time does five things: it reads a clock, names
an instant in a form people read (a date, a time of day, a zone), moves
an instant by an amount (exactly, or by the calendar), measures the
distance between two, and asks the calendar questions (what weekday, how
many days in this month, which ISO week). What does Bund have for each,
and what would a complete set look like?

## 2. What the reference has

Four names and one method. Nothing else in the six pinned crates
registers a word about time, a date or a calendar: a search of every
string literal for `time`, `date`, `clock`, `stamp`, `duration`, `epoch`,
`week`, `month`, `year`, `hour`, `minute`, `second`, `zone` finds only
these and `times` (a loop, not a clock).

| Word | Source | Does |
|---|---|---|
| `time.now` | `reference/rust_multistackvm/src/stdlib/time/timestamp.rs:5-8`, registered `:35` | Pushes `Value::now()`, a TIME holding nanoseconds since the Unix epoch (`reference/rust_dynamic/src/create_special.rs:133-144`, the clock read by `timestamp_ns`, `reference/rust_dynamic/src/value.rs:11-13`). |
| `time.timestamp` | `timestamp.rs:10-30`, registered `:36` | Pulls an INTEGER and pushes `Value::from_stamp(stamp as u128)` (`:18`), so a negative integer wraps to a huge one. Anything but an INTEGER is `TIME.TIMESTAMP return error: …` (`:21`). |
| `sleep.seconds` | `reference/Bund/src/stdlib/functions/system/sleep.rs:11-21`, registered `:32` | Waits whole seconds through `spin_sleep`, the count cast `as u64` (`:19`). F103. |
| `sleep` | `reference/Bund/src/stdlib/functions/create_aliases.rs:40` | Alias of `sleep.seconds`. |
| `.timestamp` (method) | `reference/Bund/src/stdlib/functions/oop/base_classes.rs:20-27`, registered `reference/Bund/src/stdlib/functions/oop/base_classes.rs:92` | A method of the base classes: pushes the value's own `stamp`, the FLOAT milliseconds it carries from creation (`reference/rust_dynamic/src/value.rs:7-9`). D2 made that stamp lazy in Bund2. |

**The TIME value.** Type 13 (`reference/rust_dynamic/src/types.rs:28`),
payload `Val::Time(u128)` (`types.rs:82`). What the reference gives it:

- **Equality and ordering** against another TIME, by count
  (`reference/rust_dynamic/src/eq.rs:37-43`,
  `reference/rust_dynamic/src/ord.rs:27-33`), and the comparison words
  admit it beside the numbers
  (`reference/rust_multistackvm/src/stdlib/logic/logic_compare_fun.rs:17-20`).
- **A cast back to `u128`**, `cast_timestamp`
  (`reference/rust_dynamic/src/cast.rs:209-219`), but **no word calls it**.
- **Nothing else.** `conv` has no arm for TIME and reaches
  `Can not convert Value from 13` (`reference/rust_dynamic/src/conv.rs:743`),
  so it cannot be printed or converted. `numeric_op` has none either, and a
  TIME on top reaches `Incompartible X argument for the math operations`
  (`reference/rust_dynamic/src/math.rs:403`). `Display` falls back to a
  debug form (`reference/rust_dynamic/src/display.rs:6-11`).

**What the library has and the language does not.**
`reference/rust_dynamic/src/timestamp.rs` turns a TIME into a
`chrono::DateTime<Utc>` (`:46-57`), measures `elapsed` against the clock
(`:24-45`) and subtracts stamps (`:21-23`). No registered word calls any of
them; the only callers are the crate's own tests
(`reference/rust_dynamic/tests/general-test.rs:38-44`). So the reference
had chrono in hand and exposed none of it.

**The corpus.** `time.now`, `time.timestamp` and `.timestamp` have zero
uses (D2). The only time word Bund2's own examples use is `0 sleep`, to
yield a thread while polling
(`bund_examples/threads_demo/stage.bund:51`, `pool.bund:40`).

## 3. What Bund2 has

The same four names, built under D103 and F103:

- `time.now`, `time.timestamp` and its workbench form `time.timestamp.`
  (`time_now` and `time_timestamp` in `crates/bund2-stdlib/src/host.rs`).
  `time.now` reports a clock before the epoch rather than aborting (D37).
- `sleep.seconds` and `sleep` (`sleep_seconds` in `host.rs`, and its alias in `register`):
  whole seconds, and a count the clock cannot hold refused (F103 as
  corrected).
- `Payload::Time(u128)` (`crates/bund2-value/src/lib.rs`), a heap
  payload; equality and hash by count (F177); `sort` and `unique` order and
  merge times (D106, D109).

Measured, 2026-12-17:

| Program | Answer |
|---|---|
| `time.now type println` | `Time` |
| `time.now time.now < println` | `false` |
| `time.now println` | `PRINTLN returns: Can not convert Value from 13` |
| `time.now convert.to_int println` | `CONVERT.TO_INTEGER returned error: Can not convert Value from 13` |
| `time.now 1 + println` | `ADD returns error: Incompartible Y argument for the math operations` |
| `5 time.timestamp 7 time.timestamp - println` | `SUB returns error: Incompartible X argument for the math operations: 13` |
| `"x" .timestamp println` | `Inline .timestamp not registered` (it is a method, not a word) |
| `"." fs.stat println` | `{ kind=dir :: mode=448 :: modified=1797543384 :: size=2496 :: }` |

So **a TIME is write-only**: a program can make one and compare two, and
cannot read the instant back, print it, subtract two or add to one. D103
recorded that as preserved, not repaired: "adding a conversion would be a
language decision nobody has asked for". This request is that ask.

**Times Bund2 already produces outside TIME.** `fs.stat`'s `modified` is an
INTEGER of whole seconds since the epoch, negative before it
(`fs_stat` in `crates/bund2-stdlib/src/files.rs`). The METRICS `"ts"` field is a
value's stamp (D2). Neither is a TIME, and nothing converts between them.

**Things nearby that are not about the calendar.** `ts.*` (RFC-0021) is
time-series *statistics* over a LIST of numbers. It has no time index; R's
frequency is a parameter (D282). `debug.profile` reads its own clock
(D188, D189). `times` is a loop.

**Dependencies.** `chrono` 0.4.45 is already in `Cargo.lock`, pulled in by
`prqlc`, not by any Bund2 crate (`cargo tree -i chrono`). `chrono-tz`,
`jiff` and a time-zone database are not.

## 4. The gaps

Grouped by the five things in §1, then the cross-cutting ones. "Words" are
illustrations; names are §7 Q4.

### 4.1 Clocks

| Gap | Why it matters |
|---|---|
| **The instant as a number.** No word turns a TIME into an INTEGER (ns, ms, s) or a FLOAT. | Without it `time.now` is useless: it cannot be logged, stored, sent as JSON, or subtracted. |
| **A monotonic clock.** `time.now` is the wall clock (`SystemTime`), which can step backwards. | Measuring how long something took (`elapsed`) needs `Instant`, which cannot step. The reference's `elapsed` (`timestamp.rs:24-34`) used the wall clock. |
| **Sleeping less than a second.** `sleep.seconds` takes whole seconds. | Polling loops use `0 sleep` to yield; a 50 ms back-off, a spinner or a rate limit cannot be written. |
| **The local zone's offset now.** | A prompt or a log line in local time. |

### 4.2 Reading and writing instants

| Gap | Why it matters |
|---|---|
| **Format**: an instant as RFC 3339 / ISO 8601 (`2026-12-17T21:51:31Z`), RFC 2822 (mail, HTTP), and a `strftime` pattern (`%Y-%m-%d %H:%M`). | Logs, file names, reports, `bundsh`'s prompt. Today the only path is `debug.display_stack`. |
| **Parse** the same forms, strictly, with a refusal that names the position. | Reading logs, CSV, JSON, user input. |
| **Unix seconds and milliseconds** both ways. | `fs.stat`'s `modified`, JavaScript and most APIs speak them. |
| **Broken-down fields**: year, month, day, hour, minute, second, nanosecond, weekday, day of year, ISO week, offset. Answered as a MAP; built from one. | Every calendar question starts here. |
| **TIME in containers**: `console.table`, JSON, `display`, the bus. | A TIME inside a LIST currently makes the whole LIST unprintable. |

### 4.3 Moving an instant

Two kinds of amount, and the difference is the hardest part of the
subject:

- **Exact durations** (seconds, hours as 3600 s). Adding one to an instant
  is integer arithmetic and always defined.
- **Calendar amounts** (days, months, years). "One month after January 31"
  has no single answer (February 28? March 3? an error?), and "one day
  after" a DST change is 23 or 25 hours long in a zone.

| Gap | Why it matters |
|---|---|
| **Instant ± exact duration.** | Deadlines, timeouts, "an hour ago". |
| **Date ± days, months, years**, with a stated rule at month ends. | Billing, schedules, "the same day next month". |
| **Zoned time ± a calendar amount**, with a stated rule for a DST gap (02:30 that does not exist) and a fold (01:30 that happens twice). | Anything a person schedules in local time. |
| **Truncation and rounding**: start of the day, week, month, year; round to the nearest 15 minutes. | Bucketing events, reports by month, `ts.*` aggregation. |
| **Sequences**: every day / Monday / month-end between two dates. | Calendars, a time index for `ts.*`, generating test data. |

### 4.4 Distances

| Gap | Why it matters |
|---|---|
| **Difference of two instants** as an exact duration (ns, or a value). | Elapsed time, ages of files, timeouts. |
| **Difference of two dates in calendar units**: "3 years, 2 months, 5 days", or whole days, or whole months. | Ages, tenure, interest periods. Not derivable from the exact one. |
| **A duration in a form people read**: `1h 30m`, ISO 8601 `PT1H30M`, and parsing them. | Configuration (`timeout = "90s"`), reports. |

### 4.5 Calendar questions

Leap year, days in a month, weekday of a date, day of year, ISO week and
ISO week-year (the week-year of 2026-12-31 is not always 2026), the
first day of a week (Monday in ISO, Sunday in the US), month and weekday
names, and a month laid out as weeks (what `cal` prints, a natural
`bundsh` builtin). Business days and holidays are a further step: holidays
are national data, not arithmetic.

### 4.6 Cross-cutting

- **Time zones.** A correct zoned time needs the IANA database. macOS and
  Linux ship it at `/usr/share/zoneinfo`; a library can also embed a copy.
  System copy means a bundle (D118) answers differently on two hosts;
  embedded means a binary that is out of date when governments change
  rules. Which zone is "local": the process's `TZ`, the VM's environment
  (RFC-0025 gave every VM its own, `env.get` in
  `crates/bund2-stdlib/src/os.rs`, D301 Q7), or the system's
  `/etc/localtime`?
- **Range and sign.** TIME is unsigned nanoseconds since 1970, so an
  instant before the epoch — a birthday in 1960 — cannot be a TIME, and
  `-1 time.timestamp` wraps (D103). An INTEGER of nanoseconds is signed
  but ends in 2262. A date type has neither limit.
- **Determinism.** No golden can hold `time.now`, and every test of "today"
  is a test of the machine's clock. A clock the embedder can set (for
  tests, for reproducible bundles) is a seam like D112's input seam.
- **Gates.** Reading the clock touches no file. Reading the zone database
  does. Whether zoned words sit under `--noio` is a question; the
  reference never gated `time.now`.
- **Precision.** Nanoseconds, as TIME holds them, on both platforms;
  macOS's wall clock reads microseconds, so the low digits are zeros there
  [to measure in the RFC].

## 5. What a complete set could look like

A sketch to make the questions concrete, not a proposal. Every family
follows the house conventions: a trailing `.` reads the workbench, a
refusal names the word, a word answers a value and never prints.

| Family | Words (illustrative) |
|---|---|
| Clock | `time.now` (kept), `time.timestamp` (kept), `time.mono`, `time.elapsed`, `sleep.ms` |
| Instant ↔ number | `time.ns`, `time.ms`, `time.secs`, `time.from_secs`, `time.from_ms` |
| Instant ↔ text | `time.format` (strftime), `time.iso`, `time.parse`, `time.parse.format` |
| Instant ↔ fields | `time.fields` (in UTC or a zone, a MAP), `time.from_fields` |
| Exact arithmetic | `time.add`, `time.sub`, `time.diff`, `time.trunc`, `time.round` |
| Dates | `date.today`, `date.parse`, `date.format`, `date.add` (days/weeks/months/years), `date.diff`, `date.weekday`, `date.yday`, `date.isoweek`, `date.leap?`, `date.days_in_month`, `date.start_of`, `date.end_of`, `date.range` |
| Durations | `dur.parse` (`90s`, `1h30m`, `PT1H30M`), `dur.format`, `dur.secs` |
| Zones | `tz.local`, `tz.list`, `tz.offset`, `time.in` |
| Calendar | `cal.month` (a LIST of weeks), and `cal` in `bundsh` |

## 6. The representation, which decides most of the rest

Of Bund's value types, one is temporal: TIME. Everything in
§5 can be built three ways.

**A. No new types.** Instants stay TIME; dates, durations and fields are
MAPs (`{year=2026 month=12 day=17}`) or INTEGERs; text is STRING. Cheap:
no new tag in RFC-0001, the wire, the JIT, `conv`, `display` or the
comparison gate. But a MAP is not ordered or comparable as a date, any
MAP can be passed where a date is meant, and `date.add` must validate its
operand every call.

**B. New types** — DATE, DURATION, perhaps ZONED — beside TIME, each with
equality, ordering, printing and its own arithmetic. Faithful to how
modern libraries (and JavaScript's Temporal) model time, and `<` on two
dates just works. But every new tag touches `BundValue`, `conv`'s tables,
JSON, the bus wire (D88), `debug.display_stack`, `sort`, `unique`, hashing
(D30), the JIT's type guards, and the checker. That is RFC-0001-sized.

**C. TIME widened, the rest as MAPs.** TIME gains conversions and becomes
the one temporal type; dates and spans are MAPs built and checked by the
words. A middle path, but it inherits TIME's unsigned range (§4.6) unless
that changes too.

Whichever is chosen, **the library** does the arithmetic. Hand-writing
zone rules and month-end semantics is a known source of defects.
Candidates, described from their documentation and to be measured in
the RFC; none was read in this session:

- **`jiff`** — models time the way Temporal does: an instant, civil
  date/time without a zone, a zoned time, and a span with calendar units;
  explicit DST disambiguation; reads the system zone database and can
  embed one.
- **`chrono`** (+ `chrono-tz` for zones) — already in the lock through
  `prqlc`; the long-standing choice; zone data compiled in by `chrono-tz`.
- **`time`** — formats and offsets, no IANA database of its own.

R has `Date`, `POSIXct` and `difftime`, and could supply reference values
offline under D72 and the R rule; but its month arithmetic is not
Temporal's, so a fixture from R checks only what both define the same way.

## 7. Questions an RFC must put to the owner

- **Q1. Representation.** A (TIME + MAPs/INTEGERs), B (new DATE,
  DURATION, ZONED types), or C (TIME widened, the rest MAPs)? (§6)
- **Q2. Printing a TIME.** Keep `println`'s refusal on a TIME exactly and
  add only explicit words (`time.format`), or let `conv` print and convert
  a TIME, which changes D103's measured Preserve behaviour?
- **Q3. `+` and `-` on TIME.** Words only (`time.add`, `time.diff`), or
  admit TIME into `numeric_op`, also a change to D103's measured refusals?
- **Q4. Names.** `time.*` for instants, `date.*`, `dur.*`, `tz.*`, `cal.*`?
  Or everything under `time.*`? Z0 rules out renaming anything that exists.
- **Q5. Zones.** System database, embedded, or system with embedded as
  fallback? Default zone: UTC, the VM's `TZ`, or the system's?
- **Q6. Calendar arithmetic rules.** At a month end: clamp (Jan 31 + 1
  month = Feb 28), overflow (= Mar 3), or refuse? In a DST gap or fold:
  earlier, later, or refuse? JavaScript Temporal's defaults are clamp
  ("constrain") and "compatible" [to confirm in the RFC]; adopting
  them is a decision, not a default.
- **Q7. Durations.** Exact only (nanoseconds), or also calendar spans
  (years, months, days)? If both, are they one type or two?
- **Q8. Formats.** ISO 8601 / RFC 3339 only, or `strftime` too? Strict
  parsing only? English month and weekday names only, or `system.locale`?
- **Q9. Range.** Must instants before 1970 be representable (they cannot
  be as TIME), and after 2262 (they cannot be as signed nanoseconds)?
- **Q10. A settable clock.** Should an embedder or a flag fix `time.now`
  for tests and reproducible runs?
- **Q11. Integration.** Should `fs.stat` gain a TIME beside `modified`
  (adding a key is not renaming one), `ts.*` accept a time index,
  `console.table` and JSON render TIME, `bundsh` gain `cal` and a clock in
  its prompt?
- **Q12. Gates.** Do zone-reading words sit under `--noio`?
- **Q13. Library.** `jiff`, `chrono` + `chrono-tz`, or another, measured
  for size, licence and agreement on the edge cases of Q6?
- **Q14. Business calendars.** In scope (working days, holidays as data
  the program supplies), or a later step?

## 8. What would make the work tractable

- **Milestone 1, no decisions about the calendar:** the instant as a
  number both ways (`time.ns`, `time.secs`, `time.from_secs`), a monotonic
  clock and `time.elapsed`, `sleep.ms`, and RFC 3339 format and parse in
  UTC. It makes TIME usable, needs only Q2–Q4 and Q9, and answers most
  scripts' needs.
- **Milestone 2:** fields in UTC, dates and exact arithmetic, the calendar
  questions of §4.5. Needs Q1, Q6 for days only, Q7.
- **Milestone 3:** zones and calendar arithmetic across DST. Needs Q5, Q6,
  Q12, Q13, and is where a library earns its place.
- **Milestone 4:** integration (Q11), `strftime`, durations as text,
  `cal.month` and `bundsh`'s `cal`.
- **Later:** business calendars (Q14).
