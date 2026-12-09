# RFC-0024: Provenance and explanation over knowledge bases

- Status: **Accepted** (2026-12-09) by the repository owner ("accept
  RFC-0024"), at revision 6, after six reviews and their amendments. The
  readings listed under "Open questions" are accepted as written.
- Drafted 2026-12-07; revision 6 of 2026-12-08. Revision 1 (2026-12-07) was
  reviewed in `docs/rfc/reviews/RFC-0024-review-2026-12-08.md`; revision 2
  in `…-2026-12-08-2.md` and `…-2026-12-08-3.md`; revision 3 in
  `…-2026-12-08-4.md`; revision 4 in `…-2026-12-08-5.md`; revision 5 in
  `…-2026-12-08-6.md`. Appendix A maps each finding to the passage that
  answers it.
- Depends on: RFC-0013 (logic programming; every phase built, `f1d205a`
  and after), RFC-0001 (values; a `Map` ordered by its `String` keys), RFC-0004 (effects,
  `opaque`, `bund2 check`), RFC-0006 (`--noio`, `--noeval`), RFC-0007
  (the bus), RFC-0011 (the profiler).
- Decisions consumed: D5, D35 (value semantics), D32 (`q`), D36 (errors
  are reported), D37, D39, D72 (words of Bund2's own), D78 and D79 (the
  restriction flags), D84, D111, D226 (RFC-0013's L1–L15, L6, L8 and L11
  among them), D229, D230–D243 (RFC-0013's readings). RFC-0014 (Accepted;
  `smysl.prove` runs the same engine) is read, not changed.
- **Rulings: D299, Z0–Z14**, **RESOLVED** by the repository owner on
  2026-12-07: Z0 (extend, do not redefine) first, then Z1–Z14 "as
  recommended", each **A**. Every dependent passage is marked
  **[Z*n*]**. Ruling these does not accept the RFC.
- **Ruling: D300**, where the new KB state lives (raised by the review's
  B1), **RESOLVED** by the repository owner on 2026-12-08: "D300: B",
  one key `_provenance`. Revision 2 was written against B; every
  dependent passage is marked **[D300]**. Revisions 3 to 6 add no new
  question; their readings are listed under "Open questions" for the
  owner to correct at acceptance.
- Source: the owner's outside draft `RFC-BUND-0001: Provenance-Aware &
  Explainable Reasoning Engine` (dated 2026-12-01, "Draft", target
  "bund2 0.58.0+"), handed in on 2026-12-07 with "take for
  implementation". It is not in the repository; this RFC is its
  grounded redraft, and its section numbers are cited as "the draft
  §n".
- Lands on: `development/0.61.0`. The owner held the 0.61.0 cut for it
  (2026-12-07).
- Reference SHA: `reference/Bund` 21b40b0; `reference/rust_multistackvm`
  4605832; `reference/bund_language_parser` 8037772;
  `reference/rust_dynamic` ceb27c9. Bund2 read at `0f149dc`.
- Registers searched by subject: "semiring", "well-founded",
  "three-valued", "defeasib", "structured error", "smysl-bund" found
  nothing. "certainty" found D226 (L11), D24, D215; "provenance" D21,
  D23, D244, D248 (none about logic); "explain", "aggregat", "keys",
  "json", "noio", "noeval", "pure", "error code" (F178),
  "display_stack" and "contradict" found entries, of which D32, D36,
  D72, D78, D79 and D226 bear on this RFC and are cited where they do.
  ERRATA has no logic, dict or JSON entry, and research 05's roadmap has
  none (its only `logic` rows are F2 and F7, about `if` and
  instrumentation), so no research document is superseded.

---

## Summary

The draft asks five things of RFC-0013's knowledge bases:
- answers that carry a tag computed over the derivation (a semiring);
- an account of why a goal failed;
- verdicts that tell "contradicted" from "unknown";
- aggregation inside rules;
- some interop words.

**Bund2 already has much of it.** On 2026-12-07 the owner ruled that
what exists is neither redefined nor removed: "не переопределяй и не
удаляй то что есть. Расширь если что пропущено" — do not redefine or
delete what exists; extend where something is missing (D299 Z0).

So this RFC sorts the draft into three heaps:

| Heap | The draft's items |
|---|---|
| **Exists; kept exactly** | `not` and stratification checks; proof trees (`kb.prove`, the `prove` slot); aggregation (`findall` with an `is` bridge); bottom-up evaluation (`kb.saturate`); JSON in and out (`json`, `json.to_value`, `json.from_value`); `?try`'s `error` value; `--noio` and `--noeval`; `bund2 check` |
| **Missing; added** | tags on clauses and a ring that combines them, with the tag in answers (S2–S5); an account of a failed goal (S6); contraries and a verdict word (S7); a MAP's keys and entries (S8) |
| **Not taken here** | the draft's clause syntax `[ @ tag … ]` (it does not parse); reserving `agg`, `defeats` or `~`-names (each would redefine programs that use them); the well-founded semantics; structured error codes and `--pure` (outside the logic family); soft unification and abduction (the draft's own Phase 3) |

Every new word is Bund2's own, so `conform`, `IMPLEMENTED` and
`COVERAGE` move by zero (D72). A KB that never meets a new word answers
exactly as it does today, including a KB that holds keys of the
program's own (S1).

---

## Motivation

**A failed goal is silent.** `books/paradigms/code/rules.bund:14-30` is
the harbour ledger the draft extends. The draft's §5 adds a ship whose
cargo has no rate: `[ ship heron wool 8 ]` without `[ rate wool … ]`.
Then:
- `[ due S D ] kb.query` answers the other three ships and says nothing
  about the heron;
- `[ due heron D ] kb.prove` answers `[]` (probe, Bund2 `0f149dc`).

RFC-0013 §S3's `[ not G… ]` succeeds "if G… has no solution", and §S15's
proofs exist only for answers (`[ goal ← :no-proof ]` for `not`). So
nothing in the family says which premise was missing.

**Truth carries no weight.** RFC-0013 §S14 states "Certainty factors
[L11] are not offered. `q` stays reserved (D32)", and D226 records L11 as
**C**, deferred. A fact drawn from a measurement and one drawn from a
guess are the same fact to the solver. D299 Z1 takes L11 up here by its
option **B**, "an explicit argument" (`decisions.md:3705`), and leaves
`q` to D32 (S2). D299 supersedes L11's deferral; D226 itself stands as
recorded.

**A MAP's keys cannot be listed.** The reference registers `set`, `get`
and `?key` for dicts and nothing else
(`reference/rust_multistackvm/src/stdlib/values/value_dict.rs:120-123`).
In Bund2 (probes, `0f149dc`):
- `?key` answers one key's presence (its registration, `eff(2, 2)`, in
  `crates/bund2-stdlib/src/values.rs`);
- `convert.to_list` of a MAP answers `[]`;
- `loop` refuses a MAP ("This is not a LIST/PAIR value but 11");
- `map` refuses it ("can not run map over Map").

So a program cannot walk an answer MAP, a KB's `preds`, or a JSON object
it has decoded, without knowing the keys beforehand.

What the draft says beyond these is either present already or would
change what present programs do; "Current behaviour" grounds each.

---

## Current behaviour

This is the contract the design keeps. RFC-0013 is Bund2's own (D226,
D72), so most claims cite Bund2 by symbol (Q30) and RFC-0013's accepted
text; claims about the language cite `reference/`.

### The draft's claims about today, checked

| The draft says | What is so |
|---|---|
| tags are written `[ @ tag [ fact … ] ]` (§4.2) | **Does not parse.** `@name` is the stack token (`reference/bund_language_parser/bund.pest:27`, `"@" ~ LETTER+`); Bund2's `sigil_word` (`crates/bund2-syntax/src/lib.rs`) refuses `@` alone: "`@` needs a name after it" (probe) |
| `[ ~pred X ]` is a negated head (§4.4) | `~` is a name character (`is_symbol` in `crates/bund2-syntax/src/lib.rs`; `bund.pest:36`'s `element`, through pest's Unicode `SYMBOL`), so `~pred` is an ordinary atom and `[ ~pred X ]` an ordinary compound today (RFC-0013 §S1). `[ ~p a ]` as a fact answers `[ ~p X ] kb.query` with `X=a` (probe) |
| `kb.word` is called with `Ø` (§6.2) | `Ø` (U+00D8) is a letter, so it is a name; at a call site it is "Inline Ø not registered" (probe). The unbound marker is `∅` or `\|`, aliases of `nodata` (RFC-0013 §S10) |
| custom rings use `dup2` (§4.1) | no word `dup2` is registered: "Inline dup2 not registered" (probe) |
| `not` is classical negation as failure that "conflates" (§4.4) | it is, by design: "`[ not G… ]` — succeed once, binding nothing, if G… has no solution" (RFC-0013 §S3), "sound on ground terms only" (§S17) |
| "non-stratifiable cycles … infinite looping" (§4.4) | for a tabled predicate, negation over an incomplete table is refused, E54, "The well-founded semantics is not offered" (§S18); `kb.saturate` refuses negative self-dependence, E56 (§S19). An untabled negative cycle runs until the inference cap, E30, or on with W1 (§S7) |
| totals need "an imperative loop" (§4.5) | `[ findall D [ [ due S D ] ] L ] [ is T { 0 L { + } loop } ]` in a rule body answers `T = 290` for the draft's §5 data (probe); `findall/3` is Phase 1 (§S3) |
| bottom-up evaluation is new (§6.2, Phase 3) | `kb.saturate` is semi-naive, stratum by stratum (§S19) |
| explanation DAGs are new (§4.3) | positive ones exist: `kb.prove` answers `{ answer, proof }` per answer, a proof `[ goal ← p₁ … pₖ ]` (§S15; `kb/proof.rs`) |
| `json.encode`, `json.decode` are missing (§4.6) | `json` parses text into a JSON value (`reference/rust_multistackvm/src/stdlib/artefacts_json.rs:7-33`), `json.to_value` and `json.from_value` convert (`…/json/conversion.rs:6-61`); `x json.from_value convert.to_string` answers `{"a":1,"b":[1,2]}` and `'…' json json.to_value` answers the MAP (probes) |
| errors lack codes (§4.6) | an error is text (`pub struct Error(pub String)`, `crates/bund2-api/src/lib.rs`); `?try` reifies it as a CONDITIONAL with `type`, `associated` and `context` (`reference/Bund/src/stdlib/functions/conditional/conditional_tryexcept.rs:34-39`; `run_tryexcept` in `crates/bund2-stdlib/src/conditional.rs`) |
| `--pure` is needed beside `--noeval` (§4.6) | `--noeval` disables the `bund.eval` group and "is not a claim about evaluation" (D79); `--noio` and `--noeval` have a build-time floor and must "never" be called a sandbox (D78) |
| `smysl-bund` scrapes `display_stack` (§4.6, Phase 1 criterion) | **[UNGROUNDED]** no `smysl-bund` exists in this repository or beside it; Q71 |

### The knowledge base

- **A KB is a MAP** with `type`, `preds`, `inferences`, `tabled` and
  `askable`; "a word checks only what it reads … unknown keys are
  ignored" (RFC-0013 §S2). A program may therefore keep keys of its own
  in a KB today, under any name, and every KB word carries them along.
- **Every reserved pair is fixed now.** `RESERVED` in
  `crates/bund2-stdlib/src/kb/store.rs` lists `true/0` to `fd_dom/2`; a
  head using one is E03, and "Every phase's pairs are reserved now"
  (§S3). A program today may define `agg/4`, `defeats/2` or `~p/1`
  (probe: each is an ordinary fact).
- **A predicate is defined while `preds` holds a clause for it.** A call
  to a predicate with none is E12, `existence error: unknown predicate`
  (§S12, L8 **A**). Retracting a predicate's last clause removes its key,
  and the next call is E12 (probe).
- **Answers** are a MAP per answer from each named variable to its value;
  "Names beginning with `_` are left out" (§S8). The engine adds its own
  keys under `_`: `_residual` (§S8, L15) and `_aliases` (D238). No answer
  key a program's variable makes can begin with `_`.
- **Answers come in search order**, one per derivation. The same bindings
  reached twice are two answers: `[ p a ] [ p a ]` answers `[ p X ]`
  with `X=a` twice (probe).
- **Bridges.** `is`, `test` and `in` run a λ on a scratch stack; an error
  in λ is E24, which `?try` catches (§S5).
- **The asking words** `kb.query`, `kb.once`, `kb.holds`, `kb.call`,
  `kb.prove`, `kb.saturate` are `opaque` because they may re-enter
  evaluation. `bund2 check` has an arm for each (§S9).
- **Words that change a KB.**
  - `kb.assert` appends a clause.
  - `kb.retract` removes the first clause that unifies with its operand
    (§S9).
  - `kb.merge` puts kb₂'s clauses after kb₁'s and unions `tabled` and
    `askable`. It keeps "this KB's `inferences` and other keys"
    (`Kb::merge` in `kb/store.rs`), so kb₂'s other keys are dropped.
- **Only the `query` conditional can ask.** It alone has an `ask` slot
  (`docs/rfc/RFC-0013-logic-programming.md:1021`). At an askable goal no
  clause answers, the engine checks groundness (E51), then a remembered
  reply, then "**With no `ask` slot,** the goal is E50" (`:1229-1240`).
  So `kb.query`, `kb.once`, `kb.holds` and `kb.prove` raise E50 there
  (`:951`), and so does RFC-0014's `smysl.prove`: "It has no `ask` slot
  … An askable goal it reaches is E50"
  (`docs/rfc/RFC-0014-smysl-corpora.md:1622-1624`). Replies persist across
  runs only through `query`'s `known` slot (§S16).
- **The `query` conditional** (§S11) answers one at a time, with the
  slots `limit`, `skip_first`, `ask`, `known` and `prove`. That is L6
  **A**, "`query`'s `lambda`" (`decisions.md:3700`, D84).
- **`kb.holds` stops at the first solution**: it asks the solver for one
  answer and reports whether there was one (`ask` in `kb/words.rs`,
  `Asking::Holds`).
- **`kb.saturate` answers a KB** with every derived fact added to
  `preds` (§S19; its `bund2 check` arm, 1 → MAP, in
  `crates/bund2-stdlib/src/check.rs`).
- **`if` and `once` commit.** `[ if [ C… ] [ T… ] [ E… ] ]` commits to
  C's first solution and runs T, or runs E if C has none; `[ once G… ]`
  is G…'s first solution (§S3,
  `docs/rfc/RFC-0013-logic-programming.md:577-578`).
- **The same engine runs `smysl.prove`.** RFC-0014's `smysl.prove`
  builds `Solver::new(&kb, goal)?.proving()` and drains it, as `kb.prove`
  does (`solve` in `crates/bund2-stdlib/src/smysl/prove.rs`;
  `docs/rfc/RFC-0014-smysl-corpora.md:1618-1621`). It writes each proof
  into a SMYSL library. RFC-0014 also uses `unfounded` as the bottom of a
  unit's status ladder, `unfounded` < `speculative` < … < `measured`
  (`docs/rfc/RFC-0014-smysl-corpora.md:594-601`).
- **`.` forms** of the KB words take the KB from the workbench and leave
  the answer there; opaque words have none (§S9, D111). `bench_form`
  moves *everything* the plain word leaves to the workbench
  (`crates/bund2-stdlib/src/wb.rs`, `bench_form`).
  `crates/bund2-stdlib/src/bench.rs` lists the forms in `BUILT`
  and declares each of them `(1,1)`, on the ground that "each plain word
  leaves exactly one answer".
- **Refusal codes** E00–E66 and W1 (§S12). A text is `<W>: ` and the
  message; the code is the RFC's label, not part of the text. RFC-0013's
  family stops at E66, and E67–E99 are used by no RFC; other families
  number their own (RFC-0014 from E300, RFC-0015 from E101). E02 is
  "`malformed knowledge base: <key> is not a <kind>`"
  (`docs/rfc/RFC-0013-logic-programming.md:1063`, D229), and E08
  "`<slot or operand> must be <kind>, found <type>`"
  (`docs/rfc/RFC-0013-logic-programming.md:1069`).
- **A functor operand is a STRING or a PTR.** `kb.table`, `kb.askable`,
  `kb.call` and `kb.word` read theirs through `functor_arity`
  (`crates/bund2-stdlib/src/kb/words.rs`), which takes "a STRING (or PTR,
  as `:name` lowers)"; anything else is E09.
- **Tabled calls** are keyed by their variant. The first call of a
  variant leads and resolves the predicate's clauses; a later call of the
  same variant consumes its table, and a call of a complete variant
  reads it (§S18, `docs/rfc/RFC-0013-logic-programming.md:1301-1336`:
  variants at `:1301-1311`, the steps of linear tabling at `:1317-1336`).
- **Bund2's own refusal texts name the kind found**:
  `SMYSL.UNIT: #1 parameter must be MAP, found Integer` (grep of
  `crates/bund2-stdlib/src`).
