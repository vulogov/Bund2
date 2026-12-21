//! **RFC-0026 M1 to M4: the instant as a number, the clocks, RFC 3339 in
//! UTC (§S3); exact arithmetic, fields, civil dates and the calendar
//! questions (§S4); zones, and calendar arithmetic across DST (§S5, §S6);
//! formats, durations as text and the calendar (§S7)** — D313, D314, D315.
//!
//! A TIME stays what it is, unsigned nanoseconds since the Unix epoch
//! (`Payload::Time`), and gains conversions (D313 Q1 C). These words turn it
//! into INTEGERs and RFC 3339 text and back, read a monotonic clock, and wait
//! in milliseconds. The calendar is `jiff`'s, pinned `=0.2.46` (§S10).
//!
//! **A TIME is not a number.** An INTEGER compared with a TIME answers `true`
//! both ways (D103), so the words that answer an INTEGER from a TIME say to
//! compare like with like.
//!
//! **The two ends of a TIME** (§S2). A word that reads one refuses an
//! instant past `jiff`'s `Timestamp::MAX`, 9999-12-30T22:00:00.999999999Z,
//! which only `time.timestamp`'s wrap of a negative INTEGER makes. A word
//! that makes one refuses an instant before the epoch, which a TIME cannot
//! hold, and one past `Timestamp::MAX`.
//!
//! **The clock seam** (§S8). `time.now`, `date.today`, `date.today.in`,
//! `time.mono` and `time.elapsed` read
//! the VM's [`bund2_api::os::Clock`] when the embedder set one, and the real
//! clocks otherwise. `sleep.ms` always waits on the real clock.
//!
//! Each word is Bund2's own (D72), has no `.` form, checks a shallow stack
//! before it pulls, reports a failure as `<NAME> returns: <reason>`, and is
//! registered under every flag (D313 Q12). Measured on macOS with `jiff`
//! 0.2.46; CI runs the same tests on Linux (D301 Q9).

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::sync::OnceLock;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use bund2_api::{Error, Registry, StackEffect, Vm, WordKind};
use bund2_value::BundValue;
use jiff::civil::{Date, DateTime};
use jiff::fmt::{rfc2822, strtime};
use jiff::tz::{Disambiguation, TimeZone, TimeZoneDatabase};
use jiff::{SignedDuration, Span, Timestamp, Unit};

use crate::os::{fail, shallow};
use crate::pull::operand;

/// Nanoseconds in a millisecond and in a second.
const MS: i128 = 1_000_000;
const SEC: i128 = 1_000_000_000;

/// **The wall clock in nanoseconds since the epoch**: the VM's clock when the
/// embedder set one, else `SystemTime`. A real clock before the epoch is
/// `<word> returns: <reason>`, where the reference aborts (D37).
pub(crate) fn wall_ns(vm: &dyn Vm, word: &str) -> Result<u128, Error> {
    if let Some(clock) = vm.context().clock {
        return Ok((clock.wall)());
    }
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .map_err(|e| fail(word, e))
}

/// **The monotonic reading in nanoseconds**: the embedder's `Clock.mono` as
/// it is, or the time since the process's first reading of `Instant`, an
/// origin shared by every VM of the process on every thread.
fn mono_ns(vm: &dyn Vm, word: &str) -> Result<i64, Error> {
    let ns = match vm.context().clock {
        Some(clock) => (clock.mono)(),
        None => {
            static ORIGIN: OnceLock<Instant> = OnceLock::new();
            let origin = *ORIGIN.get_or_init(Instant::now);
            Instant::now().duration_since(origin).as_nanos()
        }
    };
    i64::try_from(ns).map_err(|_| {
        fail(
            word,
            format!("the monotonic clock reads {ns} ns, past what an INTEGER holds"),
        )
    })
}

/// Operand `n`, which must be a TIME no later than `Timestamp::MAX` (§S2).
fn instant(vm: &mut dyn Vm, word: &str, n: usize) -> Result<Timestamp, Error> {
    let v = operand(vm, word, n)?;
    let at = v.as_time().ok_or_else(|| {
        fail(
            word,
            format!(
                "the instant is {}, not a TIME",
                v.type_name().to_uppercase()
            ),
        )
    })?;
    timestamp(word, at)
}

/// A TIME's count as a `jiff` instant, refusing one past `Timestamp::MAX`
/// (§S2).
fn timestamp(word: &str, at: u128) -> Result<Timestamp, Error> {
    i128::try_from(at)
        .ok()
        .and_then(|ns| Timestamp::from_nanosecond(ns).ok())
        .ok_or_else(|| {
            fail(
                word,
                format!("the instant {at} ns is past {}", Timestamp::MAX),
            )
        })
}

/// **A TIME's text as `time.iso` writes it**, for `console.table`'s cells
/// (§S9); `word` names the asker in a refusal.
pub(crate) fn iso_text(word: &str, at: u128) -> Result<String, Error> {
    Ok(timestamp(word, at)?.to_string())
}

/// Operand `n`, which must be an INTEGER; `what` names it in the refusal.
fn integer(vm: &mut dyn Vm, word: &str, n: usize, what: &str) -> Result<i64, Error> {
    let v = operand(vm, word, n)?;
    v.as_int().ok_or_else(|| {
        fail(
            word,
            format!(
                "the {what} is {}, not an INTEGER",
                v.type_name().to_uppercase()
            ),
        )
    })
}

/// **A TIME from nanoseconds since the epoch**, refusing an instant before
/// the epoch or past `Timestamp::MAX` (§S2, Q9).
fn make(word: &str, ns: i128) -> Result<BundValue, Error> {
    if ns < 0 {
        let shown =
            Timestamp::from_nanosecond(ns).map_or_else(|_| format!("{ns} ns"), |t| t.to_string());
        return Err(fail(
            word,
            format!("{shown} is before 1970-01-01T00:00:00Z, which a TIME cannot hold"),
        ));
    }
    if Timestamp::from_nanosecond(ns).is_err() {
        return Err(fail(
            word,
            format!("the instant {ns} ns is past {}", Timestamp::MAX),
        ));
    }
    let at = u128::try_from(ns)
        .map_err(|_| Error::internal(format!("{word}: {ns} ns was checked non-negative")))?;
    Ok(BundValue::time(at))
}

/// `time.ns` — TIME → INTEGER nanoseconds since the epoch (§S3).
///
/// An INTEGER holds nanoseconds to 2262-04-11T23:47:16.854775807Z; a later
/// TIME is `TIME.NS returns: the instant is past what an INTEGER of
/// nanoseconds holds`. The answer is a number, not a TIME: compare it with
/// INTEGERs, since an INTEGER and a TIME are each `<` the other (D103).
fn time_ns(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "TIME.NS";
    shallow(vm, W, 1)?;
    let t = instant(vm, W, 1)?;
    let ns = i64::try_from(t.as_nanosecond()).map_err(|_| {
        fail(
            W,
            "the instant is past what an INTEGER of nanoseconds holds",
        )
    })?;
    vm.push(BundValue::int(ns));
    Ok(())
}

/// TIME → INTEGER whole `unit`s since the epoch, truncated.
fn whole(vm: &mut dyn Vm, word: &str, unit: i128) -> Result<(), Error> {
    shallow(vm, word, 1)?;
    let t = instant(vm, word, 1)?;
    let n = i64::try_from(t.as_nanosecond() / unit)
        .map_err(|_| Error::internal(format!("{word}: an instant before 10000 fits an INTEGER")))?;
    vm.push(BundValue::int(n));
    Ok(())
}

/// `time.ms` — TIME → INTEGER milliseconds since the epoch, truncated
/// (§S3). A number, not a TIME: compare like with like (D103).
fn time_ms(vm: &mut dyn Vm) -> Result<(), Error> {
    whole(vm, "TIME.MS", MS)
}

/// `time.secs` — TIME → INTEGER seconds since the epoch, truncated (§S3). A
/// number, not a TIME: compare like with like (D103).
fn time_secs(vm: &mut dyn Vm) -> Result<(), Error> {
    whole(vm, "TIME.SECS", SEC)
}

/// INTEGER `unit`s since the epoch → TIME.
fn from(vm: &mut dyn Vm, word: &str, unit: i128) -> Result<(), Error> {
    shallow(vm, word, 1)?;
    let n = integer(vm, word, 1, "count")?;
    let t = make(word, i128::from(n) * unit)?;
    vm.push(t);
    Ok(())
}

/// `time.from_ns` — INTEGER nanoseconds since the epoch → TIME (§S3). A
/// negative count is before the epoch and refused (§S2).
fn time_from_ns(vm: &mut dyn Vm) -> Result<(), Error> {
    from(vm, "TIME.FROM_NS", 1)
}

/// `time.from_ms` — INTEGER milliseconds since the epoch → TIME (§S3).
fn time_from_ms(vm: &mut dyn Vm) -> Result<(), Error> {
    from(vm, "TIME.FROM_MS", MS)
}

/// `time.from_secs` — INTEGER seconds since the epoch → TIME (§S3).
/// `"f" fs.stat "modified" get time.from_secs` is the bridge from `fs.stat`,
/// whose `modified` is whole seconds (D313 Q11).
fn time_from_secs(vm: &mut dyn Vm) -> Result<(), Error> {
    from(vm, "TIME.FROM_SECS", SEC)
}

/// `time.mono` — INTEGER nanoseconds on a monotonic clock (§S3, T5).
///
/// **Not a TIME**: it names no instant on the calendar, and it never steps
/// backwards. The origin is the process's first reading, shared by its VMs
/// on every thread, so a reading means something to any VM of the same
/// process, through the bus included, and nothing to another process. Under
/// a clock the embedder set (§S8) it answers `Clock.mono`, whatever that
/// counts from.
fn time_mono(vm: &mut dyn Vm) -> Result<(), Error> {
    let ns = mono_ns(vm, "TIME.MONO")?;
    vm.push(BundValue::int(ns));
    Ok(())
}

/// `time.elapsed` — INTEGER from `time.mono` → INTEGER nanoseconds since it
/// (§S3). `time.mono … time.elapsed` times a section.
fn time_elapsed(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "TIME.ELAPSED";
    shallow(vm, W, 1)?;
    let start = integer(vm, W, 1, "start")?;
    let now = mono_ns(vm, W)?;
    let d = now
        .checked_sub(start)
        .ok_or_else(|| fail(W, format!("{now} - {start} is past what an INTEGER holds")))?;
    vm.push(BundValue::int(d));
    Ok(())
}

/// `sleep.ms` — wait INTEGER milliseconds, through `spin_sleep` as
/// `sleep.seconds` waits (§S3).
///
/// **A negative count is refused**, `SLEEP.MS returns: the count is
/// negative`, before anything else: there is no cast to wrap it, as
/// `sleep.seconds`'s `as u64` does (Q9). **There is no upper refusal**
/// (RFC-0026's dated note of 2026-12-19 on criterion 6): the largest INTEGER
/// of milliseconds is about 292 million years, which `Instant` holds on macOS
/// (measured) and, by the same signed-seconds layout, on Linux, so every
/// non-negative count waits. A count the clock could not hold would be
/// `SLEEP.MS returns: the clock cannot wait <n> ms`; that check stays as a
/// guard for a platform whose `Instant` is narrower. It waits on the real
/// clock even when the embedder set one (§S8).
fn sleep_ms(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "SLEEP.MS";
    shallow(vm, W, 1)?;
    let n = integer(vm, W, 1, "count")?;
    let ms = u64::try_from(n).map_err(|_| fail(W, "the count is negative"))?;
    let wait = Duration::from_millis(ms);
    if Instant::now().checked_add(wait).is_none() {
        return Err(fail(W, format!("the clock cannot wait {n} ms")));
    }
    spin_sleep::sleep(wait);
    Ok(())
}

/// `time.iso` — TIME → STRING, RFC 3339 in UTC (§S3):
/// `2026-12-17T21:51:31.5Z`, the fraction's trailing zeros dropped and the
/// fraction absent when zero.
///
/// **A TIME inside a LIST or MAP is left out of that container's printed
/// text**, as the reference's conversion skips it (D103): `list time.now +
/// println` prints `[]`. `time.iso` is how to keep it. And `push` refuses a
/// TIME in either operand, so a LIST of instants is built with `+`.
fn time_iso(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "TIME.ISO";
    shallow(vm, W, 1)?;
    let t = instant(vm, W, 1)?;
    vm.push(BundValue::str(t.to_string()));
    Ok(())
}

/// `time.parse` — STRING, RFC 3339 → TIME (§S3).
///
/// `T`, `t` or a space between date and time; `Z`, `z` or a numeric offset;
/// a fraction of up to nine digits; an RFC 9557 `[zone]` annotation, read
/// past. **An offset is required** (T4): without one the refusal is
/// `jiff`'s, which names the missing component. **A leap second is read as
/// the second before it**: `2016-12-31T23:59:60Z` is
/// `2016-12-31T23:59:59Z`, since a TIME has no leap seconds to hold one. An
/// instant before the epoch is refused (§S2).
fn time_parse(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "TIME.PARSE";
    shallow(vm, W, 1)?;
    let v = operand(vm, W, 1)?;
    let s = v.as_str().ok_or_else(|| {
        fail(
            W,
            format!("the text is {}, not a STRING", v.type_name().to_uppercase()),
        )
    })?;
    let t: Timestamp = s.parse().map_err(|e| fail(W, e))?;
    let t = make(W, t.as_nanosecond())?;
    vm.push(t);
    Ok(())
}

// **M2 (§S4): exact arithmetic, fields, civil dates, the calendar
// questions.** A civil date is a MAP `{year month day}` and a calendar span
// a MAP of INTEGER units (§S2, D313 Q1 C, Q7 C); an exact duration is
// INTEGER nanoseconds.

/// The operand's type, as a refusal names it.
fn kind(v: &BundValue) -> String {
    v.type_name().to_uppercase()
}

/// Operand `n`, which must be a MAP; `what` names it in the refusal.
fn map_operand(
    vm: &mut dyn Vm,
    word: &str,
    n: usize,
    what: &str,
) -> Result<BTreeMap<String, BundValue>, Error> {
    let v = operand(vm, word, n)?;
    v.as_map()
        .cloned()
        .ok_or_else(|| fail(word, format!("the {what} is {}, not a MAP", kind(&v))))
}

/// A MAP's INTEGER under `key`, or `None` when the key is absent.
fn field(
    word: &str,
    m: &BTreeMap<String, BundValue>,
    what: &str,
    key: &str,
) -> Result<Option<i64>, Error> {
    match m.get(key) {
        None => Ok(None),
        Some(v) => v.as_int().map(Some).ok_or_else(|| {
            fail(
                word,
                format!("the {what}'s {key} is {}, not an INTEGER", kind(v)),
            )
        }),
    }
}

/// A field `jiff` holds narrower than an INTEGER: a value that does not fit
/// becomes one past every range, so `jiff` refuses it naming the parameter.
fn narrow<T: TryFrom<i64> + Copy>(v: i64, past: T) -> T {
    T::try_from(v).unwrap_or(past)
}

