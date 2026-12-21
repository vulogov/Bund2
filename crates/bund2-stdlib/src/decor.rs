//! **Decoration** — RFC-0025 §S7, D301 Q8 B.
//!
//! `string.style` and `console.table` answer STRINGs; `term.is_tty` and
//! `term.size` ask about standard output; `eprint` and `eprintln` write the
//! program's own text to standard error. `console.text.*`, `console.box`,
//! `display` and `io.banner` are unchanged.
//!
//! **Colour follows the reporter's rule**, both layers, judged on standard
//! output, through [`bund2_api::os::colour`], reading the VM's environment
//! (R14) and the context's `nocolor` (R26). Escapes are written here, never
//! through `crossterm` or `comfy-table`'s styling, whose colour state is the
//! process's (D311 row 8).
//!
//! Each word is Bund2's own (D72), has no `.` form (R1), reports a failure
//! as `<NAME> returns: <reason>` (R2), and checks a shallow stack before it
//! pulls (§S1). Under `--noio` `term.is_tty` and `term.size` are stubs with
//! the `TERM` text (R24); the other four are ungated (D303, R16).
//!
//! Measured on macOS; CI runs the same tests on Linux (Q9).

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::io::IsTerminal as _;

use bund2_api::{Error, Registry, StackEffect, Vm, WordKind};
use bund2_value::{BundValue, LIST, MAP, STRING};
use comfy_table::modifiers::UTF8_ROUND_CORNERS;
use comfy_table::presets::UTF8_FULL;
use comfy_table::{ContentArrangement, Table};
use unicode_width::UnicodeWidthStr;

use crate::console::as_text;
use crate::host::HostOptions;
use crate::os::{fail, shallow};
use crate::pull::operand;

/// A value's type in capitals, as the refusals name it.
fn kind(v: &BundValue) -> String {
    v.type_name().to_uppercase()
}

/// Whether this VM styles what it answers now: §S7's rule over standard
/// output, the VM's `env` and `--nocolor`.
fn colour_on(vm: &dyn Vm) -> bool {
    let ctx = vm.context();
    bund2_api::os::colour(std::io::stdout().is_terminal(), ctx.nocolor, |name| {
        ctx.var_os(OsStr::new(name))
    })
}

// ---------------------------------------------------------------------------
// string.style
// ---------------------------------------------------------------------------

/// What a style name sets, and so which other names it excludes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Slot {
    /// `bold`, `dim`, `italic`, `underline`: any may join any other.
    Attribute,
    /// One foreground colour.
    Colour,
    /// One background colour.
    Background,
}

const COLOURS: [&str; 8] = [
    "black", "red", "green", "yellow", "blue", "magenta", "cyan", "white",
];

/// A name's slot, its SGR code, and the code that closes it (§S7's table,
/// D312 2026-12-12), or `None` for a name that is not a style.
fn style_name(name: &str) -> Option<(Slot, u8, u8)> {
    let attribute = match name {
        "bold" => Some((1, 22)),
        "dim" => Some((2, 22)),
        "italic" => Some((3, 23)),
        "underline" => Some((4, 24)),
        _ => None,
    };
    if let Some((open, close)) = attribute {
        return Some((Slot::Attribute, open, close));
    }
    let (slot, base, colour) = if let Some(c) = name.strip_prefix("on-bright-") {
        (Slot::Background, 100, c)
    } else if let Some(c) = name.strip_prefix("on-") {
        (Slot::Background, 40, c)
    } else if let Some(c) = name.strip_prefix("bright-") {
        (Slot::Colour, 90, c)
    } else {
        (Slot::Colour, 30, name)
    };
    let at = COLOURS.iter().position(|c| *c == colour)?;
    let at = u8::try_from(at).ok()?;
    let close = if slot == Slot::Background { 49 } else { 39 };
    Some((slot, base + at, close))
}

