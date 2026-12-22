# 10 — Strings, and parsing expression grammars

*Research, 2026-12-21, on the owner's request: "review current Bund stdlib
words related to string processing features, research missing features
and words for comprehensive PEG functionality for creating parsers in
Bund." Nothing here is decided. Every choice below is a question for an
RFC and its D-entry, not a default to be adopted (CLAUDE.md, "Registers
are append-only").*

The rules that framed research 06 to 09 frame this one too:

- **D72.** Every new word here would be Bund2's own. `conform` (143/159,
  CEILING 143/159) and `IMPLEMENTED`/`COVERAGE` (597/602, 577/602) do not
  move, whatever is added.
- **D21.** No golden can hold a Bund2-only word. Unit tests over fixed
  grammars and inputs are the pins.
- **Z0, extend, don't redefine.** Every existing string word keeps its
  behaviour exactly, operand order and refusals included, unless the
  owner rules otherwise for a named one (§7).

Measurements are from `target/debug/bund2` 0.64.0 (`bund2 --version`:
default features, conformed to `Bund:21b40b0213a7`) on macOS,
2026-12-21. Scratch programs are not committed.

## 1. The question

A parser takes text and answers a structure, or says where and why the
text is wrong. Writing one needs four things: a way to **look at the
text at a position** (a character, a literal, a class of characters),
a way to **combine recognisers** (in sequence, as alternatives, repeated,
optional, as a lookahead), a way to **build a result** from what was
recognised, and a way to **report a failure** by position and by what
was expected. A parsing expression grammar (PEG; Ford, "Parsing
Expression Grammars: A Recognition-Based Syntactic Foundation", POPL
2004) gives the second as seven operators with one meaning each, and
makes choice ordered, so a PEG is never ambiguous.

What does Bund have for each, and what would a complete set look like?

## 2. What the reference has

Two crates register string words. `rust_multistackvm` has the case words
and `format`; `Bund` has the library half. Every library word has a `.`
form; where the `.` form pushes its answer is not one rule (F73,
`crates/bund2-stdlib/src/library_string.rs:1-34`).

| Word(s) | Source | Does |
|---|---|---|
| `string.upper`, `.lower`, `.snake`, `.title`, `.camel` | `reference/rust_multistackvm/src/stdlib/string/case.rs:148-152` | Case conversion. |
| `format`, `format.` | `reference/rust_multistackvm/src/stdlib/string/format.rs:135-136` | A `leon` template (`format.rs:5`, `:17`); one value is pulled per distinct key (`:24-29`) and converted with `conv(STRING)` (`:30`). |
| `concat_with_space` | `reference/rust_multistackvm/src/stdlib/string/concat_with_space.rs:52` | Joins with a space. |
| `string.regex` | `reference/Bund/src/stdlib/functions/string/regex.rs:99-100` | `fancy_regex` (`:8`). The **string is the top** and the pattern beneath it (`:27-34`); compiles on every call (`:43`) and answers a BOOL (`:45-47`). |
| `string.regex.matches` | `regex_matches.rs:104-105` | Every whole match, as a LIST of STRING (`:45-57`). **No capture groups:** only `item.as_str()` (`:50`), which `unwrap`s a match that errored. |
| `string.regex.split` | `regex_split.rs:97-98` | The pieces between matches (`:46-49`), again through `unwrap` (`:46`). |
| `string.grok` | `grok.rs:106-107` | A grok pattern over `Grok::with_default_patterns()` (`:44`), answering a MAP of its **non-empty named captures** (`:49-53`); no match is an empty MAP, not a failure (`:55-57`). The only capturing word. |
| `string.wildcard` | `wildmatch.rs:89-90` | `WildMatch` glob, a BOOL (`:43`). |
| `string.prefix`, `.suffix` | `prefix_suffix.rs:101-104` | BOOL. |
| `string.expressionmatch` | `textexpr_match.rs:91-92` | `srch` (`:8`); compiles nothing (F75). |
| `string.fuzzymatch` | `fuzzy_match.rs:92-93` | Skim's fuzzy score (`:8-9`, `:63`). |
| `string.distance.*` (five) | `distance.rs:139-148` | Edit distances. |
| `string.tokenize`, `.unique`, `.stemmed`, `.lines` | `tokenize.rs:123-130` | `natural`'s and `rnltk`'s word tokenizers (`:9-10`, `:45-60`); `.lines` is `str::lines` (`:68`). |
| `string.wrap.english`, `string.deunicode` | `textwrap.rs:102-103`, `unicode.rs:74-75` | Wrap; transliterate to ASCII. |
| `string.random.*`, `id.uuid`, `id.ulid` | `random.rs:155-170`, `any_id.rs:35-36` | Generators. |