/// **A date MAP read** (§S2): `year`, `month` and `day` present, INTEGERs,
/// naming a real date; every other key ignored (T2), so `time.fields`' MAP
/// is a date too.
fn civil_date(word: &str, m: &BTreeMap<String, BundValue>) -> Result<Date, Error> {
    let part = |key: &str| {
        field(word, m, "date", key)?.ok_or_else(|| fail(word, format!("the date has no {key}")))
    };
    let (y, mo, d) = (part("year")?, part("month")?, part("day")?);
    Date::new(narrow(y, i16::MAX), narrow(mo, i8::MAX), narrow(d, i8::MAX))
        .map_err(|e| fail(word, format!("the date is {e}")))
}

/// Operand `n`, which must be a date MAP.
fn date_operand(vm: &mut dyn Vm, word: &str, n: usize) -> Result<Date, Error> {
    let m = map_operand(vm, word, n, "date")?;
    civil_date(word, &m)
}

/// A MAP of INTEGERs, from its pairs.
fn ints(pairs: &[(&str, i64)]) -> BTreeMap<String, BundValue> {
    pairs
        .iter()
        .map(|&(k, v)| (k.to_string(), BundValue::int(v)))
        .collect()
}

/// The date MAP `{year month day}`.
fn date_value(d: Date) -> BundValue {
    BundValue::map(ints(&[
        ("year", i64::from(d.year())),
        ("month", i64::from(d.month())),
        ("day", i64::from(d.day())),
    ]))
}

/// A span's ten units, in the order §S2 names them.
const UNITS: [&str; 10] = [
    "years",
    "months",
    "weeks",
    "days",
    "hours",
    "minutes",
    "seconds",
    "milliseconds",
    "microseconds",
    "nanoseconds",
];

/// **A span MAP read** (§S2): every key one of the ten units, every value an
/// INTEGER, the signs all alike (T3), each unit within `jiff`'s limit. The
/// empty MAP is the zero span. Answers the span and its ten values.
fn span_operand(vm: &mut dyn Vm, word: &str, n: usize) -> Result<(Span, [i64; 10]), Error> {
    let m = map_operand(vm, word, n, "span")?;
    span_of(word, &m)
}

/// A span MAP's span and its ten values, as `span_operand` reads them.
fn span_of(word: &str, m: &BTreeMap<String, BundValue>) -> Result<(Span, [i64; 10]), Error> {
    let mut v = [0i64; 10];
    for (k, x) in m {
        let i = UNITS
            .iter()
            .position(|u| u == k)
            .ok_or_else(|| fail(word, format!("the span has an unknown key {k}")))?;
        v[i] = x.as_int().ok_or_else(|| {
            fail(
                word,
                format!("the span's {k} is {}, not an INTEGER", kind(x)),
            )
        })?;
    }
    // `jiff` would not refuse a mixed span: it negates the whole (T3).
    if v.iter().any(|&x| x > 0) && v.iter().any(|&x| x < 0) {
        return Err(fail(word, "the span mixes signs"));
    }
    Ok((build_span(word, &v)?, v))
}

/// A `jiff` span from §S2's ten values, each within its unit's limit.
fn build_span(word: &str, v: &[i64; 10]) -> Result<Span, Error> {
    Span::new()
        .try_years(v[0])
        .and_then(|s| s.try_months(v[1]))
        .and_then(|s| s.try_weeks(v[2]))
        .and_then(|s| s.try_days(v[3]))
        .and_then(|s| s.try_hours(v[4]))
        .and_then(|s| s.try_minutes(v[5]))
        .and_then(|s| s.try_seconds(v[6]))
        .and_then(|s| s.try_milliseconds(v[7]))
        .and_then(|s| s.try_microseconds(v[8]))
        .and_then(|s| s.try_nanoseconds(v[9]))
        .map_err(|e| fail(word, format!("the span is {e}")))
}

/// **A date takes whole days** (T8): `jiff` adds a span's units below a day
/// to a date by dropping them, so 2026-01-31 plus five hours would be
/// 2026-01-31 (measured). `name` is the word's own name.
fn whole_days(word: &str, name: &str, v: &[i64; 10]) -> Result<(), Error> {
    if v[4..].iter().any(|&x| x != 0) {
        return Err(fail(
            word,
            format!("{name} takes years, months, weeks and days"),
        ));
    }
    Ok(())
}

/// `time.add` — TIME, INTEGER nanoseconds → TIME, exactly, in UTC (§S4). A
/// result before the epoch or past `Timestamp::MAX` is refused (§S2).
fn time_add(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "TIME.ADD";
    shallow(vm, W, 2)?;
    let n = integer(vm, W, 1, "duration")?;
    let t = instant(vm, W, 2)?;
    let r = make(W, t.as_nanosecond() + i128::from(n))?;
    vm.push(r);
    Ok(())
}

/// `time.sub` — TIME, INTEGER nanoseconds → TIME (§S4). The smallest
/// INTEGER is refused, as it cannot be negated.
fn time_sub(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "TIME.SUB";
    shallow(vm, W, 2)?;
    let n = integer(vm, W, 1, "duration")?;
    if n == i64::MIN {
        return Err(fail(W, format!("the duration {n} cannot be negated")));
    }
    let t = instant(vm, W, 2)?;
    let r = make(W, t.as_nanosecond() - i128::from(n))?;
    vm.push(r);
    Ok(())
}

/// `time.diff` — TIME `a`, TIME `b` → INTEGER nanoseconds `b − a`, the time
/// from `a` to `b` (§S4, T1). A difference past what an INTEGER holds,
/// about 292 years, is refused. The answer is a number: compare it with
/// INTEGERs (D103).
fn time_diff(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "TIME.DIFF";
    shallow(vm, W, 2)?;
    let b = instant(vm, W, 1)?;
    let a = instant(vm, W, 2)?;
    let d = b.as_nanosecond() - a.as_nanosecond();
    let d = i64::try_from(d).map_err(|_| {
        fail(
            W,
            format!("the difference {d} ns is past what an INTEGER holds"),
        )
    })?;
    vm.push(BundValue::int(d));
    Ok(())
}

/// A TIME to a multiple of a positive increment since the epoch: down, or
/// to the nearest with a tie going up (T6).
fn to_multiple(vm: &mut dyn Vm, word: &str, round: bool) -> Result<(), Error> {
    shallow(vm, word, 2)?;
    let inc = integer(vm, word, 1, "increment")?;
    if inc <= 0 {
        return Err(fail(word, format!("the increment {inc} is not positive")));
    }
    let t = instant(vm, word, 2)?;
    let (ns, inc) = (t.as_nanosecond(), i128::from(inc));
    let rem = ns.rem_euclid(inc);
    let down = ns - rem;
    let r = make(
        word,
        if round && 2 * rem >= inc {
            down + inc
        } else {
            down
        },
    )?;
    vm.push(r);
    Ok(())
}

/// `time.trunc` — TIME, INTEGER increment nanoseconds → the largest multiple
/// of the increment since the epoch not after it (§S4).
/// `86400000000000 time.trunc` is the start of the UTC day. An increment
/// that is not positive is refused.
fn time_trunc(vm: &mut dyn Vm) -> Result<(), Error> {
    to_multiple(vm, "TIME.TRUNC", false)
}

/// `time.round` — as `time.trunc`, to the nearest multiple; a tie goes up
/// (§S4, T6).
fn time_round(vm: &mut dyn Vm) -> Result<(), Error> {
    to_multiple(vm, "TIME.ROUND", true)
}

/// `time.fields` — TIME → MAP `{year month day hour minute second nanosecond
/// weekday yday offset zone}` in UTC (§S4, T7): `weekday` 1 (Monday) to 7,
/// ISO 8601; `yday` 1 to 366; `offset` 0, seconds east of UTC; `zone`
/// `"UTC"`. The MAP is a date MAP too (T2).
fn time_fields(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "TIME.FIELDS";
    shallow(vm, W, 1)?;
    let z = instant(vm, W, 1)?.to_zoned(TimeZone::UTC);
    vm.push(fields_value(&z, "UTC"));
    Ok(())
}

/// `time.fields`' MAP of a zoned instant, `zone` given.
fn fields_value(z: &jiff::Zoned, zone: &str) -> BundValue {
    let mut m = ints(&[
        ("year", i64::from(z.year())),
        ("month", i64::from(z.month())),
        ("day", i64::from(z.day())),
        ("hour", i64::from(z.hour())),
        ("minute", i64::from(z.minute())),
        ("second", i64::from(z.second())),
        ("nanosecond", i64::from(z.subsec_nanosecond())),
        ("weekday", i64::from(z.weekday().to_monday_one_offset())),
        ("yday", i64::from(z.day_of_year())),
        ("offset", i64::from(z.offset().seconds())),
    ]);
    m.insert("zone".to_string(), BundValue::str(zone));
    BundValue::map(m)
}

/// **A date-time MAP read** (§S2): a date MAP whose `hour`, `minute`,
/// `second` and `nanosecond` default to 0 (T2); every other key ignored.
fn civil_datetime(word: &str, m: &BTreeMap<String, BundValue>) -> Result<DateTime, Error> {
    let d = civil_date(word, m)?;
    let part = |key: &str| Ok::<_, Error>(field(word, m, "date", key)?.unwrap_or(0));
    let (h, mi, s, ns) = (
        part("hour")?,
        part("minute")?,
        part("second")?,
        part("nanosecond")?,
    );
    DateTime::new(
        d.year(),
        d.month(),
        d.day(),
        narrow(h, i8::MAX),
        narrow(mi, i8::MAX),
        narrow(s, i8::MAX),
        narrow(ns, i32::MAX),
    )
    .map_err(|e| fail(word, format!("the time is {e}")))
}

/// `time.from_fields` — date-time MAP, read as UTC → TIME (§S4).
///
/// `year`, `month` and `day` are required; `hour`, `minute`, `second` and
/// `nanosecond` default to 0 (T2). **`offset` and `zone` are ignored**, with
/// every other extra key, so a MAP from `time.fields.in` (M3) gives the
/// wrong instant here: in New York's winter it is five hours early, and
/// within five hours of the epoch it is refused as before it. The word for
/// such a MAP is `time.from_fields.in` with the MAP's `zone`.
fn time_from_fields(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "TIME.FROM_FIELDS";
    shallow(vm, W, 1)?;
    let m = map_operand(vm, W, 1, "date")?;
    let dt = civil_datetime(W, &m)?;
    let t = match dt.to_zoned(TimeZone::UTC) {
        Ok(z) => make(W, z.timestamp().as_nanosecond())?,
        // Past either end of `Timestamp`'s range.
        Err(_) if dt.year() < 1970 => {
            return Err(fail(
                W,
                format!("{dt}Z is before 1970-01-01T00:00:00Z, which a TIME cannot hold"),
            ));
        }
        Err(_) => return Err(fail(W, format!("{dt}Z is past {}", Timestamp::MAX))),
    };
    vm.push(t);
    Ok(())
}

/// `date.today` — today's date in UTC, a date MAP (§S4, Q5). It reads the
/// VM's clock when the embedder set one (§S8). `"local" date.today.in` (M3)
/// is today where the program is.
fn date_today(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "DATE.TODAY";
    let ns = wall_ns(vm, W)?;
    let t = i128::try_from(ns)
        .ok()
        .and_then(|n| Timestamp::from_nanosecond(n).ok())
        .ok_or_else(|| {
            fail(
                W,
                format!("the clock reads {ns} ns, past {}", Timestamp::MAX),
            )
        })?;
    vm.push(date_value(t.to_zoned(TimeZone::UTC).date()));
    Ok(())
}

/// The two shapes `date.parse` reads: `YYYY-MM-DD`, or ISO 8601's extended
/// `±YYYYYY-MM-DD`. `jiff` alone reads more, a time or a basic form
/// included (measured), which strict parsing refuses (D313 Q8).
fn date_shape(s: &str) -> bool {
    let (signed, rest) = match s.strip_prefix(['+', '-']) {
        Some(r) => (true, r),
        None => (false, s),
    };
    let parts: Vec<&str> = rest.split('-').collect();
    let digits = |p: &str, n: usize| p.len() == n && p.bytes().all(|b| b.is_ascii_digit());
    parts.len() == 3
        && digits(parts[0], if signed { 6 } else { 4 })
        && digits(parts[1], 2)
        && digits(parts[2], 2)
}

/// `date.parse` — STRING `YYYY-MM-DD`, or ISO 8601's extended
/// `±YYYYYY-MM-DD` → date MAP (§S4): `-000044-03-15` is 15 March 44 BC,
/// year −44 in ISO 8601's numbering, which has a year 0. Any other shape is
/// refused, as is a date that does not exist, in `jiff`'s text.
fn date_parse(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "DATE.PARSE";
    shallow(vm, W, 1)?;
    let s = crate::os::string(vm, W, 1, "text")?;
    if !date_shape(&s) {
        return Err(fail(
            W,
            format!("the text {s:?} is not YYYY-MM-DD or ±YYYYYY-MM-DD"),
        ));
    }
    let d: Date = s.parse().map_err(|e| fail(W, e))?;
    vm.push(date_value(d));
    Ok(())
}

/// `date.iso` — date MAP → STRING `YYYY-MM-DD`, ISO 8601's extended
/// `±YYYYYY-MM-DD` outside years 0 to 9999 (§S4).
fn date_iso(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "DATE.ISO";
    shallow(vm, W, 1)?;
    let d = date_operand(vm, W, 1)?;
    vm.push(BundValue::str(d.to_string()));
    Ok(())
}

/// `date.add` — date MAP, span MAP → date MAP (§S4). **At a month end the
/// day clamps** (Q6): 2026-01-31 + `{months 1}` is 2026-02-28, and
/// 2024-02-29 + `{years 1}` is 2025-02-28. A span with a unit below a day
/// is refused (T8). A span whose units are all negative goes back.
fn date_add(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "DATE.ADD";
    shallow(vm, W, 2)?;
    let (span, v) = span_operand(vm, W, 1)?;
    whole_days(W, "date.add", &v)?;
    let d = date_operand(vm, W, 2)?;
    let r = d
        .checked_add(span)
        .map_err(|e| fail(W, format!("the date is {e}")))?;
    vm.push(date_value(r));
    Ok(())
}

/// `date.diff` — date `a`, date `b` → span MAP `{years months days}` from
/// `a` to `b`, every key present (§S4, T1, T9). 1960-05-03 to 2026-12-17 is
/// `{years 66 months 7 days 14}`; reversed, each is negative.
fn date_diff(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "DATE.DIFF";
    shallow(vm, W, 2)?;
    let b = date_operand(vm, W, 1)?;
    let a = date_operand(vm, W, 2)?;
    let s = a.until((Unit::Year, b)).map_err(|e| fail(W, e))?;
    vm.push(BundValue::map(ints(&[
        ("years", i64::from(s.get_years())),
        ("months", i64::from(s.get_months())),
        ("days", i64::from(s.get_days())),
    ])));
    Ok(())
}