/// The style's names, each an (open, close) pair, checked left to right:
/// unknown, then a repeat, then a second colour or background (D312 reading
/// 18 and its 2026-12-13 ruling).
fn parse_style(word: &str, style: &str) -> Result<Vec<(u8, u8)>, Error> {
    let mut seen: Vec<&str> = Vec::new();
    let mut codes = Vec::new();
    let (mut colour, mut background) = (false, false);
    for name in style.split_ascii_whitespace() {
        let Some((slot, open, close)) = style_name(name) else {
            return Err(fail(word, format!("unknown style {name}")));
        };
        if seen.contains(&name) {
            return Err(fail(word, format!("style {style} repeats {name}")));
        }
        let taken = match slot {
            Slot::Attribute => None,
            Slot::Colour => Some(&mut colour),
            Slot::Background => Some(&mut background),
        };
        if let Some(taken) = taken {
            if *taken {
                return Err(fail(word, format!("style {style} names two colours")));
            }
            *taken = true;
        }
        seen.push(name);
        codes.push((open, close));
    }
    Ok(codes)
}

/// `string.style` — `"text" "bold red" string.style`: the text wrapped in
/// 16-colour SGR escapes, one per name in the order written, each closed by
/// its own reset in reverse order, never SGR 0 (§S7; D312, 2026-12-12). The
/// text is answered unchanged when colour is off, the style is empty or
/// whitespace, or the text is empty.
///
/// The order of the checks (D312 reading 27): the style's type, its names
/// left to right, the text's type, then the unchanged answers. So
/// `5 "bogus"` is `unknown style bogus` and `5 ""` is `the text is INTEGER,
/// not a STRING`.
fn string_style(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "STRING.STYLE";
    shallow(vm, W, 2)?;
    let style = operand(vm, W, 1)?;
    let text = operand(vm, W, 2)?;
    let style = match style.dt() {
        STRING => style.as_str().unwrap_or_default(),
        _ => {
            return Err(fail(
                W,
                format!("the style is {}, not a STRING", kind(&style)),
            ));
        }
    };
    let codes = parse_style(W, &style)?;
    let text = match text.dt() {
        STRING => text.as_str().unwrap_or_default(),
        _ => {
            return Err(fail(
                W,
                format!("the text is {}, not a STRING", kind(&text)),
            ));
        }
    };
    if codes.is_empty() || text.is_empty() || !colour_on(vm) {
        vm.push(BundValue::str(text));
        return Ok(());
    }
    let mut out = String::new();
    for (open, _) in &codes {
        out.push_str(&format!("\x1b[{open}m"));
    }
    out.push_str(&text);
    for (_, close) in codes.iter().rev() {
        out.push_str(&format!("\x1b[{close}m"));
    }
    vm.push(BundValue::str(out));
    Ok(())
}

// ---------------------------------------------------------------------------
// console.table
// ---------------------------------------------------------------------------