**Generic words on a STRING.** `len` counts **bytes**: `Val::String(v)
=> return v.len()` (`reference/rust_dynamic/src/len.rs:21-23`); measured,
`"héllo" len` is 6. `+` of two strings concatenates (`Ops::Add =>
format!("{}{}", &x, &y)`, `reference/rust_dynamic/src/math.rs:105`), and
`*` by an integer repeats (`:112`); every other operation answers an
operand unchanged (`:106`, F64). Measured, `"ab" "cd" +` is `cdab`.

**The reference's own parser is a PEG.** Bund's syntax is a pest grammar,
`reference/bund_language_parser/bund.pest` (54 lines), built with `pest`
and `pest_derive` 2.7.12 (`reference/bund_language_parser/Cargo.toml:15-16`).
It uses ordered choice (`bund.pest:7-20`), sequence and repetition
(`:22-33`), negative lookahead (`:25`, `:28`, `:45`), atomic rules (`@`,
`:22-30`), silent rules (`_`, `:1-7`) and the implicit `WHITESPACE` and
`COMMENT` (`:52-54`). None of it is reachable from a program.

**What the reference does not have.** No word takes a substring, finds
an index, replaces, trims, pads, reverses, or turns a character into a
code point or back. No word answers a regex's capture groups, and none
answers a match's position. Nothing builds or runs a grammar.

## 3. What Bund2 has

Every reference word above except the generators Bund2 left out
(`library_string.rs:36-40`), with the reference's operand orders
(`library_string.rs:237-258`). Three differences matter here:

- **A failed match is dropped, not a panic.** Bund2 filters
  `find_iter`'s and `split`'s errored items (`library_string.rs:242-244`,
  `:255`) where the reference `unwrap`s them.
- **`string.grok` is off by default.** It pulls `onig`, which compiles
  Oniguruma from C; D40's amendment made it `optional = true` behind a
  `grok` feature (`crates/bund2-stdlib/Cargo.toml:125`, `:328`;
  `library_string.rs:389-394`). So the default build has **no word that
  captures anything**.
- **Bund2's own string words** are presentation, not processing:
  `string.style` (RFC-0025, `crates/bund2-stdlib/src/decor.rs:129`,
  `:457`), `string.fixed` and `string.sci` (number formatting,
  `crates/bund2-stdlib/src/biomath/round.rs:136`), and the `lines` alias
  (`library_string.rs:726-727`). `match` is an alias of `valuemap`
  (`crates/bund2-stdlib/src/values.rs:746`), not a string word.

Bund2's own Bund parser is a hand-written recursive descent that follows
`bund.pest` rule by rule (`crates/bund2-syntax/src/lib.rs:5`, `:69`,
`:181`). It depends only on `bund2-value`
(`crates/bund2-syntax/Cargo.toml:11-12`), and it is not a grammar engine
a program could reuse.

**`pest` is already in the binary.** `jsonpath-rust` derives its JSONPath
grammar with `pest_derive`, so `pest` 2.9.0 and `pest_meta` 2.9.0 are in
`Cargo.lock` (`:3295`, `:3328`) and `pest` is linked into `bund2-stdlib`
(`cargo tree -i pest@2.9.0 -e normal`, 2026-12-21). `chumsky` 0.13.0 is also linked,
through `prqlc-parser` (`Cargo.lock:825`). Neither is exposed as words.

**Measured, 2026-12-21:**