/// `date.days` — date `a`, date `b` → INTEGER days `b − a` (§S4, T1).
fn date_days(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "DATE.DAYS";
    shallow(vm, W, 2)?;
    let b = date_operand(vm, W, 1)?;
    let a = date_operand(vm, W, 2)?;
    let s = a.until((Unit::Day, b)).map_err(|e| fail(W, e))?;
    vm.push(BundValue::int(i64::from(s.get_days())));
    Ok(())
}

/// `date.cmp` — date `a`, date `b` → INTEGER −1, 0 or 1, the sign of `b − a`
/// (§S4, T1), as `<` reads its operands. Dates are MAPs, which `<` does not
/// order.
fn date_cmp(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "DATE.CMP";
    shallow(vm, W, 2)?;
    let b = date_operand(vm, W, 1)?;
    let a = date_operand(vm, W, 2)?;
    let sign = match b.cmp(&a) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    };
    vm.push(BundValue::int(sign));
    Ok(())
}

/// A date MAP → an INTEGER read from the date.
fn of_date(vm: &mut dyn Vm, word: &str, f: fn(Date) -> i64) -> Result<(), Error> {
    shallow(vm, word, 1)?;
    let d = date_operand(vm, word, 1)?;
    vm.push(BundValue::int(f(d)));
    Ok(())
}

/// `date.weekday` — date MAP → INTEGER 1 (Monday) to 7, ISO 8601 (§S4).
fn date_weekday(vm: &mut dyn Vm) -> Result<(), Error> {
    of_date(vm, "DATE.WEEKDAY", |d| {
        i64::from(d.weekday().to_monday_one_offset())
    })
}

/// `date.yday` — date MAP → INTEGER day of the year, 1 to 366 (§S4).
fn date_yday(vm: &mut dyn Vm) -> Result<(), Error> {
    of_date(vm, "DATE.YDAY", |d| i64::from(d.day_of_year()))
}

/// `date.isoweek` — date MAP → MAP `{year week weekday}`, the ISO 8601 week
/// date (§S4). 2026-12-31 is `{year 2026 week 53 weekday 4}`; the `year` is
/// the week's, which near a year's ends is not the date's.
fn date_isoweek(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "DATE.ISOWEEK";
    shallow(vm, W, 1)?;
    let w = date_operand(vm, W, 1)?.iso_week_date();
    vm.push(BundValue::map(ints(&[
        ("year", i64::from(w.year())),
        ("week", i64::from(w.week())),
        ("weekday", i64::from(w.weekday().to_monday_one_offset())),
    ])));
    Ok(())
}

/// Whether a year of the proleptic Gregorian calendar is a leap year.
fn leap(y: i64) -> bool {
    y.rem_euclid(4) == 0 && (y.rem_euclid(100) != 0 || y.rem_euclid(400) == 0)
}

/// `date.is_leap` — INTEGER year → BOOL, by the proleptic Gregorian rule
/// (§S4): 2024 and 2000 are leap years, 1900 and 2026 are not.
fn date_is_leap(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "DATE.IS_LEAP";
    shallow(vm, W, 1)?;
    let y = integer(vm, W, 1, "year")?;
    vm.push(BundValue::boolean(leap(y)));
    Ok(())
}

/// `date.days_in_month` — INTEGER year, INTEGER month → INTEGER days in that
/// month (§S4, T10). A month outside 1 to 12 is refused.
fn date_days_in_month(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "DATE.DAYS_IN_MONTH";
    shallow(vm, W, 2)?;
    let m = integer(vm, W, 1, "month")?;
    let y = integer(vm, W, 2, "year")?;
    let n = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap(y) => 29,
        2 => 28,
        _ => return Err(fail(W, format!("the month {m} is not 1 to 12"))),
    };
    vm.push(BundValue::int(n));
    Ok(())
}

/// The first or last day of a date's week, month or year. **A week starts
/// on Monday** (ISO 8601, T11).
fn period(vm: &mut dyn Vm, word: &str, last: bool) -> Result<(), Error> {
    shallow(vm, word, 2)?;
    let unit = crate::os::string(vm, word, 1, "unit")?;
    let d = date_operand(vm, word, 2)?;
    let back = i64::from(d.weekday().to_monday_zero_offset());
    let r = match (unit.as_str(), last) {
        ("week", false) => Span::new().try_days(back).and_then(|s| d.checked_sub(s)),
        ("week", true) => Span::new()
            .try_days(6 - back)
            .and_then(|s| d.checked_add(s)),
        ("month", false) => Ok(d.first_of_month()),
        ("month", true) => Ok(d.last_of_month()),
        ("year", false) => Ok(d.first_of_year()),
        ("year", true) => Ok(d.last_of_year()),
        _ => {
            return Err(fail(
                word,
                format!("the unit is {unit:?}, not \"week\", \"month\" or \"year\""),
            ));
        }
    }
    .map_err(|e| fail(word, format!("the date is {e}")))?;
    vm.push(date_value(r));
    Ok(())
}

/// `date.start_of` — date MAP, unit STRING `"week"`, `"month"` or `"year"` →
/// the period's first day, a date MAP (§S4). A week starts on Monday (T11).
fn date_start_of(vm: &mut dyn Vm) -> Result<(), Error> {
    period(vm, "DATE.START_OF", false)
}

/// `date.end_of` — as `date.start_of`, the period's last day (§S4).
fn date_end_of(vm: &mut dyn Vm) -> Result<(), Error> {
    period(vm, "DATE.END_OF", true)
}

/// `date.range` — date `start`, date `end`, span `step` → LIST of date MAPs
/// (§S4).
///
/// **Element *n* is `start + n·step`**, not the previous element plus
/// `step`, so 2026-01-31 by `{months 1}` gives 01-31, 02-28, 03-31 and does
/// not drift to the 28th (T12). The LIST ends at the last element not after
/// `end`, and is empty when `end` precedes `start`. A step that is not
/// positive is refused, and so is one with a unit below a day, as
/// `date.add` refuses it (T8). **The LIST is bounded by the VM's pipe
/// bound** (`pipe.bound`, T13): `the range has more than <b> dates`. The
/// default bound is 1 048 576, so a range may hold a million date MAPs.
fn date_range(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "DATE.RANGE";
    shallow(vm, W, 3)?;
    let (step, v) = span_operand(vm, W, 1)?;
    let end = date_operand(vm, W, 2)?;
    let start = date_operand(vm, W, 3)?;
    if !v.iter().any(|&x| x > 0) {
        return Err(fail(W, "the step is not positive"));
    }
    whole_days(W, "date.range", &v)?;
    let bound = vm.context().pipe_bound;
    let mut out = Vec::new();
    let mut n: i64 = 0;
    // A step positive in every unit only moves forward, so the first
    // element past `end`, or past what `jiff` holds, ends the LIST.
    while let Some(d) = step
        .checked_mul(n)
        .ok()
        .and_then(|k| start.checked_add(k).ok())
        .filter(|d| *d <= end)
    {
        if out.len() >= bound {
            return Err(fail(W, format!("the range has more than {bound} dates")));
        }
        out.push(date_value(d));
        let Some(next) = n.checked_add(1) else { break };
        n = next;
    }
    vm.push(BundValue::list(out));
    Ok(())
}

// **M3 (§S5, §S6): zones, and calendar arithmetic across DST.** A zone
// operand is a STRING (§S2): `"UTC"` in any case, Bund2's own; `"local"`,
// exactly, §S6's lookup; an IANA name from the system database, in any case;
// or a POSIX `TZ` rule.

/// §S6's step 2 reads this file.
const LOCALTIME: &str = "/etc/localtime";

/// §S6's step 3.
const NO_LOCAL: &str = "no local time zone: TZ is not set and /etc/localtime cannot be read";

/// **A zone operand other than `"local"`**, against the database `db`
/// (§S2): `"UTC"` in any case is `TimeZone::UTC` without the database,
/// which refuses every name when there is none; then a name in `db`, its
/// canonical IANA name answered; then a POSIX rule, answered as given.
/// Answers the zone and the name `time.fields.in`'s `zone` gives (T18).
fn named_zone(word: &str, z: &str, db: &TimeZoneDatabase) -> Result<(TimeZone, String), Error> {
    if z.eq_ignore_ascii_case("UTC") {
        return Ok((TimeZone::UTC, "UTC".to_string()));
    }
    if let Ok(tz) = db.get(z) {
        // `Etc/Unknown` has no IANA name, and keeps the operand's.
        let name = tz.iana_name().map_or_else(|| z.to_string(), String::from);
        return Ok((tz, name));
    }
    if let Ok(tz) = TimeZone::posix(z) {
        return Ok((tz, z.to_string()));
    }
    Err(fail(word, format!("no time zone {z}")))
}

/// The zone's name below a `zoneinfo` directory a link points into.
fn zoneinfo_name(target: &Path) -> Option<String> {
    let t = target.to_str()?;
    let i = t.rfind("zoneinfo/")?;
    let name = &t[i + "zoneinfo/".len()..];
    (!name.is_empty()).then(|| name.to_string())
}

/// **§S6's lookup**, a function of the VM's `TZ` and the path to read: the
/// VM's `TZ`, a leading `:` dropped, as an IANA name or a POSIX rule; else
/// the file at `path`, named when it is a link into a `zoneinfo` directory;
/// else `NO_LOCAL`, never UTC (T15). Answers the zone and its name, if it
/// has one.
fn local_zone(
    word: &str,
    tz: Option<OsString>,
    path: &Path,
    db: &TimeZoneDatabase,
) -> Result<(TimeZone, Option<String>), Error> {
    if let Some(v) = tz {
        let v = v.to_string_lossy();
        let v = v.strip_prefix(':').unwrap_or(&v);
        let (zone, name) = named_zone(word, v, db)?;
        return Ok((zone, Some(name)));
    }
    let bytes = std::fs::read(path).map_err(|_| fail(word, NO_LOCAL))?;
    let name = std::fs::read_link(path)
        .ok()
        .and_then(|t| zoneinfo_name(&t));
    let zone =
        TimeZone::tzif(name.as_deref().unwrap_or(""), &bytes).map_err(|_| fail(word, NO_LOCAL))?;
    Ok((zone, name))
}

/// The VM's local zone: its own `TZ` (RFC-0025 §S2), not the process's,
/// then `/etc/localtime`.
fn vm_local(vm: &dyn Vm, word: &str) -> Result<(TimeZone, Option<String>), Error> {
    local_zone(
        word,
        vm.context().var_os(OsStr::new("TZ")),
        Path::new(LOCALTIME),
        jiff::tz::db(),
    )
}

/// Operand `n`, a zone (§S2), resolved: the zone and its name, `"local"`
/// when the local zone has none.
fn zone(vm: &mut dyn Vm, word: &str, n: usize) -> Result<(TimeZone, String), Error> {
    let z = crate::os::string(vm, word, n, "zone")?;
    if z == "local" {
        let (tz, name) = vm_local(vm, word)?;
        return Ok((tz, name.unwrap_or(z)));
    }
    named_zone(word, &z, jiff::tz::db())
}

/// **The options MAP** of the `.opts` forms (RFC-0016 §S1): only
/// `disambiguation`, one of the four (T17).
fn options(vm: &mut dyn Vm, word: &str, n: usize) -> Result<Disambiguation, Error> {
    let m = map_operand(vm, word, n, "options")?;
    let mut d = Disambiguation::Compatible;
    for (k, v) in &m {
        if k != "disambiguation" {
            return Err(fail(word, format!("unknown option {k}")));
        }
        d = match v.as_str().as_deref() {
            Some("compatible") => Disambiguation::Compatible,
            Some("earlier") => Disambiguation::Earlier,
            Some("later") => Disambiguation::Later,
            Some("reject") => Disambiguation::Reject,
            _ => {
                return Err(fail(
                    word,
                    "option disambiguation must be \"compatible\", \"earlier\", \"later\" or \"reject\"",
                ));
            }
        };
    }
    Ok(d)
}

/// A wall time in a zone → TIME, a gap or fold resolved by `d` (Q6).
fn resolve(word: &str, tz: &TimeZone, dt: DateTime, d: Disambiguation) -> Result<BundValue, Error> {
    let z = tz
        .to_ambiguous_zoned(dt)
        .disambiguate(d)
        .map_err(|e| fail(word, e))?;
    make(word, z.timestamp().as_nanosecond())
}

/// `tz.local` — the name of the local zone, a STRING (§S6): the VM's `TZ` as
/// set (a leading `:` dropped, an IANA name in its canonical form), else the
/// zone `/etc/localtime` links to. A zone with no name is `TZ.LOCAL returns:
/// the local time zone has no name`, though `"local"` as an operand still
/// works; no local zone at all is refused, never taken as UTC (T15).
fn tz_local(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "TZ.LOCAL";
    let (_, name) = vm_local(vm, W)?;
    let name = name.ok_or_else(|| fail(W, "the local time zone has no name"))?;
    vm.push(BundValue::str(name));
    Ok(())
}

/// `tz.list` — LIST of the zone names in the system database, sorted (§S5).
/// Bund2 filters nothing, so the database's own `Factory` and `posixrules`
/// are there. The count is the host's. **The database is chosen by the
/// process's `TZDIR`, once** (§S6): `"TZDIR" … env.set` in a VM changes
/// nothing. A host with no database answers an empty LIST.
fn tz_list(vm: &mut dyn Vm) -> Result<(), Error> {
    let mut names: Vec<String> = jiff::tz::db()
        .available()
        .map(|n| n.as_str().to_string())
        .collect();
    names.sort();
    vm.push(BundValue::list(
        names.into_iter().map(BundValue::str).collect(),
    ));
    Ok(())
}

/// `tz.offset` — TIME, zone → INTEGER seconds east of UTC at that instant
/// (§S5).
fn tz_offset(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "TZ.OFFSET";
    shallow(vm, W, 2)?;
    let (tz, _) = zone(vm, W, 1)?;
    let t = instant(vm, W, 2)?;
    vm.push(BundValue::int(i64::from(tz.to_offset(t).seconds())));
    Ok(())
}

/// `time.fields.in` — TIME, zone → `time.fields`' MAP in that zone, `offset`
/// filled (§S5).
///
/// **`zone` names the zone** (T18): its IANA name when it has one, `"local"`
/// resolving to a named zone included; otherwise the operand as given, so a
/// POSIX rule gives the rule and a local zone with no name gives `"local"`.
/// `time.from_fields.in` with the MAP's `zone` gives the instant back,
/// **except in the second occurrence of a wall time that occurs twice**: it
/// ignores the MAP's `offset` and resolves a fold to the first occurrence,
/// so 2026-11-01T06:30:00Z, 01:30 −05:00 in New York, comes back an hour
/// early. When the MAP's `offset` is the fold's later one, pass `{
/// disambiguation "later" }` to `time.from_fields.in.opts`. **A `zone` of
/// `"local"` is resolved where the MAP is read**: in a VM whose `TZ`
/// differs, or across the bus, it names another zone.
fn time_fields_in(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "TIME.FIELDS.IN";
    shallow(vm, W, 2)?;
    let (tz, name) = zone(vm, W, 1)?;
    let z = instant(vm, W, 2)?.to_zoned(tz);
    vm.push(fields_value(&z, &name));
    Ok(())
}