/// `console.table` — a LIST of MAPs or of LISTs, answered as a STRING drawn
/// with `comfy-table` (R15), preset `UTF8_FULL` with `UTF8_ROUND_CORNERS`, as
/// Bund2's other tables are (`draw_box_rows` in `console.rs`).
///
/// **Columns.** For MAPs, the first MAP's keys, then each later MAP's new
/// keys, appended; within one MAP its keys come in byte order. They are the
/// header row. A LIST of LISTs has no header. A missing key, or a LIST
/// shorter than the longest, is an empty cell. A cell is the value's text as
/// `print` writes it, and a value `print` refuses is refused the same way,
/// **but a TIME**, which is drawn as `time.iso` writes it (RFC-0026 §S9,
/// D313 Q11). Only a cell that is itself a TIME: a LIST or MAP holding one
/// still leaves it out, `[]`, as `print` does (D103).
/// `[ ]`, and an operand with no columns, answer `""`.
///
/// **Refusals**, the first one met, elements in order, an element's kind
/// before its cells: `the operand is <TYPE>, not a LIST`; `element <n> is
/// <TYPE>, not a MAP or a LIST`; `element <n> is <TYPE>, where element 1 is
/// <TYPE>` (D312 reading 17).
///
/// **Width.** At a terminal, bounded by standard output's width as
/// `term.size` reads it; elsewhere not bounded. The table never asks
/// `comfy-table` about the terminal (`force_no_tty`) and never styles
/// through it (D311 row 8).
///
/// **The header** is bold where [`bund2_api::os::colour`] says on: SGR 1
/// and 22 around the text of each header cell on each line it is drawn on,
/// nothing else (D312 row 2). A cell's own escapes are text, measured as
/// columns (D312, 2026-12-13).
fn console_table(vm: &mut dyn Vm) -> Result<(), Error> {
    const W: &str = "CONSOLE.TABLE";
    // A cell's text: a TIME as `time.iso` writes it, anything else as
    // `print` does (RFC-0026 §S9).
    let cell_text = |cell: &BundValue| match cell.as_time() {
        Some(at) => crate::time::iso_text(W, at),
        None => as_text(cell, W),
    };
    shallow(vm, W, 1)?;
    let v = operand(vm, W, 1)?;
    if v.dt() != LIST {
        return Err(fail(W, format!("the operand is {}, not a LIST", kind(&v))));
    }
    let items = v
        .as_list()
        .ok_or_else(|| Error::internal("a LIST value carried no items"))?
        .to_vec();
    let Some(first) = items.first() else {
        vm.push(BundValue::str(""));
        return Ok(());
    };
    let first_kind = first.dt();
    // Columns for MAPs, rows of cells for either.
    let mut columns: Vec<String> = Vec::new();
    let mut maps: Vec<BTreeMap<String, String>> = Vec::new();
    let mut lists: Vec<Vec<String>> = Vec::new();
    for (i, item) in items.iter().enumerate() {
        let n = i + 1;
        let dt = item.dt();
        if dt != MAP && dt != LIST {
            return Err(fail(
                W,
                format!("element {n} is {}, not a MAP or a LIST", kind(item)),
            ));
        }
        if dt != first_kind {
            return Err(fail(
                W,
                format!(
                    "element {n} is {}, where element 1 is {}",
                    kind(item),
                    kind(first)
                ),
            ));
        }
        if dt == MAP {
            let m = item
                .as_map()
                .ok_or_else(|| Error::internal("a MAP value carried no entries"))?;
            let mut row = BTreeMap::new();
            for (k, cell) in m {
                if !columns.contains(k) {
                    columns.push(k.clone());
                }
                row.insert(k.clone(), cell_text(cell)?);
            }
            maps.push(row);
        } else {
            let l = item
                .as_list()
                .ok_or_else(|| Error::internal("a LIST value carried no items"))?;
            let mut row = Vec::with_capacity(l.len());
            for cell in l {
                row.push(cell_text(cell)?);
            }
            lists.push(row);
        }
    }
    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .apply_modifier(UTF8_ROUND_CORNERS)
        .force_no_tty()
        .set_content_arrangement(ContentArrangement::Dynamic);
    if std::io::stdout().is_terminal()
        && let Some((w, _)) = terminal_size::terminal_size_of(std::io::stdout())
    {
        table.set_width(w.0);
    }
    let header = first_kind == MAP;
    if header {
        if columns.is_empty() {
            vm.push(BundValue::str(""));
            return Ok(());
        }
        table.set_header(columns.clone());
        for row in &maps {
            table.add_row(
                columns
                    .iter()
                    .map(|c| row.get(c).cloned().unwrap_or_default())
                    .collect::<Vec<_>>(),
            );
        }
    } else {
        let width = lists.iter().map(Vec::len).max().unwrap_or(0);
        if width == 0 {
            vm.push(BundValue::str(""));
            return Ok(());
        }
        for mut row in lists {
            row.resize(width, String::new());
            table.add_row(row);
        }
    }
    let drawn = table.to_string();
    let drawn = if header && colour_on(vm) {
        bold_header(&drawn)
    } else {
        drawn
    };
    vm.push(BundValue::str(drawn));
    Ok(())
}

/// A character's width as `comfy-table` measures text, through
/// `UnicodeWidthStr::width` (never `width_cjk`, which counts `─` as two).
fn columns_of(c: char) -> usize {
    let mut buf = [0u8; 4];
    UnicodeWidthStr::width(&*c.encode_utf8(&mut buf))
}