| Program | Answers |
|---|---|
| `"." "héllo" string.regex.matches` | `[ h :: é :: l :: l :: o :: ]`, characters, not bytes |
| `"(?<y>\d{4})-(?<m>\d\d)" "on 2026-12" string.regex.matches` | `[ 2026-12 :: ]`, names compiled, captures discarded |
| `"(a" "x" string.regex` | `STRING.REGEX returned error: Parsing error at position 2: …` |
| `"héllo" len` | `6` |

So the only way to take a string apart today is a regex that matches
each piece whole, or a split. A position in the text, a substring at a
position, and a captured group are all unavailable. A program can still
write a parser in Bund, character by character through
`"." … string.regex.matches`, but it has no cursor, nothing to remember
a result at a position, and nothing to report where it stopped.

## 4. The gaps

### 4.1 Primitives a parser stands on

1. **Positions, and what one counts.** `len` counts bytes; the regex
   words see characters. A parser's position must be one unit
   throughout, and an error must name it in a unit a person can find
   (line and column). Choosing bytes, characters (Unicode scalar values)
   or grapheme clusters is the first decision (§7 Q2).
2. **Substring and search.** `string.slice` (from, length), `string.at`
   (a character), `string.find` and `string.rfind` (an index or NODATA),
   `string.contains`, `string.count`.
3. **Edit.** `string.replace` (all, or the first n), `string.trim`,
   `.trim_start`, `.trim_end`, `string.pad.left`, `.pad.right`,
   `string.reverse`, `string.repeat` (`*` already repeats, §2),
   `string.join` (a LIST and a separator), `string.split` (on a literal,
   not a regex), `string.chars`.
4. **Characters.** `char.code` and `char.from_code`; the Unicode classes
   a grammar uses (`char.is_alpha`, `.is_digit`, `.is_space`,
   `.is_upper`, `.is_lower`, `.is_alnum`, `.is_punct`); `string.lines`
   with line endings kept or dropped.

### 4.2 Regex, beyond yes and no

5. **Captures.** `string.regex.captures`: the first match's groups, as a
   LIST by number and a MAP by name, with each group's span. This is
   what `string.grok` gives, without C (D40), and what every
   `string.regex.matches` caller who wrote a group wanted.
6. **Spans.** `string.regex.find`: the first match with its start and
   end; `string.regex.find_all` likewise for every match.
7. **Replace.** `string.regex.replace` with `$1` and `${name}`, and a
   form whose replacement is a lambda over the captures.
8. **Compile once.** Every regex word compiles its pattern on every call
   (`regex.rs:43`, `library_string.rs:239`). A REGEX value, or a cache
   keyed by the pattern, moves that out of a loop. A cache changes no
   answer; a value is a new type (§7 Q6).

### 4.3 The grammar

9. **The seven PEG operators** (Ford §2): sequence, ordered choice,
   zero-or-more, one-or-more, optional, and-predicate, not-predicate;
   over the terminals literal, character class and any character.
10. **Rules by name**, mutually recursive, with a start rule; and
    pest's conveniences, which the reference's own grammar uses: silent
    rules, atomic rules and implicit `WHITESPACE` and `COMMENT`
    (`bund.pest:1-7`, `:22-30`, `:52-54`).
11. **A result.** By default a parse tree: each node a rule's name, its
    span and its children. And a way to turn it into a value the
    program wants: either semantic actions that run as rules succeed,
    or a fold over the finished tree (§6).
12. **Errors.** On failure, the farthest position reached and the set of
    terminals and rules expected there, with line and column. pest's
    `Error` already renders this; a hand-written PEG must keep the
    farthest failure itself.
13. **Termination and cost.** A PEG with memoisation (packrat) parses in
    linear time and space; without it, backtracking can be exponential.
    Left recursion loops a naive PEG; Warth, Douglass and Millstein
    ("Packrat Parsers Can Support Left Recursion", PEPM 2008) grow the
    seed, and pest instead refuses a left-recursive grammar when it
    validates one. Depth is the other cost: F116 shows a recursive
    parse of a run-time string can abort the process, and a grammar
    engine is that by construction.