/// A date-time MAP and zone, resolved by `d`.
fn from_fields_in(vm: &mut dyn Vm, word: &str, d: Disambiguation) -> Result<(), Error> {
    let (tz, _) = zone(vm, word, 1)?;
    let m = map_operand(vm, word, 2, "date")?;
    let dt = civil_datetime(word, &m)?;
    let t = resolve(word, &tz, dt, d)?;
    vm.push(t);
    Ok(())
}

/// `time.from_fields.in` — date-time MAP, zone → TIME (§S5). A wall time in
/// a gap or fold is resolved **"compatible"** (Q6): a gap's time moves later
/// by the gap, a fold takes its first occurrence. The MAP's `offset` is
/// ignored, so see `time.fields.in` on a fold's second occurrence.
fn time_from_fields_in(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "TIME.FROM_FIELDS.IN";
    shallow(vm, W, 2)?;
    from_fields_in(vm, W, Disambiguation::Compatible)
}

/// `time.from_fields.in.opts` — as `time.from_fields.in`, an options MAP on
/// top (§S5, T17): `disambiguation` is `"compatible"`, `"earlier"`,
/// `"later"` or `"reject"`.
fn time_from_fields_in_opts(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "TIME.FROM_FIELDS.IN.OPTS";
    shallow(vm, W, 3)?;
    let d = options(vm, W, 1)?;
    let (tz, _) = zone(vm, W, 2)?;
    let m = map_operand(vm, W, 3, "date")?;
    let dt = civil_datetime(W, &m)?;
    let t = resolve(W, &tz, dt, d)?;
    vm.push(t);
    Ok(())
}

/// `time.iso.in` — TIME, zone → STRING, RFC 3339 with the zone's offset:
/// `1969-12-31T19:00:00-05:00` in New York for instant 0, with no `[zone]`
/// annotation (§S5, T14).
fn time_iso_in(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "TIME.ISO.IN";
    shallow(vm, W, 2)?;
    let (tz, _) = zone(vm, W, 1)?;
    let t = instant(vm, W, 2)?;
    vm.push(BundValue::str(
        t.display_with_offset(tz.to_offset(t)).to_string(),
    ));
    Ok(())
}

/// `date.today.in` — zone → today's date there, a date MAP (§S5). It reads
/// the VM's clock when the embedder set one (§S8). `"local" date.today.in`
/// is today where the program is.
fn date_today_in(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "DATE.TODAY.IN";
    shallow(vm, W, 1)?;
    let (tz, _) = zone(vm, W, 1)?;
    let ns = wall_ns(vm, W)?;
    let t = i128::try_from(ns)
        .ok()
        .and_then(|n| Timestamp::from_nanosecond(n).ok())
        .ok_or_else(|| {
            fail(
                W,
                format!("the clock reads {ns} ns, past {}", Timestamp::MAX),
            )
        })?;
    vm.push(date_value(t.to_zoned(tz).date()));
    Ok(())
}

/// TIME, span, zone and a disambiguation → TIME: the span's calendar units,
/// years to days, move the wall clock in the zone, the result resolved by
/// `d`; then its exact units, hours to nanoseconds, move the instant. This is
/// `jiff`'s own order for a zoned sum (measured).
fn add_in(
    word: &str,
    t: Timestamp,
    v: &[i64; 10],
    tz: TimeZone,
    d: Disambiguation,
) -> Result<BundValue, Error> {
    // The calendar units, years to days, and the exact ones.
    let (mut calendar, mut exact) = ([0i64; 10], [0i64; 10]);
    calendar[..4].copy_from_slice(&v[..4]);
    exact[4..].copy_from_slice(&v[4..]);
    let (calendar, exact) = (build_span(word, &calendar)?, build_span(word, &exact)?);
    let wall = t
        .to_zoned(tz.clone())
        .datetime()
        .checked_add(calendar)
        .map_err(|e| fail(word, format!("the date is {e}")))?;
    let z = tz
        .to_ambiguous_zoned(wall)
        .disambiguate(d)
        .map_err(|e| fail(word, e))?;
    let at = z
        .timestamp()
        .checked_add(exact)
        .map_err(|e| fail(word, e))?;
    make(word, at.as_nanosecond())
}

/// `time.add.in` — TIME, span MAP, zone → TIME (§S5). **Calendar units move
/// the wall clock in the zone, exact units move the instant**: across New
/// York's spring change, noon + `{days 1}` is noon the next day, 23 hours
/// later, and noon + `{hours 24}` is 13:00. A wall time in a gap or fold is
/// resolved "compatible" (Q6). A span whose units are all negative goes
/// back.
fn time_add_in(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "TIME.ADD.IN";
    shallow(vm, W, 3)?;
    let (tz, _) = zone(vm, W, 1)?;
    let (_, v) = span_operand(vm, W, 2)?;
    let t = instant(vm, W, 3)?;
    let r = add_in(W, t, &v, tz, Disambiguation::Compatible)?;
    vm.push(r);
    Ok(())
}

/// `time.add.in.opts` — as `time.add.in`, with `time.from_fields.in.opts`'
/// options on top (§S5, T17).
fn time_add_in_opts(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "TIME.ADD.IN.OPTS";
    shallow(vm, W, 4)?;
    let d = options(vm, W, 1)?;
    let (tz, _) = zone(vm, W, 2)?;
    let (_, v) = span_operand(vm, W, 3)?;
    let t = instant(vm, W, 4)?;
    let r = add_in(W, t, &v, tz, d)?;
    vm.push(r);
    Ok(())
}

/// `time.diff.in` — TIME `a`, TIME `b`, zone → span MAP from `a` to `b` in
/// that zone, every unit from `years` to `nanoseconds` present (§S5, T1,
/// T9). From noon to noon across New York's spring change is `{days 1}`,
/// though 23 hours pass; `weeks` is always 0.
fn time_diff_in(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "TIME.DIFF.IN";
    shallow(vm, W, 3)?;
    let (tz, _) = zone(vm, W, 1)?;
    let b = instant(vm, W, 2)?.to_zoned(tz.clone());
    let a = instant(vm, W, 3)?.to_zoned(tz);
    let s = a.until((Unit::Year, &b)).map_err(|e| fail(W, e))?;
    vm.push(span_value(&s));
    Ok(())
}

/// The span MAP of a `jiff` span, every one of §S2's ten units present
/// (T9).
fn span_value(s: &Span) -> BundValue {
    let values = [
        i64::from(s.get_years()),
        i64::from(s.get_months()),
        i64::from(s.get_weeks()),
        i64::from(s.get_days()),
        i64::from(s.get_hours()),
        s.get_minutes(),
        s.get_seconds(),
        s.get_milliseconds(),
        s.get_microseconds(),
        s.get_nanoseconds(),
    ];
    let pairs: Vec<(&str, i64)> = UNITS.iter().copied().zip(values).collect();
    BundValue::map(ints(&pairs))
}

/// `time.start_of.in` — TIME, unit `"day"`, `"week"`, `"month"` or `"year"`,
/// zone → TIME of that period's first instant in the zone (§S5). A week
/// starts on Monday (T11). **A day whose midnight falls in a gap starts at
/// the first instant that exists**: in Havana, 2026-03-08 starts at
/// 01:00 −04:00.
fn time_start_of_in(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "TIME.START_OF.IN";
    shallow(vm, W, 3)?;
    let (tz, _) = zone(vm, W, 1)?;
    let unit = crate::os::string(vm, W, 2, "unit")?;
    let d = instant(vm, W, 3)?.to_zoned(tz.clone()).date();
    let first = match unit.as_str() {
        "day" => Ok(d),
        "week" => Span::new()
            .try_days(i64::from(d.weekday().to_monday_zero_offset()))
            .and_then(|s| d.checked_sub(s)),
        "month" => Ok(d.first_of_month()),
        "year" => Ok(d.first_of_year()),
        _ => {
            return Err(fail(
                W,
                format!("the unit is {unit:?}, not \"day\", \"week\", \"month\" or \"year\""),
            ));
        }
    }
    .map_err(|e| fail(W, format!("the date is {e}")))?;
    // Midnight, "compatible": in a gap, the first instant after it.
    let z = first.to_zoned(tz).map_err(|e| fail(W, e))?;
    let t = make(W, z.timestamp().as_nanosecond())?;
    vm.push(t);
    Ok(())
}

// **M4 (§S7): formats, durations as text, the calendar.** Every pattern is
// `jiff::fmt::strtime`'s `strftime`, with English names only (D313 Q8).
// Every parse is strict, `jiff`'s grammar and nothing else; a refusal names
// the text and then `jiff`'s reason, which names the field or byte, not a
// position (D314 T4).

/// A parse refused: the text, then `jiff`'s reason (§S7).
fn unparsed(word: &str, s: &str, e: impl std::fmt::Display) -> Error {
    fail(word, format!("{s:?}: {e}"))
}

/// `time.format` — TIME, pattern STRING → STRING in UTC (§S7). `%Y-%m-%d
/// %H:%M:%S %a %b` gives `2026-12-17 21:51:31 Thu Dec` for the RFC's
/// instant; `%z` is `+0000` and `%Z` is `UTC`. A directive `jiff` cannot
/// write is refused in its text.
fn time_format(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "TIME.FORMAT";
    shallow(vm, W, 2)?;
    let pattern = crate::os::string(vm, W, 1, "pattern")?;
    let z = instant(vm, W, 2)?.to_zoned(TimeZone::UTC);
    let s = strtime::format(pattern.as_str(), &z).map_err(|e| fail(W, e))?;
    vm.push(BundValue::str(s));
    Ok(())
}

/// `time.format.in` — TIME, pattern STRING, zone → STRING in that zone
/// (§S7). Instant 0 with `%Y-%m-%d %H:%M:%S %z` in `"America/New_York"` is
/// `1969-12-31 19:00:00 -0500`. With `%a, %d %b %Y %H:%M:%S %z` it writes
/// RFC 2822 in any zone.
fn time_format_in(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "TIME.FORMAT.IN";
    shallow(vm, W, 3)?;
    let (tz, _) = zone(vm, W, 1)?;
    let pattern = crate::os::string(vm, W, 2, "pattern")?;
    let z = instant(vm, W, 3)?.to_zoned(tz);
    let s = strtime::format(pattern.as_str(), &z).map_err(|e| fail(W, e))?;
    vm.push(BundValue::str(s));
    Ok(())
}

/// `time.parse.format` — STRING, pattern STRING → TIME (§S7). **The text
/// must carry an offset** (`%z`, `%:z`), or it is refused: `offset required
/// to parse timestamp` (T4). The whole text must match; a weekday that
/// contradicts the date is refused. An instant before the epoch is refused
/// (§S2).
fn time_parse_format(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "TIME.PARSE.FORMAT";
    shallow(vm, W, 2)?;
    let pattern = crate::os::string(vm, W, 1, "pattern")?;
    let s = crate::os::string(vm, W, 2, "text")?;
    let t = strtime::parse(pattern.as_str(), s.as_str())
        .and_then(|b| b.to_timestamp())
        .map_err(|e| unparsed(W, &s, e))?;
    let t = make(W, t.as_nanosecond())?;
    vm.push(t);
    Ok(())
}

/// `date.format` — date MAP, pattern STRING → STRING (§S7): `%d %b %Y` gives
/// `17 Dec 2026` for 2026-12-17. A directive below a day is refused in
/// `jiff`'s own text: `%Y %H` gives `strftime formatting failed: %H failed:
/// requires time to format`.
fn date_format(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "DATE.FORMAT";
    shallow(vm, W, 2)?;
    let pattern = crate::os::string(vm, W, 1, "pattern")?;
    let d = date_operand(vm, W, 2)?;
    let s = strtime::format(pattern.as_str(), d).map_err(|e| fail(W, e))?;
    vm.push(BundValue::str(s));
    Ok(())
}

/// `date.parse.format` — STRING, pattern STRING → date MAP (§S7): `"17 Dec
/// 2026" "%d %b %Y"` is 2026-12-17. The text must name a day: a year alone
/// is refused in `jiff`'s text, and any time it also names is read past.
fn date_parse_format(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "DATE.PARSE.FORMAT";
    shallow(vm, W, 2)?;
    let pattern = crate::os::string(vm, W, 1, "pattern")?;
    let s = crate::os::string(vm, W, 2, "text")?;
    let d = strtime::parse(pattern.as_str(), s.as_str())
        .and_then(|b| b.to_date())
        .map_err(|e| unparsed(W, &s, e))?;
    vm.push(date_value(d));
    Ok(())
}

/// `dur.parse` — STRING → INTEGER nanoseconds (§S7). `jiff`'s friendly form,
/// `90s`, `1h30m`, `1h 30m`, `-90s`, or ISO 8601, `PT1H30M`. **Days and
/// longer are refused**, being calendar units (Q7): `dur.span` reads them.
/// A duration past what an INTEGER of nanoseconds holds, about 292 years,
/// is refused.
fn dur_parse(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "DUR.PARSE";
    shallow(vm, W, 1)?;
    let s = crate::os::string(vm, W, 1, "text")?;
    let d: SignedDuration = s.parse().map_err(|e| unparsed(W, &s, e))?;
    let ns = i64::try_from(d.as_nanos()).map_err(|_| {
        fail(
            W,
            format!("{s:?} is past what an INTEGER of nanoseconds holds"),
        )
    })?;
    vm.push(BundValue::int(ns));
    Ok(())
}

/// `dur.span` — STRING → span MAP, every unit present (§S7, T9). Calendar
/// units are read: `P1Y2M3DT4H` and `1y 2mo 3d 4h` are both `{years 1
/// months 2 days 3 hours 4}`.
fn dur_span(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "DUR.SPAN";
    shallow(vm, W, 1)?;
    let s = crate::os::string(vm, W, 1, "text")?;
    let span: Span = s.parse().map_err(|e| unparsed(W, &s, e))?;
    vm.push(span_value(&span));
    Ok(())
}

/// A duration operand: INTEGER nanoseconds or a span MAP, by type (T16).
enum Dur {
    Exact(SignedDuration),
    Calendar(Span),
}

fn duration_operand(vm: &mut dyn Vm, word: &str) -> Result<Dur, Error> {
    let v = operand(vm, word, 1)?;
    if let Some(ns) = v.as_int() {
        return Ok(Dur::Exact(SignedDuration::from_nanos(ns)));
    }
    if let Some(m) = v.as_map() {
        return Ok(Dur::Calendar(span_of(word, m)?.0));
    }
    Err(fail(
        word,
        format!("the duration is {}, not an INTEGER or a span MAP", kind(&v)),
    ))
}

/// `dur.format` — INTEGER nanoseconds or span MAP → STRING in `jiff`'s
/// friendly form (§S7, T16): 5 400 000 000 000 is `1h 30m`, and `{years 1
/// months 2 days 3 hours 4}` is `1y 2mo 3d 4h`. Zero is `0s`; a negative
/// duration ends in `ago`.
fn dur_format(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "DUR.FORMAT";
    shallow(vm, W, 1)?;
    let s = match duration_operand(vm, W)? {
        Dur::Exact(d) => format!("{d:#}"),
        Dur::Calendar(s) => format!("{s:#}"),
    };
    vm.push(BundValue::str(s));
    Ok(())
}