/// SGR 1 and 22 around the text of each header cell, on each header line
/// (D312 row 2).
///
/// `comfy-table` exposes no arranged widths, so each column's span is read
/// from the top border, between its corner and junction characters, in
/// display columns; the header lines are those between the top border and
/// the line `UTF8_FULL` draws under the header (`╞`). On each, a cell's text
/// is its span without the padding space at each side and with the trailing
/// fill removed; a cell with no text there gets no escapes. Reading spans by
/// column, not splitting on `┆`, keeps a key holding `│` or a wide
/// character right.
fn bold_header(drawn: &str) -> String {
    let lines: Vec<&str> = drawn.split('\n').collect();
    let Some(top) = lines.first() else {
        return drawn.to_string();
    };
    let mut borders = Vec::new();
    let mut col = 0;
    for c in top.chars() {
        if matches!(c, '╭' | '┬' | '╮') {
            borders.push(col);
        }
        col += columns_of(c);
    }
    let mut out: Vec<String> = Vec::with_capacity(lines.len());
    out.push((*top).to_string());
    let mut in_header = true;
    for line in &lines[1..] {
        if in_header && line.starts_with('╞') {
            in_header = false;
        }
        if !in_header {
            out.push((*line).to_string());
            continue;
        }
        let mut styled = String::with_capacity(line.len() + 16);
        let mut cell = String::new();
        let mut open = false;
        let mut col = 0;
        for c in line.chars() {
            if borders.contains(&col) {
                if open {
                    styled.push_str(&bold_cell(&cell));
                    cell.clear();
                }
                styled.push(c);
                open = true;
            } else if open {
                cell.push(c);
            } else {
                styled.push(c);
            }
            col += columns_of(c);
        }
        styled.push_str(&cell);
        out.push(styled);
    }
    out.join("\n")
}

/// One header cell's span on one line: the padding, the text in bold, the
/// fill, the padding.
fn bold_cell(span: &str) -> String {
    let inner = span.strip_prefix(' ').unwrap_or(span);
    let inner = inner.strip_suffix(' ').unwrap_or(inner);
    let text = inner.trim_end_matches(' ');
    if text.is_empty() {
        return span.to_string();
    }
    let fill = &inner[text.len()..];
    format!(" \x1b[1m{text}\x1b[22m{fill} ")
}

// ---------------------------------------------------------------------------
// term.*, eprint, eprintln
// ---------------------------------------------------------------------------

/// `term.is_tty` — whether standard output is a terminal.
fn term_is_tty(vm: &mut dyn Vm) -> Result<(), Error> {
    vm.push(BundValue::boolean(std::io::stdout().is_terminal()));
    Ok(())
}

/// `term.size` — `{columns, rows}` of **standard output's** terminal,
/// through `terminal_size_of(stdout)`, not `terminal_size()`, which falls
/// back to standard error and standard input. Off a terminal it is
/// `TERM.SIZE returns: standard output is not a terminal`.
fn term_size(vm: &mut dyn Vm) -> Result<(), Error> {
    let (w, h) = terminal_size::terminal_size_of(std::io::stdout())
        .ok_or_else(|| fail("TERM.SIZE", "standard output is not a terminal"))?;
    let mut m = BTreeMap::new();
    m.insert("columns".to_string(), BundValue::int(i64::from(w.0)));
    m.insert("rows".to_string(), BundValue::int(i64::from(h.0)));
    vm.push(BundValue::map(m));
    Ok(())
}

/// `eprint` and `eprintln` — a value's text, as `print` writes it, to
/// standard error through `out::stderr`. The program's own output, not a
/// diagnostic (D36); a failed write is dropped, as `out::stderr` drops it,
/// where `print`'s is reported (R16).
fn eprint_base(vm: &mut dyn Vm, word: &str, newline: bool) -> Result<(), Error> {
    shallow(vm, word, 1)?;
    let v = operand(vm, word, 1)?;
    let text = as_text(&v, word)?;
    bund2_api::out::stderr(format_args!("{text}"), newline);
    Ok(())
}

fn eprint(vm: &mut dyn Vm) -> Result<(), Error> {
    eprint_base(vm, "EPRINT", false)
}