### 4.4 Cross-cutting

14. **Operand order.** The reference puts the subject on top and the
    pattern beneath (`regex.rs:27-34`, `grok.rs:27-34`). New words that
    take a pattern and a subject should read the same way.
15. **Gating.** None needs `--noio`, `--noeval` or `--noexec`, unless a
    semantic action is Bund code a grammar carries in text, which is
    evaluation (§6 B).
16. **Bounds.** Input size, tree size, memo-table size and recursion
    depth each need a limit that fails with a report rather than
    exhausting memory (D37, F116).

## 5. What a complete set could look like

Grouped by namespace, assuming the owner keeps `string.*` and adds
`char.*` and `peg.*` (§7 Q1). Counts are indicative.

- **`string.*` primitives** (§4.1, about 20): `string.slice`,
  `string.at`, `string.find`, `string.rfind`, `string.contains`,
  `string.count`, `string.replace`, `string.replace.n`, `string.trim`,
  `string.trim_start`, `string.trim_end`, `string.pad.left`,
  `string.pad.right`, `string.reverse`, `string.join`, `string.split`,
  `string.chars`, `string.len` (in the chosen unit, beside `len`, which
  keeps counting bytes).
- **`char.*`** (about 9): `char.code`, `char.from_code`, `char.is_alpha`,
  `.is_digit`, `.is_space`, `.is_upper`, `.is_lower`, `.is_alnum`,
  `.is_punct`.
- **Regex** (about 5): `string.regex.captures`, `string.regex.find`,
  `string.regex.find_all`, `string.regex.replace`,
  `string.regex.replace.with` (a lambda).
- **`peg.*`** (§6): `peg.compile` (grammar to a GRAMMAR or a checked
  MAP), `peg.parse` (grammar, start rule, text to a tree or a refusal),
  `peg.match` (a BOOL and the length consumed), `peg.check` (validate
  only: undefined rules, left recursion, rules that can match nothing
  inside a repetition), `peg.tree.fold` or `peg.walk` (tree to value by
  a MAP of lambdas keyed by rule name), and `peg.error` fields
  (`position`, `line`, `column`, `expected`).
- **Examples and a book chapter**: a JSON or CSV grammar, an arithmetic
  evaluator, and Bund's own `bund.pest` run through `peg.parse` and
  compared with `bund2`'s parser on the corpus, a differential test
  research 05 already wanted as a grammar fuzzer
  (`docs/research/05-rfc-roadmap.md:250`).

## 6. Where the grammar lives, which decides most of the rest

Three designs. They differ in what a grammar *is* to a program.