/// `dur.iso` — INTEGER nanoseconds or span MAP → STRING, ISO 8601 (§S7,
/// T16): `PT1H30M`, `P1Y2M3DT4H`. Zero is `PT0S`.
fn dur_iso(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "DUR.ISO";
    shallow(vm, W, 1)?;
    let s = match duration_operand(vm, W)? {
        Dur::Exact(d) => d.to_string(),
        Dur::Calendar(s) => s.to_string(),
    };
    vm.push(BundValue::str(s));
    Ok(())
}

/// `cal.month` — INTEGER year, INTEGER month → LIST of weeks, each a LIST of
/// seven INTEGERs, **Monday first** (T11), 0 for a day outside the month
/// (§S7). December 2026 is five weeks, the first `[ 0 1 2 3 4 5 6 ]`. A
/// month outside 1 to 12, or a year outside −9999 to 9999, is refused.
fn cal_month(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "CAL.MONTH";
    shallow(vm, W, 2)?;
    let m = integer(vm, W, 1, "month")?;
    let y = integer(vm, W, 2, "year")?;
    if !(1..=12).contains(&m) {
        return Err(fail(W, format!("the month {m} is not 1 to 12")));
    }
    let first = Date::new(narrow(y, i16::MAX), narrow(m, i8::MAX), 1)
        .map_err(|e| fail(W, format!("the date is {e}")))?;
    let lead = i64::from(first.weekday().to_monday_zero_offset());
    let days = i64::from(first.days_in_month());
    let cells: Vec<i64> = (0..lead)
        .map(|_| 0)
        .chain(1..=days)
        .chain(std::iter::repeat(0))
        .take(usize::try_from((lead + days + 6) / 7 * 7).unwrap_or(42))
        .collect();
    let weeks = cells
        .chunks(7)
        .map(|w| BundValue::list(w.iter().copied().map(BundValue::int).collect()))
        .collect();
    vm.push(BundValue::list(weeks));
    Ok(())
}

/// `time.rfc2822` — TIME → STRING, RFC 2822 in UTC (§S7): `Thu, 17 Dec 2026
/// 21:51:31 +0000`. The format has no fraction, so a sub-second part is
/// dropped. The offset is `+0000`, not `-0000`, RFC 2822's "offset
/// unknown". In another zone, `time.format.in` with `%a, %d %b %Y %H:%M:%S
/// %z`.
fn time_rfc2822(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "TIME.RFC2822";
    shallow(vm, W, 1)?;
    let z = instant(vm, W, 1)?.to_zoned(TimeZone::UTC);
    let s = rfc2822::to_string(&z).map_err(|e| fail(W, e))?;
    vm.push(BundValue::str(s));
    Ok(())
}

/// `time.parse.rfc2822` — STRING, RFC 2822 → TIME (§S7). Reads a weekday or
/// none, a trailing comment such as `(UTC)`, the zones `GMT`, `UT`, `Z`,
/// `EST`, `PDT` and their kin, a two-digit year (`26` is 2026), lower-case
/// names, and a time without seconds. **Two forms read an unknown offset as
/// UTC without a word**: `-0000`, RFC 2822's "offset unknown", and a
/// one-letter military zone such as `A`. A weekday that contradicts the
/// date is refused, and so is an instant before the epoch (§S2).
fn time_parse_rfc2822(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "TIME.PARSE.RFC2822";
    shallow(vm, W, 1)?;
    let s = crate::os::string(vm, W, 1, "text")?;
    let z = rfc2822::parse(&s).map_err(|e| unparsed(W, &s, e))?;
    let t = make(W, z.timestamp().as_nanosecond())?;
    vm.push(t);
    Ok(())
}

/// §S3's eleven words, §S4's twenty-two, §S5's twelve and §S7's twelve:
/// name, consumed, produced.
/// `time.now` is the reference's and stays in `host`.
pub(crate) const WORDS: &[(&str, u8, u8)] = &[
    ("time.ns", 1, 1),
    ("time.ms", 1, 1),
    ("time.secs", 1, 1),
    ("time.from_ns", 1, 1),
    ("time.from_ms", 1, 1),
    ("time.from_secs", 1, 1),
    ("time.mono", 0, 1),
    ("time.elapsed", 1, 1),
    ("sleep.ms", 1, 0),
    ("time.iso", 1, 1),
    ("time.parse", 1, 1),
    ("time.add", 2, 1),
    ("time.sub", 2, 1),
    ("time.diff", 2, 1),
    ("time.trunc", 2, 1),
    ("time.round", 2, 1),
    ("time.fields", 1, 1),
    ("time.from_fields", 1, 1),
    ("date.today", 0, 1),
    ("date.parse", 1, 1),
    ("date.iso", 1, 1),
    ("date.add", 2, 1),
    ("date.diff", 2, 1),
    ("date.days", 2, 1),
    ("date.cmp", 2, 1),
    ("date.weekday", 1, 1),
    ("date.yday", 1, 1),
    ("date.isoweek", 1, 1),
    ("date.is_leap", 1, 1),
    ("date.days_in_month", 2, 1),
    ("date.start_of", 2, 1),
    ("date.end_of", 2, 1),
    ("date.range", 3, 1),
    ("tz.local", 0, 1),
    ("tz.list", 0, 1),
    ("tz.offset", 2, 1),
    ("time.fields.in", 2, 1),
    ("time.from_fields.in", 2, 1),
    ("time.from_fields.in.opts", 3, 1),
    ("time.iso.in", 2, 1),
    ("date.today.in", 1, 1),
    ("time.add.in", 3, 1),
    ("time.add.in.opts", 4, 1),
    ("time.diff.in", 3, 1),
    ("time.start_of.in", 3, 1),
    ("time.format", 2, 1),
    ("time.format.in", 3, 1),
    ("time.parse.format", 2, 1),
    ("date.format", 2, 1),
    ("date.parse.format", 2, 1),
    ("dur.parse", 1, 1),
    ("dur.span", 1, 1),
    ("dur.format", 1, 1),
    ("dur.iso", 1, 1),
    ("cal.month", 2, 1),
    ("time.rfc2822", 1, 1),
    ("time.parse.rfc2822", 1, 1),
];

fn function(name: &str) -> Option<bund2_api::NativeFn> {
    Some(match name {
        "time.ns" => time_ns,
        "time.ms" => time_ms,
        "time.secs" => time_secs,
        "time.from_ns" => time_from_ns,
        "time.from_ms" => time_from_ms,
        "time.from_secs" => time_from_secs,
        "time.mono" => time_mono,
        "time.elapsed" => time_elapsed,
        "sleep.ms" => sleep_ms,
        "time.iso" => time_iso,
        "time.parse" => time_parse,
        "time.add" => time_add,
        "time.sub" => time_sub,
        "time.diff" => time_diff,
        "time.trunc" => time_trunc,
        "time.round" => time_round,
        "time.fields" => time_fields,
        "time.from_fields" => time_from_fields,
        "date.today" => date_today,
        "date.parse" => date_parse,
        "date.iso" => date_iso,
        "date.add" => date_add,
        "date.diff" => date_diff,
        "date.days" => date_days,
        "date.cmp" => date_cmp,
        "date.weekday" => date_weekday,
        "date.yday" => date_yday,
        "date.isoweek" => date_isoweek,
        "date.is_leap" => date_is_leap,
        "date.days_in_month" => date_days_in_month,
        "date.start_of" => date_start_of,
        "date.end_of" => date_end_of,
        "date.range" => date_range,
        "tz.local" => tz_local,
        "tz.list" => tz_list,
        "tz.offset" => tz_offset,
        "time.fields.in" => time_fields_in,
        "time.from_fields.in" => time_from_fields_in,
        "time.from_fields.in.opts" => time_from_fields_in_opts,
        "time.iso.in" => time_iso_in,
        "date.today.in" => date_today_in,
        "time.add.in" => time_add_in,
        "time.add.in.opts" => time_add_in_opts,
        "time.diff.in" => time_diff_in,
        "time.start_of.in" => time_start_of_in,
        "time.format" => time_format,
        "time.format.in" => time_format_in,
        "time.parse.format" => time_parse_format,
        "date.format" => date_format,
        "date.parse.format" => date_parse_format,
        "dur.parse" => dur_parse,
        "dur.span" => dur_span,
        "dur.format" => dur_format,
        "dur.iso" => dur_iso,
        "cal.month" => cal_month,
        "time.rfc2822" => time_rfc2822,
        "time.parse.rfc2822" => time_parse_rfc2822,
        _ => return None,
    })
}

