# RFC-0026: Time, dates and the calendar

- Status: **Accepted** (2026-12-19) by the repository owner ("record
  RFC-0026 as Accepted"), at revision 7, after five reviews and their
  amendments; drafted 2026-12-17. The owner's rulings are D313
  (Q1–Q14), D314 (T1–T17) and D315 (T18–T19). Q75's first half,
  whether CI has `America/New_York`, stays open and is answered by the
  work item that adds criterion 10's zone cases.
- Revision 7 answers `docs/rfc/reviews/RFC-0026-review-2026-12-19-r2.md`
  (N1–N3), from `jiff` 0.2.46's source: `"UTC"` is Bund2's own operand,
  any case, resolved without the database, because `jiff`'s empty
  database refuses it; §S6's host without `tzdata` corrected and Q75's
  second half answered; the process's `TZDIR` chooses the database,
  once; `"Etc/Unknown"` accepted and unlisted; criterion 10's `"LOCAL"`
  case pins only `no time zone`.
- Revision 6 answers `docs/rfc/reviews/RFC-0026-review-2026-12-19.md`
  (N1–N3, A1), taking its option A for N1, so no new ruling: T18's round
  trip holds except in a fold's second occurrence, where
  `time.from_fields.in.opts` with `"later"` restores it, measured and
  tested; zone names other than `"local"` are matched without regard to
  case and come back canonical; a `zone` of `"local"` is resolved where
  the MAP is read; criterion 7's bundle check is stated as a review.
- Revision 5 answers `docs/rfc/reviews/RFC-0026-review-2026-12-18-r3.md`
  (N1–N7, A1–A3, its §6) and records D315: `push` refuses a TIME in
  either place, recorded and preserved; `time.fields.in`'s `zone` names
  the zone, or gives the operand when it has no name **[T18]**; a set
  context clock wins over a set options clock **[T19]**; what
  `time.parse.rfc2822` accepts, measured; Bund2's container drop cited;
  `Clock` is `Eq`; `tz.list`'s contents measured; criterion 7's bundle
  check, criterion 10's child test placed in `bund2-cli`, and new cases.
- Revision 4 answers `docs/rfc/reviews/RFC-0026-review-2026-12-18-r2.md`
  (N1–N8, A1–A3, its §6): a TIME inside a LIST or MAP is dropped from
  the printed text, recorded and preserved, and research 09's "unprintable"
  in ERRATA; the clock is the context's if it has one, else the options';
  RFC 2822 settled by measurement, so M4 adds `time.rfc2822` and
  `time.parse.rfc2822` and the RFC adds fifty-seven words; `date.format`'s
  refusal is `jiff`'s; `time.from_fields` on a zoned MAP stated in its doc
  comment, no new choice; criterion 10's process-`TZ` case run in a child
  process; a bundle's `clock: None` written out; `time.mono`'s origin
  under a set clock; a fixed case for every word that had none.
- Revision 3 records D314's rulings on T1–T17, every one as recommended;
  no design text changes.
- Revision 2 answers `docs/rfc/reviews/RFC-0026-review-2026-12-18.md`
  (R1–R4, P1–P6, A1–A4, C1, C3 and its §6): `sleep.seconds` refuses a
  negative count already; the clock seam's crate, equality, constructor and
  reach; TIME against a non-TIME; every `as_text` caller; criterion 14
  made real; §S6 testable; the `.opts` refusal's shape put to the owner
  as **T17**; `jiff`'s zone constructors, leap second and span limits
  measured under the chosen features; research 09's "names the position"
  in ERRATA.
- Depends on: RFC-0001 (`BundValue`, `Payload::Time`), RFC-0004 (effects,
  `bund2 check`), RFC-0006 (`--noio`, §B3a's by-name lists), RFC-0007 (VMs
  on threads), RFC-0016 §S1 (the `.opts` convention), RFC-0025 (the VM's
  context and environment, `console.table`, `bundsh` stage B).
- Decisions consumed: D2 (the lazy stamp), D21 (no golden holds a
  Bund2-only word), D30 (hashing by content), D36 (errors are reported),
  D37 (no panic), D48 and D55 (`PROMOTABLE.txt`), D72 (Bund2's own words),
  D78 and D79 ("not a sandbox"), D103 (TIME does as little as the
  reference's), D106 and D109 (`sort` and `unique` over times), D112 (the
  input seam; §S8 says why the clock seam takes another shape), F103
  (`sleep.seconds`, as corrected 2026-10-07), F177 (TIME's equality
  and hash), D299 Z0 (extend, do not redefine), D301 Q7 (the per-VM
  environment) and Q9 (macOS and Linux).
- **Rulings: D313, Q1–Q14**, **RESOLVED** by the repository owner on
  2026-12-17, every question as recommended. Each dependent passage is
  marked **[Q*n*]**.
- **Rulings: D314, T1–T17**, **RESOLVED** by the repository owner on
  2026-12-18, every choice as recommended: the choices this draft made
  that D313 does not rule. Each dependent passage is marked **[T*n*]**;
  the table under Open questions records them.
- **Rulings: D315, T18–T19**, **RESOLVED** by the repository owner on
  2026-12-19, both as recommended: the two choices RFC-0026's third
  review found unruled.
- Reference SHA: `reference/Bund` 21b40b0213a7,
  `reference/rust_multistackvm` 4605832678d4, `reference/rust_dynamic`
  ceb27c96fa10, `reference/rust_multistack` 9a97675ee5d8
  (`reference/PINNED.txt`).
- Supersedes: nothing. Grounded on `docs/research/09-time-and-calendar.md`.

## Summary

Bund can read the clock and cannot do anything with the answer. A TIME
value can be made and compared, and cannot be printed, converted, added
to or subtracted, in the reference and so in Bund2 (D103). No word names a
date, a duration, a zone or a calendar. This RFC adds fifty-seven words, all
Bund2's own, in four milestones, without a new value type and without
changing any existing word's behaviour: TIME stays the instant and gains
conversions to and from numbers and text; a civil date or date-time is a
MAP; an exact duration is an INTEGER of nanoseconds; a calendar span is a
MAP **[Q1, Q7]**. Arithmetic is by words, never by `+` and `-` **[Q3]**.
Zones come from the system's database; every word works in UTC unless a
zone is named **[Q5]**. The calendar arithmetic is `jiff`'s, measured here
against the rules D313 Q6 chose **[Q13]**. An embedder can set the clock
**[Q10]**. `console.table` shows a TIME, and `bundsh` gains `cal`
**[Q11]**.

## Motivation

A program that deals with time reads a clock, names an instant in a form
people read, moves an instant by an amount, measures the distance between
two, and asks the calendar questions. Bund has the first, and stops there:

- `time.now println` is `PRINTLN returns: Can not convert Value from 13`,
  because `conv` has no arm for TIME and reaches its last
  (`reference/rust_dynamic/src/conv.rs:743`).
- `time.now convert.to_int` is the same refusal. Nothing turns a TIME back
  into a number: `cast_timestamp` exists
  (`reference/rust_dynamic/src/cast.rs:209-219`) and no word calls it.
- Two TIMEs cannot be subtracted: `numeric_op` reaches
  `Incompartible X argument for the math operations: 13`
  (`reference/rust_dynamic/src/math.rs:403`).
- The reference's value library can make a `chrono::DateTime<Utc>` of a
  TIME and measure `elapsed` (`reference/rust_dynamic/src/timestamp.rs:10-57`);
  no registered word calls either, only the crate's tests
  (`reference/rust_dynamic/tests/general-test.rs:38-44`).
- `sleep.seconds` waits whole seconds
  (`reference/Bund/src/stdlib/functions/system/sleep.rs:11-21`), so Bund2's
  own examples yield a thread with `0 sleep` and cannot back off for 50 ms
  (`bund_examples/threads_demo/stage.bund:51`).
- A TIME is unsigned nanoseconds since 1970 (`reference/rust_dynamic/src/types.rs:82`),
  so no instant before 1970 is one, and `-1 time.timestamp` wraps
  (`reference/rust_multistackvm/src/stdlib/time/timestamp.rs:18`, D103).

Research 09 §4 lists the gaps by kind; this RFC closes them.

## Current behaviour

This section is the preservation contract. Measurements are from
`target/debug/bund2` 0.63.0 on macOS, 2026-12-17.

### The reference

Four names and one method. A search of every string literal in the six
pinned crates for `time`, `date`, `clock`, `stamp`, `duration`, `epoch`,
`week`, `month`, `year`, `hour`, `minute`, `second` and `zone` finds these
and `times`, a loop (research 09 §2).

| Name | Source | Does |
|---|---|---|
| `time.now` | `reference/rust_multistackvm/src/stdlib/time/timestamp.rs:5-8`, registered `reference/rust_multistackvm/src/stdlib/time/timestamp.rs:35` | Pushes `Value::now()` (`reference/rust_dynamic/src/create_special.rs:133-144`): a TIME of nanoseconds since the Unix epoch, read by `timestamp_ns` (`reference/rust_dynamic/src/value.rs:11-13`), which unwraps a clock before the epoch. |
| `time.timestamp` | `reference/rust_multistackvm/src/stdlib/time/timestamp.rs:10-30`, registered `:36` | Pulls an INTEGER, pushes `Value::from_stamp(stamp as u128)` (`:18`); a negative integer wraps. Not an INTEGER: `TIME.TIMESTAMP return error: …` (`:21`). Shallow: `Stack is too shallow for inline time.timestamp` (`:12`). |
| `sleep.seconds` | `reference/Bund/src/stdlib/functions/system/sleep.rs:11-21`, registered `reference/Bund/src/stdlib/functions/system/sleep.rs:32` | Waits `Duration::new(n as u64, 0)` through `spin_sleep` (`:19`). F103. |
| `sleep` | `reference/Bund/src/stdlib/functions/create_aliases.rs:40` | Alias of `sleep.seconds`. |
| `.timestamp` | `reference/Bund/src/stdlib/functions/oop/base_classes.rs:20-27`, registered `reference/Bund/src/stdlib/functions/oop/base_classes.rs:92` | A base-class method: pushes the value's `stamp`, FLOAT milliseconds (`reference/rust_dynamic/src/value.rs:7-9`). Lazy in Bund2 (D2). |

**What a TIME does.** Type 13 (`reference/rust_dynamic/src/types.rs:28`),
`Val::Time(u128)` (`reference/rust_dynamic/src/types.rs:82`):

- equal to another TIME by count, and to anything else by identity
  (`reference/rust_dynamic/src/eq.rs:37-43`);
- ordered against another TIME by count
  (`reference/rust_dynamic/src/ord.rs:27-33`), and admitted by the
  comparison words beside the numbers
  (`reference/rust_multistackvm/src/stdlib/logic/logic_compare_fun.rs:17-20`);
  **against anything that is not a TIME, `<` answers `true` whichever
  operand the TIME is** (`reference/rust_dynamic/src/ord.rs:32`,
  `_ => return true`), and `==` answers `false` unless the two are one
  value (`reference/rust_dynamic/src/eq.rs:42`);
- not converted or printed (`reference/rust_dynamic/src/conv.rs:743`);
  `Display` falls back to a debug form
  (`reference/rust_dynamic/src/display.rs:6-11`);
- **dropped, without a word, from a LIST or MAP that is printed**: the
  LIST conversion skips an element whose own conversion fails
  (`reference/rust_dynamic/src/conv.rs:343-351`, `Err(_) => { continue; }`),
  and the MAP conversion does the same
  (`reference/rust_dynamic/src/conv.rs:639-648`). The container prints;
  the TIME is not in the text;
- **not put into a LIST by `push`**: `push` converts both its operands
  to LISTs (`reference/Bund/src/stdlib/functions/values/push.rs:34-45`),
  and a TIME has no conversion, so it is refused whichever operand it
  is. `+` appends one;
- not added to (`reference/rust_dynamic/src/math.rs:403`), except that
  `+` onto a LIST appends it, as it appends anything
  (`reference/rust_dynamic/src/math.rs:390-394`).

### Bund2

The same names, under D103 and F103:

- `time.now`, `time.timestamp` and `time.timestamp.` (`time_now` and
  `time_timestamp` in `crates/bund2-stdlib/src/host.rs`). `time.now`
  reports a clock before the epoch, `TIME.NOW returns: …`, where the
  reference aborts (D37).
- `sleep.seconds` and `sleep` (`sleep_seconds` in `host.rs`). A count the
  clock cannot hold is `SLEEP::SECONDS: the clock cannot wait <n>
  seconds` (F103 as corrected). **Every negative count is such a count**:
  the reference's `as u64` cast is kept, and the near-`u64::MAX` wait it
  makes cannot be added to the present (`Instant::checked_add`), so the
  wrap F103 first recorded is not observable — `-1 sleep.seconds` is
  `SLEEP::SECONDS: the clock cannot wait -1 seconds` (measured). It is in
  the audit's `ACTS_ON_HOST` (`crates/bund2-stdlib/src/lib.rs`).
- `Payload::Time(u128)`, a heap payload (`crates/bund2-value/src/lib.rs`);
  equality and hash by count (F177); `sort` and `unique` order and merge
  times (D106, D109); `conv_refusal` names TIME with PAIR, CINTEGER,
  CFLOAT and METRICS (`BundValue::conv_refusal`).
- `console.table` renders every cell through `as_text`
  (`crates/bund2-stdlib/src/console.rs`), which asks `conv_refusal` first,
  so a TIME cell is `CONSOLE.TABLE returns: Can not convert Value from 13`
  (`console_table` in `crates/bund2-stdlib/src/decor.rs`, MAP rows and
  LIST rows alike). `as_text`'s other callers are `print` and `println`
  (`console.rs`), `eprint` and `eprintln` and a third word in `decor.rs`,
  and one word each in `console_text.rs`, `console_effects.rs`,
  `convert.rs` and `library.rs`, and two in `singles.rs`; every one
  refuses a TIME the same way.
- **A TIME inside a LIST or MAP is dropped, not refused**, as in the
  reference: `as_text` refuses only a TIME it is given, and a container's
  text leaves out what it cannot convert. `BundValue::conv_refusal`
  (`crates/bund2-value/src/lib.rs`) is the test both use: its doc comment
  says a container "asks it of each member, and leaves out the ones it
  names". So `list time.now + println`
  prints `[]`, and a `console.table` cell that is a LIST holding a TIME
  draws as `[]` (measured below).
- An INTEGER is an `i64` (`BundValue::int`, `crates/bund2-value/src/lib.rs`),
  and a MAP a `BTreeMap` keyed by STRING (`Payload::Map`), so a MAP's keys
  are always in byte order. Every range in §S2 and §S3 follows from the
  first; every printed MAP in this RFC's tests is stable because of the
  second.

Measured:

| Program | Answer |
|---|---|
| `time.now type println` | `Time` |
| `time.now time.now < println` | `false` |
| `time.now println` | `PRINTLN returns: Can not convert Value from 13` |
| `time.now convert.to_int println` | `CONVERT.TO_INTEGER returned error: Can not convert Value from 13` |
| `time.now 1 + println` | `ADD returns error: Incompartible Y argument for the math operations` |
| `5 time.timestamp 7 time.timestamp - println` | `SUB returns error: Incompartible X argument for the math operations: 13` |
| `"x" .timestamp println` | `… Inline .timestamp not registered` (a method, not a word) |
| `time.now 5 < println` | `true` |
| `5 time.now < println` | `true` |
| `-1 sleep.seconds` | `SLEEP::SECONDS: the clock cannot wait -1 seconds` |
| `10 3 - println` | `-7` |
| `1 2 < println` | `false` |
| `list time.now + println` | `[]` |
| `dict "a" 1 set "t" time.now set println` | `{ a=1 :: }` |
| `list dict "a" 1 set "t" list time.now + set + console.table println` | a table whose `t` cell is `[]` |
| `list time.now push` | `PUSH casting of list returned: Can not convert Value from 13` |
| `time.now list push` | `PUSH casting of list returned: Can not convert Value from 13` |

The last five were measured 2026-12-18 and 2026-12-19.

**Other times Bund2 produces.** `fs.stat`'s `modified` is an INTEGER of
whole seconds, negative before the epoch (`fs_stat` in
`crates/bund2-stdlib/src/files.rs`). A METRICS value carries its stamp as a field (D2). Neither is a TIME.

**Every other read of the wall clock.** Besides `time_now`, shipped code
reads `SystemTime::now` in three places: `now_ms`, a value's lazy stamp
(D2), read by `.timestamp`; `now_ns`, read by `Metric::new` for a METRICS
sample's stamp (both in `crates/bund2-value/src/lib.rs`);
and `fs_touch`'s `set_modified` (`crates/bund2-stdlib/src/files.rs`).
§S8 says which the
clock seam reaches.

**The VM's context.** Every VM carries an `os::Context` with its
directory, environment, pipe bound and `nocolor`
(`crates/bund2-api/src/os.rs`, `Context`), read by `Vm::context`. A
`vm.spawn` child takes a clone of its parent's
(`spawn` in `crates/bund2-runtime/src/vms.rs`), and
`Runtime::with_options_and_context` keeps it but for `nocolor`, which it
overwrites from the options (`crates/bund2-runtime/src/lib.rs`). Every
runtime is built by `Runtime::with_options_and_threshold`, which writes
the options' `nocolor` into the new interpreter's context; `with_options`
delegates to it, and the CLI calls it directly
(`crates/bund2-cli/src/main.rs`). The debugger builds its child with
`with_options_and_context` (`crates/bund2-cli/src/debugger.rs`). A native
is a plain `fn` (`NativeFn`, `crates/bund2-api/src/lib.rs`), so state a
word needs at run time rides the context, as `pipe_bound` does.
`Context` derives `PartialEq` and `Eq` (`crates/bund2-api/src/os.rs`).
`HostOptions` is `Copy` and lives in the other crate,
`bund2-stdlib` (`crates/bund2-stdlib/src/host.rs`). Two shipped places
build one field by field: a bundle's run (`crates/bund2-cli/src/main.rs`),
written out with no `..Default` so that a new field is a compile error
until someone chooses what a bundle does with it (D78's floor), and
`vm.spawn`'s child (`spawn` in `crates/bund2-runtime/src/vms.rs`). The
CLI's own flags start from `HostOptions::default()` and set fields on it;
every other literal is in a test. `bund2-async`'s `Host::with_options` keeps one and hands it to every
VM it builds, through `vm_on_this_thread`
(`crates/bund2-async/src/host.rs`).

**The clock.** `time_now` reads `SystemTime`. On macOS the wall clock
reads whole microseconds: eight readings of
`SystemTime::now().duration_since(UNIX_EPOCH).as_nanos()` each ended in
`000` (measured 2026-12-17). Linux is not measured **[UNGROUNDED, Q76]**.

## Design

### S1. What this RFC adds, and the rule it keeps

**Fifty-seven words, all Bund2's own** (D72): eleven in M1, twenty-two in
M2, twelve in M3, twelve in M4. None of their names is in `bund2 words`
(1390 names on 0.63.0), whose only `time.` names are `time.now`,
`time.timestamp` and `time.timestamp.`, and which has no `date.`, `dur.`,
`tz.` or `cal.` name (measured 2026-12-17). Each new word, as RFC-0025
§S1 set out for its own:

- **has a fixed declared effect**; none runs a lambda, so none is opaque;
- **has no `.` workbench form**, as RFC-0025's words have none. RFC-0016's
  words, whose `.opts` suffix §S5 borrows, do have `.` forms (RFC-0016
  §S1, "Forms", after RFC-0015 §S3); this family follows RFC-0025 instead,
  because none of its operands is a series a program builds on the
  workbench;
- **is unit-tested on Linux in CI and on macOS on the owner's machine**,
  and its doc comment says where it was measured **[D301 Q9]**;
- **reports a failure as `<NAME> returns: <reason>`**, the name in
  capitals, and a stack too shallow for its effect as `Stack is too
  shallow for inline <NAME>`, checked before anything is pulled;
- **never panics** (D37);
- **is ungated**: `--noio`, `--noeval` and `--noexec` leave every one
  registered and working **[Q12]**.

No existing word is renamed, removed or given a new meaning **[Q2, Q3,
Z0]**, with the one exception D313 Q11 ruled: a TIME cell in
`console.table`, which today fails, is shown (§S9).

**Operands**: the first operand deepest, the last on top, as RFC-0015 §S3
and RFC-0016 §S1 read theirs. **A difference is the top minus the one
beneath**, as `-` is: the reference's `-` pulls the top first and the one
beneath second
(`reference/rust_multistackvm/src/stdlib/math/math_op.rs:40,45`) and
computes first minus second (`reference/rust_dynamic/src/math.rs:79`), so
`10 3 -` is −7 (measured). `start end time.diff` is the time from `start`
to `end` **[T1]**. `date.cmp`'s sign agrees with `<`, which also pulls the
top first and asks whether it is below the one beneath
(`reference/rust_multistackvm/src/stdlib/logic/logic_compare_fun.rs:158,164`,
`Ops::Le` at `:31-32`; `1 2 <` is `false`, measured).

**A TIME is not a number.** `time.ns` and its siblings answer INTEGERs, and
an INTEGER compared with a TIME answers `true` both ways (Current
behaviour). That stays (D103), and each word's doc comment that answers an
INTEGER from a TIME says to compare like with like.

### S2. The four kinds of value **[Q1, Q7, Q9]**

| Kind | Bund value | Range |
|---|---|---|
| **Instant** | TIME, unchanged: unsigned nanoseconds since 1970-01-01T00:00:00Z | 1970-01-01T00:00:00Z to 9999-12-30T22:00:00.999999999Z, `jiff`'s `Timestamp::MAX` (measured) |
| **Exact duration** | INTEGER nanoseconds, signed | ±(2⁶³−1) ns, about ±292 years |
| **Civil date, civil date-time** | MAP: `year` `month` `day`, and for a date-time `hour` `minute` `second` `nanosecond`, all INTEGERs | years −9999 to 9999, `jiff`'s `Date::MIN` and `Date::MAX` (measured) |
| **Calendar span** | MAP of INTEGERs under any of `years` `months` `weeks` `days` `hours` `minutes` `seconds` `milliseconds` `microseconds` `nanoseconds` | `jiff`'s per-unit `Span` limits: `years` ±19 998, `days` ±7 304 484, `hours` ±175 307 616, `nanoseconds` the whole `i64` (measured) |

**Reading a TIME.** Every new word that reads a TIME refuses one past
`Timestamp::MAX`: `<NAME> returns: the instant <n> ns is past
9999-12-30T22:00:00.999999999Z`. Only `time.timestamp`'s wrap of a
negative INTEGER makes one (D103).

**Making a TIME.** Every new word that answers a TIME refuses an instant
before the epoch, `<NAME> returns: <instant> is before
1970-01-01T00:00:00Z, which a TIME cannot hold`, and one past
`Timestamp::MAX` **[Q9]**. `time.timestamp` keeps its wrap.

**Reading a date MAP.** `year`, `month` and `day` must be present and
INTEGERs, and name a real date: `<NAME> returns: the date is <reason>`,
the reason `jiff`'s (`parameter 'day' for 2026-02 is invalid, must be in
range 1..=28`, measured). *(Dated note 2026-12-20, M2: `jiff`'s text quotes the values in backticks, ``parameter 'day' for `2026-02` is invalid, must be in range `1..=28` ``, which the code span above dropped.)* **Other keys are ignored**, so the MAP
`time.fields` answers can be passed to a date word **[T2]**. A date-time
MAP's `hour`, `minute`, `second` and `nanosecond` default to 0 when absent
**[T2]**.

**Reading a span MAP.** Every key must be one of the ten units, and every
value an INTEGER: `<NAME> returns: the span has an unknown key <k>`. A
value past its unit's limit is `<NAME> returns: the span is <reason>`, the
reason `jiff`'s (`parameter 'years' is not in the required range of
-19998..=19998`, measured). The empty MAP is the zero span. **A span whose units have different signs is
refused**, `<NAME> returns: the span mixes signs`. `jiff` would not refuse
it: a span of one month to which −1 day is set becomes `-P1M1D`, the month
silently negated (measured). So Bund2 checks before it builds **[T3]**.

**A zone operand** is a STRING: `"UTC"`; `"local"` (§S6); an IANA name
from the system database; or a POSIX `TZ` rule such as
`"EST5EDT,M3.2.0,M11.1.0"`, which `jiff` accepts (measured). An unknown
one is `<NAME> returns: no time zone <z>` **[Q5]**. **`"local"` is
Bund2's own word, matched exactly as written**; `"LOCAL"` is not it, and
goes to `jiff` like any other name. **`"UTC"` is Bund2's own too,
matched without regard to case**, and resolved to `jiff`'s
`TimeZone::UTC` without consulting the database: `jiff`'s own lookup
special-cases `UTC` only inside a database that exists
(`jiff-0.2.46/src/tz/db/zoneinfo/enabled.rs:98-100`), and with no
database it refuses every name, `UTC` included
(`jiff-0.2.46/src/tz/db/mod.rs:510-516`), so a host without one would
otherwise have no `"UTC"` (§S6). The words that work in UTC when no zone
is named build `TimeZone::UTC` directly and never look up a name.
**Every other operand goes to `jiff`, whose lookup ignores case**:
`"america/new_york"` is found, and its name comes back as
`America/New_York` (measured, `jiff` 0.2.46), which is the name
`time.fields.in`'s `zone` gives (§S5, T18); `"utc"`'s is `UTC`.
**`"Etc/Unknown"`, in any case, is accepted** where a database exists:
`jiff` maps it to its "unknown" zone
(`jiff-0.2.46/src/tz/db/mod.rs:861-863`), which behaves as UTC and is
named `Etc/Unknown`. It is not in `tz.list`. Bund2 lets it stand.

### S3. M1: the instant as a number, the clocks, RFC 3339 in UTC

| Word | Effect | Does |
|---|---|---|
| `time.ns` | 1 → 1 | TIME → INTEGER nanoseconds. A TIME past 2262-04-11T23:47:16.854775807Z (`i64::MAX` ns) is refused: `the instant is past what an INTEGER of nanoseconds holds`. |
| `time.ms` | 1 → 1 | TIME → INTEGER milliseconds, truncated. |
| `time.secs` | 1 → 1 | TIME → INTEGER seconds, truncated. |
| `time.from_ns` | 1 → 1 | INTEGER nanoseconds → TIME. Negative refused (§S2). |
| `time.from_ms` | 1 → 1 | INTEGER milliseconds → TIME. |
| `time.from_secs` | 1 → 1 | INTEGER seconds → TIME. `"f" fs.stat "modified" get time.from_secs` is the bridge from `fs.stat` **[Q11]**. |
| `time.mono` | 0 → 1 | INTEGER nanoseconds on a monotonic clock, from an origin fixed at the process's first reading. Not a TIME: it names no instant on the calendar, and it never steps backwards. **The origin is the process's**, shared by its VMs on every thread, so a reading means something to any VM of the same process, through the bus included, and nothing to another process: one sent elsewhere is a number with no origin. **Under a set clock (§S8) the origin is the embedder's**: `time.mono` answers `Clock.mono`, whatever that counts from. |
| `time.elapsed` | 1 → 1 | INTEGER from `time.mono` → INTEGER nanoseconds since it. `time.mono … time.elapsed` times a section. |
| `sleep.ms` | 1 → 0 | Waits INTEGER milliseconds through `spin_sleep`, as `sleep.seconds` does. **A negative count is refused**, `SLEEP.MS returns: the count is negative`, before anything else. `sleep.seconds` refuses one too, but only because the wrapped count overflows the clock, and in F103's text, which names the count as a wait (Current behaviour); `sleep.ms` names what is wrong instead and has no cast to wrap **[Q9]**. A positive count the clock cannot hold is `SLEEP.MS returns: the clock cannot wait <n> ms`, tested as `sleep.seconds` tests it. Joins `ACTS_ON_HOST`. *(Dated note 2026-12-19, M1, the owner's ruling: no INTEGER count reaches that refusal, so `sleep.ms` has no upper refusal; see criterion 6's note. The check stays as a guard.)* |
| `time.iso` | 1 → 1 | TIME → STRING, RFC 3339 in UTC: `2026-12-17T21:51:31.5Z`, the fraction's trailing zeros dropped and the fraction absent when zero (`jiff`'s `Timestamp` display, measured). Its doc comment says that a TIME inside a LIST or MAP is left out of that container's printed text (Current behaviour), and that `time.iso` is how to keep it; and that `push` refuses a TIME, so a LIST of instants is built with `+`. |
| `time.parse` | 1 → 1 | STRING → TIME. RFC 3339: `T`, `t` or a space between date and time, `Z`, `z` or a numeric offset, a fraction of up to nine digits, and an RFC 9557 `[zone]` annotation, which is read past (all measured with `jiff`). **An offset is required**: `2026-12-17T16:51:31` is refused, `failed to find offset component, which is required for parsing a timestamp` (measured) **[T4]**. **A leap second is read as the second before it**: `2016-12-31T23:59:60Z` is `2016-12-31T23:59:59Z` (measured, `jiff` 0.2.46 under §S10's features); a TIME has no leap seconds to hold one. |

**Why `time.mono` is an INTEGER.** A TIME compares with other TIMEs; a
monotonic reading compared with `time.now` would be meaningless, so it is
kept out of the type **[T5]**.

### S4. M2: dates, fields, exact arithmetic, the calendar questions

**Exact arithmetic on instants**, in UTC, no calendar:

| Word | Effect | Does |
|---|---|---|
| `time.add` | 2 → 1 | TIME, INTEGER ns → TIME. |
| `time.sub` | 2 → 1 | TIME, INTEGER ns → TIME. `i64::MIN` is refused, as it cannot be negated. |
| `time.diff` | 2 → 1 | TIME `a`, TIME `b` → INTEGER `b − a` nanoseconds **[T1]**. A difference past ±(2⁶³−1) is refused. |
| `time.trunc` | 2 → 1 | TIME, INTEGER increment ns (positive) → the largest multiple of the increment since the epoch not after it. `86400000000000 time.trunc` is the start of the UTC day. |
| `time.round` | 2 → 1 | As `time.trunc`, to the nearest multiple; a tie goes up **[T6]**. |

**Fields**, in UTC:

| Word | Effect | Does |
|---|---|---|
| `time.fields` | 1 → 1 | TIME → MAP `{year month day hour minute second nanosecond weekday yday offset zone}`: `weekday` 1 (Monday) to 7, ISO 8601; `yday` 1 to 366; `offset` 0, seconds east of UTC; `zone` `"UTC"` **[T7]**. |
| `time.from_fields` | 1 → 1 | Date-time MAP, read as UTC → TIME. **`offset` and `zone` are ignored** with every other extra key **[T2]**, so a MAP from `time.fields.in` (M3) gives the wrong instant here. `t "America/New_York" time.fields.in time.from_fields` is `t` minus five hours in New York's winter, the wall clock being five hours behind UTC: for `t` = 2026-12-17T21:51:31.5Z the MAP holds 16:51:31.5, read back as 2026-12-17T16:51:31.5Z. Within five hours of the epoch the result would precede it and is refused instead (instant 0's fields there are 1969-12-31 19:00, measured). The doc comment says so and names the right word, `time.from_fields.in` with the MAP's `zone`. |

**Civil dates**, no zone involved:

| Word | Effect | Does |
|---|---|---|
| `date.today` | 0 → 1 | Today's date in UTC, a date MAP **[Q5]**. `"local" date.today.in` (M3) is today where the program is. |
| `date.parse` | 1 → 1 | STRING `YYYY-MM-DD`, or ISO 8601's extended `±YYYYYY-MM-DD` → date MAP (`-000044-03-15` measured). *(Dated note 2026-12-20, M2: `jiff`'s own `Date` parser reads more than these two shapes, `2026-12-17T10:00`, the basic `20261217` and `2026-12-17[UTC]` among them (measured, `jiff` 0.2.46), so Bund2 checks the shape first and refuses any other, `the text <s> is not YYYY-MM-DD or ±YYYYYY-MM-DD`, as D313 Q8's strict parsing asks.)* |
| `date.iso` | 1 → 1 | Date MAP → STRING, extended form outside years 0 to 9999. |
| `date.add` | 2 → 1 | Date MAP, span MAP → date MAP. **At a month end the day clamps**: 2026-01-31 + 1 month is 2026-02-28, 2024-02-29 + 1 year is 2025-02-28 (measured) **[Q6]**. A span with any non-zero unit below a day is refused: `date.add takes years, months, weeks and days` **[T8]**. |
| `date.diff` | 2 → 1 | Date `a`, date `b` → span MAP `{years months days}` from `a` to `b`, every key present **[T1, T9]**. 1960-05-03 to 2026-12-17 is `{years 66 months 7 days 14}` (`P66Y7M14D`, measured). |
| `date.days` | 2 → 1 | Date `a`, date `b` → INTEGER days `b − a`. |
| `date.cmp` | 2 → 1 | Date `a`, date `b` → INTEGER −1, 0 or 1, the sign of `b − a` **[T1]**. Dates are MAPs, which `<` does not order. |
| `date.weekday` | 1 → 1 | Date MAP → INTEGER 1 (Monday) to 7 (ISO 8601). 2026-12-17 is 4, a Thursday (measured). |
| `date.yday` | 1 → 1 | Date MAP → INTEGER 1 to 366. 2026-12-17 is 351 (measured). |
| `date.isoweek` | 1 → 1 | Date MAP → MAP `{year week weekday}`, ISO 8601 week date. 2026-12-31 is `{year 2026 week 53 weekday 4}` (`2026-W53-4`, measured). |
| `date.is_leap` | 1 → 1 | INTEGER year → BOOL. |
| `date.days_in_month` | 2 → 1 | INTEGER year, INTEGER month → INTEGER **[T10]**. |
| `date.start_of` | 2 → 1 | Date MAP, unit STRING `"week"`, `"month"` or `"year"` → date MAP. **A week starts on Monday** (ISO 8601) **[T11]**. |
| `date.end_of` | 2 → 1 | As `date.start_of`, the last day. |
| `date.range` | 3 → 1 | Date `start`, date `end`, span `step` → LIST of dates. **Element *n* is `start + n·step`**, not the previous element plus `step`, so 2026-01-31 by one month gives 01-31, 02-28, 03-31 and does not drift to the 28th **[T12]**. Ends at the last element not after `end`. A step that is not positive is refused. *(Dated note 2026-12-20, M2: so is a step with a unit below a day, in `date.add`'s text, `date.range takes years, months, weeks and days`. `jiff` adds such a unit to a date by dropping it, 2026-01-31 plus five hours being 2026-01-31 (measured), so a step of `{hours 5}` would repeat dates; T8's reason holds for the step as for `date.add`'s span.)* **The LIST is bounded by the VM's pipe bound** (`pipe.bound`, RFC-0025 §S5): `the range has more than <b> dates` **[T13]**. The default bound, `DEFAULT_PIPE_BOUND` (`crates/bund2-api/src/os.rs`), is 1 048 576, sized for a pipe stage's bytes, so a range may hold a million date MAPs before it is refused; that is accepted. |

### S5. M3: zones, and calendar arithmetic across DST **[Q5, Q6]**

| Word | Effect | Does |
|---|---|---|
| `tz.local` | 0 → 1 | The name of the local zone, a STRING (§S6). |
| `tz.list` | 0 → 1 | LIST of the names `jiff` finds in the system database, sorted by Bund2: `jiff` does not answer them in order (measured). 599 on the owner's macOS (measured, under §S10's features too). They hold no `posix/` or `right/` names, and they do hold the database's own `Factory` and `posixrules` (measured 2026-12-19); Bund2 lists what the database holds and filters nothing. The count is the host's and changes with the OS and its `tzdata`; no test pins it. |
| `tz.offset` | 2 → 1 | TIME, zone → INTEGER seconds east of UTC at that instant. |
| `time.fields.in` | 2 → 1 | TIME, zone → `time.fields`'s MAP in that zone, `offset` filled. **`zone` names the zone**: its IANA name when it has one, `"local"` resolving to a named zone included; otherwise the operand as given, so a POSIX rule gives the rule, `"local"` resolving to a rule in `TZ` gives that rule, and `"local"` resolving to a TZif with no name gives `"local"`. `time.from_fields.in` with the MAP's `zone` gives the instant back **[T18]**, **except in the second occurrence of a wall time that occurs twice**: `time.from_fields.in` ignores the MAP's `offset` (T2) and resolves a fold "compatible", the first occurrence. Measured in New York: `2026-11-01T06:30:00Z` has fields 01:30 −05:00, the second 01:30; `time.from_fields.in` gives `2026-11-01T05:30:00Z`, an hour early, and `time.from_fields.in.opts` with `{disambiguation "later"}` gives the instant back. The doc comment says so: when the MAP's `offset` is the fold's later one, pass `"later"`. **A `zone` of `"local"` is resolved where the MAP is read**, not where it was made: in a VM whose `TZ` differs, after `env.set "TZ"`, or across the bus, it names another zone, and the doc comment says so, as §S3 says of `time.mono`. An IANA name and a POSIX rule carry their meaning with them. `jiff` gives a POSIX zone no name (`iana_name()` is `None`, measured), so Bund2 keeps the operand. |
| `time.from_fields.in` | 2 → 1 | Date-time MAP, zone → TIME. A time in a gap or fold is resolved **"compatible"** **[Q6]**. |
| `time.from_fields.in.opts` | 3 → 1 | As `time.from_fields.in`, an options MAP on top (RFC-0016 §S1): `disambiguation` is `"compatible"`, `"earlier"`, `"later"` or `"reject"`. An unknown key, or a value that is not one of the four, is refused naming the key: `<NAME> returns: unknown option <k>` and `<NAME> returns: option disambiguation must be "compatible", "earlier", "later" or "reject"` **[T17]**. |
| `time.iso.in` | 2 → 1 | TIME, zone → STRING, RFC 3339 with the zone's offset: `1969-12-31T19:00:00-05:00` in New York for instant 0 (measured), no `[zone]` annotation **[T14]**. |
| `date.today.in` | 1 → 1 | Zone → today's date there. |
| `time.add.in` | 3 → 1 | TIME, span MAP, zone → TIME. Calendar units move the wall clock in the zone, exact units move the instant: across New York's spring change, noon + 1 day is noon the next day, 23 hours later, and noon + 24 hours is 13:00 (measured). A result in a gap or fold is resolved "compatible". |
| `time.add.in.opts` | 4 → 1 | As `time.add.in`, with `time.from_fields.in.opts`'s options. |
| `time.diff.in` | 3 → 1 | TIME `a`, TIME `b`, zone → span MAP from `a` to `b` in that zone, every unit from `years` to `nanoseconds` present **[T1, T9]**. |
| `time.start_of.in` | 3 → 1 | TIME, unit `"day"`, `"week"`, `"month"` or `"year"`, zone → TIME of that period's first instant in the zone. A day whose midnight falls in a gap starts at the first instant that exists. |

**"Compatible", measured on `jiff` 0.2.46, America/New_York, 2026:**

| Wall time | compatible | earlier | later | reject |
|---|---|---|---|---|
| 03-08 02:30, a gap | 03:30 −04:00 | 01:30 −05:00 | 03:30 −04:00 | refused: `falls into a gap between offsets -05 and -04` |
| 11-01 01:30, a fold | 01:30 −04:00 | 01:30 −04:00 | 01:30 −05:00 | refused: `falls into a fold between offsets -04 and -05` |

So "compatible" moves a gap's time later by the gap and takes a fold's
first occurrence, as D313 Q6 described.

### S6. Which zone is "local" **[Q5]**

1. **The VM's `TZ`**, read from its context (`env.get`'s source,
   RFC-0025 §S2), not the process's: a program that runs
   `"TZ" "Asia/Tokyo" env.set` sees Tokyo, and a VM with `TZ` unset by
   `env.unset` does not fall back to the process's `TZ`. A leading `:` is
   dropped. The value is an IANA name or a POSIX rule (§S2).
2. **Otherwise `/etc/localtime`.** If it is a link into a `zoneinfo`
   directory, the zone is the name below it; otherwise its contents are
   read as a TZif file, and the zone has no name.
3. **Otherwise the word fails**: `<NAME> returns: no local time zone: TZ
   is not set and /etc/localtime cannot be read`. It does not fall back
   to UTC: a wrong local time that looks right is worse than a refusal
   **[T15]**.

`tz.local` answers the name, or `TZ`'s value as set; a zone with no name
is `TZ.LOCAL returns: the local time zone has no name`, while `"local"`
as an operand still works.

**How the zone is built.** `jiff`'s own `TimeZone::system()` reads the
*process's* `TZ` and caches what it finds, so Bund2 does not call it; it
would break step 1. Bund2 builds the zone itself from `jiff`'s
constructors, each measured available under §S10's features
(`default-features = false`, `std`, `tz-system`, `tzdb-zoneinfo`):
`TimeZone::get` for an IANA name (`America/New_York` found), the POSIX
constructor `TimeZone::posix` for a rule (`EST5EDT,M3.2.0,M11.1.0`
accepted), and `TimeZone::tzif` for `/etc/localtime`'s bytes (accepted).
`jiff`'s database handle and its cache are the process's, shared by VMs
on every thread; a `tzdata` update during a run may or may not be seen.
**The database is chosen by the process's `TZDIR`, once.** `jiff` reads
`TZDIR` from the process's environment and tries that directory first
(`jiff-0.2.46/src/tz/db/zoneinfo/enabled.rs:43-56`), and `db()` builds
the database once for the process (`jiff-0.2.46/src/tz/db/mod.rs:34`).
So the process's `TZDIR` at the first zone lookup decides the database
for every VM, and `"TZDIR" … env.set` in a VM changes nothing. It is the
one place a process variable, not the VM's, decides what a word here
answers; `tz.list`'s doc comment says so.

**How it is tested.** The lookup is a function of two inputs, the VM's
`TZ` and the path to read, and the word passes `/etc/localtime`. Its unit
tests give it scratch files: a link into a `zoneinfo` directory (step 2,
named), a copied TZif file (step 2, no name, and `tz.local`'s refusal),
and a path that does not exist (step 3's refusal) **[T15]**. No test
depends on the host's own zone.

**The database is the system's** (`/usr/share/zoneinfo`; `jiff`'s
`tzdb-zoneinfo`). `jiff` bundles a database only on Windows and wasm
(`[target.'cfg(any(windows, target_family = "wasm"))'.dependencies.jiff-tzdb-platform]`
in its `Cargo.toml`, read 2026-12-17), so on macOS and Linux nothing is
bundled **[Q5 A]**. **A host without a zone database** (none of
`/usr/share/zoneinfo`, `/usr/share/lib/zoneinfo` and `/etc/zoneinfo`,
`jiff-0.2.46/src/tz/db/zoneinfo/enabled.rs:25-26`, and no concatenated
file) gets `jiff`'s empty database
(`jiff-0.2.46/src/tz/db/mod.rs:296-339`), which refuses every name
(`:510-516`). There Bund2 has `"UTC"` (its own, above), POSIX rules
(`TimeZone::posix` needs no database), `"local"` only through a rule in
`TZ` or a readable `/etc/localtime`, and no IANA names; `tz.list` is
empty. This answers Q75's second half from `jiff`'s source; its first,
whether CI's runner has `America/New_York`, stays open.

**Reading the database is reading files**, and no word here is gated
**[Q12]**. RFC-0006 §B3a's list of ungated names gains all fifty-seven on
acceptance. (Its `--noio` paragraph names `sleep.seconds` only as the
history of its own rewrite of 2026-10-08, so it needs no `sleep.ms`; the
review's P5 is answered by reading it.) D78's "not a sandbox", which D79
repeats, covers it: under `--noio` a program can still learn which zones
the host has.

### S7. M4: formats, durations as text, the calendar

| Word | Effect | Does |
|---|---|---|
| `time.format` | 2 → 1 | TIME, pattern STRING → STRING in UTC, `strftime` directives as `jiff::fmt::strtime` defines them: `%Y-%m-%d %H:%M:%S %a %b` gives `2026-12-17 21:51:31 Thu Dec` (measured). English names only **[Q8]**. |
| `time.format.in` | 3 → 1 | TIME, pattern, zone → STRING. |
| `time.parse.format` | 2 → 1 | STRING, pattern → TIME. **The text must carry an offset** (`%z`, `%:z`): without one, `offset required to parse timestamp` (measured) **[T4]**. |
| `date.format` | 2 → 1 | Date MAP, pattern → STRING. A directive below a day is refused, and **the refusal is `jiff`'s own**: `"%Y %H"` gives `strftime formatting failed: %H failed: requires time to format` (measured 2026-12-18), so Bund2 adds no check. `%d %b %Y` gives `17 Dec 2026` for 2026-12-17 (measured). |
| `date.parse.format` | 2 → 1 | STRING, pattern → date MAP. |
| `dur.parse` | 1 → 1 | STRING → INTEGER nanoseconds. Accepts `jiff`'s friendly form (`90s`, `1h30m`, `1h 30m`) and ISO 8601 (`PT1H30M`), both measured. **Days and longer are refused**, being calendar units: `parsing calendar units (days in this case) in this context is not supported` (measured) **[Q7]**. |
| `dur.span` | 1 → 1 | STRING → span MAP. Accepts calendar units: `P1Y2M3DT4H` (measured). |
| `dur.format` | 1 → 1 | INTEGER nanoseconds or span MAP → STRING, friendly: `1h 30m`, `1y 2mo 3d 4h` (measured) **[T16]**. |
| `dur.iso` | 1 → 1 | INTEGER nanoseconds or span MAP → STRING, ISO 8601: `PT1H30M`, `P1Y2M3DT4H` (measured) **[T16]**. |
| `cal.month` | 2 → 1 | INTEGER year, INTEGER month → LIST of weeks, each a LIST of seven INTEGERs, Monday first, 0 for a day outside the month **[T11]**. |
| `time.rfc2822` | 1 → 1 | TIME → STRING, RFC 2822 in UTC, through `jiff::fmt::rfc2822`: `Thu, 17 Dec 2026 21:51:31 +0000` (measured). The format has no fraction, so a sub-second part is dropped. The instant is written as a UTC zoned time, giving `+0000`; `jiff`'s printer for a bare timestamp writes `-0000`, RFC 2822's "offset unknown" (measured), which Bund2 does not use. |
| `time.parse.rfc2822` | 1 → 1 | STRING → TIME, through `jiff::fmt::rfc2822::parse`. Measured, `jiff` 0.2.46: a weekday or none; a trailing comment such as `(UTC)`; the zones `GMT`, `UT` and `Z` as +00:00, `EST` as −05:00 and `PDT` as −07:00; a two-digit year (`26` is 2026); lower-case names; a time without seconds (`21:51` is `21:51:00`). **Two forms read an unknown offset as UTC without a word**: `-0000`, RFC 2822's "offset unknown", and a one-letter military zone such as `A`; the doc comment says so. A date before 1970 is refused (§S2). |

**RFC 2822, settled by measurement** **[Q8]**. Revision 3 left it to M4
whether `time.format`'s pattern `%a, %d %b %Y %H:%M:%S %z` serves, and
promised two words if `strtime` could not read every RFC 2822 form. It
cannot. With that pattern, `strtime` refuses three forms RFC 2822 allows
(measured, `jiff` 0.2.46 under §S10's features, 2026-12-18):

- `GMT` as the zone: `%z failed: … expected + or - sign`;
- no weekday: `%a failed: expected to find weekday abbreviation`;
- a trailing comment `(UTC)`: the input `remains unparsed`.

`jiff::fmt::rfc2822::parse` reads all three. So M4 adds `time.rfc2822`
and `time.parse.rfc2822`, and the RFC adds fifty-seven words. The pattern
still works for writing, and `time.format.in` with it writes RFC 2822 in
any zone; a `time.rfc2822.in` is left out (§S11). **Both parsers refuse a
weekday that contradicts the date**: `Wed, 17 Dec 2026 21:51:31 +0000` is refused
by `rfc2822` with ``found parsed weekday of `Wednesday`, but parsed
datetime has weekday `Thursday` `` and by `strtime` with ``parsed weekday
`Wednesday` does not match weekday `Thursday` from parsed date``
(measured).

**Strict parsing.** Every parse is `jiff`'s, which accepts exactly its
grammar and fails on anything else. **`jiff`'s refusals name the field or
the byte, not a position**: `failed to parse two digit integer as month:
parameter 'month' is not in the required range of 1..=12`, `expected to
match literal byte '-' from format string, but found byte 'x' in input`
(both measured). The refusal is `<NAME> returns: <text>: <jiff's reason>`.
D313 Q8 asked for "the position"; **D314 T4 rules that the field or
byte stands for it**, and Bund2 computes no offset. Research 09 §4 listed a refusal naming the position as something
the set needs; the measurement contradicts its assumption that a library
gives one, and `docs/research/ERRATA.md` records it.

### S8. The clock seam **[Q10]**

```rust
/// A clock the embedder supplies (RFC-0026 §S8).
#[derive(Debug, Clone, Copy)]
pub struct Clock {
    /// Nanoseconds since the Unix epoch, as `time.now` reads them.
    pub wall: fn() -> u128,
    /// Nanoseconds on a clock that never steps backwards.
    pub mono: fn() -> u128,
}
```

- **`Clock` lives in `bund2-api`'s `os` module**, beside `Context`, which
  holds it; `bund2-stdlib`'s `HostOptions` names it from there.
- `HostOptions` gains `pub clock: Option<Clock>`, `None` by default.
  `HostOptions` stays `Copy`: a `fn` pointer is `Copy`.
- `os::Context` gains `pub clock: Option<Clock>`.
  `Runtime::with_options_and_threshold`, which every constructor goes
  through, sets it from the options where it writes `nocolor`.
  **`Runtime::with_options_and_context` takes the context's clock if it
  has one, else the options'**: `clock: context.clock.or(opts.clock)`.
  So a `vm.spawn` child, whose options are rebuilt from constants with
  `clock: None` (`spawn` in `vms.rs`), keeps its parent's clock, and so
  does the debugger's child; and an embedder that sets
  `HostOptions.clock` and passes a context with none, such as a fresh
  `Context::inherited()`, keeps its own. Keeping the context's
  unconditionally would lose the second. **When both are set, the
  context's wins** **[T19]**: a `vm.spawn` child and the debugger's child
  must keep their parent's clock whatever options they are built with.
  No new `vm.spawn` instance is needed.
- **Every shipped `HostOptions` literal names `clock`.** A bundle's run
  writes `clock: None` at its exhaustive literal (Current behaviour): a
  bundle has no embedder, so it runs on the real clock, and D78's floor
  is kept by choosing, not by `..Default`. `vm.spawn`'s literal writes
  `clock: None`, which the rule above makes right. `bund2-async`'s `Host`
  hands its options to every VM it builds, so an async host's clock
  reaches each of its VMs; that is intended, and its doc comment says so.
- **`Clock`'s equality is written by hand.** `Context` derives `PartialEq`,
  and a derived `PartialEq` over `fn` pointers draws rustc's
  `unpredictable_function_pointer_comparisons` warning (measured on the
  toolchain, 1.95.0), which criterion 16's `-D warnings` makes an error.
  `Clock`'s `eq` compares both pointers with `std::ptr::fn_addr_eq`, the
  form the lint asks for, and `impl Eq for Clock {}` sits beside it,
  since `Context` derives `Eq` as well. Its doc comment says what the
  lint says: two clocks equal by address are the same functions, and two
  unequal ones may still be.
- `time.now`, `date.today`, `date.today.in`, `time.mono` and
  `time.elapsed` read the context's clock when it is set. **With it unset,
  `time.now` is exactly today's word.** `sleep.seconds` and `sleep.ms`
  sleep on the real clock.
- **What the seam does not reach.** A value's lazy stamp (D2, `now_ms`),
  a METRICS sample's stamp (`Metric::new`, `now_ns`) and `fs.touch`'s
  modification time keep the real clock. `bund2-value` builds values with
  no VM in reach, and a file's time is the file system's. So under a set
  clock, `time.now` and `.timestamp` or a METRICS `ts` can disagree; the
  seam is for the words this RFC adds and `time.now`, and its doc comment
  says so.
- **A `Clock` carries no state.** `fn() -> u128` captures nothing, so a
  test clock that advances keeps its state in a `static`, and two
  runtimes in one process with different clocks need different
  functions. Enough for criterion 7 and for an embedder's fixed or
  replayed clock; a closure-shaped seam is left until an embedder needs
  one.
- **Why not D112's shape.** D112's input seam is a `Vm` method answered by
  an implementor the interpreter holds beside its reporter, because a
  read has a caller to answer and a TUI to serve. A clock has neither: it
  is two numbers, needed in children the options cannot reach. Riding the
  context, as `pipe_bound` and `nocolor` do, carries it into `vm.spawn`
  children with no new `Vm` method.
- No command-line flag **[Q10]**.

### S9. Integration **[Q11]**

- **`console.table`** renders a TIME cell as `time.iso` does. `as_text`
  is unchanged, so every other caller named in Current behaviour still
  refuses a TIME **[Q2]**: `console.table` asks for a TIME before calling
  it. **Only a cell that is itself a TIME is shown.** A cell that is a
  LIST or MAP holding a TIME still goes through `as_text`, and its TIMEs
  are still left out, as `[]` (Current behaviour); reaching inside a
  container would change what every container prints.
- **`bundsh` stage B** gains `cal`, `cal YYYY MM`, printing `cal.month`
  under a header of the month's English name and year, Monday first;
  plain `cal` is this month in the local zone, through
  `"local" date.today.in`. `MANUAL_B.md` and the README's list of commands
  gain it. The test runs `cal 2026 12` only, which no clock or zone moves.
- **`fs.stat`** is unchanged; `time.from_secs` reads its `modified`.
- **`ts.*`, JSON and the bus** are unchanged. A TIME crosses the bus
  already (D103).

### S10. The library **[Q13]**

`jiff` 0.2.46, measured 2026-12-17 in a scratch crate outside the
repository:

- **Licence** `Unlicense OR MIT`; `deny.toml` allows MIT.
- **Size**: a stripped release probe using parsing, `strftime`, RFC 2822,
  spans and zones is 810 688 bytes, against 341 712 for a stripped program
  reading `SystemTime` alone, so about 469 KB. The release `bund2` is
  23 054 448 bytes. With exactly the features chosen below, a stripped
  probe doing the same and more (zones by name, POSIX rules, TZif, the
  database listing, `strftime`, RFC 2822, friendly spans) is 757 920
  bytes, about 416 KB over the `SystemTime` program (measured
  2026-12-18). M1 measures the real cost in `bund2`.
- **MSRV**: `jiff` 0.2.46 declares `rust-version = "1.70"`; the workspace
  builds on 1.95.0 (`rust-toolchain.toml`).
- **Target-only dependencies**: `jiff-tzdb-platform`, and through it
  `jiff-tzdb`, will be in `Cargo.lock`, which resolves every target, and
  so in `cargo deny`'s view, since `deny.toml` sets no `targets`. Both
  are `Unlicense OR MIT` (their `Cargo.toml`s, read in the local
  registry), which `deny.toml` allows. Neither is built on macOS or
  Linux.
- **The Q6 edge cases**: month-end clamping, a day across DST, and all
  four disambiguations, as §S4 and §S5's tables record.
- **Features**: `default-features = false`, with `std`, `tz-system` and
  `tzdb-zoneinfo`; M1 adds any further feature a criterion needs and
  says why. Pinned `=0.2.46`, as SMYSL and `glob` are pinned.
- `chrono` 0.4.45 is in `Cargo.lock` through `prqlc`. It is not used:
  it has no zone database without `chrono-tz`, which compiles one in,
  against Q5 A.

### S11. Not in this RFC

- **Business calendars** (D313 Q14): `docs/plan.md`.
- **A time index for `ts.*`**, TIME in JSON, a TIME key in `fs.stat`
  (D313 Q11 C).
- **Locale names** for months and weekdays (D313 Q8).
- **New value types** (D313 Q1 B). If MAPs prove too loose, a later RFC
  may add them; no name here would change.
- **Words the families leave out, deliberately.** No UTC `time.start_of`
  (`time.trunc` by a day's nanoseconds is the start of a UTC day, and a
  UTC week, month or year is `"UTC" time.start_of.in`); no
  `time.end_of.in` (a period's end is the next period's start, which
  `time.add.in` reaches); no `time.sub.in` (`time.add.in` takes a span
  whose units are all negative, which §S2 allows); no `time.rfc2822.in`
  (`time.format.in` with §S7's pattern writes it in any zone). Each can be
  added later without changing a word here.

## Preservation analysis

| Behaviour | Disposition |
|---|---|
| `time.now`: a TIME of wall-clock nanoseconds | **Preserved exactly** with the clock seam unset, as every CLI run has it. An embedder that sets `HostOptions.clock` chooses another clock (§S8). |
| `time.timestamp`: the `as u128` wrap, its three texts | **Preserved exactly** **[Q9]**. |
| `sleep.seconds`, `sleep`: whole seconds; every negative count, and every count the clock cannot hold, refused in F103's corrected text | **Preserved exactly**. `sleep.ms` is new and refuses a negative count in its own text. |
| `.timestamp`, D2's lazy stamp | **Preserved exactly**, on the real clock even when the seam is set (§S8). |
| TIME's equality, ordering, hash, `sort`, `unique` | **Preserved exactly**. |
| TIME against a non-TIME: `<` `true` both ways, `==` by identity | **Preserved exactly** (D103); the INTEGER-answering words' doc comments warn (§S1). |
| `conv` refusing TIME: every `as_text` caller named in Current behaviour but `console.table`, and `convert.*` | **Preserved exactly** **[Q2]**. |
| A LIST or MAP holding a TIME printing without it (`[]`, `{ a=1 :: }`), by every `as_text` caller, `console.table`'s cells that are containers included | **Preserved exactly** (D103): the container conversion is the reference's, and changing it would move every container's text. `time.iso`'s doc comment names the loss (§S3). |
| `numeric_op` refusing TIME; `+` appending one to a LIST | **Preserved exactly** **[Q3]**. |
| `push` refusing a TIME, in either operand | **Preserved exactly** (D103); `time.iso`'s doc comment names `+` (§S3). |
| `console.table` refusing a TIME cell | **Deliberately changed**: shown as RFC 3339 **[Q11]**. A Bund2 word (RFC-0025), so no reference behaviour moves; D313 Q11 is the sign-off. |
| `fs.stat`, `fs.touch`, `ts.*`, METRICS stamps, the bus | **Preserved exactly**; `fs.touch` and METRICS stamps stay on the real clock under a set seam (§S8). |
| `os::Context`'s equality | **Extended**: a `clock` field compared by `fn` address (§S8); two contexts with no clock compare as today. |
| `HostOptions`' struct literals | **Extended**: each shipped literal names `clock: None` (§S8); a bundle runs on the real clock. |
| `bundsh` stage B's commands | **Extended**: `cal` added; nothing else changes. |
| `bund2 words` | **Extended** by exactly the fifty-seven names. |
| `conform`, `coverage` | **Unchanged**: no reference word is touched, and Bund2-only words enter neither (D72, D21). |

## Alternatives considered

- **New DATE, DURATION and ZONED types** (D313 Q1 B). Cleanest for a
  user, and `<` would order two dates. Rejected for now: every new tag
  reaches `BundValue`, `conv`'s tables, JSON, the wire (D88),
  `debug.display_stack`, `sort`, `unique`, D30's hash, the JIT's guards
  and the checker. MAPs cost none of that, and the names here survive a
  later move to types.
- **Printing and adding TIMEs through `conv` and `numeric_op`** (Q2 B, Q3
  B). Shorter programs, at the price of D103's measured refusals.
- **`chrono` with `chrono-tz`** (Q13 B). Already half in the lock; but
  `chrono-tz` compiles a database in, against Q5 A. Its behaviour on Q6's
  edge cases was not measured.
- **Writing the calendar by hand** (Q13 C). Zone rules and month-end
  semantics are a known source of defects; the measured library behaviour
  is the specification's check.
- **A signed TIME** (Q9 B). Would change `time.timestamp`'s wrap. Dates
  before 1970 are civil MAPs instead.
- **`time.mono` answering a TIME.** Rejected (§S3, T5).

## Acceptance criteria

Criteria marked *(per milestone)* are checked at every milestone, over
the words added so far. In an operand or an answer, `{ … }` is a MAP and
`[ … ]` a LIST, as value notation, not Bund source.

1. **Numbers unchanged** *(per milestone)*. `cargo xtask conform` reads
   143/159, CEILING 143/159; `cargo xtask coverage` reads `IMPLEMENTED`
   597/602 and `COVERAGE` 577/602.
2. **Names and effects** *(per milestone)*. `bund2 words` gains exactly
   the milestone's names: 11 after M1, 33 after M2, 45 after M3, 57 after
   M4. A unit test asserts
   each declared effect against §S3–§S7's tables. A sweep runs each word
   that consumes `n ≥ 1` with `n − 1` values and asserts `Stack is too
   shallow for inline <NAME>` and an unchanged depth. `bund2 check`
   accepts a program that uses each of the milestone's words once with
   the right operands.
3. **Ungated** *(per milestone)*. A registry sweep under `--noio`,
   `--noeval` and `--noexec`, each alone, finds every new word registered
   as its real native, not a stub **[Q12]**.
4. **Preserved words** *(per milestone)*. Unit tests pin, unchanged:
   `time.timestamp`'s wrap of −1 and its three texts; `sleep.seconds`'s
   refusal of `-1` and of the largest positive count, in F103's text;
   `time.now println`, `time.now convert.to_int` and `time.now 1 +`
   refusing with the texts in "Current behaviour"; `time.now 5 <` and
   `5 time.now <` both `true`; `list time.now + println` printing `[]`
   and `dict "a" 1 set "t" time.now set println` printing `{ a=1 :: }`;
   `list time.now push` and `time.now list push` refusing with the text
   in "Current behaviour".
5. **Round trips** (M1). For instants 0, 1, 10⁹−1 and 1 797 544 291 500
   000 000: `time.from_ns time.ns` and `time.iso time.parse` are the
   identity; `time.from_secs time.secs` is the identity on whole seconds.
   `Timestamp::MAX`, which no INTEGER reaches, starts from text:
   `"9999-12-30T22:00:00.999999999Z" time.parse time.iso` gives the text
   back, and `time.ns` refuses it as past what an INTEGER holds. −1 is
   refused by `time.from_ns`, `time.from_ms` and `time.from_secs`.
   For 1 797 544 291 500 000 000, `time.ms` is 1 797 544 291 500 and
   `time.secs` 1 797 544 291; `1797544291500 time.from_ms` is that
   instant; instant 1 999 999 `time.ms` is 1, truncated (all measured,
   `jiff` 0.2.46).
   `"2026-12-17T16:51:31" time.parse` is refused naming the missing
   offset. `"2016-12-31T23:59:60Z" time.parse time.iso` is
   `2016-12-31T23:59:59Z`.
6. **The clocks** (M1). `time.mono` never decreases over 10 000 readings;
   `time.mono 10 sleep.ms time.elapsed` is at least 10 000 000; `-1
   sleep.ms` is refused and returns at once; the largest INTEGER is
   refused by `sleep.ms` as a count the clock cannot hold.
   *(Dated note 2026-12-19, M1. The last clause was wrong, and the owner
   ruled that `sleep.ms` has no upper refusal. `sleep.seconds`'s largest
   count is refused because 2⁶³ seconds overflows `Instant`; 2⁶³
   milliseconds is about 292 million years, which `Instant` holds:
   `Instant::now().checked_add(Duration::from_millis(i64::MAX as u64))`
   is `Some` on macOS and the seconds form `None` (measured). Linux's
   `Instant` has the same signed-seconds layout, so the same is expected
   there, not measured. Every non-negative count therefore waits, and M1's
   first test of the clause slept until it was stopped. The check stays in
   `sleep.ms` as a guard for a narrower `Instant`; the test asserts instead
   that the largest count is a wait `Instant` holds.)*
7. **The clock seam** (M1, M2, M3). With `HostOptions.clock` set to a
   fixed wall of 1 797 544 291 500 000 000 ns: `time.now time.ns` answers
   it; `date.today date.iso` answers `2026-12-17`; a `vm.spawn` child's
   `time.now` answers it; the debugger's child, built through
   `with_options_and_context`, keeps it; a runtime built by
   `with_options_and_context` from those options and
   `Context::inherited()`, which has no clock, answers it too (§S8's
   rule); a context whose clock is set wins over options with another
   **[T19]**. Nothing can set a bundle's clock, so its check is the
   literal: the bundle's `HostOptions` in `crates/bund2-cli/src/main.rs`
   names `clock: None`. **That is checked once, by review of M1's diff,
   not by a test**: the literal is exhaustive, so it cannot compile
   without naming `clock`, and nothing can set a bundle's clock at run
   time, so no test could observe a wrong value beyond what the run
   below sees. One bundle run's `time.now` is within a second of
   `SystemTime::now`. With it unset, `time.now` is
   within a second of `SystemTime::now`. Two `Context`s with the same
   `Clock` compare equal, and the crate builds under criterion 16's
   clippy with no `unpredictable_function_pointer_comparisons` warning.
8. **Exact arithmetic** (M2). Instant 0 `5 time.add` is instant 5;
   instant 5 `5 time.sub` is instant 0, and `6 time.sub` is refused below
   the epoch; `time.add` past `Timestamp::MAX` is refused; instants 0 and
   5 `time.diff` is 5, and reversed −5; instant 0 and the instant from
   text `2262-04-12T00:00:00Z` `time.diff` is refused past 2⁶³−1;
   1 797 544 291 500 000 000 `86400000000000 time.trunc` is the TIME of
   `2026-12-17T00:00:00Z`; instant 15 `10 time.round` is 20 (the tie up,
   **[T6]**) and instant 14 is 10; `0 time.trunc` is refused.
   `time.fields` of 1 797 544 291 500 000 000 is `{day 17 hour 21 minute
   51 month 12 nanosecond 500000000 offset 0 second 31 weekday 4 yday 351
   year 2026 zone "UTC"}`, and `time.from_fields` of that MAP is the
   instant back; of `{year 2026 month 12 day 17}` it is
   `2026-12-17T00:00:00Z`, the absent time fields 0 **[T2]**.
9. **The calendar** (M2). Fixed cases, each measured on `jiff` 0.2.46 in
   §S4: 2026-01-31 + `{months 1}` is 2026-02-28; 2024-02-29 + `{years 1}`
   is 2025-02-28; 1960-05-03 to 2026-12-17 is `{years 66 months 7 days
   14}`; 2026-12-17 has weekday 4 and yday 351; 2026-12-31 is ISO week
   `{year 2026 week 53 weekday 4}`; `-000044-03-15` parses and prints
   back; 2026-02-30 is refused; a span `{months 1 days -1}` is refused as
   mixing signs; `date.range` from 2026-01-31 to 2026-04-30 by `{months
   1}` is 01-31, 02-28, 03-31, 04-30; a range over the pipe bound is
   refused, and so is a step `{days 0}` or `{days -1}`; `date.start_of`
   and `date.end_of` of 2026-12-17 by `"week"` are 12-14 and 12-20, by
   `"month"` 12-01 and 12-31, by `"year"` 01-01 and 12-31; a span
   `{years 19999}` is refused past its limit. `date.days` from 1960-05-03
   to 2026-12-17 is 24 334, and reversed −24 334; `date.cmp` of 2026-12-16
   and 2026-12-17 is 1, reversed −1, and of a date with itself 0 **[T1]**;
   `date.is_leap` is `true` for 2024 and 2000 and `false` for 1900 and
   2026; `2026 2 date.days_in_month` is 28 and `2024 2` is 29 (all
   measured, `jiff` 0.2.46).
10. **Zones** (M3). With the VM's `TZ` set to `America/New_York` by
    `env.set`: §S5's gap and fold table, all four disambiguations through
    `time.from_fields.in.opts`; noon on 2026-03-07 `{days 1}
    time.add.in` is noon on 03-08, and `{hours 24}` is 13:00;
    `tz.offset` at instant 0 is −18000; `time.iso.in` at instant 0 is
    `1969-12-31T19:00:00-05:00`; `time.fields.in` at instant 0 is
    `{day 31 hour 19 minute 0 month 12 nanosecond 0 offset -18000 second
    0 weekday 3 yday 365 year 1969 zone "America/New_York"}`, and
    `time.from_fields` of that MAP is refused as before the epoch (§S4),
    while `time.from_fields.in` of it with its `zone` is instant 0;
    `time.fields.in` at instant 0 in `"EST5EDT,M3.2.0,M11.1.0"` has
    `offset` −18000 and `zone` that rule, and `time.from_fields.in` of it
    with its `zone` is instant 0 **[T18]**;
    `time.diff.in` from noon on 03-07 to noon on 03-08 is `{days 1}` with
    every other unit 0, though 23 hours pass **[T9]**; 02:30 on 03-07
    `{days 1}` `time.add.in.opts` lands in the gap and gives 03:30 −04:00
    under `"compatible"` and `"later"`, 01:30 −05:00 under `"earlier"`,
    and a refusal under `"reject"` (all measured, `jiff` 0.2.46);
    `"local" date.today.in` follows the VM's `TZ`; `"Mars/Olympus"` is
    refused. **The process's `TZ` is never set in a test**: the
    workspace is edition 2024, where `std::env::set_var` is `unsafe` and
    races with parallel tests. So "after `env.unset`, `/etc/localtime`,
    not the process's `TZ`" is checked by running the `bund2` binary as a
    child with `TZ=Asia/Tokyo` in its environment, from `bund2-cli`'s
    integration tests, the one place `CARGO_BIN_EXE_bund2` is defined. It
    rests on RFC-0025 §S2: a VM whose environment is `Inherited` reads the
    process's, and `env.unset` copies it once into `Owned` and edits the
    copy. In the child, `tz.local` answers
    `Asia/Tokyo`, and after `"TZ" env.unset` it answers what §S6's lookup
    gives for no `TZ` and `/etc/localtime`, computed by the test, or the
    same refusal;
    `time.from_fields.in.opts` refuses an unknown key and an unknown
    `disambiguation` in §S5's texts **[T17]**; `time.start_of.in` of noon
    on 2026-03-08 by `"day"` is midnight −05:00 in New York and, where
    midnight falls in the gap, `2026-03-08T01:00:00-04:00` in
    `America/Havana` (both measured, `jiff` 0.2.46); `tz.list` is sorted and
    holds `America/New_York` and `UTC`. **The fold's second occurrence**
    (§S5, T18): `2026-11-01T06:30:00Z` `"America/New_York"`
    `time.fields.in` has `hour` 1, `minute` 30 and `offset` −18000;
    `time.from_fields.in` of it with its `zone` is `2026-11-01T05:30:00Z`;
    `time.from_fields.in.opts` with `{disambiguation "later"}` is
    `2026-11-01T06:30:00Z` (all measured). **Case**: instant 0
    `"america/new_york"` `time.fields.in` has `zone`
    `"America/New_York"`, and `"LOCAL"` is refused, the test pinning
    `no time zone` and not `jiff`'s reason after it, which differs on a
    host with no database. **`"UTC"` without the database**: Bund2's
    zone function takes the database as an input, as §S6's lookup takes
    its path, and a unit test gives it `jiff`'s empty database,
    `TimeZoneDatabase::none()`: `"UTC"`, `"utc"` and `"Utc"` each resolve
    to `TimeZone::UTC`, a POSIX rule resolves, and `"America/New_York"`
    is refused. §S6's lookup, given scratch
    files: a link into a `zoneinfo` directory names its zone; a copied
    TZif file has no name, and `tz.local` refuses it; a missing path is
    step 3's refusal **[T15]**. Run on macOS and in CI on Linux (Q75); if
    Q75 finds the runner without `America/New_York`, the zone cases run on
    macOS only and M3's commit says so.
11. **Formats** (M4). `time.format` with `%Y-%m-%d %H:%M:%S %a %b` gives
    `2026-12-17 21:51:31 Thu Dec` for 1 797 544 291 500 000 000;
    `time.parse.format` without an offset is refused; `dur.parse` of
    `90s`, `1h30m` and `PT1H30M`; `"1d" dur.parse` refused; `dur.span`
    of `P1Y2M3DT4H`; `dur.format` and `dur.iso` of 5 400 000 000 000 and
    of that span; `time.format.in` of instant 0 with
    `%Y-%m-%d %H:%M:%S %z` and `"America/New_York"` is
    `1969-12-31 19:00:00 -0500`; `date.format` of 2026-12-17 with
    `%d %b %Y` is `17 Dec 2026`, `"17 Dec 2026" "%d %b %Y"
    date.parse.format` is that date back, and `date.format` with `%Y %H`
    is refused in `jiff`'s text (§S7). **RFC 2822**: `time.rfc2822` of
    1 797 544 291 500 000 000 is `Thu, 17 Dec 2026 21:51:31 +0000`, the
    fraction dropped; `time.parse.rfc2822` reads that text,
    `17 Dec 2026 21:51:31 GMT` and `Thu, 17 Dec 2026 21:51:31 +0000 (UTC)`
    as 1 797 544 291 000 000 000, `Thu, 17 Dec 2026 21:51:31 EST` as
    18 000 s later, and `Thu, 17 Dec 2026 21:51:31 -0000` as
    1 797 544 291 000 000 000, UTC; `Wed, 17 Dec 1969 21:51:31 +0000` is
    refused as before the epoch (§S2); `time.format` with §S7's pattern gives
    the same text as `time.rfc2822`. **Strict parsing**: a weekday that
    contradicts the date, `Wed, 17 Dec 2026 21:51:31 +0000`, is refused
    by `time.parse.rfc2822` and by `time.parse.format` with §S7's
    pattern (all measured, `jiff` 0.2.46).
12. **`cal`** (M4). `2026 12 cal.month` is five weeks, the first `[ 0 1 2
    3 4 5 6 ]` (2026-12-01 is a Tuesday); `bundsh` stage B's test runs
    `cal 2026 12` and compares its output in `expected_b.txt`.
13. **`console.table`** (M4). A table holding a TIME cell, in a MAP row
    and in a LIST row, draws it as `time.iso` does. A sweep over every
    other `as_text` caller named in Current behaviour finds each still
    refusing a TIME with `Can not convert Value from 13`. A cell that is a
    LIST holding a TIME still draws as `[]` (Preservation analysis).
    *(Dated note 2026-12-21, M4. Current behaviour's list of `as_text`
    callers names the words that ask `BundValue::conv_refusal`. Only
    `print`, `println`, `eprint`, `eprintln` and `console.table` call
    `as_text`; `console.text`, `spinner.text`, `convert.to_string`,
    `string.upper` and `display` ask `conv_refusal` themselves. The sweep
    covers all nine, and each still refuses a TIME. One of the two words
    in `singles.rs` is `len`, which does not refuse: a value
    `conv_refusal` names has length 1 (F171), and `time.now len` is 1,
    unchanged and pinned beside the sweep. §S7's parse refusal,
    `<NAME> returns: <text>: <jiff's reason>`, is read with `<text>` as
    the operand quoted: `TIME.PARSE.FORMAT returns: "2026-12-17
    21:51:31": offset required to parse timestamp`.)*
14. **The library** (M1). `jiff` is pinned `=0.2.46` with the features
    §S10 names; `cargo deny check` passes with `jiff-tzdb-platform` and
    `jiff-tzdb` in the lock; `cargo tree --target all -i jiff-tzdb-platform`
    shows it reached only through `jiff`'s `cfg(any(windows, target_family
    = "wasm"))` edge, and `cargo tree -e normal -i jiff-tzdb-platform`
    on macOS and on Linux finds nothing; the release binary's growth is
    stated in M1's commit.
    *(Dated note 2026-12-19, M1. `jiff-tzdb-platform` and `jiff-tzdb` are
    not in the lock at all: `jiff` declares the first optional
    (`jiff-0.2.46/Cargo.toml:245-247`), enabled only by its
    `tzdb-bundle-platform` feature (`:126-129`), a default feature that
    §S10's `default-features = false` turns off. So both `cargo tree -i
    jiff-tzdb-platform` checks answer that no package matches, which
    meets the criterion's aim more strongly than its text, and `cargo deny
    check` passes with the lock as it is. The lock gained `jiff`,
    `jiff-core` and `jiff-static`.)*
15. **`PROMOTABLE.txt`** *(per milestone)*. Regenerated through
    `BUND2_UPDATE_PROMOTABLE`. `sleep.ms` joins `ACTS_ON_HOST`. A word
    that fails on a host without a local zone (`tz.local`) joins
    `HOST_DECIDED` if CI's runner is such a host.
16. **Clean** *(per milestone)*. `cargo fmt --all -- --check`,
    `cargo xtask cite`, `cargo xtask lint` and `cargo clippy --workspace
    --all-features --all-targets -- -D warnings` pass; no `panic!`,
    `unwrap`, `expect` or `unreachable!` in shipped code (D37).
17. **Amendments on acceptance.** RFC-0006 §B3a's ungated list gains the
    fifty-seven names, `time.rfc2822` and `time.parse.rfc2822` among them; Q75 and Q76 are answered or carried.
18. **Release notes** (M4). `docs/release_notes/<version>.md` lists the
    words by milestone, the clock seam for embedders, and `console.table`'s
    change.

## Implementation plan

| Milestone | Words | Also |
|---|---|---|
| M1 | 11: §S3 | `jiff` added (§S10); the clock seam (§S8); a new module, `time`, in `bund2-stdlib` |
| M2 | 22: §S4 | — |
| M3 | 12: §S5 | §S6's local zone |
| M4 | 12: §S7 | `console.table` (§S9), `bundsh` `cal`, release notes |

## Open questions

**Author's choices, ruled by D314** (2026-12-18, T1–T17) **and D315**
(2026-12-19, T18–T19), every one as recommended. The table keeps the
alternatives for the record.

| | Choice | Ruled (D314, D315) | Alternative |
|---|---|---|---|
| **T1** | Order of a difference | `a b time.diff` is `b − a`, as `-` is top minus beneath; `date.days`, `date.diff`, `time.diff.in` and `date.cmp` follow | `a − b`, reading left to right |
| **T2** | Loose date MAPs | Other keys ignored, so `time.fields`'s MAP feeds date words; absent time fields are 0 | Refuse unknown keys |
| **T3** | Mixed-sign spans | Refused, because `jiff` silently negates the whole span (measured) | Normalise them by hand |
| **T4** | Parsing | An offset required for an instant (`time.parse`, `time.parse.format`); `jiff`'s refusals, which name the field or byte, stand for D313 Q8's "position" | A byte offset computed by Bund2; a missing offset read as UTC |
| **T5** | `time.mono`'s answer | INTEGER, not TIME | TIME |
| **T6** | `time.round`'s tie | Up | To even |
| **T7** | `time.fields`'s keys | `year month day hour minute second nanosecond weekday yday offset zone` | Fewer; or `isoweek` too |
| **T8** | `date.add` and units below a day | Refused | Whole days of hours accepted |
| **T9** | Span answers | Every unit key present, zeros included | Zero keys omitted |
| **T10** | `date.days_in_month`'s operands | Two INTEGERs | A date MAP |
| **T11** | First day of the week | Monday (ISO 8601), in `date.start_of` and `cal.month` | Sunday; or an option |
| **T12** | `date.range`'s steps | `start + n·step`, no drift | Each from the previous |
| **T13** | `date.range`'s bound | The VM's pipe bound | Its own bound |
| **T14** | `time.iso.in`'s form | RFC 3339 with the offset, no `[zone]` | RFC 9557 with `[zone]` |
| **T15** | No local zone found | Refuse | Fall back to UTC |
| **T16** | `dur.format` and `dur.iso` operands | INTEGER or span MAP, by type | Separate words for each |
| **T17** | The `.opts` words' refusals | RFC-0016 §S1's options MAP (STRING keys, an unknown key refused naming it), refused in this RFC's `<NAME> returns: <reason>` shape, as RFC-0025's words refuse; RFC-0016's E-codes are RFC-0015's statistical family's, and this family has none | E101, as RFC-0016's `.opts` words refuse |
| **T18** | `time.fields.in`'s `zone` | The zone's IANA name when it has one, else the operand as given, so the MAP's `zone` gets the instant back | The operand always; the key absent for an unnamed zone |
| **T19** | Two set clocks | The context's wins; the options' only when the context has none | The options' wins |

**Not grounded** (`docs/registers/open-questions.md`):

- **Q75** — Does the Linux CI runner have `/usr/share/zoneinfo` with
  `America/New_York`? §S6 and criterion 10. Its second half, what a host
  without `tzdata` has, is answered from `jiff`'s source (§S6,
  revision 7).
- **Q76** — What resolution does Linux's wall clock read? §"The clock"
  states macOS's (microseconds, measured).