fn eprintln(vm: &mut dyn Vm) -> Result<(), Error> {
    eprint_base(vm, "EPRINTLN", true)
}

// ---------------------------------------------------------------------------
// Registration
// ---------------------------------------------------------------------------

/// The words, their `--noio` GROUP, and their effects (§S7's table). An
/// empty GROUP is never stubbed (D303, R16).
pub(crate) const WORDS: &[(&str, &str, u8, u8)] = &[
    ("string.style", "", 2, 1),
    ("console.table", "", 1, 1),
    ("term.is_tty", "TERM", 0, 1),
    ("term.size", "TERM", 0, 1),
    ("eprint", "", 1, 0),
    ("eprintln", "", 1, 0),
];

fn function(name: &str) -> Option<bund2_api::NativeFn> {
    Some(match name {
        "string.style" => string_style,
        "console.table" => console_table,
        "term.is_tty" => term_is_tty,
        "term.size" => term_size,
        "eprint" => eprint,
        "eprintln" => eprintln,
        _ => return None,
    })
}

pub fn register(r: &mut Registry, opts: &HostOptions) {
    for &(name, group, consumes, produces) in WORDS {
        let e = StackEffect::fixed(consumes, produces);
        let f: bund2_api::NativeFn = if opts.noio && !group.is_empty() {
            // §S4, R24: the namespace in capitals, at any depth.
            |_vm| Err(Error("bund TERM functions disabled with --noio".into()))
        } else if let Some(f) = function(name) {
            f
        } else {
            continue;
        };
        r.register_native(name, f, e, WordKind::Sync);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bund2_interp::Interp;

    fn interp(opts: HostOptions) -> Interp {
        let mut i = Interp::new();
        crate::register_all_with(&mut i.registry, &opts);
        i
    }

    /// A VM whose environment forces colour, with neither `NO_COLOR` nor
    /// `BUND2_NOCOLOR` (criterion 15's preamble), so the answer does not
    /// depend on the stream.
    fn forced() -> Interp {
        let mut i = interp(HostOptions::default());
        let ctx = Vm::context_mut(&mut i);
        ctx.remove_var(OsStr::new("NO_COLOR"));
        ctx.remove_var(OsStr::new("BUND2_NOCOLOR"));
        ctx.set_var("CLICOLOR_FORCE".into(), "1".into());
        i
    }

    /// A VM in which colour is off whatever the stream: `--nocolor`.
    fn plain() -> Interp {
        let mut i = interp(HostOptions::default());
        Vm::context_mut(&mut i).nocolor = true;
        i
    }

    fn run(i: &mut Interp, src: &str) -> Result<(), String> {
        let stream = bund2_syntax::compile(src).map_err(|e| e.render(src))?;
        i.eval(&stream).map_err(|e| e.0)
    }

    fn reason(e: &str) -> String {
        e.split_once("returned error: ")
            .map_or(e.to_owned(), |(_, t)| t.to_owned())
    }

    fn call(i: &mut Interp, args: Vec<BundValue>, word: &str) -> Result<BundValue, String> {
        for a in args {
            Vm::push(i, a);
        }
        run(i, word).map_err(|e| reason(&e))?;
        Vm::pull(i).ok_or_else(|| "nothing left".to_string())
    }

    fn s(x: &str) -> BundValue {
        BundValue::str(x)
    }

    fn style(i: &mut Interp, text: BundValue, st: BundValue) -> Result<String, String> {
        call(i, vec![text, st], "string.style").map(|v| v.as_str().unwrap_or_default())
    }

    /// Criterion 2: the declared effects, §S7's table.
    #[test]
    fn effects_are_section_s7s() {
        let i = interp(HostOptions::default());
        for &(name, _, c, p) in WORDS {
            assert_eq!(
                Vm::effect_of(&i, name),
                Some(StackEffect::fixed(c, p)),
                "{name}"
            );
        }
    }

    /// Criteria 2 and 15: one value short is refused before anything is
    /// pulled, and the value is still there.
    #[test]
    fn a_shallow_stack_is_refused_and_left_alone() {
        for &(name, _, need, _) in WORDS {
            if need == 0 {
                continue;
            }
            let mut i = interp(HostOptions::default());
            for k in 1..need {
                Vm::push(&mut i, BundValue::int(i64::from(k)));
            }
            let e = reason(&run(&mut i, name).unwrap_err());
            assert_eq!(
                e,
                format!("Stack is too shallow for inline {}", name.to_uppercase()),
                "{name}"
            );
            assert_eq!(Vm::depth(&i), usize::from(need) - 1, "{name}");
        }
    }

    /// Criterion 12: under `--noio` the two `term.*` words are stubs at any
    /// depth; the other four run. `--noexec` stubs none.
    #[test]
    fn noio_stubs_term_only() {
        let mut i = interp(HostOptions {
            noio: true,
            ..HostOptions::default()
        });
        for w in ["term.is_tty", "term.size"] {
            assert_eq!(
                reason(&run(&mut i, w).unwrap_err()),
                "bund TERM functions disabled with --noio",
                "{w}"
            );
        }
        Vm::context_mut(&mut i).nocolor = true;
        assert_eq!(style(&mut i, s("hi"), s("red")).unwrap(), "hi");
        run(&mut i, "\"\" eprint").unwrap();
        let mut i = interp(HostOptions {
            noexec: true,
            ..HostOptions::default()
        });
        run(&mut i, "term.is_tty").unwrap();
    }

    /// Criterion 15: `string.style`'s bytes under forced colour.
    #[test]
    fn string_style_writes_sgr_codes() {
        let mut i = forced();
        for (st, want) in [
            ("bold red", "\x1b[1m\x1b[31mhi\x1b[39m\x1b[22m"),
            ("bright-green", "\x1b[92mhi\x1b[39m"),
            ("on-blue underline", "\x1b[44m\x1b[4mhi\x1b[24m\x1b[49m"),
            ("dim italic", "\x1b[2m\x1b[3mhi\x1b[23m\x1b[22m"),
            ("bold dim", "\x1b[1m\x1b[2mhi\x1b[22m\x1b[22m"),
            ("on-bright-cyan", "\x1b[106mhi\x1b[49m"),
            // A raw tab separates names as a space does.
            ("bold\tred", "\x1b[1m\x1b[31mhi\x1b[39m\x1b[22m"),
            ("  red  ", "\x1b[31mhi\x1b[39m"),
            // Empty and whitespace-only styles answer the text unchanged.
            ("", "hi"),
            (" \t ", "hi"),
        ] {
            assert_eq!(style(&mut i, s("hi"), s(st)).unwrap(), want, "{st:?}");
        }
        assert_eq!(style(&mut i, s(""), s("bold red")).unwrap(), "");
    }

    /// Criterion 15: the refusals, the same with colour on and off.
    #[test]
    fn string_style_refusals() {
        let cases: [(BundValue, &str, &str); 14] = [
            (s("hi"), "bogus", "unknown style bogus"),
            (s("hi"), "Red", "unknown style Red"),
            (s("hi"), "bold\\tred", "unknown style bold\\tred"),
            (s("hi"), "bold bold", "style bold bold repeats bold"),
            (s("hi"), "bold  bold", "style bold  bold repeats bold"),
            (s("hi"), "red red", "style red red repeats red"),
            (s("hi"), "red blue", "style red blue names two colours"),
            (
                s("hi"),
                "red bright-red",
                "style red bright-red names two colours",
            ),
            (
                s("hi"),
                "on-red on-blue",
                "style on-red on-blue names two colours",
            ),
            (
                s("hi"),
                "red blue bogus",
                "style red blue bogus names two colours",
            ),
            (s(""), "bogus", "unknown style bogus"),
            (
                BundValue::int(5),
                "red",
                "the text is INTEGER, not a STRING",
            ),
            (BundValue::int(5), "bogus", "unknown style bogus"),
            (BundValue::int(5), "", "the text is INTEGER, not a STRING"),
        ];
        for mut i in [forced(), plain()] {
            for (text, st, want) in &cases {
                assert_eq!(
                    style(&mut i, text.clone(), s(st)).unwrap_err(),
                    format!("STRING.STYLE returns: {want}"),
                    "{st:?}"
                );
            }
            assert_eq!(
                style(&mut i, BundValue::int(5), BundValue::int(6)).unwrap_err(),
                "STRING.STYLE returns: the style is INTEGER, not a STRING"
            );
        }
    }

    /// With colour off, a valid style answers the text unchanged.
    #[test]
    fn string_style_without_colour_is_the_text() {
        let mut i = plain();
        assert_eq!(style(&mut i, s("hi"), s("bold red")).unwrap(), "hi");
    }

    fn table(i: &mut Interp, src: &str) -> Result<String, String> {
        run(i, src).map_err(|e| reason(&e))?;
        Ok(Vm::pull(i).and_then(|v| v.as_str()).unwrap_or_default())
    }

    /// Criterion 15: `console.table`'s refusals, first one met.
    #[test]
    fn console_table_refusals() {
        let mut i = plain();
        for (src, want) in [
            ("5 console.table", "the operand is INTEGER, not a LIST"),
            (
                "| list 5 fold console.table",
                "element 1 is INTEGER, not a MAP or a LIST",
            ),
            (
                "| 5 dict fold console.table",
                "element 2 is INTEGER, not a MAP or a LIST",
            ),
            (
                "| list dict fold console.table",
                "element 2 is LIST, where element 1 is MAP",
            ),
        ] {
            assert_eq!(
                table(&mut i, src).unwrap_err(),
                format!("CONSOLE.TABLE returns: {want}"),
                "{src}"
            );
        }
        // A VALUEMAP element, built in Rust: Bund has no literal for one.
        let vm_value = BundValue::list(vec![BundValue::valuemap(std::collections::HashMap::new())]);
        Vm::push(&mut i, vm_value);
        let e = reason(&run(&mut i, "console.table").unwrap_err());
        assert!(
            e.starts_with("CONSOLE.TABLE returns: element 1 is VALUEMAP, not a MAP or a LIST"),
            "{e}"
        );
        // A cell `print` refuses: a PAIR.
        Vm::push(
            &mut i,
            BundValue::list(vec![BundValue::list(vec![BundValue::pair(
                BundValue::int(1),
                BundValue::int(2),
            )])]),
        );
        let e = reason(&run(&mut i, "console.table").unwrap_err());
        assert!(
            e.starts_with("CONSOLE.TABLE returns: Can not convert"),
            "{e}"
        );
    }

    /// Criterion 15: empty answers and empty cells.
    #[test]
    fn console_table_empties() {
        let mut i = plain();
        for src in [
            "list console.table",
            "| dict fold console.table",
            "| list fold console.table",
        ] {
            assert_eq!(table(&mut i, src).unwrap(), "", "{src}");
        }
        // A short LIST gets an empty cell.
        let t = table(&mut i, "| | 1 fold | 3 2 fold fold console.table").unwrap();
        assert_eq!(t, "╭───┬───╮\n│ 2 ┆ 3 │\n├╌╌╌┼╌╌╌┤\n│ 1 ┆   │\n╰───┴───╯");
        // A MAP without a column's key gets an empty cell; columns are the
        // first MAP's keys in byte order, then the later MAPs' new keys.
        let mut a = BTreeMap::new();
        a.insert("b".to_string(), BundValue::int(1));
        a.insert("a".to_string(), BundValue::int(2));
        let mut b = BTreeMap::new();
        b.insert("c".to_string(), BundValue::int(3));
        b.insert("a".to_string(), BundValue::int(4));
        Vm::push(
            &mut i,
            BundValue::list(vec![BundValue::map(a), BundValue::map(b)]),
        );
        let t = table(&mut i, "console.table").unwrap();
        assert_eq!(
            t,
            "╭───┬───┬───╮\n│ a ┆ b ┆ c │\n╞═══╪═══╪═══╡\n│ 2 ┆ 1 ┆   │\n├╌╌╌┼╌╌╌┼╌╌╌┤\n│ 4 ┆   ┆ 3 │\n╰───┴───┴───╯"
        );
    }

    /// Criterion 15: under forced colour the header's text is bold on each
    /// of its lines and nothing else changes; a LIST of LISTs has no
    /// escapes, and a styled cell passes through, measured as 12 columns.
    #[test]
    fn console_table_bold_header() {
        let mut i = forced();
        let mut a = BTreeMap::new();
        a.insert("long\nkey".to_string(), BundValue::int(1));
        a.insert("k".to_string(), BundValue::str("v"));
        Vm::push(&mut i, BundValue::list(vec![BundValue::map(a)]));
        let t = table(&mut i, "console.table").unwrap();
        let lines: Vec<&str> = t.split('\n').collect();
        // Written by hand: `k` and `long`, then a blank under `k` and `key`.
        assert_eq!(lines[1], "│ \x1b[1mk\x1b[22m ┆ \x1b[1mlong\x1b[22m │");
        assert_eq!(lines[2], "│   ┆ \x1b[1mkey\x1b[22m  │");
        let plain_t = t.replace("\x1b[1m", "").replace("\x1b[22m", "");
        let mut p = plain();
        let mut a = BTreeMap::new();
        a.insert("long\nkey".to_string(), BundValue::int(1));
        a.insert("k".to_string(), BundValue::str("v"));
        Vm::push(&mut p, BundValue::list(vec![BundValue::map(a)]));
        assert_eq!(plain_t, table(&mut p, "console.table").unwrap());

        let t = table(
            &mut i,
            "| | \"abcdefghijkl\" fold | \"hi\" \"red\" string.style fold fold console.table",
        )
        .unwrap();
        assert_eq!(
            t,
            "╭──────────────╮\n│ \x1b[31mhi\x1b[39m │\n├╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤\n│ abcdefghijkl │\n╰──────────────╯"
        );
    }

    /// Criterion 15: the bold header reads spans by column, so a key holding
    /// `│` or a wide character is styled whole.
    #[test]
    fn bold_header_reads_spans_by_column() {
        let mut i = forced();
        let mut a = BTreeMap::new();
        a.insert("a│b".to_string(), BundValue::int(1));
        a.insert("日本".to_string(), BundValue::int(2));
        Vm::push(&mut i, BundValue::list(vec![BundValue::map(a)]));
        let t = table(&mut i, "console.table").unwrap();
        let header = t.split('\n').nth(1).unwrap_or_default();
        assert_eq!(header, "│ \x1b[1ma│b\x1b[22m ┆ \x1b[1m日本\x1b[22m │");
    }

    /// RFC-0026 criterion 13: a TIME cell, in a MAP row and in a LIST row,
    /// is drawn as `time.iso` writes it; a cell that is a LIST holding a
    /// TIME still draws as `[]`.
    #[test]
    fn console_table_draws_a_time_cell() {
        const AT: u128 = 1_797_544_291_500_000_000;
        const ISO: &str = "2026-12-17T21:51:31.5Z";
        let mut i = plain();
        let row = |cell: BundValue| {
            let mut m = BTreeMap::new();
            m.insert("t".to_string(), cell);
            BundValue::list(vec![BundValue::map(m)])
        };
        Vm::push(&mut i, row(BundValue::time(AT)));
        let got = table(&mut i, "console.table").unwrap();
        Vm::push(&mut i, row(BundValue::str(ISO)));
        assert_eq!(got, table(&mut i, "console.table").unwrap());
        assert!(got.contains(ISO), "{got}");

        let cells = |cell: BundValue| BundValue::list(vec![BundValue::list(vec![cell])]);
        Vm::push(&mut i, cells(BundValue::time(AT)));
        let got = table(&mut i, "console.table").unwrap();
        Vm::push(&mut i, cells(BundValue::str(ISO)));
        assert_eq!(got, table(&mut i, "console.table").unwrap());

        // A LIST holding a TIME leaves it out, as `print` does.
        Vm::push(&mut i, row(BundValue::list(vec![BundValue::time(AT)])));
        let got = table(&mut i, "console.table").unwrap();
        Vm::push(&mut i, row(BundValue::str("[]")));
        assert_eq!(got, table(&mut i, "console.table").unwrap());
    }
}
