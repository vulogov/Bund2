//! **RFC-0026 M1: the instant as a number, the clocks, RFC 3339 in UTC** —
//! §S3, D313, D314.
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
//! **The clock seam** (§S8). `time.now`, `time.mono` and `time.elapsed` read
//! the VM's [`bund2_api::os::Clock`] when the embedder set one, and the real
//! clocks otherwise. `sleep.ms` always waits on the real clock.
//!
//! Each word is Bund2's own (D72), has no `.` form, checks a shallow stack
//! before it pulls, reports a failure as `<NAME> returns: <reason>`, and is
//! registered under every flag (D313 Q12). Measured on macOS with `jiff`
//! 0.2.46; CI runs the same tests on Linux (D301 Q9).

use std::sync::OnceLock;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use bund2_api::{Error, Registry, StackEffect, Vm, WordKind};
use bund2_value::BundValue;
use jiff::Timestamp;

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

/// §S3's eleven words: name, consumed, produced. `time.now` is the
/// reference's and stays in `host`.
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
        _ => return None,
    })
}

/// Register §S3's words. Ungated: no flag stubs them (D313 Q12).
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
        assert_eq!(WORDS.len(), 11);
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
                       time.from_ns time.iso time.parse drop time.mono time.elapsed sleep.ms";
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
                 time.mono time.elapsed drop 0 sleep.ms",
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
}