- **INT `+` wraps**: `9223372036854775807 1 +` answers
  `-9223372036854775808` (probe).

### MAPs

- `set`, `get`, `?key` are the reference's dict words
  (`value_dict.rs:120-123`); `?key` keeps the MAP, `eff(2, 2)`.
- `len` is `eff(1, 2)` and keeps its operand (RFC-0013 "Current
  behaviour", `singles.rs`).
- A MAP's payload is `Payload::Map(BTreeMap<String, BundValue>)`; a
  VALUEMAP's is `Payload::ValueMap(HashMap<BundValue, BundValue>)`
  (`crates/bund2-value/src/lib.rs`). RFC-0001 orders a `Map` by its
  `String` keys (`docs/rfc/RFC-0001-value.md:383`), that is, byte order.

### The bus, saving, the profiler

- A LAMBDA on the bus "crosses as bytes and runs if the receiver runs
  it" (`docs/rfc/RFC-0007-concurrency-and-the-two-buses.md:685`), and
  `save.model` writes through the same codec (`:756`).
- The profiler profiles the solving words, the `query` runner and
  "bridge bodies" (RFC-0013 §S14, `docs/rfc/RFC-0013-logic-programming.md:1159-1161`).

---

## Design

### S1. What this RFC adds, and the rule it keeps

**The rule (Z0, ruled).** No existing word, goal, answer, refusal text or
KB key changes meaning. A new capability takes one of three forms:
- a new word;
- new KB state that existing words ignore (RFC-0013 §S2);
- a new answer key under `_`.

A program that uses none of them is untouched, and every RFC-0013
criterion still holds.

**Where the new state lives [D300].** All of it goes under one new KB key,
`_provenance`, a MAP. It holds up to three entries:

| Entry | Holds | Set by |
|---|---|---|
| `ring` | a ring's name (STRING) or a custom ring (MAP) | `kb.ring` (S2) |
| `tags` | a LIST of `[ clause tag ]` pairs | `kb.tag` (S3) |
| `contrary` | a LIST of `[ "p/n" "q/n" ]` pairs | `kb.contrary` (S7) |

A program's own `ring`, `tags` or `contrary` key in a KB stays the
program's: nothing in this RFC reads it. Revision 1 used those three
names as top-level keys, which would have turned such a KB's queries
into E70 or silently re-weighted them. That is the same redefinition the
RFC refuses for `agg/4` (S9).

The `_` prefix follows `_residual` and `_aliases`. It is only a
convention, though: a program could hold its own `_provenance` today, and
that one name is the residual risk the owner accepted in ruling D300 B.

The new words and the one new answer key:

| New | Kind | Operands → result | Effect | Section |
|---|---|---|---|---|
| `kb.ring` | word | kb ring → kb | `eff(2,1)` | S2 |
| `kb.tag` | word | kb clause tag → kb | `eff(3,1)` | S3 |
| `kb.tags` | word | kb → list | `eff(1,1)` | S3 |
| `_tag` | answer key | under a ring | — | S4 |
| `kb.explain` | word | kb goal → list | `opaque(2)` | S6 |
| `kb.contrary` | word | kb p q n → kb | `eff(4,1)` | S7 |
| `kb.verdict` | word | kb goal → MAP | `opaque(2)` | S7 |
| `dict.keys`, `dict.entries` | words | map → map list | `eff(1,2)` | S8 |

`kb.tags` is `eff(1,1)`, as its sibling `kb.clauses` is (RFC-0013 §S9).
(Revision 2 made it keep the KB, `eff(1,2)`; that broke the `kb.*` forms'
one-answer rule below, and `kb.tag` already answers the KB.)

**`.` forms** (D111, RFC-0013 §S9):
- `kb.ring.`, `kb.tag.`, `kb.tags.` and `kb.contrary.` take the KB from
  the workbench and leave the answer there, as `kb.inferences.` and
  `kb.table.` do. Their other operands come from the stack.
- `dict.keys.` and `dict.entries.` take the MAP from the workbench.
- **Workbench halves.** The four `kb.*` forms join `BUILT`, `(1,1)`:
  each plain word leaves one value. `dict.keys` and `dict.entries` leave
  two, the MAP and the LIST, and `bench_form` moves both, so their forms
  are declared `(1,2)` on their own, outside `BUILT`.
- The opaque words have no `.` form.

**`bund2 check`.**
- `kb.explain` and `kb.verdict` join the asking words' arm (§S9),
  `smysl.prove`'s neighbour in `check.rs`. Their
  effect on the current stack is fixed, because ring lambdas run on the
  scratch stack (S2).
- `kb.explain` answers `Abs::Tagged(LIST)` and `kb.verdict`
  `Abs::Tagged(MAP)`.
- The sync words declare their effects as the table lists.

### S2. Rings **[Z1, Z2, Z3]**

A ring is how tags combine. It has four parts:
- `zero`;
- `one`;
- `and` (⊗), along a derivation;
- `or` (⊕), across the derivations of one answer.

**One ring per KB.** `kb.ring` stores the ring as `_provenance`'s `ring`
**[D300]**, and every asking word on that KB uses it. No query overrides
it; the draft's `kb.with` also reads a ring per KB. The operand is
either:
- a STRING naming a built-in ring; or
- a MAP, a custom ring.

`"boolean"` removes the entry, and removes `_provenance` once it is
empty, so a KB set back to `boolean` is the KB it was.

**Built-in rings [Z2]:**

| Name | Tags | `zero` | `one` | ⊗ | ⊕ | Preferred tag (S7) |
|---|---|---|---|---|---|---|
| `boolean` | — | — | — | — | — (today's engine; no `_tag`) | — |
| `prob` | FLOAT in [0, 1] (not NaN) | 0.0 | 1.0 | a·b | 1 − (1 − a)(1 − b), noisy-or | greater |
| `certainty` | INT or FLOAT (not NaN) | −∞ | +∞ | min | max | greater |
| `minplus` | INT or FLOAT (not NaN) | +∞ | 0 (INT) | a + b | min | smaller |
| `lineage` | LIST of LISTs of STRINGs | `[]` | `[ [] ]` | each pair's union | the union of the two LISTs | none |

**`prob`.**
- The draft's `prob` ⊕ reads "min(1.0, a + b) or noisy-OR". A ring needs
  one, and noisy-or keeps tags in [0, 1] without a clamp **[Z2]**.
- **`prob` is not a semiring.** Product does not distribute over
  noisy-or: a⊗(b⊕c) = ab + ac − abc, but (a⊗b)⊕(a⊗c) = ab + ac − a²bc.
- So this RFC defines a tag operationally. An answer's tag is ⊕, taken
  over its whole derivations, of ⊗ taken along each one (S4). That is a
  sum of products, and it is well defined. It treats derivations as
  independent, so a premise shared by two derivations counts once in
  each.
- The answer therefore depends on how the program derives it, not only
  on what it derives. It also means S4's refusal of tabling under a ring
  (E74) cannot be lifted for `prob` by a semi-naive fixpoint, which
  needs distributivity.
- `certainty` (max, min), `minplus` (min, +) and `lineage` are semirings.
- A `prob` tag is a FLOAT: INT `1` and `0` are E71, as is NaN. Write
  `1.0`.

**`lineage`.**
- The draft gives `provenance` `[]` for both `zero` and `one`. With ⊗ as
  union, that `one` would make every derivation equal to `zero`'s
  absence of support. Why-provenance's `one` is the set holding the
  empty set, `[ [] ]`.
- This text says `lineage`, to keep "provenance" for the RFC's subject.
- **Source ids are STRINGs.** Each inner LIST is sorted by byte order,
  with duplicates removed. The outer LIST is sorted by comparing its
  inner LISTs element by element in byte order, shorter first on a tie,
  also with duplicates removed.
- That makes equal sets equal values (RFC-0001's value equality),
  without needing an order over arbitrary values.
- A tag that is not of this shape is E71.
- **Size is not capped.** ⊗ is a cross product of sets of sets, so a
  derivation through k clauses tagged with m alternatives each answers up
  to mᵏ sets. `kb.inferences` caps the work of solving, not the size of
  a tag; a program that tags with many alternatives bounds them itself.

**`certainty`.**
- Its `one` is +∞ rather than the draft's 5, so a ladder of any height
  works, and an untagged clause does not lower a conclusion.
- min and max compare by numeric value, so INT 5 against FLOAT 4.5 picks
  4.5. They return the operand chosen, kind and all.
- So `_tag` is an INT whenever the deciding tag is one. It is FLOAT +∞
  only for a derivation that met no tagged clause.
- A NaN tag is E71: no order holds for it.

**`minplus`.**
- Its + is INT when both operands are INT and FLOAT otherwise.
- **INT + is checked.** Bund's `+` wraps (probe), which would turn a
  large cost negative and make it the best. On overflow the sum is
  instead the FLOAT sum of the two. It never wraps, and never panics.
- `one` is INT 0, so an untagged derivation answers INT 0.

**A custom ring [Z3]** is a MAP with `zero`, `one`, `and` and `or`.
- `and` and `or` are LAMBDAs that take two tags and leave one. The left
  operand is on top, as every Bund operator takes it (RFC-0013 "Current
  behaviour": "Comparisons take the top of the stack as the left
  operand").
- They run as bridges run (RFC-0013 §S5): on the scratch stack, with the
  current stack restored. An error in one is E72; leaving nothing is E73.
- The profiler counts their calls with bridge bodies. This is a design
  choice: a ring lambda is the same kind of call, made by the same
  scratch-stack runner.
- A custom ring has no preferred direction, so S7 treats it as
  unordered.
- The draft's `semiring … !` builder would make a new conditional type
  for what a MAP already says.

**`q` is not used [Z1].** D32 reserves `q` for "fuzzy math", and its
amendment keeps it "kept, not averaged" (`decisions.md:1671`). A tag is
an explicit value the program gives, L11's option **B**.

### S3. Tags on clauses **[Z4]**

**What `kb.tag` does.**
- It records the clause's tag in `_provenance`'s `tags` **[D300]**, a
  LIST of `[ clause tag ]` pairs.
- **It adds the clause only if `preds` holds no variant of it**, appending
  it as `kb.assert` does. A clause the KB already holds, such as a fact
  written in its `kb!` literal, is tagged where it stands and is not
  added again. (Revision 3 added the clause unconditionally. `kb.assert`
  keeps duplicates, so tagging a held fact doubled every derivation
  through it: under `prob`, whose ⊕ is not idempotent, that changed the
  tag, and with no ring it doubled the answers.)
- If a pair's clause is already a variant of the new clause, that pair's
  tag is replaced in place. No second pair is added, so `tags` holds at
  most one pair per variant class.
- To neutralise a clause's tag, tag it with the ring's `one`. The pair
  stays. This RFC adds no `kb.untag`, so no word removes a pair (see
  `kb.saturate` below).

**A clause is tagged iff some pair's clause is a variant of it.**
- An activation looks up a clause's tag when it compiles the clause
  (RFC-0013 §S4, D242).
- It indexes the pairs by `functor/arity` once per activation, so the
  lookup scans only one predicate's pairs.
- **The tag follows variants, not copies:**
  - a clause added by `kb.assert` that is a variant of a tagged clause
    has that tag;
  - `kb.retract` of one copy leaves the others tagged;
  - re-asserting a retracted clause tags it again;
  - a pair finds nothing only while no variant of its clause is in
    `preds`.
- (Revision 1 said a clause added by `kb.assert` is untagged. That does
  not follow from matching by variant, and its criterion 5 contradicted
  it.)
- `kb.retract`, `kb.clauses` and `kb!` are unchanged. `kb.merge` is
  extended for `_provenance` alone (S3a).
- **An untagged clause** has the ring's `one`.
- **A rule may be tagged too.** Its tag is ⊗-ed into each derivation
  through it, the rule's own strength.

**Checking a tag's kind.**
- The kind is checked against the ring when a query uses the clause, not
  when it is stored, since `kb.ring` may come after `kb.tag`.
- A tag of the wrong kind is E71, naming the clause.
- So a wrong tag on a clause no query reaches is never reported.
  `kb.tags` lets a program inspect every tag.
- **A clause tagged `zero` never matches.** It is tried and fails, as a
  head that does not unify fails. The predicate stays defined, so a call
  is a failure, not E12.
- **"Tagged `zero`" is decided by the ring.** Under `prob`, `certainty`
  and `minplus` it is numeric equality, so `-0.0` is `prob`'s `zero` and
  only FLOAT −∞ or +∞ is the others'. Under `lineage` it is the empty
  LIST. Under a custom ring it is RFC-0001's value equality with the
  MAP's `zero`, so INT `0` is not a FLOAT `0.0` `zero`.
- **`kb.tags`** answers the `tags` LIST (`[]` if none), as `kb.clauses`
  answers the clauses, for reading and saving.

**Tags do not survive becoming facts.** A fact made from an answer is
untagged, so it answers the ring's `one`. Under `certainty` that is +∞, the
strongest tag, and under `prob` it is 1.0.
- **`kb.saturate`** would do this for every derived fact. So it is E74
  whenever `_provenance`'s `tags` is a non-empty LIST, ring or not (S4).
  An empty `tags`, `[]`, does not count. Revision 2 refused it only under
  a ring. Then a KB saturated first and given a ring after would answer
  gull's due at +∞, not 4.
- **The refusal is permanent for that KB.** E74 looks at whether pairs
  exist, not at their values, so tagging every clause with `one` does not
  lift it. With no ring there is no `one` to write anyway. A program that
  wants to saturate a tagged KB drops the tags itself, by `set`-ting
  `_provenance` without `tags`: that is the program's own act, as
  asserting its answers is. This is revision 4's reading, open to the
  owner's correction; the other way is a `kb.untag` that removes pairs.
- **A program that `kb.assert`s its own answers** does the same. That is
  the program's own act, and this RFC leaves it to the program: `kb.tag`
  the answer with its `_tag` instead.

**Why not the draft's wrapper.** `@` alone does not parse ("Current
behaviour"). Any wrapper written with a name, such as
`[ tagged 5 [ … ] ]`, is a fact today (probe) and would stop being one.

**Why not a LIST beside each predicate's clauses.** `kb.assert` and
`kb.retract` would have to keep it in step, which redefines them.

#### S3a. `kb.merge` and `_provenance` [D300]

`kb.merge` today keeps kb₁'s keys other than `preds`, `tabled` and
`askable`, and drops kb₂'s (`Kb::merge`). Left alone, merging a tagged
kb₂ into kb₁ would drop kb₂'s tags. Its clauses would become `one`,
which under `certainty` is the strongest tag there is.

So `kb.merge` is extended. When either KB holds `_provenance`, the
result's `_provenance` is:
- **`tags`**: kb₁'s pairs, then each of kb₂'s pairs whose clause is a
  variant of none of kb₁'s. On a clash, kb₁'s tag wins, as kb₁ wins
  everything else in a merge.
- **`contrary`**: kb₁'s pairs, then kb₂'s that are new.
- **`ring`**: kb₁'s, as `inferences` is kb₁'s. If kb₁ has none, the
  result has none: kb₂'s tags are kept, but they wait for a `kb.ring`.

**Clauses are merged as today, duplicates included.** A clause both KBs
hold is in the result twice, and both copies carry kb₁'s tag (they are
variants, S3). Under `prob`, whose ⊕ is not idempotent, every derivation
through it then counts twice: two ledgers sharing `[ ship marta salt 40 ]`
tagged 0.5, with salt's rate held and tagged 0.5 by kb₁ alone, answer marta's due
at 1 − 0.75² = 0.4375, not 0.25. Under `certainty`, `minplus` and
`lineage` nothing shows. This is the effect S3 removed from `kb.tag`; it
stays in `kb.merge` because changing which clauses a merge keeps would
redefine it (Z0). A program that merges overlapping ledgers under `prob`
removes the duplicates itself.

**Z0 holds.** A merge in which neither KB holds `_provenance` is
byte-for-byte today's: the extension reads only that key, and no KB
today has it except under D300's residual risk.

### S4. Answers under a ring **[Z5, Z6]**

With no ring, nothing in this section runs.

**Along a derivation**, the tag is ⊗ of:
- each tagged or untagged clause used, fact or rule (untagged is `one`);
- `one` for each of these that succeeds: `=`, `true`, a bridge (`is`,
  `test`, `in/2`), `not`, `findall`, `dif`, a Phase 3 constraint or
  `label`/`labeling`, and an asked or remembered reply;
- for `or`, `call`, `if` and `once`, the ⊗ of the goals they run: the
  branch taken, the goal called.

**`if` and `once` commit, so their tag is one derivation's.** `[ once G ]`
contributes the ⊗ of G's first derivation only, and `if` that of C's first
solution. So `[ [ q ] ← [ once [ p ] ] ]` gives `q` the tag of `p`'s first
derivation, while `[ p ] kb.once` answers ⊕ over every derivation of its
first answer (the table below). The goal commits and the word asks for an
answer, and the two are meant to differ.

**A commit is made before tags are known.** If the derivation `once` or
`if`'s condition commits to has a ⊗ of `zero`, the outer derivation is
dropped at the answer boundary (below), and neither a later derivation
of G nor `if`'s E branch is tried: the commit cut them. Under `boolean`
the same goal answers. This follows from committing as RFC-0013 §S3
commits; a `once` that looked past a `zero` derivation would make the
commit depend on arithmetic.

**Inside `not` and `findall`, nothing new happens.**
- `not G` succeeds iff G has no solution, as today. A clause tagged
  `zero` is a failing clause there as everywhere (S3), and that is the
  only way a ring changes what `not` sees.
- `findall` collects one element per derivation of its goal, as today.
  Nothing is merged and no tag reaches the LIST.
- So the S9 total idiom gives the same LIST under every ring, **as long
  as no clause it reaches is tagged `zero`**. A `zero`-tagged clause
  fails there as everywhere, and the LIST loses its elements.

**Failure is unchanged.**
- A `test` that answers `false` fails, as today. An error in a bridge is
  E24, as today.
- The draft's "contribute :zero when … an error occurs" would turn an
  error into a quiet failure, which is a redefinition.

**Across derivations [Z6]**, at the asking word's answer boundary only:
- Two answers merge iff their answer MAPs are equal: the shown variables
  and any `_residual` or `_aliases`.
- The merged answer stands at the first's place, and its tag is ⊕ of
  theirs.
- This changes the number of answers only under a ring, which nothing
  today sets.
- A FLOAT NaN in a binding is not equal to itself, so answers binding NaN
  never merge. NaN *tags* are refused (S2); NaN bindings are the
  program's.

**A derivation whose tag is `zero` is dropped.** A derivation's ⊗ can
reach `zero` with no clause tagged `zero`:
- under `prob`, a product that underflows (`1.0e-200 · 1.0e-200` is
  `0.0`; Bund's FLOAT needs the dot before an exponent,
  `reference/bund_language_parser/bund.pest:23`,
  and `1e-200` is INT `1` and the name `e-200`);
- under `minplus`, two FLOAT costs whose sum overflows to +∞ (S2's
  overflow rule is for INT);
- under a custom ring, an `and` that returns `zero`.

At the answer boundary, before merging, each derivation's tag is tested
against `zero` as S3 tests a clause's, and one that is `zero` is dropped,
as a derivation through a `zero`-tagged clause never exists. This is the
semiring's reading: `zero` is no support, and ⊕ with it changes nothing.
- Every asking word drops it: `kb.query`, `kb.once`, `kb.holds`,
  `kb.call`, `kb.word`, `kb.prove`, the `query` conditional,
  `smysl.prove`, and the solves of `kb.explain` and `kb.verdict`.
- Inside `not` and `findall` nothing is tested, as no tag is computed
  there (above). **So a computed `zero` does not change what they see**,
  as a `zero`-tagged clause does. On a KB where `p`'s only derivation
  computes `zero`, `[ p ] kb.holds` answers `false`, yet `[ [ q ] ←
  [ not [ p ] ] ]` gives `[ q ] kb.holds` `false` too, since inside `not`
  `p` has a solution; and a `findall` over `[ p ]` keeps its element
  where `[ p ] kb.query` answers `[]`. Testing ⊗ inside `not`
  would make its outcome depend on arithmetic, which S4 keeps out.
- A goal whose every derivation is dropped has no answers. `kb.explain`
  then answers `unfounded`, and its `missing` lists only calls no head
  unified, so it may be `[]`.
- This is revision 5's reading, open to the owner's correction; the
  other way keeps such an answer with `_tag` `zero`.

**The answer** gains `_tag`, the tag. Its `_` keeps it apart from every
variable (§S8 leaves `_`-names out), as `_residual` and `_aliases` are
kept. This answers the draft's open question 1.

**Each asking word:**

| Word | Under a ring |
|---|---|
| `kb.query` | merged answers, each with `_tag` |
| `kb.once` | the first answer, with ⊕ over every derivation of its bindings. To find them it solves on past the first, so a goal with unboundedly many derivations runs to E30, or on with W1, where `boolean` answers at once |
| `kb.holds` | BOOL as today; it stops at the first solution ("Current behaviour") whose derivation is not dropped as `zero` (above) |
| `kb.call`, `kb.word` | argument LISTs as today, one per derivation, without the tag (the draft's open question 3); a derivation dropped as `zero` gives none |
| `kb.prove` | one `{ answer, proof }` per **derivation**, as today, not merged: a proof is one derivation's. Each `answer` gains `_tag`, that derivation's ⊗ |
| the `query` conditional (§S11) | answers as `kb.query`'s, merged and tagged. Its `limit` and `skip_first` count merged answers. `prove` gives `kb.prove`'s, and `known` and `ask` work as today. **L6 is set aside under a ring:** to merge, it solves to the end before its `lambda` first runs, so a goal with unboundedly many derivations never runs `lambda` and reaches E30, or runs on with W1, where `boolean` streams. With no ring it streams exactly as L6 says |
| `smysl.prove` (RFC-0014) | as `kb.prove`: one proof per derivation, nothing merged. The tag is in each proof's `answer` but is not written into the library: `smysl.prove` writes proofs, and RFC-0014's unit has no slot for it. A tabled predicate under a ring is E74, prefixed `SMYSL.PROVE: `; an askable goal is E50, as today |
| `kb.saturate` | E74 under a ring, and also when `_provenance` holds a non-empty `tags` (S3) |

**Tabled predicates and `kb.saturate` under a ring are E74, and so is `kb.saturate` of a KB with tags.**
- Their fixpoints would iterate ⊕ to convergence. Over `prob` or
  `minplus` with cycles, that needs the ε or cap the draft's open
  question 2 asks about, and for `prob` no fixpoint is sound at all (S2).
- E74 is raised when a call reaches a tabled predicate, or when
  `kb.saturate` starts. A KB that names a predicate in `tabled` but
  never calls it under the ring is not refused.
- A KB whose `_provenance` holds only `contrary` saturates as today:
  contraries are read by `kb.verdict` alone.

### S5. Refusals

Codes continue RFC-0013 §S12's numbering, prefixed `<W>: ` as there.

| Code | Text after `<W>: ` |
|---|---|
| E70 | `ring must be boolean, prob, certainty, minplus, lineage or a MAP with zero, one, and, or: <value>` |
| E71 | `<tag> is not a <ring> tag, on <clause>` (NaN included, and INT under `prob`) |
| E72 | `ring <and or or> lambda returns: <error>` |
| E73 | `ring <and or or> lambda left nothing` |
| E74 | `<f>/<n> is tabled, and a ring is set` (a call) / `saturate: a ring or tags are set` (`kb.saturate`) |
| E75 | `contrary: <p>/<n> and <q>/<n> must be two different predicates` |
| E76 | `verdict: the goal must be one call to a predicate, found <goal>` |

E70 covers a malformed `ring` entry met at query time, as well as a bad
operand to `kb.ring`.

**A malformed `_provenance` is E02.** RFC-0013's E02 is
"`malformed knowledge base: <key> is not a <kind>`" (D229), and it already
names a key inside `preds` as `preds <f>/<n>`. It names this state the
same way:
- `_provenance is not a MAP`;
- `_provenance tags is not a LIST of pairs`;
- `_provenance contrary is not a LIST of pairs`.

Every reader of `_provenance` raises it: the asking words, `kb.merge`,
`kb.tags`, and the words that write it. E70 is kept for a `ring` entry
that is the wrong *value*.

**Each new word's refusals**, in RFC-0013 §S9's form:

| Word | Refuses |
|---|---|
| `kb.ring` | E00, E01, E02, E70 (any operand neither a built-in's name nor a well-formed MAP) |
| `kb.tag` | `kb.assert`'s (E00, E01, E02, E03–E06, E26); the tag is not checked until used (S3) |
| `kb.tags` | E00, E01, E02 |
| `kb.contrary` | E00, E01, E02, E03, E09 (as `kb.table`: functor neither a STRING nor a PTR, arity not a non-negative INT), E75 |
| `kb.explain` | the asking words' (`docs/rfc/RFC-0013-logic-programming.md:951`: E00, E01, E02, E04, E05, E10–E14, E20–E24, E26, E30, E40, E50, E51, E54, E60–E66), and E70–E74 |
| `kb.verdict` | `kb.explain`'s, and E76 |
| `dict.keys`, `dict.entries` | E00's text for a shallow stack; `DICT.KEYS: #1 parameter must be MAP, found <type>` |

### S6. Why a goal failed: `kb.explain` **[Z7, Z8]**

`kb.explain` answers a LIST.

- **When the goal has answers**, the LIST is `kb.prove`'s, exactly: one
  `{ answer, proof }` per derivation (RFC-0013 §S15). Under a ring each
  `answer` carries its derivation's `_tag` (S4's `kb.prove` row).
- **When it has none**, the LIST holds one MAP:
  `{ status: "unfounded", goal: <goal>, missing: <LIST> }`.
- **Errors pass through.** E12 for an undefined predicate, E30, E54 and
  every other refusal stops `kb.explain` as it stops `kb.prove`; none is
  listed in `missing`.

**What is missing [Z7].** A *missing premise* is a call to a defined
predicate for which no clause head unified (a `zero`-tagged clause
counts as not unifying, S3).
- It is read back as it stood when it was called.
- `missing` holds them in the order first met, one per variant.
- Calls made while solving inside `not`, inside `findall`'s goal, or
  inside `if`'s condition are not counted: there, failure is an outcome,
  not a gap. The program says what follows from it (`if` runs E).
- **The exclusion is transitive.** It covers every call made in solving
  those goals, at any depth, not only the calls written in them.
- **A tabled call** asks two questions, one about its variant and one
  about the call:
  - **Is the variant headless?** It is iff no clause head unified when
    its leader resolved it ("Current behaviour"). A table that is empty
    because bodies failed is not headless, as an untabled call whose
    bodies fail is not missing.
  - **Is the call counted?** It is iff it is made outside every `not`,
    `findall` goal and `if` condition, as for an untabled call.
  - The call is missing iff both hold, whether it leads or consumes, and
    `missing` lists its variant once.
  - So in `[ [ not [ t a ] ] [ t a ] ]`, with `t/1` tabled and no
    `[ t a ]` head, the leader inside `not` is not counted, but the
    second call, outside it, reads the complete empty table and is
    listed. (Revision 4 made a consumer missing iff its leader was, which
    left this gap unlisted.)
- For the draft's §5 data, `[ due heron D ]` answers
  `missing: [ [ rate wool R ] ]`, with R read back as NODATA, as every
  unbound variable reads back (§S1).

A goal that fails only on a `test`, a bridge, `dif` or a constraint has
no missing premise: it answers `unfounded` with `missing: []`. That is
the ruled reading; the reason is in the program's own test.

**Cost [Z8].**
- Recording runs only for `kb.explain`, and only once the first solve
  has found no answer. The goal is then solved again, with recording on.
- So a goal with answers costs what `kb.prove` costs.
- **`kb.explain` cannot ask.** It has no `ask` slot, as no asking word
  but `query` has, so an askable goal no clause answers is E50 in the
  first solve, and that stops `kb.explain` ("Current behaviour"). The
  same holds for `kb.verdict`. (Revision 2 said the second solve reused
  the first's replies. The first review's N2, which it answered, had not
  followed the call to §S16's E50.)
- `kb.inferences` caps each solve separately. Both solves make the same
  calls, so the second reaches E30 only where the first did, and the
  whole costs at most twice the cap.

### S7. Contraries and verdicts: `kb.contrary`, `kb.verdict` **[Z9, Z10]**

**Declaring a contrary.** `kb "p" "q" n kb.contrary` declares `p/n` and
`q/n` contrary: a `p(…)` and a `q(…)` with the same arguments cannot both
hold. (Revision 1's prose gave `p n q`; the operand order is S1's.)
- The relation is symmetric, and a pair is unordered. It is stored
  sorted, as `[ "p/n" "q/n" ]` with `p/n` first in byte order, so
  declaring `p q` and then `q p` stores one pair. S3a's "new" means "not
  already stored" in this sense.
- `p` and `q` are each a STRING or a PTR, as `kb.table`'s functor is:
  both read through `functor_arity` ("Current behaviour"), and the pair is
  stored as STRINGs. Anything else, a non-INT `n` or a negative `n` is
  E09, as for `kb.table` (RFC-0013 `:919`, `:1070`). A reserved pair is
  E03. `p` equal to `q` is E75. (Revision 3 said STRING only, which
  `kb.table` is not.)
- The pair is stored in `_provenance`'s `contrary` **[D300]**, once.
- Neither predicate need be defined when it is declared. An undefined
  one is E12 when `kb.verdict` calls it, as any call is.
- The draft's `~p` naming and `defeats` head would give meaning to names
  programs may already use (S1, "Current behaviour"). A declaration
  gives meaning only where it is asked for.

**What `kb.verdict` answers.** A MAP:

| Key | Holds |
|---|---|
| `status` | `"supported"`, `"defeated"`, `"contention"` or `"unfounded"` |
| `solutions` | the goal's answers, exactly as `kb.query`'s (merged and with `_tag` under a ring), defeated ones included |
| `contradictions` | one entry for each answer **and each declared contrary of it that holds**, whatever the outcome: `{ goal, contrary, tag, contrary_tag, verdict }`, where `verdict` is that contrary's outcome against the answer |
| `missing` | as S6, when there are no answers; else `[]` |

**The goal is one call.** `kb.verdict`'s goal must be a single atom or
compound naming a predicate that is not reserved. A conjunction (a LIST
of goals, RFC-0013 `:556-557`), a control goal or a bridge has no one
functor to rewrite, and is E76. Checking each conjunct would judge parts
of an answer the program asked for as a whole; a program that wants that
names the conjunction as a rule and asks for its head.

**Checking a contrary.**
- For each answer, the goal instantiated by the answer is rewritten with
  each declared contrary's functor.
- Variables named with a leading `_` are not in an answer (§S8), so they
  stay unbound in the instantiated goal, as unshown variables do.
- An argument left unbound stays a fresh variable, so a non-ground
  answer is checked against every instance.
- The contrary holds iff that goal has an answer. Its answers are merged
  as S4 merges, per binding, and are never merged across bindings.
- **`contrary_tag`** is absent with no ring. Otherwise:
  - with one merged answer, it is that answer's tag;
  - with several (a non-ground instance met several contrary facts),
    under a ring with a preferred direction it is the most preferred of
    their tags, so the answer is judged against its strongest single
    contrary; under `lineage` or a custom ring it is the first's, and it
    decides nothing (a holding contrary is `contention` there).
  - (Revision 3 took ⊕ over every derivation, which under `prob`
    noisy-ored weak contraries about different instances into one strong
    one.)
- This costs one more solve per answer per declared contrary. Each is
  its own activation, with its own `kb.inferences` cap, as S6's two
  solves are.
- The contrary's solve is not itself checked for contraries: one level.

**Each answer's verdict:**
- **`supported`** if no contrary holds.
- **Under `prob`, `certainty` or `minplus`**, S2's "preferred tag" column
  decides:
  - an answer whose tag is preferred to the contrary's stays
    `supported`;
  - one whose contrary's tag is preferred is `defeated`;
  - equal tags are `contention`.
  - For `minplus` the smaller cost is preferred. (Revision 1 said
    "higher" for all three, which is backwards for a cost.)
- **Under `boolean`, `lineage` or a custom ring**, a contrary that holds
  is `contention`: there is no order to decide by.
- **With several contraries holding**, each gives an outcome as above,
  one `contradictions` entry each. The answer's verdict is the worst of
  them: `defeated` if any defeats it, else `contention` if any contends,
  else `supported`.
- **Defeat does not propagate.** Only the asked goal's own predicate is
  checked. A conclusion derived through a premise that would itself be
  defeated is still `supported`. Propagation would mean checking every
  premise of every derivation, which is a defeasible engine, not a
  verdict over one. This is revision 3's reading, open to the owner's
  correction.

**The goal's `status`:**
- `unfounded` if there are no answers;
- otherwise `supported` if any answer is supported;
- otherwise `contention` if any answer is in contention;
- otherwise `defeated`.

This ranking is revision 3's own. The draft's §4.4 decides between one
derivation and its contrary, not across a goal's several answers. The
choice made here is that a goal stands if some answer stands.

**`"unfounded"` is not SMYSL's status.** RFC-0014 makes `unfounded` the
bottom of a unit's ladder, reachable by retraction (`:594-601`), and the
draft's `certainty` row borrows that ladder. Here `"unfounded"` is a
verdict on a goal: nothing derives it. The two meet in sense, since in
both nothing supports the thing. But a SMYSL unit's status is never
computed by `kb.verdict`, and `kb.verdict` never reads one. The draft's
word is kept (Z0); renaming it is one of the readings listed for the
owner.

**No `uncertain` [Z10].** The draft's third value comes from the
well-founded semantics over negative cycles. RFC-0013 refuses those
(E54, E56) and runs an untabled one to the cap (§S7). A third truth
value would be a second engine, so it is deferred.

### S8. `dict.keys` and `dict.entries` **[Z11]**

- `dict.keys` keeps the MAP and pushes a LIST of its keys, as STRINGs,
  in the MAP's key order. A MAP's payload is a `BTreeMap<String, …>`
  (`Payload::Map`), so keys come in byte order, the order `kb.clauses`
  relies on (RFC-0013 §S9).
- `dict.entries` pushes a LIST of `[ key value ]` pairs, in the same
  order.
- Both are `eff(1, 2)`, keeping their operand as `len` and `?key` keep
  theirs. Their `.` forms are `(1,2)` on the workbench (S1).
- A non-MAP is refused with `DICT.KEYS: #1 parameter must be MAP, found
  <type>` (`DICT.ENTRIES: …` for the other), in the house style of
  Bund2's own words ("Current behaviour"). That includes a VALUEMAP,
  which reads "found ValueMap": its payload is a `HashMap` with no fixed
  order (`Payload::ValueMap`).
- A KB is a MAP, so `dict.keys` of a KB answers its keys, `_provenance`
  among them when set.
- The names follow the draft, as Z11 ruled; no `dict.` word exists today.

### S9. What is not taken, and why

- **`agg` [Z12].** Aggregation exists: `findall` and an `is` bridge
  (probe above), and `kb.saturate` accepts `findall` (§S19). Reserving
  `agg/4` would make a program's own `agg/4` E03. The idiom is documented
  in the example (M5).
- **`json.encode`, `json.decode` [Z13].** `json.from_value
  convert.to_string` and `json json.to_value` do it today. Two more names
  for one composition each are not missing capability.
- **Structured error codes, `--pure` [Z14].** Both change things outside
  the logic family:
  - every word's error text;
  - `?try`'s reference-shaped `error` value;
  - RFC-0006's flags, which D78 forbids calling a sandbox.

  Each gets its own RFC, grounded against RFC-0003, D36 and RFC-0006.
- **The draft's Phase 3**, soft unification and `kb.abduce`: out of
  scope; `kb.explain`'s `missing` is the part of abduction that needs no
  new engine.
- **`bund2 check --file` and workbench balance** (the draft's open
  question 4): unchanged; the new words declare effects as S1 lists.

### S10. Interactions

- **Tiers.**
  - `kb.explain` and `kb.verdict` are opaque and never crossed, as
    `kb.prove` is (RFC-0013 §S13).
  - The fixed `kb.*` words do not join the palette, as RFC-0013's fixed
    KB words do not: the palette's `dict` has no `type`.
  - `dict.keys` and `dict.entries` are sync, `eff(1, 2)`, and take any
    MAP, so the palette's `dict` very likely reaches them.
  - **M1 therefore expects the owner to regenerate `PROMOTABLE.txt`,**
    as RFC-0023's M3 and M4 did. It is never edited here, and the
    promotable test is expected to fail between M1's commit and that
    regeneration.
- **The bus, `save.model`.**
  - `_provenance` is a MAP of MAP, LIST and STRING values and crosses as
    any do.
  - A custom ring's lambdas cross as lambdas: "as bytes", and they run
    if the receiver runs them (RFC-0007:685).
  - The codec's depth bound (RFC-0007:756) applies to a deeply nested
    `lineage` tag as to any value.
- **The profiler** counts ring lambda calls with bridge bodies (S2).

---

## Preservation analysis

| Behaviour | Disposition |
|---|---|
| Every RFC-0013 word, goal, answer shape, code and text | preserved exactly: no new word changes an old one, and `_provenance` is ignored by every old word except `kb.merge` and `kb.saturate` (rows below) |
| A KB with no `_provenance` | preserved exactly: S4 does not run, no `_tag`, answers per derivation as today |
| A KB holding a program's own `ring`, `tags` or `contrary` key | preserved exactly: nothing reads those names **[D300]** (revision 1 would have read them) |
| A KB holding a program's own `_provenance` key | **not preserved**: read as S1's state, so a malformed one is E02 (or E70, E71) at the next query, and `kb.merge` merges it. The owner accepted this one name as the residual risk (D300 B) |
| `kb.merge` of two KBs without `_provenance` | preserved exactly |
| `kb.merge` when either KB holds `_provenance` | extended (S3a): kb₂'s tags and contraries kept, kb₁'s ring kept. Today kb₂'s would be dropped |
| `RESERVED` | preserved exactly: nothing is added (Z12); `agg`, `defeats`, `~p` stay ordinary names |
| `not`, `findall`, E54, E56 | preserved exactly, under every ring (S4); a `zero`-tagged clause is a failing clause |
| `kb.prove` and its proof shape | preserved exactly; under a ring each `answer` gains `_tag`, one per derivation, nothing merged |
| `kb.once`, the `query` conditional, under a ring | a new behaviour of a new key: both solve past the first answer to merge (S4) and can reach E30 or W1 where `boolean` would not |
| An askable goal under `kb.explain` or `kb.verdict` | E50, as under `kb.prove` (S6) |
| `smysl.prove` on a KB without `_provenance` | preserved exactly |
| `smysl.prove` under a ring | per derivation, as `kb.prove`; nothing written changes; tabled is E74 (S4) |
| `kb.saturate` of a KB with `_provenance` `tags`, no ring | **E74** (S3, S4): saturating would launder the tags. No KB has tags today |
| The `query` conditional streams answers (L6) | preserved exactly with no ring; under a ring it buffers to merge (S4) |
| A body's `once` and `if` | preserved exactly; under a ring they contribute one derivation's tag, which `kb.once` does not (S4) |
| `kb.tag` of a clause the KB already holds | not duplicated (S3): the answer count is unchanged, ring or not |
| `findall`, `not`, `kb.call` and `kb.word` under a ring with a `zero`-tagged clause | that clause fails, so their results lose what it gave (S3, S4); without one, unchanged |
| `kb.saturate` after tags are neutralised with `one` | still E74; the program drops `_provenance`'s `tags` to saturate (S3) |
| An answer whose derivations all compute `zero` under a ring | dropped (S4): `kb.query` answers fewer, `kb.holds` `false`. A new behaviour of a new key; with no ring nothing is tested |
| `kb.merge` of KBs sharing a tagged fact, under `prob` | the clause is duplicated as today, and the duplicate now changes the tag (S3a) |
| `json`, `json.to_value`, `json.from_value`, `?try`'s `error` value, `--noio`, `--noeval` | preserved exactly; untouched (Z13, Z14) |
| `q` | preserved exactly; unused (Z1, D32) |
| `PROMOTABLE.txt` | regenerated by the owner if the palette reaches `dict.keys`/`dict.entries` (S10); never edited here |
| Under a ring, equal answers merge (S4) | a new behaviour of a new key, not a deviation: no program today has a ring |

No deviation from the reference: every new word is Bund2's own (D72).

### Assumptions, stated

1. A KB has one ring; no query overrides it (S2).
2. "Equal answers" means equal answer MAPs, `_residual` and `_aliases`
   included (S4).
3. Lineage source ids are STRINGs (S2).
4. `kb.verdict` costs up to one solve per answer per declared contrary
   (S7).
5. `"unfounded"` is one string for `kb.explain` and `kb.verdict`, and
   `kb.verdict`'s `missing` is S6's, computed the same way.
6. A tag's kind is checked only on use (S3).
7. Tags are looked up per activation through an index by
   `functor/arity`, so their cost grows with one predicate's pairs, not
   with the KB's.
8. Defeat is checked only at the asked goal, and a contrary's own solve
   is not checked for contraries (S7).
9. `lineage` tags are not capped in size (S2).
10. A program that asserts its own answers back makes them untagged
    (S3).
11. `once` and `if` commit to one derivation's tag (S4).
12. A contrary pair is unordered (S7).
13. `kb.tag` adds a clause only when no variant of it is held (S3).
14. A KB stays unsaturable while its `tags` is non-empty (S3).
15. `kb.verdict`'s goal is one call to a predicate (S7).
16. A tabled call is missing iff its variant's leader is (S6).
17. `contrary_tag` is per binding, the most preferred one deciding (S7).
18. `zero` is compared numerically for the numeric rings, by value
    otherwise (S3).
19. `_`-named variables stay unbound in a contrary's goal (S7).
20. A tabled call is missing iff its variant is headless and the call is
    counted (S6).
21. A derivation whose tag is `zero` is dropped at the answer boundary
    (S4).
22. `kb.merge`'s duplicates count twice under a non-idempotent ⊕ (S3a).
23. A computed `zero` does not change what `not` and `findall` see (S4).
24. A committed derivation that is dropped is not replaced by a later one
    (S4).

## Alternatives considered

- **Implement the draft as written.** Rejected:
  - its tag syntax does not parse;
  - `~p`, `defeats` and `agg` redefine names programs may use;
  - half its words exist (Z0).
- **Tags through `q`** (L11 **A**). Rejected: D32's amendment keeps `q`
  inert, and a tag the solver reads from the value header would make
  every fact's tag 100.0 unless written otherwise.
- **Tags as a third clause part** (a clause LIST `[ head ← body… @ t ]`).
  Rejected: a fact is "a term" and a rule's items are its body (§S2);
  either would read the tag as a term.
- **Top-level KB keys `ring`, `tags`, `contrary`** (revision 1).
  Withdrawn: a program's own key of any of those names would change
  meaning (D300 **C**).
- **Well-founded semantics.** Deferred (Z10): a second engine, against
  §S18's "not offered".

## Acceptance criteria

Phase-free; milestones in "Implementation plan".

1. **Nothing moves.**
   - `cargo xtask conform` reads 143/159, CEILING 143/159, before and
     after every milestone.
   - `IMPLEMENTED` 597/602 and `COVERAGE` 577/602 are unchanged (D72).
   - Every RFC-0013 test passes unchanged.
   - `books/paradigms/code/rules.bund` and every `bund_examples/` program
     print what they print at `0f149dc`.
2. **Old words ignore the new state.** For every RFC-0013 worked
   example, take two KBs, each beside the same KB with no extra keys:
   - one holding a program's own `ring`, `tags` and `contrary` keys;
   - one holding `_provenance` with `tags` and `contrary`, but no ring,
     put there by `set` so that `preds` is the plain KB's.

   Each answers `kb.query`, `kb.once`, `kb.holds`, `kb.call`, `kb.prove`,
   `kb.clauses`, the `query` conditional and `smysl.prove` (into a
   scratch library) as its plain KB does. `kb.saturate` does too on the
   first KB, and on a KB whose `_provenance` holds only `contrary`; on
   the second it is E74 (S3).
3. **Rings**, on the draft's §5 ledger (heron included), with clause tags
   as follows. The KB is the ledger's `kb!` literal, and each tag is put
   by `kb.tag` on a fact the literal holds, so no clause is duplicated
   (S3). Every number is exact in binary floating point.

   | Ring | Tags | `[ due S D ]`'s `_tag` for marta, gull, osprey |
   |---|---|---|
   | `certainty` | ships 5, 4, 5, 5; rates and mooring 5 | INT 5, 4, 5 |
   | `prob` | marta 0.5, salt's rate 0.5, gull 0.75, the rest untagged | 0.25, 0.75, 1.0 |
   | `minplus` | marta 1, gull 2, osprey 3, salt's rate 10, the rest untagged | INT 11, 2, 3 |
   | `lineage` | marta `[ [ "log" ] ]`, salt's rate `[ [ "tariff" ] ]`, the rest untagged | `[ [ "log" "tariff" ] ]`, `[ [] ]`, `[ [] ]` |

   The KB `[ a ] [ b ] [ [ p ] ← [ a ] ] [ [ p ] ← [ b ] ]` has a and b
   tagged as follows, by `kb.tag` on the literal's own `[ a ]` and
   `[ b ]`. Under each ring `[ p ] kb.query` gives one answer, and
   `kb.prove` gives two, each with its own derivation's tag.

   | Ring | a | b | `[ p ]`'s `_tag` |
   |---|---|---|---|
   | `prob` | 0.5 | 0.5 | 0.75 |
   | `minplus` | 4 | 7 | 4 |
   | `certainty` | 3 | 5 | 5 |
   | `lineage` | `[ [ "x" ] ]` | `[ [ "y" ] ]` | `[ [ "x" ] [ "y" ] ]` |

   Also under these rings:
   - `findall`'s LIST and the total 290 are the same under every ring;
   - `kb.once` answers the merged tag;
   - the `query` conditional with `limit 1` answers the merged first
     answer;
   - under `certainty`, on the KB `[ r ] [ s ] [ [ p ] ← [ r ] ]
     [ [ p ] ← [ s ] ] [ [ q ] ← [ once [ p ] ] ]` with `r` tagged 3 and
     `s` tagged 5, `[ q ] kb.query` answers `_tag` 3 and `[ p ] kb.once`
     answers 5 (two variant facts cannot carry two tags, S3);
   - under `minplus`, two INT tags whose sum overflows `i64` answer their
     FLOAT sum;
   - under `prob`, on the KB `[ a ] [ b ] [ [ p ] ← [ a ] [ b ] ]` with `a`
     and `b` tagged `1.0e-200`, `[ p ] kb.query` answers `[]`, `[ p ]
     kb.holds` answers `false`, and `[ p ] kb.explain` answers
     `unfounded` with `missing: []`; with no ring the same KB's
     `[ p ] kb.query` answers one answer, an empty MAP (`[ {} ]`);
   - on the same KB under `prob`, `[ [ q ] ← [ not [ p ] ] ]` makes
     `[ q ] kb.holds` answer `false` (a computed `zero` is not tested
     inside `not`);
   - under `prob`, with `[ r ] [ s ]` tagged `1.0e-200` and 0.5, the rule
     `[ [ w ] ← [ once [ v ] ] ]` over `[ [ v ] ← [ r ] [ r ] ]` and
     `[ [ v ] ← [ s ] ]` makes `[ w ] kb.query` answer `[]`, the commit
     having taken the `zero` derivation, while `[ v ] kb.query` answers
     `_tag` 0.5.
4. **A custom ring** (a MAP of min and max lambdas) answers as
   `certainty`. An erroring lambda is E72 and an empty one E73. The
   current stack is unchanged after each.
5. **Tags by variant:**
   - `kb.tag` twice on variants leaves one pair, with the second tag,
     and one clause;
   - `kb.tag` of a fact the `kb!` literal holds leaves `kb.clauses`
     unchanged, and with no ring `kb.query` answers as before;
   - a clause `kb.assert`ed after a variant was tagged has the tag;
   - `kb.retract` of one of two tagged copies leaves the other tagged;
   - retracting both and re-asserting tags it again;
   - a `zero`-tagged fact fails, and its predicate is not E12;
   - `kb.tags` answers the pairs, `eff(1,1)`;
   - `kb.saturate` of a tagged KB with no ring is E74, and still E74
     after every tag is set to `one`; with only `contrary` set, or with
     `tags` `[]`, it saturates;
   - under `prob`, a fact tagged `-0.0` fails as `zero`;
   - a wrong-kind tag is E71.
6. **`kb.merge` (S3a):**
   - kb₂'s tags and contraries survive a merge into an untagged kb₁;
   - kb₁'s tag wins on a variant in both;
   - kb₁'s ring is kept, and with none in kb₁ the result has none;
   - a merge of two KBs without `_provenance` is unchanged from
     `0f149dc`;
   - under `prob`, two ledgers sharing a tagged fact merge with the fact
     twice, and marta's due answers 0.4375 as S3a computes.
7. **`kb.explain`:**
   - the heron answers `missing: [ [ rate wool ∅ ] ]`, NODATA in place
     of R;
   - a goal with answers answers `kb.prove`'s LIST exactly;
   - failures under `not`, `findall` and an `if` condition are not
     listed, nor are those of a predicate called from inside them (the
     exclusion is transitive);
   - a goal failing only on a `test` answers `missing: []`;
   - an undefined predicate is E12;
   - an askable goal no clause answers is E50;
   - with no ring, `t/1` tabled and no `[ t a ]` head:
     - `[ or [ [ t a ] [ fail ] ] [ [ t a ] ] ]` lists `[ t a ]` once,
       its leader in the first branch and its consumer in the second;
     - `[ [ not [ t a ] ] [ t a ] ]` lists `[ t a ]`, from the consumer
       outside `not`;
     - `[ not [ t a ] ]` followed by a failing `test` lists nothing;
     - a tabled predicate whose table is empty because a body failed is
       not listed.
8. **`kb.verdict`**, each on a small KB:
   - `supported`;
   - `unfounded`;
   - `contention` under `boolean`, and under `lineage`, with both
     contraries holding;
   - `defeated` under `certainty` (the contrary's tag higher) and under
     `minplus` (the contrary's cost lower);
   - `supported` under `minplus` when the answer's cost is lower;
   - a goal with one supported and one defeated answer is `supported`,
     with both in `solutions` and one entry in `contradictions`;
   - an answer with two contraries, one weaker and one stronger, is
     `defeated`, with two `contradictions` entries;
   - `kb.contrary` with `p q` then `q p` stores one pair;
   - a PTR functor (`:p`) is accepted and stored as `"p/n"`, and an INT
     functor is E09;
   - a conjunction goal, and a `[ not … ]` goal, are E76;
   - under `prob`, on the KB `[ p _ ] [ q a ] [ q b ] [ q c ]` with
     `"p" "q" 1 kb.contrary`, `[ p _ ]` tagged 0.75 and each `q` fact
     tagged 0.5, `[ p X ]` answers one answer with X unbound. Its
     contrary goal `[ q X′ ]` has three answers, `contrary_tag` is 0.5,
     and the answer stays `supported` (revision 3's ⊕, 1 − 0.5³ = 0.875,
     would have defeated it).
9. **`dict.keys`, `dict.entries`:**
   - on an empty MAP, a KB's `preds`, and a decoded JSON object;
   - keys in MAP order;
   - a non-MAP and a VALUEMAP refused, the texts ending `found <type>`;
   - the `.` forms.
10. **Refusals.** E70–E76 each, with texts pinned. That includes:
    - both of E74's texts, and E70 for a malformed `ring` entry met at
      query time;
    - E71 for a NaN tag and for INT `1` under `prob`;
    - E02 for each of S5's three malformed `_provenance` shapes;
    - one test per row of S5's per-word table, each word's codes beyond
      E70–E76 included.
11. **`bund2 check`.** A program using `kb.explain` and `kb.verdict`
    passes `bund2 check` with their effects tracked. Each `kb.*` form of
    S1 is checked at `(1,1)` on the workbench, and `dict.keys.` and
    `dict.entries.` at `(1,2)`.
12. **The example.** `bund_examples/epistemic_ledger/` runs the draft's
    §5 program, rewritten to this RFC's words, and prints `expected.txt`:
    - marta 140, certainty 5;
    - gull 80, certainty 4;
    - osprey 70, certainty 5;
    - heron unreckoned for want of `[ rate wool R ]`;
    - total 290, by the `findall` idiom.

    A test compares the output with `expected.txt`, and
    `bund_examples/README.md` lists the example.

## Implementation plan

| Milestone | Work | Criteria | Needs |
|---|---|---|---|
| M1 | `dict.keys`, `dict.entries` | 1, 9, 11 (their forms) | the owner's `PROMOTABLE.txt` regeneration, probably |
| M2 | `kb.explain` (S6) | 1, 7, 11 | — |
| M3 | `kb.ring`, `kb.tag`, `kb.tags`, S3a's `kb.merge`, S4's evaluation, E70–E74 | 1–6, 10, 11 | — |
| M4 | `kb.contrary`, `kb.verdict`, E75, E76 | 1, 8, 10, 11 | — |
| M5 | the example | 12 | — |

D300 is ruled, so no milestone waits on a decision; every one waits on
the RFC's acceptance.

## Open questions

**D299** is RESOLVED, 2026-12-07, each question as recommended (**A**):

| | Question | Ruled |
|---|---|---|
| Z0 | Redefine or extend | extend only |
| Z1 | Take up L11 (certainty) by an explicit tag, leaving `q` alone | **A** yes |
| Z2 | The built-in rings and `prob`'s ⊕ | **A** S2's five, noisy-or, `lineage` with `one` `[ [] ]` |
| Z3 | A custom ring | **A** a MAP of `zero`, `one`, `and`, `or` |
| Z4 | Where a tag lives | **A** pairs matched by variant (S3), under `_provenance` (D300 B) |
| Z5 | A failing `test` or erroring bridge under a ring | **A** as today: fail; E24 |
| Z6 | Equal-binding answers under a ring | **A** merged by ⊕; `kb.call`/`kb.word` untagged |
| Z7 | What `missing` lists | **A** predicate calls no head unified, outside `not`/`findall` |
| Z8 | When `kb.explain` records | **A** a second solve, only on failure |
| Z9 | Contraries | **A** declared by `kb.contrary`, not by name |
| Z10 | `uncertain` and the well-founded semantics | **A** deferred |
| Z11 | Names `dict.keys`, `dict.entries` | **A** as the draft |
| Z12 | `agg` | **A** not reserved; the `findall` idiom documented |
| Z13 | `json.encode`, `json.decode` | **A** not added |
| Z14 | Error codes, `--pure` | **A** their own RFCs |

**D300** is **RESOLVED**, 2026-12-08, **B** ("D300: B"): where the new KB state lives.

| | Option | Effect |
|---|---|---|
| **A** | three keys `_ring`, `_tags`, `_contrary` | no collision with a program's `ring`/`tags`/`contrary`; three residual names; `kb.merge` extended for three keys |
| **B** *(ruled)* | one key `_provenance`, a MAP holding `ring`, `tags`, `contrary` | one residual name; one key for `kb.merge` and for `dict.keys` to show; a KB set back to `boolean` with no tags loses the key entirely |
| **C** | revision 1's `ring`, `tags`, `contrary` | a program's own key of those names becomes E70/E71 or re-weights its answers; recorded as accepted |
| **D** | revision 1's names, read only when the value carries a marker (e.g. `{ type: "kb.ring" … }`), otherwise ignored | no E70 from a program's key, but a malformed ring set by `kb.ring` would be silently ignored too, unless `kb.ring` validates and the solver trusts it |

The other readings revisions 2 to 6 add answer the reviews' findings
within the rulings above, and are listed in Appendix A. They were open to
the owner's correction at acceptance, and were accepted as written
(2026-12-09):
- S4's `kb.prove`, `query` and `smysl.prove` rows (L6 set aside under a
  ring);
- S7's preferred direction, the answer's worst-of-contraries verdict, and
  the goal's status ranking;
- S7's "defeat does not propagate";
- S7's keeping of `"unfounded"` beside SMYSL's `unfounded`;
- S3's replace-in-place for `kb.tag`;
- S3's E74 for `kb.saturate` of a tagged KB;
- S3a's merge rules;
- S2's FLOAT sum on `minplus` overflow;
- S3's `kb.tag` adding a clause only when no variant is held;
- S3's permanent E74 for a KB with tags, dropped only by the program;
- S6's judging a tabled call by its variant's headlessness and the
  call's own place;
- S4's dropping of a derivation whose tag is `zero`;
- S3a's keeping of `kb.merge`'s duplicates under `prob`;
- S4's not testing a computed `zero` inside `not` and `findall`, and
  `once`/`if` committing before tags are known;
- S7's E76 for a goal that is not one call, and its per-binding
  `contrary_tag`.

Q71 (the draft's `smysl-bund` bridge) is `[UNGROUNDED]` above.

## Appendix A: review history

**Revision 2 (2026-12-08)** answers
`docs/rfc/reviews/RFC-0024-review-2026-12-08.md`:

| Finding | Answered in |
|---|---|
| B1 the new keys redefine programs that use them | S1 (`_provenance`), Preservation, criterion 2; raised as **D300** |
| B2 `kb.merge` drops kb₂'s tags | S3a, Preservation, criterion 6 |
| B3 merging inside `findall`/`not`/`kb.prove`; the `query` conditional | S4 (merge at the answer boundary only; per-word table), criterion 3 |
| B4 S3 against criterion 5 on variants | S3 ("tagged iff a variant is paired"; replace in place), criterion 5 |
| B5 S7's order wrong for `minplus` | S2's "preferred tag" column, S7, criterion 8 |
| N1 `prob` is not a semiring | S2 |
| N2 `kb.explain` re-asks; a second inference budget | S6, criterion 7 |
| N3 `kb.contrary`'s operand order and kinds | S1, S7 |
| N4 which operand a `.` form takes | S1 |
| N5 `bund2 check` arms; `PROMOTABLE.txt` | S1, S10, criterion 11, M1's row |
| N6 E12 and retracted predicates in `kb.explain` | "Current behaviour", S3, S6 |
| N7 `missing: []` | S6, criterion 7 |
| N8 mixed INT and FLOAT tags | S2 |
| N9 criterion 3 not runnable | criterion 3's tables |
| N10 D226's L11 | Motivation |
| §1.5 uncited claims | "Current behaviour" (bus, profiler, duplicate answers); S2 (lineage ids STRINGs) |
| §6 unstated assumptions | "Assumptions, stated" |

**Revision 3 (2026-12-08)** answers
`docs/rfc/reviews/RFC-0024-review-2026-12-08-2.md` (C1–C9) and
`…-2026-12-08-3.md` (K1–K9):

| Finding | Answered in |
|---|---|
| C1 `kb.explain` cannot ask; N2 was wrong | "Current behaviour", S6, Preservation, criterion 7 |
| C2 `smysl.prove` runs the engine; "unfounded" twice | "Current behaviour", S4's table, S7, Preservation, criterion 2 |
| C3 the `.` forms' workbench halves; `kb.tags` | S1, S3, S8, criterion 11 |
| C4 malformed `_provenance` | S5 (E02), criterion 10 |
| C5 INT overflow, NaN, INT under `prob` | S2, S5, criteria 3 and 10 |
| C6 several contraries on one answer | S7, criterion 8 |
| C7 defeat does not propagate | S7, assumptions, the readings list |
| C8 the status ranking is not the draft's | S7 |
| C9 `lineage` size | S2, assumptions |
| §1 RFC-0001 wording; "E67 or above" | header, "Current behaviour" |
| K1 `kb.saturate` launders tags | S3, S4, S5's E74 text, Preservation, criteria 2 and 5 |
| K2 `if`'s condition; transitive exclusion | S6, criterion 7 |
| K3 `once` against `kb.once` | S4, criterion 3 |
| K4 L6 set aside under a ring | "Current behaviour", S4's table, Preservation |
| K5 per-word refusals | S5's table, criterion 10 |
| K6 control and Phase 3 goals' tags | S4 |
| K7 `dict.keys`'s text | "Current behaviour", S8, criterion 9 |
| K8 contrary pairs unordered | S7, criterion 8 |
| K9 NaN bindings | S4 |
| §1 `kb.holds` uncited | "Current behaviour" (`Asking::Holds`) |

**Revision 4 (2026-12-08)** answers
`docs/rfc/reviews/RFC-0024-review-2026-12-08-4.md`:

| Finding | Answered in |
|---|---|
| 1.1 `if`/`once` off by one | "Current behaviour" (`:577-578`) |
| 1.2 `kb.table` takes a PTR | "Current behaviour", S5, S7, criterion 8 |
| 1.3 E08's text | "Current behaviour" |
| 1.4 bare `:951` | S5 |
| L1 `kb.tag` duplicates a held clause | S3, Preservation, assumptions, criteria 3 and 5 |
| L2 criterion 3's `once` case | criterion 3 |
| L3 a tagged KB is never saturable | S3, S4, Preservation, criterion 5, the readings list |
| L4 `kb.verdict`'s goal | S5 (E76), S7, criterion 8 |
| L5 tabled calls in `missing` | "Current behaviour", S6, criterion 7 |
| L6 `zero` tags and `findall` | S4, Preservation |
| L7 `contrary_tag` across bindings | S7, criterion 8 |
| L8 equality with `zero` | S3, criterion 5 |
| L9 `_`-named variables | S7, assumptions |

**Revision 5 (2026-12-08)** answers
`docs/rfc/reviews/RFC-0024-review-2026-12-08-5.md`:

| Finding | Answered in |
|---|---|
| 1.1 the tabling range | "Current behaviour" (`:1301-1336`) |
| M1 a consumer inherits an excluded leader's silence | S6, assumptions, criterion 7 |
| M2 a derivation whose tag computes to `zero` | S4, Preservation, assumptions, criterion 3, the readings list |
| M3 `kb.merge` duplicates under `prob` | S3a, Preservation, assumptions, criterion 6 |
| M4 criterion 8's non-ground KB | criterion 8 |

**Revision 6 (2026-12-08)** answers
`docs/rfc/reviews/RFC-0024-review-2026-12-08-6.md`:

| Finding | Answered in |
|---|---|
| P1 `1e-200` is not a FLOAT | S4, criterion 3 (`1.0e-200`) |
| P2 "(below)" | S4's `kb.holds` row |
| P3 `not`/`findall` and a computed `zero` | S4, assumptions, criterion 3, the readings list |
| P4 a commit to a dropped derivation | S4, assumptions, criterion 3, the readings list |
| P5 "answers `[ p ]` once" | criterion 3 |