**A. Grammar as pest text, interpreted at run time.** The program writes
a pest grammar in a STRING; `peg.compile` parses and validates it with
`pest_meta`, already in the lock (§3), and `peg.parse` runs it. The
result is pest's pairs, converted to Bund values: a MAP `{rule start end
text children}`.

- *For:* the syntax is documented, tested and the one Bund's own grammar
  is written in (`bund.pest`). Validation (undefined rules, left
  recursion) and error rendering come with it.
- *Against:* running a grammar at run time needs an interpreter for
  `pest_meta`'s optimised rules. pest publishes one, `pest_vm`, which is
  not in the lock and was not read; its version, size, licence and
  whether it agrees with `pest_derive` on `bund.pest` are to be
  measured (§8). Semantic actions are not part of pest; the tree is
  folded afterwards. A grammar is text, so an error in it is found when
  it is compiled, not when the program is parsed.

**B. Combinators as words.** `peg.lit`, `peg.class`, `peg.seq`,
`peg.choice`, `peg.many`, `peg.many1`, `peg.opt`, `peg.and`, `peg.not`,
`peg.rule`, `peg.ref`, `peg.action` build a PARSER value from lambdas
and other parsers, as `chumsky` or `nom` do in Rust.

- *For:* a grammar is Bund code, built and composed like any other
  value, and an action is a lambda run as its rule succeeds.
- *Against:* every step of a parse calls back into the VM, so it is the
  slowest of the three, and an action that has effects runs again on
  every backtrack unless the engine memoises. Recursion between rules
  needs late binding (`peg.ref` by name). Whether a PARSER value is a
  new value type is the same question as Q6's REGEX.

**C. Grammar as Bund data.** A grammar is a MAP of rule name to a
parsing expression written as nested LISTs, `[ :seq [ :lit "(" ] [ :ref
"expr" ] [ :lit ")" ] ]`, interpreted by one native word with packrat
memoisation.

- *For:* homoiconic: a program can build, inspect and transform a
  grammar with the list and map words it already has, and `peg.check`
  can report on it before a parse. No new value type, no new crate:
  the engine is Bund2's own Rust, a few hundred lines, and the place
  where bounds (§4.4) and Unicode positions (Q2) are decided once.
- *Against:* a new notation to document, and more verbose than pest
  text. A front end that reads pest text into this form (A's syntax, C's
  engine) is possible and could come later.

A and C produce the same tree and can share `peg.walk`. B is a different
programming model. Semantic actions in A or C are a fold over the tree,
never Bund code embedded in grammar text, so neither evaluates anything
a grammar carries, and neither needs `--noeval` (§4.4 item 15).

## 7. Questions an RFC must put to the owner

1. **Scope and names.** Primitives only (§4.1, §4.2), PEG only, or both,
   and in which milestones? `string.*`, `char.*` and `peg.*`, or another
   namespace?
2. **The unit of a position.** Bytes (as `len`), Unicode scalar values
   (as the regex words see characters), or grapheme clusters? Whether
   `len` keeps counting bytes is Z0's answer (yes) unless ruled
   otherwise.
3. **The grammar's form.** §6's A (pest text), B (combinators) or C
   (Bund data), or C now with A's syntax as a front end later.
4. **The result.** A parse tree folded afterwards, actions run during
   the parse, or both. The tree's shape: MAPs with `rule`, `start`,
   `end`, `text`, `children`, or LISTs.
5. **Left recursion.** Refuse it at compile time (pest's choice), or
   support it (Warth et al.).
6. **Value types.** Do a compiled REGEX and a compiled GRAMMAR become
   value types, or do the words take text and data and cache compiled
   forms internally?
7. **Captures without grok.** Does `string.regex.captures` on
   `fancy_regex` stand beside `string.grok`, which stays gated (D40), or
   does a grok pattern become something `peg` or the regex words can
   expand?
8. **Bounds.** Default limits on input length, tree nodes, memo entries
   and depth; whether a program may raise them, as `pipe.bound` is set
   (RFC-0025).
9. **Errors.** A refusal string in the usual `<NAME> returns: …` form, or
   a MAP a program can inspect (`position`, `line`, `column`,
   `expected`), or both.
10. **Bund's own grammar.** Should `bund.pest`, or its §6 C translation,
    ship as an example and a differential test against `bund2-syntax`?

## 8. What would make the work tractable

- **Measure before choosing A.** Build `pest_vm` in a scratch crate,
  outside the workspace: its version, licence, the bytes it adds to the
  release binary, and whether it parses the example corpus with
  `bund.pest` to the same pairs `pest_derive` does. The same scratch
  crate can time a packrat interpreter of §6 C on the same grammar.
- **The primitives first.** §4.1 and §4.2 need no decision about
  grammars, beyond Q2's unit, and make a hand-written parser possible
  in Bund at once. A PEG milestone can follow on them.
- **Fixtures.** Each grammar example (JSON, CSV, arithmetic, `bund.pest`)
  with inputs that pass and inputs that fail at a known position; the
  expected trees and errors are committed text, pinned by unit tests
  (D21).
- **Registers searched for this subject** (CLAUDE.md, "Grounding an
  RFC"): D40 (`string.grok`'s C dependency), F64 (string arithmetic),
  F73 (where a `.` form answers), F75 (`string.expressionmatch`), F116
  (parsing a run-time string recurses), and research 05's grammar
  fuzzer (`05-rfc-roadmap.md:99`, `:250`). An RFC re-reads each.
