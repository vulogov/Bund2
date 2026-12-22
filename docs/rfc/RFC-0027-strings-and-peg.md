# RFC-0027: Strings, and parsing expression grammars

- Status: **Draft** (2026-12-21), revision 2.
- Revision 2 records D317's rulings on P1–P14, every one as recommended;
  no design text changes.
- Depends on: RFC-0001 (`BundValue`), RFC-0003 (`bund2-syntax`, whose
  parser §S11's differential test reads), RFC-0004 (effects, `bund2
  check`, opaque effects), RFC-0006 (`--noio`, `--noeval`, `--noexec`),
  RFC-0007 (VMs on threads, which inherit the context), RFC-0025 (the
  VM's context, `pipe.bound`, its §S1 conventions for new words).
- Decisions consumed: D21 (no golden holds a Bund2-only word), D30
  (hashing by content), D36 (errors are reported), D37 (no panic), D40
  (`string.grok` gated), D48 and D55 (`PROMOTABLE.txt`), D72 (Bund2's own
  words), D299 Z0 (extend, do not redefine), F64 (string arithmetic), F73
  (where a `.` form answers), F116 (a recursive parse of a run-time
  string), F232 (Bund2's `LETTER` and `SYMBOL`).
- **Rulings: D316, Q1–Q10**, **RESOLVED** by the repository owner on
  2026-12-21, every question as recommended. Each dependent passage is
  marked **[Q*n*]**.
- **Rulings: D317, P1–P14**, **RESOLVED** by the repository owner on
  2026-12-21, every choice as recommended: the choices this draft made
  that D316 does not rule. Each dependent passage is marked **[P*n*]**;
  the table under Open questions records them.
- Reference SHA: `reference/Bund` 21b40b0213a7,
  `reference/bund_language_parser` 80377728f45b,
  `reference/rust_multistackvm` 4605832678d4, `reference/rust_dynamic`
  ceb27c96fa10 (`reference/PINNED.txt`).
- Supersedes: nothing. Grounded on `docs/research/10-strings-and-peg.md`.

## Summary

Bund can recognise text and cannot take it apart. Its string words
answer whether a pattern matches, the whole matches, or the pieces
between them; nothing gives a position, a substring, a captured group or
a parse. This RFC adds forty-one words, all Bund2's own, in four
milestones, without a new value type and without changing any existing
word's behaviour **[Q1, Q6]**. M1 adds the primitives a parser stands
on: positions in characters, substrings, search, edit and character
classes **[Q2]**. M2 gives the regex family captures, spans and
replacement, in the default build, without `string.grok`'s C dependency
**[Q7]**. M3 adds a parsing expression grammar engine: a grammar is a
Bund MAP of rules to expressions written as LISTs, checked before use,
run by a memoising engine on a heap stack, with bounds a program can
raise **[Q3, Q5, Q8]**. A parse answers a tree of MAPs **[Q4]**, or fails
naming the line, the column and what was expected **[Q9]**. M4 folds a
tree into a value with lambdas by rule name, ships four example
grammars, and runs Bund's own grammar, translated, against Bund2's
parser over the whole corpus **[Q10]**. That test also fixes F232.

## Motivation

A program that reads a configuration format, a log line, a small
language or a data file has today two tools. A regex that matches each
piece whole: `string.regex.matches` answers only `item.as_str()`
(`reference/Bund/src/stdlib/functions/string/regex_matches.rs:50`), so a
group in the pattern is compiled and thrown away (research 10 §3,
measured). Or a split: `string.regex.split` answers the pieces between
matches (`regex_split.rs:46-49`). Neither says where anything was.

The one word that captures, `string.grok`, answers a MAP of named
captures (`grok.rs:44-57`), but it brings `onig`, which compiles
Oniguruma from C, so D40 put it behind a feature that is off by default
(`crates/bund2-stdlib/Cargo.toml`, the optional `grok` dependency and the `grok` feature). The default build has no
word that captures anything.

There is no substring, index, replace, trim, pad, join or
character-code word in either implementation (research 10 §2). `len`
counts bytes (`reference/rust_dynamic/src/len.rs:21-23`), so `"héllo"
len` is 6 (measured), while the regex words see characters. A program
cannot even step through text one character at a time without a regex
per character.

And yet Bund's own syntax is a parsing expression grammar:
`reference/bund_language_parser/bund.pest`, run by `pest`
(`reference/bund_language_parser/Cargo.toml:15-16`). The tool exists one
layer down and no program can reach it.

## Current behaviour

### The reference

**The regex family.** `string.regex`, `.matches` and `.split` compile
with `fancy_regex` (`regex.rs:8`) on every call (`regex.rs:43`,
`regex_matches.rs:43`, `regex_split.rs:43`). Each pulls **the subject
first, from the top, and the pattern second** (`regex.rs:27-34`;
`regex_matches.rs:27-34`; `regex_split.rs:27-34`). `string.regex`
answers a BOOL (`regex.rs:45-47`); `.matches` a LIST of every whole
match (`regex_matches.rs:45-57`), `unwrap`ping each (`:50`); `.split` a
LIST of the pieces (`regex_split.rs:46-49`), `unwrap`ping each (`:46`).
A pattern that fails to compile is refused, `<NAME> compile returns:
<fancy_regex's error>` (`regex.rs:54-55`). Every `.` form pulls the
subject from the workbench and the pattern from the stack
(`regex.rs:27-34`).

**`string.grok`** pulls the subject from the top and the pattern beneath
(`grok.rs:27-34`), compiles against `Grok::with_default_patterns()`
(`:44-45`) and answers a MAP of the named captures that are not empty
(`:49-53`); no match answers an empty MAP (`:55-57`, `:64`).

**`format`** pulls a `leon` template (`reference/rust_multistackvm/src/stdlib/string/format.rs:13-17`)
and one value per distinct key (`:24-29`), each through `conv(STRING)`
(`:30`).

**String arithmetic.** `+` of two STRINGs concatenates
(`reference/rust_dynamic/src/math.rs:105`); `*` by an INTEGER repeats
(`:112`); every other operation answers an operand unchanged (`:106`,
F64). Measured, `"ab" "cd" +` is `cdab`.

**`len`** of a STRING is its byte count
(`reference/rust_dynamic/src/len.rs:21-23`). **`at`** pulls the value
first, from the top
(`reference/rust_multistackvm/src/stdlib/values/value_carcdr.rs:27`), and
the index second (`:122-125`), and is 1-based: `raw_list[(n-1)]`, `None`
past the end or below zero (`reference/rust_dynamic/src/carcdr.rs:57-60`).
Measured, `2 [ 10 20 30 ] at` is `20`, and `2 "hello" at` answers
`hello`, the STRING itself.

**The reference's own grammar** is `bund.pest`, 54 lines, built with
`pest` and `pest_derive` (`reference/bund_language_parser/Cargo.toml:15-16`)
at 2.9.4 in the oracle's lock (`reference/Bund/Cargo.lock:7009-7010`). It
uses ordered choice (`bund.pest:7-20`), sequence and repetition
(`:22-33`), negative lookahead (`:25`, `:28`, `:45`), bounded repetition
(`{4}`, `{8}`, `:42`, `:47`), atomic rules (`@`, `:22-30`), silent rules
(`_`, `:1-7`), `SOI` and `EOI` (`:1`), and the classes `LETTER`,
`SYMBOL`, `ASCII_DIGIT`, `ASCII_NONZERO_DIGIT`, `ASCII_ALPHANUMERIC`,
`ASCII_HEX_DIGIT`, `ANY` and `NEWLINE` (`:36-50`). What pest does with
them, read in the source at the versions the lock holds:

- **Implicit whitespace.** When a grammar defines `WHITESPACE` or
  `COMMENT`, pest's generated `skip` repeats them, **only in a
  non-atomic state** (`pest_generator-2.9.0/src/generator.rs:372-400`),
  and calls `skip` between the items of a sequence
  (`generator.rs:470-485`) and before each repetition of `*` after the
  first (`:518-536`). `WHITESPACE` and `COMMENT` are themselves made
  atomic, so nothing is skipped inside them (`:304-311`).
- **Atomic and silent rules.** An atomic rule records its own token,
  then sets `Atomicity::Atomic` for its body (`generator.rs:336-345`); no
  token is recorded while atomic or inside a lookahead
  (`pest-2.9.0/src/parser_state.rs:676`), so an atomic rule's inner rules
  leave no node. A silent rule records nothing (`generator.rs:329-335`).
  A normal rule sets no atomicity, so it inherits its caller's
  (`generator.rs:319-327`, against `:359-367` for `!{`).
- **Validation.** `pest_meta` refuses a repetition of an expression that
  cannot fail, an alternative after one that cannot fail, a `WHITESPACE`
  or `COMMENT` that cannot fail, and left recursion
  (`pest_meta-2.9.0/src/validator.rs:213-216`, `:508`, `:552`, `:589`),
  the last as `rule a is left-recursive (a -> a)` (`:634-653`, `:1783`).

**Nothing else.** No word takes a substring, finds an index, replaces,
trims, pads, reverses, joins, or converts a character to a code point
(research 10 §2).

### Bund2

Every reference word above, with the reference's operand orders
(`crates/bund2-stdlib/src/library_string.rs`, its module doc and `regex_matches`, `regex_split`). Three
differences matter:

- **A match that errors is dropped**, not `unwrap`ped:
  `filter_map(|m| m.ok())` (`library_string.rs`, `regex_matches` and `regex_split`). An
  error is `fancy_regex`'s backtrack limit, 1 000 000 steps by default
  (`fancy-regex-0.14.0/src/lib.rs:524-534`).
- **`string.grok` is off by default** (D40;
  `library_string.rs`, the `#[cfg(feature = "grok")]` items).
- **Bund2's own parser** is a hand-written recursive descent following
  `bund.pest` (`crates/bund2-syntax/src/lib.rs`, its module doc), `parse`
  answering a `Vec<Term>`, each term with a span (`Term`). It
  preserves F49, F50, F51 and F61, and deviates twice: atomic rules end
  at whitespace **or end of input** (S1), and atoms are widened (F63)
  (the module doc, "The two deviations"). Its `LETTER` and `SYMBOL` are
  approximations (`is_element`, `is_symbol`), which differ from pest's on measured characters
  (F232).

**What the new words reuse.** `pipe.bound` stores a positive INTEGER in
the VM's context (`crates/bund2-stdlib/src/pipes.rs`, `pipe_bound`), the
field `os::Context::pipe_bound` with the default `DEFAULT_PIPE_BOUND`
(`crates/bund2-api/src/os.rs`), which a spawned VM inherits
(`pipe_bound`'s doc comment). `filter` and `pipe` run lambdas through
`vm.eval_lambda` (`filter_word`) and declare `StackEffect::opaque(2)`
(`pipes.rs`, `register`).
The audit that lists every native with more than two operands,
`UNVARIED`, has 118 entries in sorted order
(`crates/bund2-stdlib/src/lib.rs`, `UNVARIED`).

**`fancy_regex` 0.14**, which Bund2 pins (`crates/bund2-stdlib/Cargo.toml`, `fancy-regex = "0.14"`), cited at
`fancy-regex-0.14.0/src/lib.rs`:

- `Match::start` and `end` are **byte offsets** (`fancy-regex-0.14.0/src/lib.rs:1214-1223`);
- `captures` answers `Result<Option<Captures>>` (`fancy-regex-0.14.0/src/lib.rs:857`), with
  `get(i)` and `name(n)` (`:1262`, `:1290`);
- `Captures::expand` reads `$1`, `$name`, `${1}` and `$$`, and an
  unknown group expands to nothing (`fancy-regex-0.14.0/src/lib.rs:1300-1314`);
- **`replacen` panics on an error**; `try_replacen` returns it
  (`fancy-regex-0.14.0/src/lib.rs:1062-1080`).

## Design

### S1. What this RFC adds, and the rule it keeps

**Forty-one words, all Bund2's own** (D72): twenty-seven in M1, five in
M2, eight in M3, one in M4. None of their names is in `bund2 words`
(1447 names on 0.64.0, measured 2026-12-21), which has no `char.` or
`peg.` name. Each new word, as RFC-0025 §S1 and RFC-0026 §S1 set out:

- **has a fixed declared effect**, except `string.regex.replace.with` and
  `peg.walk`, which run lambdas and are opaque, as `filter` is
  (`crates/bund2-stdlib/src/pipes.rs`, `register`);
- **has no `.` workbench form**, as RFC-0025's and RFC-0026's words have
  none, which also keeps F73 out of the new words;
- **reports a failure as `<NAME> returns: <reason>`**, the name in
  capitals, and a stack too shallow for its effect as `Stack is too
  shallow for inline <NAME>`, checked before anything is pulled;
- **refuses an operand of the wrong kind** as `<NAME> returns: the
  <operand> is <kind>, not a <KIND>`, as RFC-0026's words do;
- **never panics** (D37); in particular every `fancy_regex` replacement
  goes through `try_replacen` (`fancy-regex-0.14.0/src/lib.rs:1062-1080`);
- **is ungated**: `--noio`, `--noeval` and `--noexec` leave every one
  registered and working. `peg.walk` and `string.regex.replace.with` run
  lambdas the program passes, as `filter` does; neither evaluates text.

No existing word is renamed, removed or given a new meaning **[Z0]**.
`len` keeps counting bytes **[Q2]**; `+` and `*` on strings are
untouched (F64).

**Operands: the first deepest, the last on top.** Two families, by what
they extend **[P2]**:

- **M1's primitives and the `peg.*` words take the subject deepest**,
  then its arguments, as RFC-0026's words do (`time.format.in` is TIME,
  pattern, zone, RFC-0026 §S7) and as `"text" "name" file.write` does
  (`crates/bund2-stdlib/src/host.rs`, `file_write`'s doc comment): `"hello" 1 3 string.slice`,
  `text grammar "start" peg.parse`.
- **M2's regex words take the pattern deeper and the subject on top**,
  as every existing regex word does (`regex.rs:27-34`), and as `at` takes
  its value on top (`value_carcdr.rs:27`): `"(\d+)" "a12"
  string.regex.captures`.

### S2. Positions **[Q2]**

- **A position counts Unicode scalar values**, Rust's `char`, from **0**,
  and a span is **half-open**, `start ≤ i < end` **[P1]**. `"héllo"
  string.len` is 5; `"é"` is at 1.
- **Lines and columns** are 1-based. A line ends at `\n`; a `\r` before
  it is a character of the line it ends. A column counts characters from
  the line's start.
- **Every word that reads a position converts**: `fancy_regex`'s byte
  offsets (`fancy-regex-0.14.0/src/lib.rs:1214-1223`) are mapped to character positions before
  any answer is made.
- **A position past the end is refused**, never clamped, except where a
  word's table says otherwise (`string.slice`'s length).
- **Grapheme clusters are not positions.** `string.reverse` of `e` and a
  combining accent reverses the two scalar values, and its doc comment
  says so.

### S3. M1: the primitives **[Q1, Q2]**

Effects are consumed → produced. `s` is a STRING, `i`, `n`, `w` INTEGERs.

| Word | Effect | Answers |
|---|---|---|
| `string.len` | `s` → 1 | Its length in characters. |
| `string.at` | `s i` → 1 | The character at `i`, a one-character STRING. `i` outside `0 ≤ i < len` refused: `the index <i> is outside the text's <len> characters`. |
| `string.slice` | `s i n` → 1 | `n` characters from `i`, fewer if the text ends first. `i` outside `0 ≤ i ≤ len`, or `n < 0`, refused. |
| `string.find` | `s t` → 1 | The position of the first `t` in `s`, or **−1** **[P3]**. An empty `t` is at 0. |
| `string.rfind` | `s t` → 1 | The position of the last `t`, or −1. An empty `t` is at `len`. |
| `string.contains` | `s t` → 1 | BOOL. |
| `string.count` | `s t` → 1 | Non-overlapping occurrences. An empty `t` refused. |
| `string.replace` | `s t r` → 1 | Every `t` replaced by `r`. An empty `t` refused. |
| `string.replace.n` | `s t r n` → 1 | The first `n` (`n ≥ 0`). |
| `string.trim` | `s` → 1 | Without leading and trailing `char::is_whitespace`. |
| `string.trim_start`, `string.trim_end` | `s` → 1 | One side. |
| `string.pad.left`, `string.pad.right` | `s w c` → 1 | Padded to `w` characters with `c`, which must be one character; a text already `w` or longer is unchanged, never cut. |
| `string.reverse` | `s` → 1 | Its scalar values reversed (§S2). |
| `string.join` | `l t` → 1 | A LIST's items joined by `t`. Every item must be a STRING **[P4]**: `the item at <n> is <kind>, not a STRING`, `n` from 1 as `at` counts. |
| `string.split` | `s t` → 1 | A LIST of the pieces between each `t`, a literal. An empty `t` refused, pointing at `string.chars`. |
| `string.chars` | `s` → 1 | A LIST of one-character STRINGs. |
| `char.code` | `c` → 1 | The scalar value of a one-character STRING; any other length refused. |
| `char.from_code` | `n` → 1 | The one-character STRING; a surrogate or a value past U+10FFFF refused: `<n> is not a Unicode scalar value`. |
| `char.is_alpha`, `.is_digit`, `.is_space`, `.is_upper`, `.is_lower`, `.is_alnum`, `.is_punct` | `c` → 1 | BOOL for a one-character STRING; any other length refused **[P5]**. |

**The classes** **[P5]**: `is_alpha` `char::is_alphabetic`; `is_digit`
ASCII `0`–`9`; `is_space` `char::is_whitespace`; `is_upper`
`char::is_uppercase`; `is_lower` `char::is_lowercase`; `is_alnum`
`char::is_alphanumeric`; `is_punct` ASCII punctuation
(`char::is_ascii_punctuation`). Each doc comment states its definition.

`string.replace.n`, `string.slice`, `string.replace` and the two pads
take three or four operands, so each enters `UNVARIED` in sorted order
(`crates/bund2-stdlib/src/lib.rs`, `UNVARIED`).

### S4. M2: captures, spans and replacement **[Q7]**

A **span MAP** is `{ text start end }`, character positions (§S2). A
**captures MAP** is `{ groups named }`: `groups` a LIST whose item 1 (as
`at` counts) is the whole match and item `k + 1` group `k`, each a span
MAP or an empty MAP for a group that took no part; `named` a MAP from
each named group that took part to its span MAP.

| Word | Effect | Answers |
|---|---|---|
| `string.regex.captures` | `p s` → 1 | The first match's captures MAP, or an **empty MAP** when nothing matches, as `string.grok` answers no match (`grok.rs:55-57`). |
| `string.regex.find` | `p s` → 1 | The first match's span MAP, or an empty MAP. |
| `string.regex.find_all` | `p s` → 1 | A LIST of every match's span MAP. |
| `string.regex.replace` | `p s r` → 1 | Every match replaced by `r`, expanded as `Captures::expand` reads it: `$1`, `$name`, `${1}`, `$$` (`fancy-regex-0.14.0/src/lib.rs:1300-1314`). |
| `string.regex.replace.with` | `p s l` → opaque | Every match replaced by what lambda `l` leaves: it runs with the match's captures MAP pushed, and must leave exactly one STRING **[P6]**. |

- **A compile error** is refused as the existing words refuse it,
  `<NAME> compile returns: <fancy_regex's error>` (`regex.rs:54-55`).
- **A match that errors**, the backtrack limit, is **refused**:
  `<NAME> returns: <fancy_regex's error>` **[P7]**. The existing words
  keep dropping it (`library_string.rs`, `regex_matches`), preserved.
- **The cache** **[Q6]**. Every `string.regex*` word, the existing
  included, takes its compiled pattern from a cache of at most 64 entries
  keyed by the pattern's text, least recently used evicted **[P8]**. It
  changes no answer, including the existing words' error texts.

### S5. M3: the grammar as data **[Q3]**

A **grammar** is a MAP from a rule's name, a STRING, to its
**expression**. An expression is one of:

| Form | Matches |
|---|---|
| a STRING `"…"` | that text exactly |
| `[ "seq" e … ]` | each in order, at least one |
| `[ "choice" e … ]` | the first that matches, at least one; ordered, so never ambiguous |
| `[ "star" e ]`, `[ "plus" e ]`, `[ "opt" e ]` | zero or more, one or more, zero or one; greedy and never backtracking into |
| `[ "rep" e min max ]` | `min` to `max` times; `max` −1 for no bound; `bund.pest`'s `{4}` is `[ "rep" e 4 4 ]` |
| `[ "and" e ]`, `[ "not" e ]` | lookahead, consuming nothing |
| `[ "ref" "name" ]` | the rule `name` |
| `[ "range" "a" "z" ]` | one character from `a` to `z` inclusive |
| `[ "chars" "abc" ]` | one of the characters |
| `[ "class" "NAME" ]` | one character of a built-in class, or `SOI`/`EOI` (below) |
| `[ "atomic" e ]`, `[ "silent" e ]` | only as a rule's whole expression: pest's `@{` and `_{` |

**Built-in classes** **[P9]**, pest's names: `ANY`, `SOI`, `EOI`,
`NEWLINE` (`\n`, `\r\n`, `\r`), `ASCII_DIGIT`, `ASCII_NONZERO_DIGIT`,
`ASCII_ALPHA`, `ASCII_ALPHANUMERIC`, `ASCII_HEX_DIGIT`, and the Unicode
General_Category sets `LETTER` (`L`) and `SYMBOL` (`S`), **exactly** as
`pest` 2.9.4's `unicode::LETTER` and `unicode::SYMBOL`, the oracle's
(`reference/Bund/Cargo.lock:7009-7010`). They are a table generated from
that version and committed as Rust source, with a test that compares it
to `pest::unicode` over every scalar value **[P10]**.

**Rules with pest's meaning** (§"Current behaviour", "The reference's
own grammar"):

- **`WHITESPACE` and `COMMENT`**, when defined, are skipped implicitly,
  as pest's `skip` does, between the items of a `seq` and between the
  repetitions of `star`, `plus` and `rep`, in a non-atomic state only.
- **`atomic`** records the rule's node and nothing inside it, and
  suspends skipping in everything it calls. A plain rule inherits its
  caller's state.
- **`silent`** records no node; its children are its parent's.
- **The start rule always makes the root node**, silent or not, so a
  parse answers one tree **[P11]**.
- **`WHITESPACE` and `COMMENT` are atomic** themselves, as pest makes
  them (`generator.rs:304-311`).

**Checking** (`peg.check`, and before every parse) refuses, naming the
rule: an unknown operator or a wrong count of operands; a `ref` to no
rule; `atomic` or `silent` not outermost; `min > max` in `rep`; a
repetition of an expression that can succeed without consuming; an
alternative after one that cannot fail; a `WHITESPACE` or `COMMENT` that
cannot fail; and **left recursion**, as `rule expr is left-recursive
(expr -> term -> expr)`, pest's form (`validator.rs:653`) **[Q5]**.

### S6. M3: parsing **[Q4, Q8, Q9]**

| Word | Effect | Answers |
|---|---|---|
| `peg.check` | `g` → 1 | A LIST of every problem in §S5's list, as STRINGs, sorted; empty when the grammar is sound. |
| `peg.parse` | `s g r` → 1 | The tree for the whole of `s` from rule `r`, or a refusal. |
| `peg.try` | `s g r` → 1 | `{ ok true tree <node> }`, or `{ ok false position line column expected }`. A grammar that fails its check is still refused. |
| `peg.match` | `s g r` → 2 | The characters `r` matched from the start, beneath a BOOL; on no match, 0 beneath `false`. It does not ask for the whole text. |
| `peg.bound.input`, `peg.bound.nodes`, `peg.bound.memo`, `peg.bound.depth` | `n` → 0 | Set a bound for this VM and the VMs it spawns from now on, as `pipe.bound` does (`pipes.rs`, `pipe_bound`). Anything but a positive INTEGER refused. |

- **A node** is `{ rule start end text children }`: the rule's name, its
  span (§S2), the text it matched, and a LIST of the nodes of the rules
  it matched inside, in order.
- **The whole text** **[P12]**. `peg.parse` and `peg.try` succeed only
  when `r` matches all of `s`; a match that stops short fails at the
  farthest position reached, expecting what failed there, or `end of
  input`.
- **What was expected.** The engine keeps the farthest position at which
  a terminal failed outside a lookahead, and the terminals that failed
  there: a literal as itself in quotes, a range as `"a".."z"`, `chars` as
  `one of "abc"`, a class by its name, and `end of input`. Sorted, each
  once.
- **The refusal**: `PEG.PARSE returns: line 3, column 7: expected ")",
  ASCII_DIGIT or "-"`. `peg.try`'s `expected` is the same terminals, a
  LIST of STRINGs.
- **Memoisation.** Each `(rule, position)` result is kept for the
  parse, so a parse takes time and memory linear in the text times the
  rules. The memo is dropped when the word returns.
- **No Rust recursion** **[Q8]**. The engine is a loop over an explicit
  stack on the heap. Its depth is the number of rules and expressions
  open at once.
- **Bounds**, each refused as `<NAME> returns: the parse went past the
  <name> bound of <n>`, the stack left as it was before the word:

  | Bound | Default **[P13]** | Counts |
  |---|---|---|
  | `input` | 16 777 216 | characters of `s`, checked before parsing |
  | `nodes` | 1 048 576 | nodes in the tree, as `pipe.bound`'s default (`os.rs`, `DEFAULT_PIPE_BOUND`) |
  | `memo` | 4 194 304 | memo entries |
  | `depth` | 65 536 | the engine's stack |

  `os::Context` gains the four fields, with these defaults; every
  shipped `Context` literal names them. A struct literal an embedder
  wrote must add them.
- **The grammar cache** **[Q6]**: checked grammars kept by D30's
  content hash, at most 16, least recently used evicted. It changes no
  answer.

### S7. M4: from a tree to a value **[Q4]**

| Word | Effect | Answers |
|---|---|---|
| `peg.walk` | `t a` → opaque | Tree `t` folded bottom-up by `a`, a MAP from a rule's name to a lambda. |

For each node, children first, left to right: its `children` become the
LIST of their results; then, if `a` has a lambda for its `rule`, the
lambda runs with that node MAP pushed and must leave **exactly one
value**, the node's result; otherwise the node itself, with its new
`children`, is the result. A lambda that leaves no value or more than
one is refused: `PEG.WALK returns: the action for "<rule>" left <n>
values`. The walk is a loop over a heap stack, bounded by
`peg.bound.depth`. A key of `a` that is not a STRING, or a value that is
not a lambda, is refused before the walk.

### S8. M4: examples

`bund_examples/peg/`, with a README:

- `json.bund`: a JSON grammar and a walk to Bund values, compared with
  `json.to_value` on the same texts;
- `csv.bund`: RFC 4180 records with quoted fields;
- `arith.bund`: `+ - * /` and parentheses, precedence by rule layering
  (no left recursion, §S5), walked to an INTEGER;
- `bund_grammar.bund`: `bund.pest` in §S5's form, rule for rule.

### S9. M4: Bund's grammar against Bund2's parser **[Q10]**

A test in `bund2-cli` translates nothing at run time: it loads
`bund_grammar.bund`'s grammar and, for every `.bund` file in
`reference/Bund/examples` (132), `tests/probes` (100) and `bund_examples`
(29), compares `peg.parse` from `program` with `bund2_syntax::parse`
(`crates/bund2-syntax/src/lib.rs`, `parse`):

- the text given to `peg.parse` has `\n` appended, as four of the
  reference's five parse sites do (`bund2-syntax`'s module doc, S1), so S1 makes no
  difference;