/// Register §S3's, §S4's, §S5's and §S7's words. Ungated: no flag stubs them (D313 Q12).
pub fn register(r: &mut Registry) {
    for &(name, consumes, produces) in WORDS {
        if let Some(f) = function(name) {
            r.register_native(
                name,
                f,
                StackEffect::fixed(consumes, produces),
                WordKind::Sync,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::HostOptions;
    use bund2_interp::Interp;

    /// 2026-12-17T21:51:31.5Z, the RFC's fixed instant.
    const AT: i64 = 1_797_544_291_500_000_000;

    fn interp(opts: HostOptions) -> Interp {
        let mut i = Interp::new();
        crate::register_all_with(&mut i.registry, &opts);
        i
    }

    fn run(i: &mut Interp, src: &str) -> Result<(), String> {
        let stream = bund2_syntax::compile(src).map_err(|e| e.render(src))?;
        i.eval(&stream).map_err(|e| e.0)
    }

    /// Run `src` in a fresh VM and answer the value it leaves on top.
    fn top(src: &str) -> BundValue {
        let mut i = interp(HostOptions::default());
        run(&mut i, src).unwrap_or_else(|e| panic!("{src}: {e}"));
        Vm::peek(&i).unwrap_or_else(|| panic!("{src}: an empty stack"))
    }

    fn int(src: &str) -> i64 {
        top(src)
            .as_int()
            .unwrap_or_else(|| panic!("{src}: not an INTEGER"))
    }

    fn text(src: &str) -> String {
        top(src)
            .as_str()
            .unwrap_or_else(|| panic!("{src}: not a STRING"))
    }

    fn refusal(src: &str) -> String {
        let mut i = interp(HostOptions::default());
        run(&mut i, src).expect_err(src)
    }

    /// **Criterion 2**: each declared effect is §S3's table's; one value
    /// short, each word says `Stack is too shallow for inline <NAME>` and
    /// leaves the stack as it was; `bund2 check` accepts a program using each
    /// word once, and `bund2 words` gains exactly eleven names.
    #[test]
    fn effects_shallow_stacks_and_check() {
        let i = interp(HostOptions::default());
        assert_eq!(WORDS.len(), 57);
        for &(name, consumes, produces) in WORDS {
            assert_eq!(
                i.registry.effect_of(name),
                Some(StackEffect::fixed(consumes, produces)),
                "{name}"
            );
            if consumes == 0 {
                continue;
            }
            let mut i = interp(HostOptions::default());
            let pre: String = (1..consumes).map(|_| "1 ").collect();
            let err = run(&mut i, &format!("{pre}{name}")).unwrap_err();
            let want = format!("Stack is too shallow for inline {}", name.to_uppercase());
            assert!(err.ends_with(&want), "{name}: {err}");
            assert_eq!(Vm::depth(&i), usize::from(consumes - 1), "{name}");
        }
        let program = "0 time.from_ns time.ns time.from_ms time.ms time.from_secs time.secs \
                       time.from_ns time.iso time.parse drop time.mono time.elapsed sleep.ms \
                       0 time.from_ns 5 time.add 1 time.sub dup time.diff drop \
                       0 time.from_ns 10 time.trunc 10 time.round time.fields \
                       time.from_fields drop date.today date.iso date.parse \
                       dup dict date.add dup date.diff drop dup dup date.days drop \
                       dup dup date.cmp drop dup date.weekday drop dup date.yday drop \
                       dup date.isoweek drop 2024 date.is_leap drop 2024 2 \
                       date.days_in_month drop dup \"week\" date.start_of drop \
                       dup \"month\" date.end_of dict \"days\" 1 set date.range drop \
                       tz.local drop tz.list drop 0 time.from_ns \"UTC\" tz.offset drop \
                       0 time.from_ns \"UTC\" time.fields.in \"UTC\" time.from_fields.in \
                       time.fields \"UTC\" dict time.from_fields.in.opts \
                       \"UTC\" time.iso.in drop \"UTC\" date.today.in drop \
                       0 time.from_ns dict \"UTC\" time.add.in dict \"UTC\" dict \
                       time.add.in.opts dup dup \"UTC\" time.diff.in drop \
                       \"day\" \"UTC\" time.start_of.in drop \
                       0 time.from_ns \"%Y\" time.format drop \
                       0 time.from_ns \"%Y\" \"UTC\" time.format.in drop \
                       \"1970-01-01 +0000\" \"%Y-%m-%d %z\" time.parse.format drop \
                       date.today \"%Y\" date.format drop \
                       \"2026-12-17\" \"%Y-%m-%d\" date.parse.format drop \
                       \"1s\" dur.parse dur.format drop \"P1D\" dur.span dur.iso drop \
                       2026 12 cal.month drop \
                       0 time.from_ns time.rfc2822 time.parse.rfc2822 drop";
        let stream = bund2_syntax::compile(program).unwrap();
        let r = crate::check::check(&stream, &i.registry, 0);
        assert!(r.findings.is_empty() && r.abandoned == 0, "{r:?}");
    }

    /// **Criterion 3**: under `--noio`, `--noeval` and `--noexec`, each
    /// alone, every word is registered as its real native.
    #[test]
    fn ungated_under_every_flag() {
        let flags = [
            HostOptions {
                noio: true,
                ..HostOptions::default()
            },
            HostOptions {
                noeval: true,
                ..HostOptions::default()
            },
            HostOptions {
                noexec: true,
                ..HostOptions::default()
            },
        ];
        for opts in flags {
            let mut i = interp(opts);
            run(
                &mut i,
                "\"1970-01-01T00:00:01Z\" time.parse time.ns time.from_ns time.ms \
                 time.from_ms time.secs time.from_secs time.iso drop \
                 time.mono time.elapsed drop 0 sleep.ms \
                 date.today dup dict \"days\" 1 set date.add date.days drop \
                 tz.list drop \"UTC\" date.today.in drop \
                 0 time.from_ns \"UTC\" time.iso.in drop \
                 0 time.from_ns \"%Y\" time.format drop \"90s\" dur.parse dur.iso drop \
                 2026 12 cal.month drop 0 time.from_ns time.rfc2822 \
                 time.parse.rfc2822 drop",
            )
            .unwrap_or_else(|e| panic!("{opts:?}: {e}"));
            assert_eq!(Vm::depth(&i), 0, "{opts:?}");
        }
    }

    /// **Criterion 4**: the reference's time words and TIME's refusals,
    /// unchanged.
    #[test]
    fn preserved_words() {
        let e = refusal("time.now println");
        assert!(
            e.ends_with("PRINTLN returns: Can not convert Value from 13"),
            "{e}"
        );
        let e = refusal("time.now convert.to_int");
        assert!(
            e.ends_with("CONVERT.TO_INTEGER returned error: Can not convert Value from 13"),
            "{e}"
        );
        let e = refusal("time.now 1 +");
        assert!(
            e.ends_with("ADD returns error: Incompartible Y argument for the math operations"),
            "{e}"
        );
        for p in ["time.now 5 <", "5 time.now <"] {
            assert!(matches!(top(p), BundValue::Bool(true, _)), "{p}");
        }
        assert_eq!(
            top("-1 time.timestamp").as_time(),
            Some(u128::MAX),
            "the wrap of -1"
        );
        let e = refusal("time.timestamp");
        assert!(
            e.ends_with("Stack is too shallow for inline time.timestamp"),
            "{e}"
        );
        let e = refusal("\"x\" time.timestamp");
        assert!(
            e.ends_with("TIME.TIMESTAMP return error: This Dynamic type is not integer"),
            "{e}"
        );
        let e = refusal("-1 sleep.seconds");
        assert!(
            e.ends_with("SLEEP::SECONDS: the clock cannot wait -1 seconds"),
            "{e}"
        );
        let e = refusal("9223372036854775807 sleep.seconds");
        assert!(
            e.ends_with("SLEEP::SECONDS: the clock cannot wait 9223372036854775807 seconds"),
            "{e}"
        );
        for p in ["list time.now push", "time.now list push"] {
            let e = refusal(p);
            assert!(
                e.ends_with("PUSH casting of list returned: Can not convert Value from 13"),
                "{p}: {e}"
            );
        }
        // What `println` prints is `as_text` of its operand.
        for (p, want) in [
            ("list time.now +", "[]"),
            ("dict \"a\" 1 set \"t\" time.now set", "{ a=1 :: }"),
        ] {
            let got = crate::console::as_text(&top(p), "PRINTLN").unwrap();
            assert_eq!(got, want, "{p}");
        }
    }

    /// **Criterion 5**: round trips, the two ends, truncation and parsing.
    #[test]
    fn round_trips() {
        for n in [0, 1, 999_999_999, AT] {
            assert_eq!(int(&format!("{n} time.from_ns time.ns")), n);
            assert_eq!(
                int(&format!("{n} time.from_ns time.iso time.parse time.ns")),
                n
            );
            let whole = n / 1_000_000_000;
            assert_eq!(int(&format!("{whole} time.from_secs time.secs")), whole);
        }
        let max = "\"9999-12-30T22:00:00.999999999Z\"";
        assert_eq!(
            text(&format!("{max} time.parse time.iso")),
            "9999-12-30T22:00:00.999999999Z"
        );
        let e = refusal(&format!("{max} time.parse time.ns"));
        assert!(
            e.ends_with(
                "TIME.NS returns: the instant is past what an INTEGER of nanoseconds holds"
            ),
            "{e}"
        );
        for w in ["time.from_ns", "time.from_ms", "time.from_secs"] {
            let e = refusal(&format!("-1 {w}"));
            assert!(
                e.contains("is before 1970-01-01T00:00:00Z, which a TIME cannot hold"),
                "{w}: {e}"
            );
        }
        assert!(refusal("-1 time.from_ns").ends_with(
            "TIME.FROM_NS returns: 1969-12-31T23:59:59.999999999Z is before \
                 1970-01-01T00:00:00Z, which a TIME cannot hold"
        ));
        assert_eq!(
            int(&format!("{AT} time.from_ns time.ms")),
            1_797_544_291_500
        );
        assert_eq!(int(&format!("{AT} time.from_ns time.secs")), 1_797_544_291);
        assert_eq!(int("1797544291500 time.from_ms time.ns"), AT);
        assert_eq!(int("1999999 time.from_ns time.ms"), 1);
        assert_eq!(
            text(&format!("{AT} time.from_ns time.iso")),
            "2026-12-17T21:51:31.5Z"
        );
        assert_eq!(text("0 time.from_ns time.iso"), "1970-01-01T00:00:00Z");
        let e = refusal("\"2026-12-17T16:51:31\" time.parse");
        assert!(
            e.contains("TIME.PARSE returns: ") && e.contains("offset"),
            "{e}"
        );
        assert_eq!(
            text("\"2016-12-31T23:59:60Z\" time.parse time.iso"),
            "2016-12-31T23:59:59Z"
        );
        // A TIME past `Timestamp::MAX`, which only the wrap makes (§S2).
        let e = refusal("-1 time.timestamp time.iso");
        assert!(
            e.ends_with(&format!(
                "TIME.ISO returns: the instant {} ns is past 9999-12-30T22:00:00.999999999Z",
                u128::MAX
            )),
            "{e}"
        );
        // Past `Timestamp::MAX` when made.
        let e = refusal("9223372036854775807 time.from_secs");
        assert!(
            e.contains("TIME.FROM_SECS returns: the instant ")
                && e.ends_with(" ns is past 9999-12-30T22:00:00.999999999Z"),
            "{e}"
        );
        let e = refusal("\"x\" time.ns");
        assert!(
            e.ends_with("TIME.NS returns: the instant is STRING, not a TIME"),
            "{e}"
        );
        let e = refusal("1.5 time.from_ns");
        assert!(
            e.ends_with("TIME.FROM_NS returns: the count is FLOAT, not an INTEGER"),
            "{e}"
        );
        let e = refusal("1969 time.parse");
        assert!(
            e.ends_with("TIME.PARSE returns: the text is INTEGER, not a STRING"),
            "{e}"
        );
    }

    /// **Criterion 6**: the monotonic clock, and `sleep.ms`.
    #[test]
    fn the_clocks() {
        let mut i = interp(HostOptions::default());
        let mut last = i64::MIN;
        for _ in 0..10_000 {
            run(&mut i, "time.mono").unwrap();
            let n = Vm::pull(&mut i).and_then(|v| v.as_int()).unwrap();
            assert!(n >= last, "{n} after {last}");
            last = n;
        }
        assert!(int("time.mono 10 sleep.ms time.elapsed") >= 10_000_000);
        let start = std::time::Instant::now();
        let e = refusal("-1 sleep.ms");
        assert!(
            e.ends_with("SLEEP.MS returns: the count is negative"),
            "{e}"
        );
        assert!(start.elapsed() < std::time::Duration::from_secs(1));
        // No upper refusal (the RFC's dated note on criterion 6): the
        // largest count is a wait `Instant` holds, so it is not run here.
        assert!(
            Instant::now()
                .checked_add(Duration::from_millis(i64::MAX as u64))
                .is_some()
        );
    }

    /// A date MAP's source.
    fn date(y: i64, m: i64, d: i64) -> String {
        format!("dict \"year\" {y} set \"month\" {m} set \"day\" {d} set")
    }

    /// A span MAP's source, from its pairs.
    fn span(pairs: &[(&str, i64)]) -> String {
        pairs.iter().fold("dict".to_string(), |acc, (k, v)| {
            format!("{acc} \"{k}\" {v} set")
        })
    }

    /// The INTEGERs of a MAP on top, sorted by key, as `k=v` text.
    fn fields(src: &str) -> String {
        let v = top(src);
        let m = v.as_map().unwrap_or_else(|| panic!("{src}: not a MAP"));
        m.iter()
            .map(|(k, v)| match v.as_int() {
                Some(n) => format!("{k}={n}"),
                None => format!("{k}={}", v.as_str().unwrap_or_default()),
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// The ISO text of each date MAP in the LIST on top.
    fn dates(src: &str) -> Vec<String> {
        let v = top(src);
        let items = v.as_list().unwrap_or_else(|| panic!("{src}: not a LIST"));
        items
            .iter()
            .map(|d| {
                let m = d.as_map().unwrap_or_else(|| panic!("{src}: not a date"));
                civil_date("TEST", m).unwrap().to_string()
            })
            .collect()
    }

    /// **Criterion 7**, M2's part: under a fixed clock `date.today` is that
    /// clock's date.
    #[test]
    fn date_today_reads_the_set_clock() {
        fn wall() -> u128 {
            1_797_544_291_500_000_000
        }
        fn mono() -> u128 {
            0
        }
        let mut i = interp(HostOptions::default());
        Vm::context_mut(&mut i).clock = Some(bund2_api::os::Clock { wall, mono });
        run(&mut i, "date.today date.iso").unwrap();
        assert_eq!(
            Vm::peek(&i).and_then(|v| v.as_str()).as_deref(),
            Some("2026-12-17")
        );
        // Unset, it is the real clock's date in UTC.
        let today = Timestamp::now().to_zoned(TimeZone::UTC).date().to_string();
        let got = text("date.today date.iso");
        let after = Timestamp::now().to_zoned(TimeZone::UTC).date().to_string();
        assert!(got == today || got == after, "{got}");
    }

    /// **Criterion 8**: exact arithmetic and fields.
    #[test]
    fn exact_arithmetic() {
        assert_eq!(int("0 time.from_ns 5 time.add time.ns"), 5);
        assert_eq!(int("5 time.from_ns 5 time.sub time.ns"), 0);
        let e = refusal("5 time.from_ns 6 time.sub");
        assert!(
            e.ends_with(
                "TIME.SUB returns: 1969-12-31T23:59:59.999999999Z is before \
                 1970-01-01T00:00:00Z, which a TIME cannot hold"
            ),
            "{e}"
        );
        let e = refusal("\"9999-12-30T22:00:00.999999999Z\" time.parse 1 time.add");
        assert!(
            e.contains("TIME.ADD returns: the instant ")
                && e.ends_with(" ns is past 9999-12-30T22:00:00.999999999Z"),
            "{e}"
        );
        let e = refusal("0 time.from_ns 1 -9223372036854775807 - time.sub");
        assert!(
            e.ends_with("TIME.SUB returns: the duration -9223372036854775808 cannot be negated"),
            "{e}"
        );
        assert_eq!(int("0 time.from_ns 5 time.from_ns time.diff"), 5);
        assert_eq!(int("5 time.from_ns 0 time.from_ns time.diff"), -5);
        let e = refusal("0 time.from_ns \"2262-04-12T00:00:00Z\" time.parse time.diff");
        assert!(
            e.contains("TIME.DIFF returns: the difference ")
                && e.ends_with(" ns is past what an INTEGER holds"),
            "{e}"
        );
        assert_eq!(
            text(&format!(
                "{AT} time.from_ns 86400000000000 time.trunc time.iso"
            )),
            "2026-12-17T00:00:00Z"
        );
        assert_eq!(int("15 time.from_ns 10 time.round time.ns"), 20);
        assert_eq!(int("14 time.from_ns 10 time.round time.ns"), 10);
        assert_eq!(int("19 time.from_ns 10 time.trunc time.ns"), 10);
        for w in ["time.trunc", "time.round"] {
            let e = refusal(&format!("0 time.from_ns 0 {w}"));
            assert!(
                e.ends_with(&format!(
                    "{} returns: the increment 0 is not positive",
                    w.to_uppercase()
                )),
                "{e}"
            );
        }
        assert_eq!(
            fields(&format!("{AT} time.from_ns time.fields")),
            "day=17 hour=21 minute=51 month=12 nanosecond=500000000 offset=0 \
             second=31 weekday=4 yday=351 year=2026 zone=UTC"
        );
        assert_eq!(
            int(&format!(
                "{AT} time.from_ns time.fields time.from_fields time.ns"
            )),
            AT
        );
        assert_eq!(
            text(&format!("{} time.from_fields time.iso", date(2026, 12, 17))),
            "2026-12-17T00:00:00Z"
        );
        // `offset` and `zone` are ignored (T2).
        assert_eq!(
            text(&format!(
                "{} \"offset\" -18000 set \"zone\" \"America/New_York\" set \
                 time.from_fields time.iso",
                date(2026, 12, 17)
            )),
            "2026-12-17T00:00:00Z"
        );
        let e = refusal(&format!("{} time.from_fields", date(1969, 12, 31)));
        assert!(
            e.ends_with(
                "TIME.FROM_FIELDS returns: 1969-12-31T00:00:00Z is before \
                 1970-01-01T00:00:00Z, which a TIME cannot hold"
            ),
            "{e}"
        );
        let e = refusal(&format!("{} time.from_fields", date(-9999, 1, 1)));
        assert!(
            e.ends_with(
                "TIME.FROM_FIELDS returns: -009999-01-01T00:00:00Z is before \
                 1970-01-01T00:00:00Z, which a TIME cannot hold"
            ),
            "{e}"
        );
        let e = refusal(&format!("{} time.from_fields", date(9999, 12, 31)));
        assert!(
            e.ends_with(
                "TIME.FROM_FIELDS returns: 9999-12-31T00:00:00Z is past \
                 9999-12-30T22:00:00.999999999Z"
            ),
            "{e}"
        );
        let e = refusal(&format!(
            "{} \"hour\" 24 set time.from_fields",
            date(2026, 1, 1)
        ));
        assert!(
            e.contains("TIME.FROM_FIELDS returns: the time is parameter 'hour'"),
            "{e}"
        );
    }

    /// **Criterion 9**: the calendar.
    #[test]
    fn the_calendar() {
        let iso = |src: String| text(&format!("{src} date.iso"));
        assert_eq!(
            iso(format!(
                "{} {} date.add",
                date(2026, 1, 31),
                span(&[("months", 1)])
            )),
            "2026-02-28"
        );
        assert_eq!(
            iso(format!(
                "{} {} date.add",
                date(2024, 2, 29),
                span(&[("years", 1)])
            )),
            "2025-02-28"
        );
        assert_eq!(
            iso(format!(
                "{} {} date.add",
                date(2026, 3, 1),
                span(&[("days", -1)])
            )),
            "2026-02-28"
        );
        assert_eq!(
            iso(format!("{} dict date.add", date(2026, 3, 1))),
            "2026-03-01"
        );
        let e = refusal(&format!(
            "{} {} date.add",
            date(2026, 1, 31),
            span(&[("hours", 5)])
        ));
        assert!(
            e.ends_with("DATE.ADD returns: date.add takes years, months, weeks and days"),
            "{e}"
        );
        assert_eq!(
            fields(&format!(
                "{} {} date.diff",
                date(1960, 5, 3),
                date(2026, 12, 17)
            )),
            "days=14 months=7 years=66"
        );
        assert_eq!(
            fields(&format!(
                "{} {} date.diff",
                date(2026, 12, 17),
                date(1960, 5, 3)
            )),
            "days=-14 months=-7 years=-66"
        );
        assert_eq!(
            fields(&format!("{} dup date.diff", date(2026, 12, 17))),
            "days=0 months=0 years=0"
        );
        assert_eq!(
            int(&format!(
                "{} {} date.days",
                date(1960, 5, 3),
                date(2026, 12, 17)
            )),
            24_334
        );
        assert_eq!(
            int(&format!(
                "{} {} date.days",
                date(2026, 12, 17),
                date(1960, 5, 3)
            )),
            -24_334
        );
        assert_eq!(
            int(&format!(
                "{} {} date.cmp",
                date(2026, 12, 16),
                date(2026, 12, 17)
            )),
            1
        );
        assert_eq!(
            int(&format!(
                "{} {} date.cmp",
                date(2026, 12, 17),
                date(2026, 12, 16)
            )),
            -1
        );
        assert_eq!(int(&format!("{} dup date.cmp", date(2026, 12, 17))), 0);
        assert_eq!(int(&format!("{} date.weekday", date(2026, 12, 17))), 4);
        assert_eq!(int(&format!("{} date.yday", date(2026, 12, 17))), 351);
        assert_eq!(
            fields(&format!("{} date.isoweek", date(2026, 12, 31))),
            "week=53 weekday=4 year=2026"
        );
        assert_eq!(
            fields(&format!("{} date.isoweek", date(2027, 1, 1))),
            "week=53 weekday=5 year=2026"
        );
        assert_eq!(
            text("\"-000044-03-15\" date.parse date.iso"),
            "-000044-03-15"
        );
        assert_eq!(
            fields("\"-000044-03-15\" date.parse"),
            "day=15 month=3 year=-44"
        );
        assert_eq!(text("\"2026-12-17\" date.parse date.iso"), "2026-12-17");
        assert_eq!(text("\"+002026-12-17\" date.parse date.iso"), "2026-12-17");
        for bad in [
            "2026-12-17T10:00",
            "20261217",
            "2026-12-17[UTC]",
            " 2026-12-17",
            "26-12-17",
        ] {
            let e = refusal(&format!("{bad:?} date.parse"));
            assert!(
                e.ends_with(&format!(
                    "DATE.PARSE returns: the text {bad:?} is not YYYY-MM-DD or ±YYYYYY-MM-DD"
                )),
                "{bad}: {e}"
            );
        }
        let e = refusal("\"2026-02-30\" date.parse");
        assert!(
            e.contains("DATE.PARSE returns: ") && e.contains("'day'"),
            "{e}"
        );
        let e = refusal(&format!("{} date.iso", date(2026, 2, 30)));
        assert!(
            e.contains("DATE.ISO returns: the date is parameter 'day' for `2026-02` is invalid"),
            "{e}"
        );
        let e = refusal(&format!("{} date.iso", date(100_000, 1, 1)));
        assert!(
            e.ends_with(
                "DATE.ISO returns: the date is parameter 'year' is not in the required \
                 range of -9999..=9999"
            ),
            "{e}"
        );
        let e = refusal("dict \"year\" 2026 set \"month\" 1 set date.iso");
        assert!(e.ends_with("DATE.ISO returns: the date has no day"), "{e}");
        let e = refusal("dict \"year\" 2026 set \"month\" 1 set \"day\" \"1\" set date.iso");
        assert!(
            e.ends_with("DATE.ISO returns: the date's day is STRING, not an INTEGER"),
            "{e}"
        );
        let e = refusal("1 date.iso");
        assert!(
            e.ends_with("DATE.ISO returns: the date is INTEGER, not a MAP"),
            "{e}"
        );
        // Spans (§S2).
        let e = refusal(&format!(
            "{} {} date.add",
            date(2026, 1, 1),
            span(&[("months", 1), ("days", -1)])
        ));
        assert!(e.ends_with("DATE.ADD returns: the span mixes signs"), "{e}");
        let e = refusal(&format!(
            "{} {} date.add",
            date(2026, 1, 1),
            span(&[("years", 19_999)])
        ));
        assert!(
            e.ends_with(
                "DATE.ADD returns: the span is parameter 'years' is not in the required \
                 range of -19998..=19998"
            ),
            "{e}"
        );
        let e = refusal(&format!(
            "{} {} date.add",
            date(2026, 1, 1),
            span(&[("fortnights", 1)])
        ));
        assert!(
            e.ends_with("DATE.ADD returns: the span has an unknown key fortnights"),
            "{e}"
        );
        let e = refusal(&format!(
            "{} {} date.add",
            date(9999, 12, 31),
            span(&[("days", 1)])
        ));
        assert!(
            e.contains("DATE.ADD returns: the date is parameter 'year'"),
            "{e}"
        );
        // Ranges (T12, T13).
        assert_eq!(
            dates(&format!(
                "{} {} {} date.range",
                date(2026, 1, 31),
                date(2026, 4, 30),
                span(&[("months", 1)])
            )),
            ["2026-01-31", "2026-02-28", "2026-03-31", "2026-04-30"]
        );
        assert_eq!(
            dates(&format!(
                "{} {} {} date.range",
                date(2026, 1, 2),
                date(2026, 1, 1),
                span(&[("days", 1)])
            )),
            Vec::<String>::new()
        );
        for step in [
            span(&[("days", 0)]),
            span(&[("days", -1)]),
            "dict".to_string(),
        ] {
            let e = refusal(&format!(
                "{} {} {step} date.range",
                date(2026, 1, 1),
                date(2026, 2, 1)
            ));
            assert!(
                e.ends_with("DATE.RANGE returns: the step is not positive"),
                "{e}"
            );
        }
        let e = refusal(&format!(
            "{} {} {} date.range",
            date(2026, 1, 1),
            date(2026, 2, 1),
            span(&[("days", 1), ("hours", 1)])
        ));
        assert!(
            e.ends_with("DATE.RANGE returns: date.range takes years, months, weeks and days"),
            "{e}"
        );
        let mut i = interp(HostOptions::default());
        Vm::context_mut(&mut i).pipe_bound = 3;
        let src = |end: i64| {
            format!(
                "{} {} {} date.range",
                date(2026, 1, 1),
                date(2026, 1, end),
                span(&[("days", 1)])
            )
        };
        run(&mut i, &src(3)).unwrap();
        assert_eq!(
            Vm::pull(&mut i).and_then(|v| v.as_list().map(<[_]>::len)),
            Some(3)
        );
        let e = run(&mut i, &src(4)).unwrap_err();
        assert!(
            e.ends_with("DATE.RANGE returns: the range has more than 3 dates"),
            "{e}"
        );
        // A range running to the last date `jiff` holds ends there.
        assert_eq!(
            dates(&format!(
                "{} {} {} date.range",
                date(9999, 12, 30),
                date(9999, 12, 31),
                span(&[("days", 1)])
            )),
            ["9999-12-30", "9999-12-31"]
        );
        // Periods (T11).
        for (unit, first, last) in [
            ("week", "2026-12-14", "2026-12-20"),
            ("month", "2026-12-01", "2026-12-31"),
            ("year", "2026-01-01", "2026-12-31"),
        ] {
            assert_eq!(
                iso(format!("{} \"{unit}\" date.start_of", date(2026, 12, 17))),
                first
            );
            assert_eq!(
                iso(format!("{} \"{unit}\" date.end_of", date(2026, 12, 17))),
                last
            );
        }
        let e = refusal(&format!("{} \"day\" date.start_of", date(2026, 12, 17)));
        assert!(
            e.ends_with(
                "DATE.START_OF returns: the unit is \"day\", not \"week\", \"month\" or \"year\""
            ),
            "{e}"
        );
        // Leap years and month lengths (T10).
        for (y, leap) in [(2024, true), (2000, true), (1900, false), (2026, false)] {
            assert!(
                matches!(top(&format!("{y} date.is_leap")), BundValue::Bool(b, _) if b == leap),
                "{y}"
            );
        }
        assert_eq!(int("2026 2 date.days_in_month"), 28);
        assert_eq!(int("2024 2 date.days_in_month"), 29);
        assert_eq!(int("2026 12 date.days_in_month"), 31);
        let e = refusal("2026 13 date.days_in_month");
        assert!(
            e.ends_with("DATE.DAYS_IN_MONTH returns: the month 13 is not 1 to 12"),
            "{e}"
        );
    }

    /// A date-time MAP's source.
    fn datetime(y: i64, mo: i64, d: i64, h: i64, mi: i64) -> String {
        format!("{} \"hour\" {h} set \"minute\" {mi} set", date(y, mo, d))
    }

    /// The instant RFC 3339 text names, as source.
    fn at(iso: &str) -> String {
        format!("\"{iso}\" time.parse")
    }

    const NY: &str = "\"America/New_York\"";

    /// **Criterion 10**: zones, gaps and folds, and calendar arithmetic
    /// across DST, in America/New_York (measured, `jiff` 0.2.46). Needs the
    /// system database to hold it (Q75).
    #[test]
    fn zones() {
        // §S5's table, through `time.from_fields.in.opts`.
        for (wall, cases) in [
            (
                datetime(2026, 3, 8, 2, 30),
                [
                    ("compatible", Some("2026-03-08T03:30:00-04:00")),
                    ("earlier", Some("2026-03-08T01:30:00-05:00")),
                    ("later", Some("2026-03-08T03:30:00-04:00")),
                    ("reject", None),
                ],
            ),
            (
                datetime(2026, 11, 1, 1, 30),
                [
                    ("compatible", Some("2026-11-01T01:30:00-04:00")),
                    ("earlier", Some("2026-11-01T01:30:00-04:00")),
                    ("later", Some("2026-11-01T01:30:00-05:00")),
                    ("reject", None),
                ],
            ),
        ] {
            for (d, want) in cases {
                let src = format!(
                    "{wall} {NY} dict \"disambiguation\" \"{d}\" set time.from_fields.in.opts"
                );
                match want {
                    Some(w) => assert_eq!(text(&format!("{src} {NY} time.iso.in")), w, "{d}"),
                    None => {
                        let e = refusal(&src);
                        assert!(
                            e.contains("TIME.FROM_FIELDS.IN.OPTS returns: ")
                                && (e.contains("falls into a gap between offsets -05 and -04")
                                    || e.contains("falls into a fold between offsets -04 and -05")),
                            "{e}"
                        );
                    }
                }
            }
        }
        // `time.from_fields.in` is "compatible".
        assert_eq!(
            text(&format!(
                "{} {NY} time.from_fields.in {NY} time.iso.in",
                datetime(2026, 3, 8, 2, 30)
            )),
            "2026-03-08T03:30:00-04:00"
        );
        // Noon + 1 day and + 24 hours across the spring change.
        let noon = at("2026-03-07T17:00:00Z");
        assert_eq!(
            text(&format!(
                "{noon} {} {NY} time.add.in {NY} time.iso.in",
                span(&[("days", 1)])
            )),
            "2026-03-08T12:00:00-04:00"
        );
        assert_eq!(
            text(&format!(
                "{noon} {} {NY} time.add.in {NY} time.iso.in",
                span(&[("hours", 24)])
            )),
            "2026-03-08T13:00:00-04:00"
        );
        assert_eq!(
            text(&format!(
                "{} {} {NY} time.add.in {NY} time.iso.in",
                at("2026-03-08T16:00:00Z"),
                span(&[("days", -1)])
            )),
            "2026-03-07T12:00:00-05:00"
        );
        assert_eq!(int(&format!("0 time.from_ns {NY} tz.offset")), -18_000);
        assert_eq!(
            text(&format!("0 time.from_ns {NY} time.iso.in")),
            "1969-12-31T19:00:00-05:00"
        );
        assert_eq!(
            fields(&format!("0 time.from_ns {NY} time.fields.in")),
            "day=31 hour=19 minute=0 month=12 nanosecond=0 offset=-18000 second=0 \
             weekday=3 yday=365 year=1969 zone=America/New_York"
        );
        let e = refusal(&format!(
            "0 time.from_ns {NY} time.fields.in time.from_fields"
        ));
        assert!(
            e.ends_with(
                "TIME.FROM_FIELDS returns: 1969-12-31T19:00:00Z is before \
                 1970-01-01T00:00:00Z, which a TIME cannot hold"
            ),
            "{e}"
        );
        assert_eq!(
            int(&format!(
                "0 time.from_ns {NY} time.fields.in {NY} time.from_fields.in time.ns"
            )),
            0
        );
        // A POSIX rule (T18).
        let rule = "\"EST5EDT,M3.2.0,M11.1.0\"";
        assert_eq!(
            fields(&format!("0 time.from_ns {rule} time.fields.in")),
            "day=31 hour=19 minute=0 month=12 nanosecond=0 offset=-18000 second=0 \
             weekday=3 yday=365 year=1969 zone=EST5EDT,M3.2.0,M11.1.0"
        );
        assert_eq!(
            int(&format!(
                "0 time.from_ns {rule} time.fields.in {rule} time.from_fields.in time.ns"
            )),
            0
        );
        // Calendar difference: a day, though 23 hours pass (T9).
        assert_eq!(
            fields(&format!(
                "{noon} {} {NY} time.diff.in",
                at("2026-03-08T16:00:00Z")
            )),
            "days=1 hours=0 microseconds=0 milliseconds=0 minutes=0 months=0 \
             nanoseconds=0 seconds=0 weeks=0 years=0"
        );
        // Landing in the gap, by option.
        let two30 = at("2026-03-07T07:30:00Z");
        for (d, want) in [
            ("compatible", Some("2026-03-08T03:30:00-04:00")),
            ("later", Some("2026-03-08T03:30:00-04:00")),
            ("earlier", Some("2026-03-08T01:30:00-05:00")),
            ("reject", None),
        ] {
            let src = format!(
                "{two30} {} {NY} dict \"disambiguation\" \"{d}\" set time.add.in.opts",
                span(&[("days", 1)])
            );
            match want {
                Some(w) => assert_eq!(text(&format!("{src} {NY} time.iso.in")), w, "{d}"),
                None => assert!(
                    refusal(&src).contains("falls into a gap between offsets -05 and -04"),
                    "{d}"
                ),
            }
        }
        // Options refused naming the key (T17).
        for w in ["time.from_fields.in.opts", "time.add.in.opts"] {
            let pre = if w == "time.add.in.opts" {
                format!("{two30} dict")
            } else {
                datetime(2026, 1, 1, 0, 0)
            };
            let e = refusal(&format!("{pre} {NY} dict \"fold\" 1 set {w}"));
            assert!(
                e.ends_with(&format!(
                    "{} returns: unknown option fold",
                    w.to_uppercase()
                )),
                "{e}"
            );
            let e = refusal(&format!(
                "{pre} {NY} dict \"disambiguation\" \"first\" set {w}"
            ));
            assert!(
                e.ends_with(&format!(
                    "{} returns: option disambiguation must be \"compatible\", \"earlier\", \
                     \"later\" or \"reject\"",
                    w.to_uppercase()
                )),
                "{e}"
            );
        }
        // Periods; a midnight in a gap starts at the first instant that exists.
        let noon8 = at("2026-03-08T16:00:00Z");
        assert_eq!(
            text(&format!(
                "{noon8} \"day\" {NY} time.start_of.in {NY} time.iso.in"
            )),
            "2026-03-08T00:00:00-05:00"
        );
        let havana = "\"America/Havana\"";
        assert_eq!(
            text(&format!(
                "{noon8} \"day\" {havana} time.start_of.in {havana} time.iso.in"
            )),
            "2026-03-08T01:00:00-04:00"
        );
        for (unit, want) in [
            ("week", "2026-03-02T00:00:00-05:00"),
            ("month", "2026-03-01T00:00:00-05:00"),
            ("year", "2026-01-01T00:00:00-05:00"),
        ] {
            assert_eq!(
                text(&format!(
                    "{noon8} \"{unit}\" {NY} time.start_of.in {NY} time.iso.in"
                )),
                want,
                "{unit}"
            );
        }
        let e = refusal(&format!("{noon8} \"hour\" {NY} time.start_of.in"));
        assert!(
            e.ends_with(
                "TIME.START_OF.IN returns: the unit is \"hour\", not \"day\", \"week\", \
                 \"month\" or \"year\""
            ),
            "{e}"
        );
        // The fold's second occurrence (T18).
        let second = at("2026-11-01T06:30:00Z");
        let f = fields(&format!("{second} {NY} time.fields.in"));
        assert!(
            f.contains("hour=1 ") && f.contains("minute=30 ") && f.contains("offset=-18000 "),
            "{f}"
        );
        assert_eq!(
            text(&format!(
                "{second} {NY} time.fields.in {NY} time.from_fields.in time.iso"
            )),
            "2026-11-01T05:30:00Z"
        );
        assert_eq!(
            text(&format!(
                "{second} {NY} time.fields.in {NY} dict \"disambiguation\" \"later\" set \
                 time.from_fields.in.opts time.iso"
            )),
            "2026-11-01T06:30:00Z"
        );
        // Case: IANA names in any case, "UTC" in any case, "local" exactly.
        assert!(
            fields("0 time.from_ns \"america/new_york\" time.fields.in")
                .ends_with("zone=America/New_York")
        );
        assert!(
            fields("0 time.from_ns \"utc\" time.fields.in")
                .ends_with("offset=0 second=0 weekday=4 yday=1 year=1970 zone=UTC")
        );
        for z in ["LOCAL", "Mars/Olympus"] {
            let e = refusal(&format!("0 time.from_ns \"{z}\" tz.offset"));
            assert!(
                e.ends_with(&format!("TZ.OFFSET returns: no time zone {z}")),
                "{e}"
            );
        }
        // The database's names, sorted.
        let list = top("tz.list");
        let names: Vec<String> = list
            .as_list()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        assert!(names.windows(2).all(|w| w[0] <= w[1]));
        assert!(names.iter().any(|n| n == "America/New_York"));
        assert!(names.iter().any(|n| n == "UTC"));
    }

    /// **Criterion 10**, the VM's `TZ`: `"local"` and `tz.local` follow
    /// `env.set`, never the process's `TZ`, which no test sets.
    #[test]
    fn local_follows_the_vm_s_tz() {
        fn wall() -> u128 {
            1_797_544_291_500_000_000
        }
        fn mono() -> u128 {
            0
        }
        for (tz, name, today) in [
            ("Asia/Tokyo", "Asia/Tokyo", "2026-12-18"),
            ("America/New_York", "America/New_York", "2026-12-17"),
            (":asia/tokyo", "Asia/Tokyo", "2026-12-18"),
            (
                "EST5EDT,M3.2.0,M11.1.0",
                "EST5EDT,M3.2.0,M11.1.0",
                "2026-12-17",
            ),
        ] {
            let mut i = interp(HostOptions::default());
            Vm::context_mut(&mut i).clock = Some(bund2_api::os::Clock { wall, mono });
            run(
                &mut i,
                &format!("\"TZ\" \"{tz}\" env.set tz.local \"local\" date.today.in date.iso"),
            )
            .unwrap();
            let iso = Vm::pull(&mut i).and_then(|v| v.as_str());
            let local = Vm::pull(&mut i).and_then(|v| v.as_str());
            assert_eq!(local.as_deref(), Some(name), "{tz}");
            assert_eq!(iso.as_deref(), Some(today), "{tz}");
        }
        let mut i = interp(HostOptions::default());
        let e = run(&mut i, "\"TZ\" \"Mars/Olympus\" env.set tz.local").unwrap_err();
        assert!(
            e.ends_with("TZ.LOCAL returns: no time zone Mars/Olympus"),
            "{e}"
        );
        // `"local"` names a rule in `TZ` by the rule.
        assert!(
            fields(
                "\"TZ\" \"EST5EDT,M3.2.0,M11.1.0\" env.set 0 time.from_ns \"local\" time.fields.in"
            )
            .ends_with("zone=EST5EDT,M3.2.0,M11.1.0")
        );
    }

    /// **Criterion 10**, `"UTC"` without the database: Bund2's zone function
    /// takes the database, and `jiff`'s empty one refuses every name.
    #[test]
    fn utc_needs_no_database() {
        let none = TimeZoneDatabase::none();
        for z in ["UTC", "utc", "Utc"] {
            let (tz, name) = named_zone("T", z, &none).unwrap();
            assert_eq!(tz, TimeZone::UTC, "{z}");
            assert_eq!(name, "UTC");
        }
        let (_, name) = named_zone("T", "EST5EDT,M3.2.0,M11.1.0", &none).unwrap();
        assert_eq!(name, "EST5EDT,M3.2.0,M11.1.0");
        let e = named_zone("T", "America/New_York", &none).unwrap_err().0;
        assert_eq!(e, "T returns: no time zone America/New_York");
    }

    /// **Criterion 10**, §S6's lookup given scratch files (T15): a link into
    /// a `zoneinfo` directory names its zone; a copied TZif file has no
    /// name; a missing path is step 3's refusal.
    #[test]
    fn the_local_lookup() {
        let db = jiff::tz::db();
        let dir = std::env::temp_dir().join(format!("bund2-tz-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let zones = dir.join("zoneinfo/Test");
        std::fs::create_dir_all(&zones).unwrap();
        let tzif = std::fs::read("/usr/share/zoneinfo/America/New_York").unwrap();
        std::fs::write(zones.join("Zone"), &tzif).unwrap();
        let link = dir.join("localtime-link");
        std::os::unix::fs::symlink(zones.join("Zone"), &link).unwrap();
        let (tz, name) = local_zone("T", None, &link, db).unwrap();
        assert_eq!(name.as_deref(), Some("Test/Zone"));
        assert_eq!(tz.to_offset(Timestamp::UNIX_EPOCH).seconds(), -18_000);
        let copy = dir.join("localtime-copy");
        std::fs::write(&copy, &tzif).unwrap();
        let (tz, name) = local_zone("T", None, &copy, db).unwrap();
        assert_eq!(name, None, "a copy has no name, and tz.local refuses it");
        assert_eq!(tz.to_offset(Timestamp::UNIX_EPOCH).seconds(), -18_000);
        let e = local_zone("T", None, &dir.join("missing"), db)
            .unwrap_err()
            .0;
        assert_eq!(e, format!("T returns: {NO_LOCAL}"));
        // `TZ` wins over the file, a leading `:` dropped.
        let (_, name) = local_zone(
            "T",
            Some(OsString::from(":Asia/Tokyo")),
            &dir.join("missing"),
            db,
        )
        .unwrap();
        assert_eq!(name.as_deref(), Some("Asia/Tokyo"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The RFC's instant, as source.
    fn at_src() -> String {
        format!("{AT} time.from_ns")
    }

    /// Asserts `src` is refused with a reason ending in `want`.
    fn refused(src: &str, want: &str) {
        refused_text(&refusal(src), want);
    }

    fn refused_text(e: &str, want: &str) {
        assert!(e.ends_with(want), "{e}\nwant: {want}");
    }

    /// **Criterion 11**: formats, durations as text, RFC 2822 and strict
    /// parsing (all measured, `jiff` 0.2.46).
    #[test]
    fn formats() {
        let t = at_src();
        assert_eq!(
            text(&format!(r#"{t} "%Y-%m-%d %H:%M:%S %a %b" time.format"#)),
            "2026-12-17 21:51:31 Thu Dec"
        );
        assert_eq!(text(&format!(r#"{t} "%z %Z" time.format"#)), "+0000 UTC");
        refused(
            r#""2026-12-17 21:51:31" "%Y-%m-%d %H:%M:%S" time.parse.format"#,
            r#"TIME.PARSE.FORMAT returns: "2026-12-17 21:51:31": offset required to parse timestamp"#,
        );
        assert_eq!(
            int(r#""2026-12-17 16:51:31 -0500" "%Y-%m-%d %H:%M:%S %z" time.parse.format time.ns"#),
            1_797_544_291_000_000_000
        );
        let e = refusal(r#""2026-12-17 x" "%Y-%m-%d" time.parse.format"#);
        assert!(e.contains("remains unparsed"), "{e}");
        // Durations.
        assert_eq!(int(r#""90s" dur.parse"#), 90_000_000_000);
        for s in ["1h30m", "1h 30m", "PT1H30M"] {
            assert_eq!(int(&format!("\"{s}\" dur.parse")), 5_400_000_000_000, "{s}");
        }
        assert_eq!(int(r#""-90s" dur.parse"#), -90_000_000_000);
        let e = refusal(r#""1d" dur.parse"#);
        assert!(
            e.contains(r#"DUR.PARSE returns: "1d": "#)
                && e.contains(
                    "parsing calendar units (days in this case) in this context is not supported"
                ),
            "{e}"
        );
        let e = refusal(r#""PT3000000H" dur.parse"#);
        refused_text(
            &e,
            r#"DUR.PARSE returns: "PT3000000H" is past what an INTEGER of nanoseconds holds"#,
        );
        let span_text = "days=3 hours=4 microseconds=0 milliseconds=0 minutes=0 months=2 \
                         nanoseconds=0 seconds=0 weeks=0 years=1";
        assert_eq!(fields(r#""P1Y2M3DT4H" dur.span"#), span_text);
        assert_eq!(fields(r#""1y 2mo 3d 4h" dur.span"#), span_text);
        assert_eq!(text("5400000000000 dur.format"), "1h 30m");
        assert_eq!(text("5400000000000 dur.iso"), "PT1H30M");
        let s = span(&[("years", 1), ("months", 2), ("days", 3), ("hours", 4)]);
        assert_eq!(text(&format!("{s} dur.format")), "1y 2mo 3d 4h");
        assert_eq!(text(&format!("{s} dur.iso")), "P1Y2M3DT4H");
        assert_eq!(text("0 dur.format"), "0s");
        assert_eq!(text("dict dur.iso"), "PT0S");
        refused(
            r#""1h" dur.format"#,
            "DUR.FORMAT returns: the duration is STRING, not an INTEGER or a span MAP",
        );
        refused(
            &format!("{} dur.iso", span(&[("days", 1), ("hours", -1)])),
            "DUR.ISO returns: the span mixes signs",
        );
        // Zones and dates.
        assert_eq!(
            text(&format!(
                r#"0 time.from_ns "%Y-%m-%d %H:%M:%S %z" {NY} time.format.in"#
            )),
            "1969-12-31 19:00:00 -0500"
        );
        let d = date(2026, 12, 17);
        assert_eq!(
            text(&format!(r#"{d} "%d %b %Y" date.format"#)),
            "17 Dec 2026"
        );
        assert_eq!(
            fields(r#""17 Dec 2026" "%d %b %Y" date.parse.format"#),
            "day=17 month=12 year=2026"
        );
        refused(
            &format!(r#"{d} "%Y %H" date.format"#),
            "DATE.FORMAT returns: strftime formatting failed: %H failed: requires time to format",
        );
        // RFC 2822.
        const RFC: &str = "Thu, 17 Dec 2026 21:51:31 +0000";
        const WHOLE: i64 = 1_797_544_291_000_000_000;
        assert_eq!(text(&format!("{t} time.rfc2822")), RFC);
        for s in [
            RFC,
            "17 Dec 2026 21:51:31 GMT",
            "Thu, 17 Dec 2026 21:51:31 +0000 (UTC)",
            "Thu, 17 Dec 2026 21:51:31 -0000",
        ] {
            assert_eq!(
                int(&format!("\"{s}\" time.parse.rfc2822 time.ns")),
                WHOLE,
                "{s}"
            );
        }
        assert_eq!(
            int(r#""Thu, 17 Dec 2026 21:51:31 EST" time.parse.rfc2822 time.ns"#),
            WHOLE + 18_000_000_000_000
        );
        let e = refusal(r#""Wed, 17 Dec 1969 21:51:31 +0000" time.parse.rfc2822"#);
        assert!(
            e.ends_with("is before 1970-01-01T00:00:00Z, which a TIME cannot hold"),
            "{e}"
        );
        const PATTERN: &str = "%a, %d %b %Y %H:%M:%S %z";
        assert_eq!(text(&format!("{t} \"{PATTERN}\" time.format")), RFC);
        // Strict parsing: a weekday that contradicts the date.
        const WRONG: &str = "Wed, 17 Dec 2026 21:51:31 +0000";
        let e = refusal(&format!("\"{WRONG}\" time.parse.rfc2822"));
        assert!(
            e.contains(
                "found parsed weekday of `Wednesday`, but parsed datetime has weekday `Thursday`"
            ),
            "{e}"
        );
        let e = refusal(&format!("\"{WRONG}\" \"{PATTERN}\" time.parse.format"));
        assert!(
            e.contains("parsed weekday `Wednesday` does not match weekday `Thursday`"),
            "{e}"
        );
    }

    /// The weeks of the LIST on top, each a LIST of INTEGERs.
    fn weeks(src: &str) -> Vec<Vec<i64>> {
        let v = top(src);
        let items = v.as_list().unwrap_or_else(|| panic!("{src}: not a LIST"));
        items
            .iter()
            .map(|w| {
                let w = w.as_list().unwrap_or_else(|| panic!("{src}: not a week"));
                w.iter().map(|d| d.as_int().unwrap()).collect()
            })
            .collect()
    }

    /// **Criterion 12**: `cal.month`, Monday first (T11).
    #[test]
    fn cal_month_weeks() {
        let w = weeks("2026 12 cal.month");
        assert_eq!(w.len(), 5);
        assert_eq!(w[0], [0, 1, 2, 3, 4, 5, 6]);
        assert_eq!(w[4], [28, 29, 30, 31, 0, 0, 0]);
        // February 2021 starts on a Monday and fills four weeks exactly.
        let w = weeks("2021 2 cal.month");
        assert_eq!(w.len(), 4);
        assert_eq!(w[0], [1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(w[3], [22, 23, 24, 25, 26, 27, 28]);
        // March 2026 starts on a Sunday and needs six.
        assert_eq!(weeks("2026 3 cal.month").len(), 6);
        refused(
            "2026 13 cal.month",
            "CAL.MONTH returns: the month 13 is not 1 to 12",
        );
        let e = refusal("10000 1 cal.month");
        assert!(e.contains("CAL.MONTH returns: the date is "), "{e}");
    }

    /// **Criterion 13**, the sweep: every other word that converts a value
    /// to text still refuses a TIME, and `len` still answers 1 for one.
    #[test]
    fn other_text_words_still_refuse_a_time() {
        for word in [
            "print",
            "println",
            "eprint",
            "eprintln",
            "console.text",
            "spinner.text",
            "convert.to_string",
            "string.upper",
            "display",
        ] {
            let e = refusal(&format!("time.now {word}"));
            assert!(e.ends_with("Can not convert Value from 13"), "{word}: {e}");
        }
        assert_eq!(int("time.now len"), 1);
    }
}
