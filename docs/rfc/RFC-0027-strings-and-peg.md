# RFC-0027: Strings, and parsing expression grammars

- Status: **Draft** (2026-12-22), revision 3.
- Revision 3 answers the first review
  (`docs/rfc/reviews/RFC-0027-review-2026-12-22.md`):
  - It re-grounds pest's behaviour on 2.9.4, the oracle's version.
  - It takes D319, which supersedes D317 P2: every new word takes its
    subject **on top**.
  - It takes D318.
  - It fixes F233, F234 and F235.
  - It specifies §S9's comparison.
  - It rewrites criteria 4, 6 and 10–13.
  - It adds author's choices P15–P18, ruled by D320 as recommended.
- Revision 2 recorded D317's rulings on P1–P14.
- Depends on: RFC-0001 (`BundValue`), RFC-0003 (`bund2-syntax`, whose
  parser §S9's differential test reads, and which §S9 amends), RFC-0004
  (effects, `bund2 check`, opaque effects), RFC-0006 (`--noio`, `--noeval`,
  `--noexec`), RFC-0007 (VMs on threads, which inherit the context),
  RFC-0025 (the VM's context, `pipe.bound`, and its §S1 conventions for new
  words).
- Decisions consumed:
  - D21 (no golden holds a Bund2-only word); D30 (hashing by content); D36
    (errors are reported); D37 (no panic); D39 (internal loops are
    bounded); D40 (`string.grok` gated); D48 and D55 (`PROMOTABLE.txt`);
    D72 (Bund2's own words); D106 (strings order by code point); D172
    (deep values); D218 (the grammar fuzzer); D299 Z0 (extend, do not
    redefine).
  - F49, F63 (the parser's recorded traps); F64 (string arithmetic); F73
    (where a `.` form answers); F115 and F119 (deep values drop and render
    without recursion); F116 (a recursive parse of a run-time string).
  - F232 (Bund2's `LETTER` and `SYMBOL`); F233 (`string.regex`'s
    refusals); F234 (Bund2's whitespace); F235 (a regex match error).
- **Rulings: D316, Q1–Q10.** **RESOLVED** by the repository owner on
  2026-12-21, every question as recommended. Each dependent passage is
  marked **[Q*n*]**.
- **Rulings: D317, P1–P14.** **RESOLVED** by the repository owner on
  2026-12-21, every choice as recommended. P2 is **superseded by D319**.
  Each dependent passage is marked **[P*n*]**.
- **Rulings: D318** ("A: refuse") **and D319** ("B: on top, all").
  **RESOLVED** by the repository owner on 2026-12-22. Marked **[D318]** and
  **[D319]**.
- **Rulings: D320, P15–P18**, the author's choices revision 3 adds.
  **RESOLVED** by the repository owner on 2026-12-22, every choice as
  recommended. Each dependent passage is marked **[P*n*]**.
- Reference SHA: `reference/Bund` 21b40b0213a7,
  `reference/bund_language_parser` 80377728f45b,
  `reference/rust_multistackvm` 4605832678d4, `reference/rust_dynamic`
  ceb27c96fa10 (`reference/PINNED.txt`).
- Third-party sources read: `pest`, `pest_derive`, `pest_generator` and
  `pest_meta` 2.9.4, the oracle's (`reference/Bund/Cargo.lock:7009-7010`),
  fetched into `~/.cargo/registry` on 2026-12-22; and `fancy-regex` 0.14.0,
  which both locks hold.
- Supersedes: nothing. Grounded on `docs/research/10-strings-and-peg.md`.

## Summary

Bund can recognise text but cannot take it apart. Its string words answer
whether a pattern matches, the whole matches, or the pieces between them.
None gives a position, a substring, a captured group or a parse.

This RFC adds forty-one words, all Bund2's own, in four milestones, without
a new value type **[Q1, Q6]**:

- **M1** adds the primitives a parser stands on: positions in characters,
  substrings, search, edit and character classes **[Q2]**.
- **M2** gives the regex family captures, spans and replacement, in the
  default build and without `string.grok`'s C dependency **[Q7]**.
- **M3** adds a parsing expression grammar engine. A grammar is a Bund MAP
  of rules to expressions written as LISTs. It is checked before use and
  run by a memoising engine on a heap stack, with bounds a program can
  raise **[Q3, Q5, Q8]**. A parse answers a tree of MAPs **[Q4]**, or fails
  naming the line, the column and what was expected **[Q9]**.
- **M4** folds a tree into a value with lambdas by rule name and ships four
  example grammars. It also runs Bund's own grammar, translated, against
  Bund2's parser over the whole corpus **[Q10]**.

Every new word takes its subject on top, as every Bund string word does
**[D319]**.

The RFC changes no existing word's meaning. It fixes four Bund2 defects in
existing behaviour, each to the reference's behaviour, or to a refusal
where the reference panics:

- `string.regex`'s two refusal texts, in M2 (F233);
- the hang in `string.regex.matches` and `.split` on a match error, in M2
  (F235, D318);
- `bund2-syntax`'s `LETTER` and `SYMBOL`, in M4 (F232);
- `bund2-syntax`'s whitespace, in M4 (F234).

## Motivation

Today a program that reads a configuration format, a log line, a small
language or a data file has two tools:

- **A regex that matches each piece whole.** `string.regex.matches` answers
  only `item.as_str()`
  (`reference/Bund/src/stdlib/functions/string/regex_matches.rs:50`), so a
  group in the pattern is compiled and thrown away (research 10 §3,
  measured).
- **A split.** `string.regex.split` answers the pieces between matches
  (`regex_split.rs:46-49`).

Neither says where anything was.

The one word that captures, `string.grok`, answers a MAP of named captures
(`grok.rs:44-57`). But it brings `onig`, which compiles Oniguruma from C, so
D40 put it behind a feature that is off by default
(`crates/bund2-stdlib/Cargo.toml`, the optional `grok` dependency and the
`grok` feature). The default build has no word that captures anything.

Neither implementation has a substring, index, replace, trim, pad, join or
character-code word (research 10 §2). `len` counts bytes
(`reference/rust_dynamic/src/len.rs:21-23`), so `"héllo" len` is 6
(measured), while the regex words see characters. A program cannot even
step through text one character at a time without a regex per character.

And yet Bund's own syntax is a parsing expression grammar:
`reference/bund_language_parser/bund.pest`, run by `pest`
(`reference/bund_language_parser/Cargo.toml:15-16`). The tool exists one
layer down, and no program can reach it.

## Current behaviour

### The reference

**The string words' operand order.** Every reference string word that takes
a second operand pulls **the subject first, from the top**, and the other
operand second:

- `string.prefix` and `.suffix`
  (`reference/Bund/src/stdlib/functions/string/prefix_suffix.rs:32-39`,
  tested as `string_data.starts_with(&pattern)` at `:48-49`); measured,
  `"he" "hello" string.prefix` is `true`;
- `string.regex`, `.matches` and `.split` (`regex.rs:27-34`;
  `regex_matches.rs:27-34`; `regex_split.rs:27-34`);
- `string.grok` (`grok.rs:27-34`);
- `string.wrap.english`, which pulls its text, then its width
  (`textwrap.rs:29-36`, `cast_int` at `:57`).

Every `.` form pulls the subject from the workbench and the other operand
from the stack (`regex.rs:27-34`).

**The regex family** compiles with `fancy_regex` (`regex.rs:8`) on every
call (`regex.rs:43`, `regex_matches.rs:43`, `regex_split.rs:43`):

- **`string.regex`** answers a BOOL (`regex.rs:45-47`). It refuses a match
  error as `<NAME> matching returns: <err>` (`:49-50`).
- **`.matches`** answers a LIST of every whole match
  (`regex_matches.rs:45-57`), `unwrap`ping each one (`:50`).
- **`.split`** answers a LIST of the pieces (`regex_split.rs:46-49`),
  `unwrap`ping each one (`:46`).
- **A pattern that fails to compile** is refused in every word as `<NAME>
  compile returns: <err>` (`regex.rs:54-55`, `regex_matches.rs:59-60`,
  `regex_split.rs:52-53`).

**A match error** is `fancy_regex`'s backtrack limit, 1 000 000 steps by
default (`fancy-regex-0.14.0/src/lib.rs:524-534`). `Matches` returns it
without advancing its position (`fancy-regex-0.14.0/src/lib.rs:303`), and
`Split` passes it on (`:455`). So `.matches` and `.split` panic the
reference on the first one. Measured, `(a|aa)*(?=b)\\1` against forty `a`s
exits 101 under either word (F235).

**`string.grok`** compiles against `Grok::with_default_patterns()`
(`grok.rs:44-45`). It answers a MAP of the named captures that are not
empty (`:49-53`). No match answers an empty MAP (`:55-57`, `:64`).

**`format`** pulls a `leon` template
(`reference/rust_multistackvm/src/stdlib/string/format.rs:13-17`) and one
value per distinct key (`:24-29`), each through `conv(STRING)` (`:30`).

**String arithmetic** (`reference/rust_dynamic/src/math.rs`):

- `+` of two STRINGs concatenates (`:105`), and every other operation on
  two STRINGs answers the first operand unchanged (`:106`, F64);
- `+` of a STRING and an INTEGER concatenates the number's text (`:113`);
- `*` by an INTEGER repeats (`:112`), and so does `*` by a FLOAT (`:120`).

Measured, `"ab" "cd" +` is `cdab`.

**`len`** of a STRING is its byte count
(`reference/rust_dynamic/src/len.rs:21-23`).

**`at`** pulls the value first, from the top
(`reference/rust_multistackvm/src/stdlib/values/value_carcdr.rs:27`), and
the index second (`:122-125`). It counts from 1, `raw_list[(n-1)]`, and
answers `None` past the end or below zero
(`reference/rust_dynamic/src/carcdr.rs:57-60`). Measured,
`2 [ 10 20 30 ] at` is `20`, and `2 "hello" at` answers `hello`, the
STRING itself.

**The reference's own grammar** is `bund.pest`, 54 lines, built with `pest`
and `pest_derive` (`reference/bund_language_parser/Cargo.toml:15-16`) at
2.9.4 in the oracle's lock (`reference/Bund/Cargo.lock:7009-7010`). It
uses:

- ordered choice (`bund.pest:7-20`), sequence and repetition (`:22-33`);
- negative lookahead (`:25`, `:28`, `:45`);
- bounded repetition: `{4}` at `:42` and `:47`, and `{8}` at `:47`;
- atomic rules (`@`, `:22-30`, `:36-50`) and silent rules (`_`, `:1-7`,
  `:52`, `:54`);
- `SOI` and `EOI` (`:1`);
- the classes `LETTER`, `SYMBOL`, `ASCII_DIGIT`, `ASCII_NONZERO_DIGIT`,
  `ASCII_ALPHANUMERIC`, `ASCII_HEX_DIGIT`, `ANY` and `NEWLINE` (`:27`,
  `:36-50`);
- `WHITESPACE` as exactly four characters, `" " | "\t" | "\r" | "\n"`
  (`:52`).

The five atomic rules `atom`, `stack`, `name`, `ptr` and `command` end in
`~ WHITESPACE+` (`:26-30`).

Four of the reference's five parse sites append `\n` to the text before
parsing. `compile` does not
(`reference/bund_language_parser/src/compile.rs:14-15`).

What pest 2.9.4 does with all this, read in its source:

- **Implicit whitespace.** When a grammar defines `WHITESPACE` or
  `COMMENT`, the generated `skip` repeats them, **only in a non-atomic
  state** (`pest_generator-2.9.4/src/generator.rs:384-424`, the check at
  `:392`).
  - `skip` runs between the items of a sequence (`generator.rs:477-500`,
    `:493`).
  - It also runs before each repetition of `*` after the first
    (`:530-550`, `:539`), inside a `sequence` that is undone when the
    repetition fails, so `*` never consumes trailing whitespace.
  - `+` and the `{…}` forms are rewritten into sequences before generation
    (`pest_meta-2.9.4/src/optimizer/unroller.rs:19-63`). `e+` becomes
    `e ~ e*` (`:19`). `e{n}` becomes `n` copies in a sequence (`:20-27`).
    `e{n,}` becomes `n` copies, then `e*` (`:28-41`). `e{,m}` and `e{n,m}`
    become copies and `e?`s in a sequence (`:42-63`). Because they are now
    sequences, `skip` runs between *every* item, including after an `e?`
    that matched nothing.
  - `WHITESPACE` and `COMMENT` are themselves made atomic, so nothing is
    skipped inside them (`generator.rs:316-323`).
- **Atomic and silent rules.** An atomic rule records its own token, then
  sets `Atomicity::Atomic` for its body (`generator.rs:348-358`). No token
  is recorded while atomic, or inside a lookahead
  (`pest-2.9.4/src/parser_state.rs:757`), so an atomic rule's inner rules
  leave no node. A silent rule records nothing (`generator.rs:340-347`). A
  normal rule sets no atomicity, so it inherits its caller's
  (`generator.rs:331-339`, against `:370-380` for `!{`).
- **The stack.** 2.9.4 checks native stack headroom on entry to a rule
  whose body is a reference or a choice (`generator.rs:303-313`, calling
  `parser_state.rs:712-717`). It fails the parse rather than overflowing.
- **Validation.** `validate_ast` runs four checks
  (`pest_meta-2.9.4/src/validator.rs:220-233`):
  - It refuses a `*`, `+` or `{n,}` of an expression that cannot fail
    or does not progress (`:511-550`, `:519-522`, `:532`). The bounded
    `{n}`, `{,m}` and `{n,m}` are not checked.
  - It refuses an alternative after one that cannot fail (`:555-588`,
    `:574`).
  - It refuses a `WHITESPACE` or `COMMENT` that cannot fail or does not
    progress (`:592-627`, `:599`, `:609`).
  - It refuses left recursion, as `rule a is left-recursive (a -> a);
    pest::pratt_parser might be useful in this case` (`:637-662`,
    `:656-657`; the test at `:1794`).

  A separate check, `rule <name> is undefined`, catches a reference to no
  rule (`:202-205`). The fifth check, `stack_loops` (`:230`), concerns
  `PUSH` and `POP`, which this RFC does not offer.
- **`NEWLINE`** is `"\n" | "\r\n" | "\r"`
  (`pest_generator-2.9.4/src/generator.rs:150-157`).
- **`LETTER` and `SYMBOL`** are `pest::unicode`'s tries
  (`pest-2.9.4/src/unicode/category.rs:788`, `:3299`), generated from
  **Unicode 18.0.0** (`:5`). `pest::unicode` is `#[doc(hidden)]`
  (`pest-2.9.4/src/lib.rs:375-376`).
- **A parse error** names the *rules* that were expected at the farthest
  position. Measured, `1<U+00A0>2` on line 2 gives `--> 2:2` and `expected
  EOI, integer, float, string, literal, atom, stack, name, ptr, command,
  lambda, list, or ctx`.

**Nothing else.** No word takes a substring, finds an index, replaces,
trims, pads, reverses or joins, or converts a character to a code point
(research 10 §2). A grep of `reference/` `.rs` files finds none of this
RFC's forty-one names quoted.

### Bund2

Bund2 has every reference word above, with the reference's operand orders
(`crates/bund2-stdlib/src/library_string.rs`, its module doc;
`crates/bund2-stdlib/src/singles.rs`, `pattern_match`, for the plain
`string.regex`). Four differences matter:

- **`string.regex` refuses in its own words** (F233). A compile error is
  `<NAME> returned error: <err>`, and a match error is swallowed as
  `false` (`singles.rs`, `pattern_match`; `library_string.rs`,
  `pattern_match_wb`). Measured, `"(a" "x" string.regex` gives `STRING.REGEX
  returned error: Parsing error at position 2: …`. The oracle gives
  `STRING.REGEX compile returns: …`.
- **A match error hangs `.matches` and `.split`** (F235). They use
  `filter_map(|m| m.ok())` (`library_string.rs`, `regex_matches` and
  `regex_split`) over an iterator that returns the same error forever.
  Measured, the program above had not returned after five minutes.
- **`string.grok` is off by default** (D40; `library_string.rs`, the
  `#[cfg(feature = "grok")]` items).
- **Bund2's own parser** is a hand-written recursive descent following
  `bund.pest` (`crates/bund2-syntax/src/lib.rs`, its module doc). `parse`
  answers a `Vec<Term>`, each term with a `Span`, which is **a byte range**
  (`Span`'s doc comment). `Lambda`, `List` and `Ctx` hold their terms
  nested (`Term`). A term's span ends at its last character. For a name,
  that is before the whitespace that terminates it (`Parser::name`).
  - It preserves F49, F50, F51 and F61.
  - It deviates twice: atomic rules end at whitespace **or end of input**
    (S1), and atoms are widened (F63) (the module doc, "The two
    deviations").
  - It refuses nesting past `MAX_NESTING`, 1024 (F116).
  - Its `LETTER` and `SYMBOL` are approximations (`is_element`,
    `is_symbol`; F232).
  - Its whitespace is `char::is_whitespace` (`Parser::skip_trivia`,
    `at_terminator`, `sigil_word`, `name`; F234).

**What the new words reuse.**

- **`pipe.bound`** stores a positive INTEGER in the VM's context
  (`crates/bund2-stdlib/src/pipes.rs`, `pipe_bound`): the field
  `os::Context::pipe_bound`, which defaults to `DEFAULT_PIPE_BOUND`
  (`crates/bund2-api/src/os.rs`). A spawned VM inherits it (`pipe_bound`'s
  doc comment).
- **`filter` and `pipe`** run lambdas through `vm.eval_lambda`
  (`filter_word`) and declare `StackEffect::opaque(2)`, their operand count
  (`pipes.rs`, `register`). `filter_word` refuses a non-lambda as `the
  lambda is <kind>, not a LAMBDA`; RFC-0026's words say `the instant is
  <kind>, not a TIME` (`crates/bund2-stdlib/src/time.rs`).
- **The `UNVARIED` audit** has 118 entries in sorted order
  (`crates/bund2-stdlib/src/lib.rs`, `UNVARIED`). It lists every
  fixed-effect, ungated native that consumes more operands than the
  palette varies. The palette varies two operands, or one for a name ending
  in `.` or `,` (the `varied_of` closure beside it).
- **Values nest without recursion.** A value drops through a worklist
  (`bund2-value`'s `impl Drop for HeapValue`, F115), and both renderers are
  iterative (F119).
- **Two values are compared by identity in places.** `impl Hash for
  BundValue` hashes a STRING by content (D30) and a MAP or a LIST by
  identity. `==` refuses two LISTs (measured, `COMPARE: unsupported operand
  #1`).

**`fancy_regex` 0.14**, which Bund2 pins (`crates/bund2-stdlib/Cargo.toml`,
`fancy-regex = "0.14"`):

- `Match::start` and `end` are **byte offsets**
  (`fancy-regex-0.14.0/src/lib.rs:1214-1223`).
- `captures` answers `Result<Option<Captures>>`
  (`fancy-regex-0.14.0/src/lib.rs:857`), with `get(i)` and `name(n)`
  (`:1262`, `:1290`).
- `Captures::expand` reads `$1`, `$name`, `${1}` and `$$`, and an unknown
  group expands to nothing (`fancy-regex-0.14.0/src/lib.rs:1300-1314`).
- **`replacen` panics on an error**; `try_replacen` returns it
  (`fancy-regex-0.14.0/src/lib.rs:1062-1080`).
- A pattern with no backreference or lookaround is delegated to the
  `regex` crate, whose `is_match` cannot fail
  (`fancy-regex-0.14.0/src/lib.rs:710-712`, the `Wrap` arm). Only a fancy
  pattern can reach the backtrack limit.

## Design

### S1. What this RFC adds, and the rules it keeps

**Forty-one words, all Bund2's own** (D72): twenty-seven in M1, five in M2,
eight in M3 and one in M4. None of their names is in `bund2 words` (1447
names on 0.64.0, measured 2026-12-21 and again 2026-12-22), which has no
`char.` or `peg.` name. None is quoted in `reference/`.

Each new word follows RFC-0025 §S1 and RFC-0026 §S1:

- **It has a fixed declared effect.** The exceptions are
  `string.regex.replace.with`, which is `opaque(3)`, and `peg.walk`, which
  is `opaque(2)`. Both run lambdas, as `filter` does, and each floor is the
  word's operand count (`pipes.rs`, `register`).
- **It has no `.` workbench form**, as RFC-0025's and RFC-0026's words have
  none. That also keeps F73 out of the new words.
- **It reports a failure as `<NAME> returns: <reason>`**, with the name in
  capitals. A stack too shallow for its effect is `Stack is too shallow for
  inline <NAME>`, checked before anything is pulled. For the two opaque
  words, the check is against the floor.
- **It refuses an operand of the wrong kind** as `<NAME> returns: the
  <operand> is <kind>, not a <KIND>`, as `filter_word` and RFC-0026's words
  do.
- **A refusal after the depth check has spent the operands**, as the
  reference's words do and as `pattern_match`'s comment records **[P15]**.
  That includes a bound refusal (§S6).
- **It never panics** (D37). In particular, every `fancy_regex`
  replacement goes through `try_replacen`
  (`fancy-regex-0.14.0/src/lib.rs:1062-1080`).
- **It is ungated.** `--noio`, `--noeval` and `--noexec` leave every new
  word registered and working. `peg.walk` and `string.regex.replace.with`
  run lambdas the program passes, as `filter` does; neither evaluates text.
- **Platforms.** RFC-0025 §S1's rule, unit-tested on Linux in CI and on
  macOS by the owner, applies here by CI alone. No word reads the system,
  so its answers cannot differ between the two.

No existing word is renamed, removed or given a new meaning **[Z0]**. `len`
keeps counting bytes **[Q2]**, and `+` and `*` on strings are untouched
(F64). The four fixes in the Summary change answers. Each moves Bund2
*to* the reference, or to a refusal where the reference panics.

**Operands: the subject on top** **[D319]**. Every new word pulls its
subject first, from the top, then its other operands in the order the
tables list them. That is how every Bund string word pulls (§"Current
behaviour"). In the tables, **operands are listed in the order they are
pulled, the top first**, so a program writes them in the reverse order:

- `string.slice` is `s i n`, written `3 1 "hello" string.slice`, which
  answers `ell`;
- `string.contains` is `s t`, written `"ll" "hello" string.contains`, as
  `"he" "hello" string.prefix` is written;
- `string.regex.captures` is `s p`, written `"(\d+)" "a12"
  string.regex.captures`, as `string.regex.matches` is written;
- `peg.parse` is `s r g`, written `grammar "start" text peg.parse`, so the
  grammar, the operand a program reuses, sits deepest.

### S2. Positions **[Q2]**

- **A position counts Unicode scalar values**, Rust's `char`, from **0**.
  A span is **half-open**, `start ≤ i < end` **[P1]**. `"héllo"
  string.len` is 5, and `"é"` is at 1.
- **Lines and columns** are 1-based. A line ends at `\n`; a `\r` before it
  is a character of the line it ends. A column counts characters from the
  line's start, as pest's do (measured, `--> 2:2` above).
- **Every word that reads a position converts.** `fancy_regex`'s byte
  offsets (`fancy-regex-0.14.0/src/lib.rs:1214-1223`) are mapped to
  character positions before any answer is made.
- **A position past the end is refused**, never clamped, except where a
  word's table says otherwise (`string.slice`'s length).
- **Grapheme clusters are not positions.** `string.reverse` of `e` and a
  combining accent reverses the two scalar values, and its doc comment says
  so.

### S3. M1: the primitives **[Q1, Q2]**

Effects are consumed → produced, with operands top first (§S1). `s` is a
STRING, and `i`, `n` and `w` are INTEGERs.

| Word | Effect | Answers |
|---|---|---|
| `string.len` | `s` → 1 | Its length in characters. |
| `string.at` | `s i` → 1 | The character at `i`, a one-character STRING. `i` outside `0 ≤ i < len` is refused: `the index <i> is outside the text's <len> characters`. |
| `string.slice` | `s i n` → 1 | `n` characters from `i`, fewer if the text ends first. `i` outside `0 ≤ i ≤ len`, or `n < 0`, is refused. |
| `string.find` | `s t` → 1 | The position of the first `t` in `s`, or **−1** **[P3]**. An empty `t` is at 0. |
| `string.rfind` | `s t` → 1 | The position of the last `t`, or −1. An empty `t` is at `len`. |
| `string.contains` | `s t` → 1 | A BOOL. |
| `string.count` | `s t` → 1 | Non-overlapping occurrences. An empty `t` is refused. |
| `string.replace` | `s t r` → 1 | Every `t` replaced by `r`. An empty `t` is refused. |
| `string.replace.n` | `s t r n` → 1 | The first `n` replaced (`n ≥ 0`). |
| `string.trim` | `s` → 1 | Without leading and trailing `char::is_whitespace`. |
| `string.trim_start`, `string.trim_end` | `s` → 1 | One side only. |
| `string.pad.left`, `string.pad.right` | `s w c` → 1 | Padded to `w` characters with `c`, which must be one character. A text already `w` or longer is unchanged, never cut. |
| `string.reverse` | `s` → 1 | Its scalar values reversed (§S2). |
| `string.join` | `l t` → 1 | A LIST's items joined by `t`. Every item must be a STRING **[P4]**: `the item at <n> is <kind>, not a STRING`, with `n` counted from 1, as `at` counts. |
| `string.split` | `s t` → 1 | A LIST of the pieces between each `t`, a literal. An empty `t` is refused, with a pointer to `string.chars`. |
| `string.chars` | `s` → 1 | A LIST of one-character STRINGs. |
| `char.code` | `c` → 1 | The scalar value of a one-character STRING. Any other length is refused. |
| `char.from_code` | `n` → 1 | The one-character STRING. A surrogate, or a value past U+10FFFF, is refused: `<n> is not a Unicode scalar value`. |
| `char.is_alpha`, `.is_digit`, `.is_space`, `.is_upper`, `.is_lower`, `.is_alnum`, `.is_punct` | `c` → 1 | A BOOL, for a one-character STRING. Any other length is refused **[P5]**. |

**The classes** **[P5]**:

| Word | Definition |
|---|---|
| `is_alpha` | `char::is_alphabetic` |
| `is_digit` | ASCII `0`–`9` |
| `is_space` | `char::is_whitespace` |
| `is_upper` | `char::is_uppercase` |
| `is_lower` | `char::is_lowercase` |
| `is_alnum` | `char::is_alphanumeric` |
| `is_punct` | ASCII punctuation (`char::is_ascii_punctuation`) |

Each doc comment states its definition. `is_space` is not the grammar's
`WHITESPACE` (F234), and its doc comment says so.

**`UNVARIED`.** `string.slice`, `string.replace`, `string.replace.n` and the
two pads take three or four operands, so each enters `UNVARIED` in sorted
order (`crates/bund2-stdlib/src/lib.rs`, `UNVARIED`).

### S4. M2: captures, spans and replacement **[Q7]**

A **span MAP** is `{ text start end }`, in character positions (§S2).

A **captures MAP** is `{ groups named }`:

- `groups` is a LIST. Its item 1 (as `at` counts) is the whole match, and
  item `k + 1` is group `k`. Each item is a span MAP, or an empty MAP for a
  group that took no part.
- `named` is a MAP from each named group that took part to its span MAP.

Operands are top first (§S1). `s` is the subject, `p` the pattern, `r` a
replacement STRING and `l` a lambda.

| Word | Effect | Answers |
|---|---|---|
| `string.regex.captures` | `s p` → 1 | The first match's captures MAP, or an **empty MAP** when nothing matches, as `string.grok` answers no match (`grok.rs:55-57`). |
| `string.regex.find` | `s p` → 1 | The first match's span MAP, or an empty MAP. |
| `string.regex.find_all` | `s p` → 1 | A LIST of every match's span MAP. |
| `string.regex.replace` | `s p r` → 1 | Every match replaced by `r`, expanded as `Captures::expand` reads it: `$1`, `$name`, `${1}`, `$$` (`fancy-regex-0.14.0/src/lib.rs:1300-1314`). |
| `string.regex.replace.with` | `s p l` → opaque(3) | Every match replaced by what lambda `l` answers. It runs with the match's captures MAP pushed, and its answer must be one STRING **[P6, P16]**. |

`string.regex.replace` enters `UNVARIED` (§S3).

**One rule for the whole family**, the five new words and the three
existing ones:

- **A compile error** is refused as `<NAME> compile returns:
  <fancy_regex's error>`, the reference's text in every regex word
  (`regex.rs:54-55`, `regex_matches.rs:59-60`, `regex_split.rs:52-53`).
  `string.regex` and `string.regex.` move to it from `returned error:`
  (F233, FIX).
- **A match error**, the backtrack limit, is refused as `<NAME> matching
  returns: <fancy_regex's error>`. That is the reference's text in
  `string.regex` (`regex.rs:49-50`).
  - In the new words, this is P7.
  - In `string.regex`, it replaces answering `false` (F233, FIX).
  - In `.matches` and `.split`, it replaces a panic in the reference and a
    hang in Bund2 **[D318]** (F235). Each stops at the first error, so
    neither loops.
- **The cache** **[Q6, P8]**. Every regex word takes its compiled pattern
  from one cache of at most 64 entries, keyed by the pattern's text, with
  the least recently used entry evicted. That covers the new words, the
  existing words, and their `.` forms (`library_string.rs` and `singles.rs`,
  `pattern_match`). The cache changes no answer and no error text. A
  pattern that fails to compile is not cached.

### S5. M3: the grammar as data **[Q3]**

A **grammar** is a MAP from a rule's name, a STRING, to its
**expression**. An expression is one of:

| Form | Matches |
|---|---|
| a STRING `"…"` | that text exactly |
| `[ "seq" e … ]` | each in order; at least one |
| `[ "choice" e … ]` | the first that matches; at least one; ordered, so never ambiguous |
| `[ "star" e ]`, `[ "plus" e ]`, `[ "opt" e ]` | zero or more, one or more, zero or one; greedy, and never backtracking into |
| `[ "rep" e min max ]` | `min` to `max` times, with `max` −1 for no bound. `bund.pest`'s `{4}` is `[ "rep" e 4 4 ]` |
| `[ "and" e ]`, `[ "not" e ]` | lookahead, consuming nothing |
| `[ "ref" "name" ]` | the rule `name` |
| `[ "range" "a" "z" ]` | one character from `a` to `z`, inclusive |
| `[ "chars" "abc" ]` | one of the characters |
| `[ "class" "NAME" ]` | one character of a built-in class, or `SOI` or `EOI` (below) |
| `[ "atomic" e ]`, `[ "silent" e ]` | only as a rule's whole expression: pest's `@{` and `_{` |

**Built-in classes** **[P9]**, with pest's names:

- `ANY`, `SOI`, `EOI`;
- `NEWLINE`, which is `"\n" | "\r\n" | "\r"`, as pest's is
  (`pest_generator-2.9.4/src/generator.rs:150-157`);
- `ASCII_DIGIT`, `ASCII_NONZERO_DIGIT`, `ASCII_ALPHA`,
  `ASCII_ALPHANUMERIC`, `ASCII_HEX_DIGIT`;
- the Unicode General_Category sets `LETTER` (`L`) and `SYMBOL` (`S`),
  **exactly** as `pest` 2.9.4's `unicode::LETTER` and `unicode::SYMBOL`,
  the oracle's, which are generated from Unicode 18.0.0
  (`pest-2.9.4/src/unicode/category.rs:5`, `:788`, `:3299`).

`LETTER` and `SYMBOL` are a table generated from 2.9.4 and committed as
Rust source in `bund2-syntax` **[P10]**:

- A test in `bund2-syntax`, which has `pest = "=2.9.4"` as a
  dev-dependency, compares the table with `pest::unicode` over every scalar
  value.
- Run with `BUND2_UPDATE_UNICODE_TABLE=1`, the same test rewrites the
  table, as `BUND2_UPDATE_PROMOTABLE` rewrites `PROMOTABLE.txt`. That test
  is the generator, and it is how the table is re-made.

`SOI`, `EOI` and the classes make no node. pest's `EOI` does make one; the
difference is recorded in §S10.

**Rules with pest's meaning** (§"Current behaviour"):

- **`WHITESPACE` and `COMMENT`**, when defined, are skipped implicitly as
  pest's `skip` skips them, in a non-atomic state only:
  - between the items of a `seq`;
  - before each repetition of `star` after the first, undone if the
    repetition fails;
  - inside `plus` and `rep`, as pest's rewrite of `+` and `{…}` into
    sequences places it (`pest_meta-2.9.4/src/optimizer/unroller.rs:19-63`):
    - `plus` is `e` then `star e`;
    - `rep e n m` is `n` copies of `e`, then `m − n` copies of `opt e`, in
      one `seq`;
    - `rep e n −1` is `n` copies of `e`, then `star e`.

    So whitespace is skipped after an `opt` that matched nothing, exactly
    where pest skips it.
- **`atomic`** records the rule's node and nothing inside it, and suspends
  skipping in everything it calls. A plain rule inherits its caller's
  state.
- **`silent`** records no node. Its children become its parent's.
- **The start rule always makes the root node**, silent or not, so a parse
  answers one tree **[P11]**.
- **`WHITESPACE` and `COMMENT` are atomic** themselves, as pest makes them
  (`generator.rs:316-323`).

**Checking** (`peg.check`, and before every parse) refuses the following,
naming the rule:

- the shape of an expression:
  - an unknown operator, or a wrong count of operands;
  - a `ref` to no rule;
  - `atomic` or `silent` anywhere but outermost;
- the types of operands:
  - a `ref` or `class` operand that is not a STRING;
  - an unknown class name;
  - a `range` whose bounds are not one character each, or whose start
    comes after its end;
  - an empty `chars`;
  - a `rep` whose `min` is not an INTEGER of 0 or more, or whose `max` is
    neither −1 nor an INTEGER at least `min`;
  - a rule name, or an expression, that is not a STRING or a LIST;
- a `star`, a `plus`, or a `rep` with `max` −1, over an expression that
  cannot fail or does not progress. The bounded `rep` is not checked, as
  pest does not check `{n,m}` (`validator.rs:519-521`);
- an alternative after one that cannot fail;
- a `WHITESPACE` or `COMMENT` that cannot fail **or does not progress**
  (`validator.rs:599`, `:609`). Either would make the skip loop forever;
- **left recursion** **[Q5]**, as `rule expr is left-recursive (expr ->
  term -> expr)`. That is pest's message (`validator.rs:656-657`) without
  the clause after its semicolon, which names a pest API.

Every analysis the check makes runs on an explicit heap stack, not by Rust
recursion. That covers the shape walk, "cannot fail" and "does not
progress", and the left-recursion search. Each is bounded by
`peg.bound.depth` (§S6). A grammar nested deeper than that is refused by
the check, before any parse.

### S6. M3: parsing **[Q4, Q8, Q9]**

Operands are top first (§S1). `s` is the text, `r` the start rule's name
and `g` the grammar.

| Word | Effect | Answers |
|---|---|---|
| `peg.check` | `g` → 1 | A LIST of every problem in §S5's list, as STRINGs, sorted by code point (D106). Empty when the grammar is sound. |
| `peg.parse` | `s r g` → 1 | The tree for the whole of `s` from rule `r`, or a refusal. |
| `peg.try` | `s r g` → 1 | `{ ok true tree <node> }`, or `{ ok false position line column expected }`. A grammar that fails its check is still refused. |
| `peg.match` | `s r g` → 2 | The number of characters `r` matched from the start, beneath a BOOL. On no match, 0 beneath `false`. It does not ask for the whole text. |
| `peg.bound.input`, `peg.bound.nodes`, `peg.bound.memo`, `peg.bound.depth` | `n` → 0 | Each sets a bound for this VM and the VMs it spawns from now on, as `pipe.bound` does (`pipes.rs`, `pipe_bound`). Anything but a positive INTEGER is refused. |

`peg.parse`, `peg.try` and `peg.match` each take three operands, so each
enters `UNVARIED` (§S3).

- **A node** is `{ rule start end text children }`: the rule's name, its
  span (§S2), the text it matched, and a LIST of the nodes of the rules it
  matched inside, in order. An atomic rule's span includes everything its
  body consumed, the trailing `WHITESPACE+` of `bund.pest`'s `name`
  included.
- **The whole text** **[P12]**. `peg.parse` and `peg.try` succeed only when
  `r` matches all of `s`. A match that stops short fails at the farthest
  position reached. The error expects whatever failed there, or `end of
  input`.
- **What was expected** **[P18]**. The engine keeps the farthest position
  at which a terminal failed outside a lookahead, and the terminals that
  failed there. Each is shown as follows:

  | Terminal | Shown as |
  |---|---|
  | a literal | itself, in quotes |
  | a range | `"a".."z"` |
  | `chars` | `one of "abc"` |
  | a class | its name |
  | the end of the text | `end of input` |

  They are sorted by code point (D106), each once. pest reports rules
  instead (§"Current behaviour"). This is Bund2's form, and the README of
  `bund_examples/peg/` says so.
- **The refusal** is, for example, `PEG.PARSE returns: line 3, column 7:
  expected ")", ASCII_DIGIT or "-"`. `peg.try`'s `expected` holds the same
  terminals, as a LIST of STRINGs.
- **Memoisation.** Each `(rule, position)` result is kept for the length of
  the parse, so a parse takes time and memory linear in the text's length
  times the number of rules. The memo is dropped when the word returns.
- **No Rust recursion** **[Q8]**. The engine is a loop over an explicit
  stack on the heap. Its depth is the number of rules and expressions open
  at once. The tree is built on the same stack, and so is everything else
  the RFC does over a grammar or a tree: the check (§S5), the cache's hash
  (below) and the walk (§S7). Dropping and rendering a deep tree are
  already iterative (F115, F119).
- **Bounds.** Each is refused as `<NAME> returns: the parse went past the
  <name> bound of <n>`. The operands are spent **[P15]**.

  | Bound | Default **[P13]** | Counts |
  |---|---|---|
  | `input` | 16 777 216 | characters of `s`, checked before parsing |
  | `nodes` | 1 048 576 | nodes in the tree, the same default as `pipe.bound`'s (`os.rs`, `DEFAULT_PIPE_BOUND`) |
  | `memo` | 4 194 304 | memo entries |
  | `depth` | 65 536 | the engine's stack, the check's, and the walk's |

  `os::Context` gains the four fields, with these defaults, and every
  shipped `Context` literal names them. `Context::default()` and
  `Context::inherited()` fill them in. A struct literal that an embedder
  wrote must add them.
- **The grammar cache** **[Q6, P17]**. Checked grammars are kept, at most
  16, with the least recently used evicted. The key is a **structural
  hash** of the grammar, computed on a heap stack. A hit is confirmed by
  structural equality with the stored grammar, so a collision cannot
  answer another grammar's check. D30's `Hash` is not used, because it
  hashes a MAP by identity (§"Current behaviour"). The cache changes no
  answer.

### S7. M4: from a tree to a value **[Q4]**

| Word | Effect | Answers |
|---|---|---|
| `peg.walk` | `t a` → opaque(2) | Tree `t`, on top, folded bottom-up by `a`, a MAP from a rule's name to a lambda. Written `actions tree peg.walk`. |

The walk visits each node children first, left to right:

1. The node's `children` become the LIST of their results.
2. If `a` has a lambda for the node's `rule`, the lambda runs with that
   node MAP pushed, and its answer is the node's result.
3. Otherwise the node itself, with its new `children`, is the result.

**A lambda's answer** **[P16]**. Before the MAP is pushed, the walk records
the stack's depth `d`. After the lambda, the stack must be exactly `d + 1`
deep, and the value on top is the answer. A lambda that never touches the
MAP therefore answers the MAP.

- A lambda that leaves the stack at any other depth is refused: `PEG.WALK
  returns: the action for "<rule>" left <n> values`, where `n` is the
  depth after it, minus `d`.
- If the depth falls below `d`, the walk refuses the moment the lambda
  returns: `the action for "<rule>" took values it was not given`.

`string.regex.replace.with` follows the same contract, and its answer must
also be a STRING.

The walk is a loop over a heap stack, bounded by `peg.bound.depth`. A key
of `a` that is not a STRING, or a value that is not a lambda, is refused
before the walk starts. A lambda's own failure is reported inside the
word's, as `filter_word` reports one (`inside`).

### S8. M4: examples

`bund_examples/peg/`, with a README that states §S6's error form and §S10's
omissions:

- `json.bund`: a JSON grammar, and a walk to Bund values. Its output is
  compared with `json.to_value` on the same texts.
- `csv.bund`: RFC 4180 records, with quoted fields.
- `arith.bund`: `+ - * /` and parentheses, with precedence by rule layering
  (no left recursion, §S5). It is walked to an INTEGER.
- `bund_grammar.bund`: `bund.pest` in §S5's form, rule for rule.

### S9. M4: Bund's grammar against Bund2's parser **[Q10]**

A test in `bund2-cli` loads `bund_grammar.bund`'s grammar. It translates
nothing at run time. It compares `peg.parse` from `program` with
`bund2_syntax::parse` (`crates/bund2-syntax/src/lib.rs`, `parse`) for every
`.bund` file in three places:

- `reference/Bund`: 132 files, of which 120 are in `examples` and 12 in
  `tests`;
- `tests/probes`: 100 files;
- `bund_examples`: 29 files.

The comparison works as follows:

- **The text.** `peg.parse` is given the text with `\n` appended, as four
  of the reference's five parse sites append it
  (`reference/bund_language_parser/src/compile.rs:14-15` is the fifth). S1
  then makes no difference.
- **Acceptance.** Both accept, or both refuse.
- **Terms.** When both accept, the tree's nodes of the twelve term rules,
  in pre-order, equal the terms in pre-order. The twelve rules are
  `integer`, `float`, `string`, `literal`, `atom`, `stack`, `name`, `ptr`,
  `command`, `lambda`, `list` and `ctx`.
  - **Kinds.** `integer` is `Int`, `float` is `Float`, and `string`,
    `literal` and `atom` are all `Str` (`Term::Str`'s doc comment).
    `stack` is `Stack`, `name` is `Name`, `ptr` is `Ptr` and `command` is
    `Command`. `lambda`, `list` and `ctx` are `Lambda`, `List` and `Ctx`,
    whose nested terms follow them in the pre-order.
  - **Spans.** A term's byte span is converted to characters. A node of the
    five rules that end in `WHITESPACE+` (`bund.pest:26-30`) has that
    trailing whitespace trimmed from its end. Both are then compared as
    half-open character spans.
- **The only differences allowed** are listed in the test by file, each
  with the character or construct that causes it:
  - F63's: an atom holding a character that `aelement` refuses
    (`bund.pest:38`);
  - F49's: a number with `_`, which the grammar accepts (`bund.pest:49`) and the
    conversion refuses;
  - an integer past `i64`, which the grammar accepts and the conversion
    refuses;
  - nesting past `MAX_NESTING` (F116).

  No corpus file holds any of the last three today. Any other difference is
  a defect, to be recorded before the test is changed.

**F232 and F234 are fixed here.**

- `bund2-syntax`'s `LETTER` and `SYMBOL` become §S5's table: `is_element`
  and `is_symbol` are replaced, so its `element` is the reference's.
- Its whitespace becomes the grammar's four characters (`bund.pest:52`)
  wherever `bund.pest` says `WHITESPACE`: `Parser::skip_trivia`,
  `at_terminator`, `sigil_word` and `name`.
- `bund2-syntax` keeps no dependency beyond `bund2-value`
  (`crates/bund2-syntax/Cargo.toml`, `[dependencies]`). The table is plain
  Rust source, and `pest` is a dev-dependency only.
- RFC-0003 gains an amendment note that lists both fixes, since its module
  doc promises "the deviations RFC-0003 states and no others".

**The grammar fuzzer** (D218, `cargo xtask fuzz`) compares generated
programs with the oracle. It never found F232 or F234, because it generates
only what each rule accepts. §S9's test complements it. Once the table
exists, the fuzzer draws `element` characters from it.

### S10. Not in this RFC

- **pest text as a grammar's syntax** (D316 Q3 D): a later front end that
  reads pest text into §S5's form.
- **Left-recursion support** (Q5 B), **actions during a parse** (Q4 B), and
  **REGEX and GRAMMAR value types** (Q6 A).
- **Grapheme clusters** (§S2), and **`string.grok`**, which is unchanged
  (D40).
- **pest features with no form in §S5:**
  - case-insensitive literals `^"…"`;
  - compound-atomic `${`;
  - non-atomic `!{`, so inside `atomic` nothing turns skipping back on;
  - `PUSH`, `POP`, `PEEK` and `DROP`;
  - node tags `#`;
  - the classes `ASCII`, `ASCII_ALPHA_LOWER`, `ASCII_ALPHA_UPPER`,
    `ASCII_BIN_DIGIT` and `ASCII_OCT_DIGIT`;
  - an `EOI` node.

  `bund.pest` uses none of these, except the `EOI` node, which its
  `program` rule produces and §S9's comparison ignores.
- **A `regex` terminal in a grammar.**

## Preservation analysis

| Behaviour | Disposition |
|---|---|
| `string.regex.matches`, `.split` and their `.` forms: operands, answers, compile refusals, F73's destinations | **Preserved exactly.** The cache (§S4) changes when a pattern is compiled, not what any word answers. |
| `string.regex` and `string.regex.`: operands, answers, F73's destination | **Preserved exactly.** |
| `string.regex`'s compile and match refusals | **Changed to the reference's** (F233, FIX): `compile returns:` and `matching returns:` (`regex.rs:49-55`). A program that tested the old text, or relied on `false` for a match error, sees the reference's behaviour. |
| A match error in `.matches` and `.split` | **Changed**: refused (D318, F235). The reference panics and Bund2 hung, so no program could rely on either. |
| `string.grok`: gated, answers | **Preserved exactly** **[Q7]**. |
| `len` counting bytes; `at` counting from 1 | **Preserved exactly** **[Q2]**. `string.len` and `string.at` are new words with their own units, and each doc comment names the difference. |
| `+`, `*` and the other operations on strings (F64) | **Preserved exactly.** |
| `format`, the case words, the tokenizers, `string.prefix`, `.suffix`, `.wildcard`, `.distance.*`, `.fuzzymatch`, `.deunicode`, `.wrap.english`, `.expressionmatch` (F75) | **Preserved exactly**; untouched. `string.wildcard` shares `pattern_match` but cannot fail. |
| The string words' operand order | **Kept by the new words** **[D319]**: the subject on top, as every reference string word has it. |
| `bund2-syntax`'s `LETTER` and `SYMBOL` | **Changed to the reference's** (F232, FIX). Programs holding `ͅ`, `Ⅷ` or `‐` in a name stop parsing, as on the reference. |
| `bund2-syntax`'s whitespace | **Changed to the reference's** (F234, FIX). Programs separating terms with U+00A0, U+2003 or another non-grammar space stop parsing, as on the reference. |
| `bund2-syntax`'s S1 and F63 deviations, F49, F50, F51, F61, `MAX_NESTING` | **Preserved exactly.** §S9's test lists the files they affect. |
| `os::Context` | **Extended** by four bound fields (§S6). |
| `UNVARIED` | **Extended**, in sorted order, by the nine new fixed-effect words with three or more operands. |
| `bund2 words` | **Extended** by exactly the forty-one names. |
| `Cargo.lock` | **Changed**: `pest`, `pest_derive`, `pest_generator` and `pest_meta` move from 2.9.0 to 2.9.4 for the whole workspace, because the dev-dependency pins `=2.9.4` and Cargo keeps one compatible version. `jsonpath-rust` 0.7.5 asks for `pest = "2.0"`, so it accepts 2.9.4. Its tests, and the JSONPath words' tests, must pass unchanged. |
| `conform`, `coverage` | **Unchanged.** No golden holds a regex error, a non-grammar space or one of F232's characters, and Bund2-only words enter neither number (D72, D21). |

## Alternatives considered

- **pest text run by `pest_vm`** (D316 Q3 A). The syntax is documented and
  is Bund's own, but `pest_vm` is not in the lock and was not measured, and
  a text grammar is opaque to the program that holds it. It is kept as a
  later front end (Q3 D).
- **Combinator words** (Q3 B). A grammar would be Bund code, but every step
  of a parse would call into the VM, and an effectful action would run
  again on each backtrack.
- **Expanding grok patterns into `fancy_regex`** (Q7 B). D40's argument
  holds: a near-miss engine answers the easy patterns right and the rest
  silently wrong.
- **Clamping out-of-range positions** in `string.at` and `string.slice`'s
  start. A parser that walks off the end should hear about it.
- **NODATA for "not found"** in `string.find` (P3). A program can test for
  NODATA (`type` answers `NODATA`, measured), but −1 compares with `<` like
  any INTEGER, and NODATA does not. D317's record of this finding is
  corrected (2026-12-22).
- **Using `pest::unicode` at run time** for `LETTER` and `SYMBOL` (P10). It
  is `#[doc(hidden)]` (`pest-2.9.4/src/lib.rs:375-376`), so not a stable
  interface, and it would give `bund2-syntax` a dependency.
- **The subject deepest** (D317 P2, superseded by D319). It matches
  RFC-0026's words, but no Bund string word.

## Acceptance criteria

Criteria marked *(per milestone)* are checked at every milestone, over the
words added so far.

1. **Numbers unchanged** *(per milestone)*. `cargo xtask conform` reads
   143/159, CEILING 143/159. `cargo xtask coverage` reads `IMPLEMENTED`
   597/602 and `COVERAGE` 577/602.
2. **Names and effects** *(per milestone)*.
   - `bund2 words` gains exactly the milestone's names: 27 after M1, 32
     after M2, 40 after M3 and 41 after M4.
   - A unit test asserts each declared effect against the tables in §S3,
     §S4, §S6 and §S7, `opaque(3)` and `opaque(2)` included.
   - A sweep runs each word that consumes `n ≥ 1` with `n − 1` values (for
     an opaque word, `n` is its floor). It asserts `Stack is too shallow
     for inline <NAME>`, and an unchanged depth.
3. **Ungated** *(per milestone)*. A registry sweep under `--noio`,
   `--noeval` and `--noexec`, each alone, finds every new word registered
   as its real native.
4. **Operand order** *(per milestone)*. Unit tests pin `3 1 "hello"
   string.slice` as `ell`, `"ll" "hello" string.contains` as `true`, and,
   from M3, `grammar "start" text peg.parse` succeeding on a one-rule
   grammar. A swapped order is refused by the operand-kind check, where the
   kinds differ.
5. **Preserved words** *(per milestone)*. Unit tests pin, unchanged:
   - `"héllo" len` is 6;
   - `"ab" "cd" +` is `cdab`;
   - `2 [ 10 20 30 ] at` is `20`, and `2 "hello" at` is `hello`;
   - `"(\d)(\d)" "a12" string.regex.matches` is `[ "12" ]`;
   - `"(a" "x" string.regex.matches`'s compile refusal text;
   - `string.grok` is absent from the default build.

   The existing `library_string` tests pass, except those that M2
   deliberately changes under criterion 7.
6. **M1's primitives.**
   - Fixed cases for every row of §S3, on ASCII, on `"héllo"`, on
     `"日本語"`, and on a text with `e` and U+0301.
   - Every refusal in §S3, by its text.
   - `string.find` and `rfind` with an empty needle.
   - `string.replace.n` with `n` 0.
   - `string.pad.left` of a text already too long.
   - `char.from_code` of 55296 (a surrogate) and of 1114112, both refused.
   - Each class word, on one ASCII and one non-ASCII character.
7. **M2's regex words.**
   - `"(?<y>\d{4})-(\d\d)" "on 2026-12" string.regex.captures` answers
     `groups` of three span MAPs: `text` `"2026-12"`, `start` 3, `end` 10;
     then `"2026"`, 3, 7; then `"12"`, 8, 10. Its `named` has one key, `y`,
     which holds the second.
   - A group that took no part is an empty MAP, and no match is an empty
     MAP.
   - Spans on `"héllo wörld"` are character positions.
   - `$1`, `${name}` and `$$` work in `string.regex.replace`.
   - `replace.with` works with a lambda that upper-cases group 1. It is
     refused when the lambda leaves two values, when it answers an
     INTEGER, and when it takes a value it was not given.
   - **F233**: `"(a" "x" string.regex` and its `.` form refuse with
     `STRING.REGEX compile returns: …` and `STRING.REGEX. compile returns:
     …`, as the oracle does.
   - **F235 and D318**: the pattern `(a|aa)*(?=b)\\1`, against forty `a`s,
     is refused as `<NAME> matching returns: …` by `string.regex`,
     `.matches`, `.split` and each new regex word. Each refusal is returned
     within ten seconds, so the test cannot hang.
8. **The cache.** A test compiles 65 distinct patterns and then the first
   again, and asserts that the answers equal an uncached compile's. A unit
   test of the cache asserts that its size never passes 64. A pattern that
   fails to compile is refused the same way twice.
9. **Grammars checked.**
   - `peg.check` answers `[]` for each grammar in §S8.
   - For each problem in §S5's list, a grammar with only that problem
     answers exactly one STRING naming it, `WHITESPACE` of `[ "not" "x" ]`
     included.
   - `{ "a" [ "seq" [ "ref" "a" ] "x" ] }` answers `rule a is
     left-recursive (a -> a)`, and a two-rule cycle names both rules.
   - `[ "rep" [ "opt" "x" ] 4 4 ]` passes, as pest passes `("x"?){4}`.
   - `peg.parse` refuses each bad grammar with the first problem in
     `peg.check`'s order.
10. **Parsing.**
    - For each grammar in §S8, there are texts that parse, and texts that
      fail at a stated line, column and expected set. They are committed as
      fixtures with their expected trees and errors (D21).
    - The expected values are written by hand from the grammar, not copied
      from Bund2's output.
    - `peg.try` answers the same errors as MAPs.
    - `peg.match` on a prefix answers its length and `true`; on no match,
      `0` and `false`.
    - Implicit `WHITESPACE` and `COMMENT`, `atomic`, `silent`, the root
      node, and skipping inside `plus` and `rep` behave as §S5 says, with
      one fixed case each.
11. **Bounds.**
    - For each of the four bounds, a parse that passes it is refused with
      its text and with its operands spent. The same parse succeeds after
      the bound is raised.
    - A VM spawned after `peg.bound.*` inherits the value.
    - A grammar nesting 1 000 000 `seq`s deep, built at run time, is
      refused by `peg.check` at `depth`.
    - A text of 1 000 000 `(` against a recursive rule is refused by the
      parse at `depth`.
    - The process does not abort in either case (F116).
12. **Linear work.** The grammar `a ← "x" a "y" / "x" a "z" / "x"` takes
    exponential time without memoisation. Against thirty-one `x`s followed
    by thirty `z`s, which it parses in full, a Rust unit test asserts two
    things:
    - each `(rule, position)` pair is evaluated at most once;
    - the memo never holds more than rules × (length + 1) entries.

    No wall-clock bound is asserted.
13. **The walk.**
    - `arith.bund`'s walk answers 7 for `1 + 2 * 3`.
    - A node with no action passes through, with its `children` replaced.
    - An action leaving 0 or 2 values is refused, and so is one that takes
      a value it was not given.
    - On ten committed texts, `json.bund` walked equals `json.to_value`. A
      Rust test compares the two values structurally, since `==` refuses
      LISTs.
    - With `peg.bound.depth` raised to 1 000 000, a tree 100 000 deep, from
      100 000 nested `(`, walks to its answer, and the process does not
      abort.
14. **Bund's grammar** (§S9). The differential test passes over all 261
    files. Its allowed differences are listed by file and cause, each one
    of §S9's four.
15. **F232 and F234.**
    - `bund2-syntax` refuses `ͅx`, `Ⅷx` and `‐x` at line 1, column 1, and
      accepts `™x` and `€x`, as the oracle does on each.
    - It refuses `1`, U+00A0, `2` at line 1, column 2, as the oracle refuses
      it (measured at 2:2 on a second line).
    - The table test agrees with `pest::unicode` 2.9.4 on every scalar
      value.
16. **Audits** *(per milestone)*. `UNVARIED` lists every new fixed-effect
    word with three or more operands, in sorted order. `PROMOTABLE.txt` is
    regenerated through `BUND2_UPDATE_PROMOTABLE`, in its own commit.
17. **No panic** *(per milestone)*.
    - `cargo clippy --workspace --all-targets` passes with the workspace's
      lints.
    - A grep of shipped code finds no `replacen`, `replace_all` or
      `replace(` call on a `fancy_regex::Regex`, and no new `unwrap` or
      `expect`.
18. **Dependencies** (M3). `Cargo.lock` holds `pest` 2.9.4 and no other
    `pest` version. `bund2-syntax`'s `[dependencies]` is still
    `bund2-value` alone. The `jsonpath` words' tests pass.
19. **Release notes.** The notes in `docs/release_notes/` for each release
    that ships a milestone list its words. The release that ships M2 also
    lists F233's and F235's changed behaviour. The one that ships M4 also
    lists the four bounds, `Context`'s new fields for embedders, and the
    fixes for F232 and F234, with the characters they affect.

## Implementation plan

| Milestone | Words | Also |
|---|---|---|
| M1 | 27: §S3 | a new module, `text`, in `bund2-stdlib` **[P14]** |
| M2 | 5: §S4 | the regex cache, over the existing words too; F233; F235 (D318) |
| M3 | 8: §S5, §S6 | the engine, the class table and its generator (§S5), `Context`'s bounds, the lock's move to pest 2.9.4 |
| M4 | 1: §S7 | §S8's examples, §S9's test, the fixes for F232 and F234, RFC-0003's amendment note, the fuzzer's `element` table, the release notes |

## Open questions

**Author's choices ruled by D317** (2026-12-21, P1–P14), every one as
recommended. P2 is superseded by D319 (2026-12-22). The table keeps the
alternatives for the record.

| | Choice | Ruled | Alternative |
|---|---|---|---|
| **P1** | Where positions start | 0, half-open spans, as `fancy_regex`, pest and every parser count; lines and columns from 1 | From 1, as `at` counts a LIST |
| **P2** | Operand order | ~~Primitives and `peg.*` subject deepest~~. **Superseded by D319 B**: every new word takes its subject on top, as every Bund string word does | — |
| **P3** | "Not found" in `string.find` and `rfind` | −1 | NODATA |
| **P4** | `string.join`'s items | STRINGs only, refused by position otherwise | Each converted with `conv(STRING)`, as `format` does (`format.rs:30`) |
| **P5** | `char.*` | One character only; `is_digit` and `is_punct` ASCII, the rest Rust's Unicode properties | Any length, true when every character is; Unicode digits and punctuation |
| **P6** | What `replace.with`'s lambda sees | The captures MAP (§S4) | The match's text only |
| **P7** | A backtrack-limit error in the new regex words | Refused, now as `matching returns:` (§S4), the rule D318 extends to the whole family | Dropped |
| **P8** | Regex cache size and reach | 64, every regex word | New words only; another size |
| **P9** | The class names | pest's (`ASCII_DIGIT`, `LETTER`, …), so `bund.pest` translates name for name | Bund-style names (`digit`, `letter`) |
| **P10** | Where `LETTER` and `SYMBOL` come from | A table generated from `pest` 2.9.4 and committed, tested against it | `pest::unicode` at run time; another crate |
| **P11** | A silent start rule | Still makes the root node | Refused as a start rule; or a LIST of roots |
| **P12** | `peg.parse` and the end of the text | Must match all of it | As pest, a prefix is a success unless the grammar asks for `EOI` |
| **P13** | The bounds' defaults | input 16 777 216, nodes 1 048 576, memo 4 194 304, depth 65 536 | Others |
| **P14** | Module name for M1 and M2 | `text` | Extend `library_string` |

**Author's choices added by revision 3, ruled by D320** (2026-12-22,
P15–P18), every one as recommended. The table keeps the alternatives for
the record.

| | Choice | Ruled | Alternative |
|---|---|---|---|
| **P15** | What a refusal does to the operands | **A.** Spent, for every refusal after the depth check, bound refusals included, as the reference's words spend theirs (`pattern_match`'s comment) | **B.** The stack restored on every refusal. **C.** Restored for bound refusals only, as revision 2 had it, so a program can raise the bound and retry without rebuilding its operands |
| **P16** | What a lambda in `peg.walk` and `replace.with` must leave | **A.** The stack exactly one deeper than before the MAP was pushed, the top being the answer. A lambda that ignores the MAP answers it. A lambda that took values it was not given is refused (§S7) | **B.** The MAP must be consumed, and one new value left |
| **P17** | The grammar cache's key | **A.** A structural hash, computed iteratively, with every hit confirmed by structural equality (§S6) | **B.** By identity, holding the grammar's `Rc` so it cannot change in place. **C.** No grammar cache |
| **P18** | What `expected` names | **A.** The terminals that failed at the farthest position (§S6) | **B.** As pest does: the innermost non-silent rules attempted there |

**Not grounded**: none.

- Every claim about the reference cites `reference/`.
- Every claim about `pest`, `pest_derive`, `pest_generator` and `pest_meta`
  cites their 2.9.4 source, the oracle's.
- Every claim about `fancy_regex` cites 0.14.0, the version both locks
  hold.
- `pest_vm` (under Alternatives) was not read, and nothing here depends on
  it.