- both accept or both refuse;
- when both accept, the sequence of leaf nodes, by rule and span, equals
  the terms' kinds and spans, `Str` matched by `string`, `literal` or
  `atom` (`Term::Str`'s doc comment);
- **the only differences allowed** are F63's, a file whose atom holds a
  character `aelement` refuses (`bund.pest:38`), listed by name in the
  test with the character. Any other difference is a defect to record
  before the test is changed.

**F232 is fixed here.** `bund2-syntax`'s `LETTER` and `SYMBOL` become
§S5's table (`is_element` and `is_symbol` replaced), so its `element` is the
reference's. `bund2-syntax` keeps no dependency beyond `bund2-value`
(`crates/bund2-syntax/Cargo.toml`, `[dependencies]`): the table is plain Rust source,
and the comparison with `pest::unicode` is a dev-dependency's test.

### S10. Not in this RFC

- **pest text as a grammar's syntax** (D316 Q3 D): a later front end
  that reads pest text into §S5's form.
- **Left-recursion support** (Q5 B), **actions during a parse** (Q4 B),
  **REGEX and GRAMMAR value types** (Q6 A).
- **Grapheme clusters** (§S2); **`string.grok`** (unchanged, D40).
- **A `regex` terminal in a grammar**, and case-insensitive literals
  (pest's `^"…"`).

## Preservation analysis

| Behaviour | Disposition |
|---|---|
| `string.regex`, `.matches`, `.split` and their `.` forms: operands, answers, compile refusals, F73's destinations | **Preserved exactly**. The cache (§S4) changes when a pattern is compiled, not what any word answers. |
| An errored match dropped by `.matches` and `.split` (`library_string.rs`, `regex_matches` and `regex_split`) | **Preserved exactly**; the new words refuse it instead (§S4, P7). |
| `string.grok`: gated, answers | **Preserved exactly** **[Q7]**. |
| `len` counting bytes; `at` 1-based | **Preserved exactly** **[Q2]**. `string.len` and `string.at` are new words with their own units, each doc comment naming the difference. |
| `+`, `*` and the other operations on strings (F64) | **Preserved exactly**. |
| `format`, the case words, the tokenizers, `string.prefix`, `.suffix`, `.wildcard`, `.distance.*`, `.fuzzymatch`, `.deunicode`, `.wrap.english`, `.expressionmatch` (F75) | **Preserved exactly**; untouched. |
| `bund2-syntax`'s `LETTER` and `SYMBOL` | **Changed to the reference's** (F232, FIX): a Bund2 defect, so this restores preservation. Programs holding `ͅ`, `Ⅷ` or `‐` in a name stop parsing, as on the reference. |
| `bund2-syntax`'s S1 and F63 deviations, F49, F50, F51, F61 | **Preserved exactly**; §S9's test lists F63's files. |
| `os::Context` | **Extended** by four bound fields (§S6). |
| `UNVARIED` | **Extended**, in sorted order, by every new word with more than two operands. |
| `bund2 words` | **Extended** by exactly the forty-one names. |
| `conform`, `coverage` | **Unchanged**: no reference word is touched, and Bund2-only words enter neither (D72, D21). |

## Alternatives considered

- **pest text run by `pest_vm`** (D316 Q3 A). The syntax is documented
  and Bund's own; but `pest_vm` is not in the lock and was not measured,
  and a text grammar is opaque to the program that holds it. Kept as a
  later front end (Q3 D).
- **Combinator words** (Q3 B). A grammar would be Bund code, but every
  step of a parse would call into the VM, and an effectful action would
  run again on each backtrack.
- **Expanding grok patterns into `fancy_regex`** (Q7 B). D40's argument
  holds: a near-miss engine answers the easy patterns right and the rest
  silently wrong.
- **Clamping out-of-range positions** in `string.at` and `string.slice`'s
  start. A parser that walks off the end should hear it.
- **NODATA for "not found"** in `string.find` (P3). Bund2 has `nodata`,
  which makes one, and no word that asks whether a value is one; −1 is
  compared with `<` like any INTEGER.
- **Using `pest::unicode` at run time** for `LETTER` and `SYMBOL` (P10).
  It is `#[doc(hidden)]` (`pest-2.9.0/src/lib.rs:375-376`), so not a
  stable interface, and it would give `bund2-syntax` a dependency.

## Acceptance criteria

Criteria marked *(per milestone)* are checked at every milestone, over
the words added so far.

1. **Numbers unchanged** *(per milestone)*. `cargo xtask conform` reads
   143/159, CEILING 143/159; `cargo xtask coverage` reads `IMPLEMENTED`
   597/602 and `COVERAGE` 577/602.
2. **Names and effects** *(per milestone)*. `bund2 words` gains exactly
   the milestone's names: 27 after M1, 32 after M2, 40 after M3, 41 after
   M4. A unit test asserts each declared effect against §S3, §S4, §S6 and
   §S7's tables. A sweep runs each fixed-effect word that consumes `n ≥
   1` with `n − 1` values and asserts `Stack is too shallow for inline
   <NAME>` and an unchanged depth.
3. **Ungated** *(per milestone)*. A registry sweep under `--noio`,
   `--noeval` and `--noexec`, each alone, finds every new word registered
   as its real native.
4. **Preserved words** *(per milestone)*. Unit tests pin, unchanged:
   `"héllo" len` 6; `"ab" "cd" +` `cdab`; `2 [ 10 20 30 ] at` `20` and
   `2 "hello" at` `hello`; `"(\d)(\d)" "a12" string.regex.matches` `[ "12" ]`;
   `"(a" "x" string.regex`'s compile refusal text; `string.grok` absent
   from the default build. The existing `library_string` tests pass.
5. **M1's primitives.** Fixed cases for every row of §S3, on ASCII and
   on `"héllo"`, `"日本語"` and a text with `e` and U+0301; every refusal
   in §S3 by its text; `string.find` and `rfind` with an empty needle;
   `string.replace.n` with `n` 0; `string.pad.left` of a text already
   too long; `char.from_code` of 55296 (a surrogate) and 1114112
   refused; each class word on one ASCII and one non-ASCII character
   and its doc comment's definition.
6. **M2's regex words.** `"(?<y>\d{4})-(\d\d)" "on 2026-12"
   string.regex.captures` answers `groups` of three span MAPs, `text`
   `"2026-12"`, `start` 3, `end` 10; `"2026"`, 3, 7; and `"12"`, 8, 10;
   and `named` with one key, `y`, holding the second; a group that took no part
   is an empty MAP; no match is an empty MAP; spans on `"héllo wörld"`
   are character positions; `$1`, `${name}`, `$$` in
   `string.regex.replace`; `replace.with` with a lambda that upper-cases
   group 1, and refused when the lambda leaves two values or an INTEGER;
   a pattern that exceeds the backtrack limit refused by the new words
   and dropped by `.matches`, both by test.
7. **The cache.** A test compiles 65 distinct patterns and then the
   first again, and asserts the answers equal an uncached compile's; a
   unit test of the cache asserts its size never passes 64.
8. **Grammars checked.** `peg.check` answers `[]` for each §S8 grammar,
   and for each problem in §S5's list a grammar that has only that
   problem answers exactly one STRING naming it; `{ "a" [ "seq" [ "ref"
   "a" ] "x" ] }` answers `rule a is left-recursive (a -> a)`, and a
   two-rule cycle names both. `peg.parse` refuses each with the first
   problem.
9. **Parsing.** For each §S8 grammar, texts that parse and texts that
   fail at a stated line, column and expected set, committed as fixtures
   with their expected trees and errors (D21). `peg.try` answers the same
   errors as MAPs. `peg.match` on a prefix answers its length and `true`,
   and on no match `0` and `false`. Implicit `WHITESPACE` and `COMMENT`,
   `atomic`, `silent` and the root node behave as §S5 says, one fixed
   case each.
10. **Bounds.** For each of the four bounds, a parse that passes it is
    refused with its text and leaves the stack as before; the same parse
    succeeds after the bound is raised; a VM spawned after `peg.bound.*`
    inherits the value. A grammar nesting 1 000 000 `seq`s deep and a
    text of 1 000 000 `(` against a recursive rule are each refused at
    `depth`, and the process does not abort (F116).
11. **Linear time.** A grammar that backtracks exponentially without
    memoisation (`a ← "x" a "y" / "x" a "z" / "x"`, on 30 `x`s and a
    `z`) parses within one second on the debug binary.
12. **The walk.** `arith.bund`'s walk answers 7 for `1 + 2 * 3`; a node
    with no action is passed through with its `children` replaced; an
    action leaving 0 or 2 values refused; `json.bund` walked equals
    `json.to_value` on ten committed texts; a tree 100 000 deep walks
    without aborting.
13. **Bund's grammar** (§S9). The differential test passes over all 261
    files, its allowed differences listed by file and character, each
    one F63's.
14. **F232.** `bund2-syntax` refuses `ͅx`, `Ⅷx` and `‐x` at line 1,
    column 1, and accepts `™x` and `€x`, as the oracle does; the table
    test agrees with `pest::unicode` 2.9.4 on every scalar value.
15. **Audits** *(per milestone)*. `UNVARIED` lists every new word with
    more than two operands, in sorted order; `PROMOTABLE.txt` is
    regenerated through `BUND2_UPDATE_PROMOTABLE`, in its own commit.
16. **No panic** *(per milestone)*. `cargo clippy --workspace
    --all-targets` passes with the workspace's lints; no new `unwrap`,
    `expect` or panicking `fancy_regex` call in shipped code.
17. **Release notes.** `docs/release_notes/` for the release that ships
    M4 lists the words by milestone, the four bounds, `Context`'s new
    fields for embedders, and F232's fix with the characters it affects.

## Implementation plan

| Milestone | Words | Also |
|---|---|---|
| M1 | 27: §S3 | a new module, `text`, in `bund2-stdlib` |
| M2 | 5: §S4 | the regex cache, over the existing words too |
| M3 | 8: §S5, §S6 | the engine, the class table (§S5), `Context`'s bounds |
| M4 | 1: §S7 | §S8's examples, §S9's test, F232's fix, release notes |

## Open questions

**Author's choices, ruled by D317** (2026-12-21, P1–P14), every one as
recommended. The table keeps the alternatives for the record.

| | Choice | Ruled (D317) | Alternative |
|---|---|---|---|
| **P1** | Where positions start | 0, half-open spans, as `fancy_regex`, pest and every parser count; lines and columns from 1 | From 1, as `at` counts a LIST |
| **P2** | Operand order | Primitives and `peg.*` subject deepest, as RFC-0026's words and `file.write`; regex words subject on top, as the regex family and `at` | Subject on top for all, as `at` and the regex family |
| **P3** | "Not found" in `string.find` and `rfind` | −1 | NODATA |
| **P4** | `string.join`'s items | STRINGs only, refused by position otherwise | Each converted with `conv(STRING)`, as `format` does (`format.rs:30`) |
| **P5** | `char.*` | One character only; `is_digit` and `is_punct` ASCII, the rest Rust's Unicode properties | Any length, true when every character is; Unicode digits and punctuation |
| **P6** | What `replace.with`'s lambda sees | The captures MAP (§S4) | The match's text only |
| **P7** | A backtrack-limit error in the new regex words | Refused | Dropped, as `.matches` drops it |
| **P8** | Regex cache size and reach | 64, every `string.regex*` word | New words only; another size |
| **P9** | The class names | pest's (`ASCII_DIGIT`, `LETTER`, …), so `bund.pest` translates name for name | Bund-style names (`digit`, `letter`) |
| **P10** | Where `LETTER` and `SYMBOL` come from | A table generated from `pest` 2.9.4 and committed, tested against it | `pest::unicode` at run time; another crate |
| **P11** | A silent start rule | Still makes the root node | Refused as a start rule; or a LIST of roots |
| **P12** | `peg.parse` and the end of the text | Must match all of it | As pest, a prefix is a success unless the grammar asks for `EOI` |
| **P13** | The bounds' defaults | input 16 777 216, nodes 1 048 576, memo 4 194 304, depth 65 536 | Others |
| **P14** | Module name for M1 and M2 | `text` | Extend `library_string` |

**Not grounded**: none. Every claim about the reference cites
`reference/`; every claim about `pest`, `pest_meta`, `pest_generator` and
`fancy_regex` cites their source at the versions in `Cargo.lock`.
`pest_vm` (Alternatives) was not read and nothing here depends on it.
