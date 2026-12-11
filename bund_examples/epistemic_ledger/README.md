# epistemic_ledger

RFC-0024's worked example: the epistemic harbour ledger of the outside
draft's §5, written in this RFC's words. Wendhaven's harbour charges each
ship its cargo's rate per unit and a mooring fee. The heron has come in
with wool before the council has set a wool rate, so no due can be
derived for it. A plain `[ due S D ] kb.query` answers the other three
ships and says nothing of the heron. Here each ship is audited by
`kb.verdict`, which answers `unfounded` for the heron and names the
premise it lacks.

    make            # run demo.bund
    make check      # run it and compare the output with expected.txt

or, without `make`, from this directory:

    bund2 demo.bund

## The output

`expected.txt` is what a run prints. A test in `crates/bund2-cli/tests`,
`epistemic_ledger_demo.rs`, runs the demo and compares the two. It is not
a golden: the reference has none of these words, so there is no oracle to
capture one from.

| | What it shows | Words | It prints |
|---|---|---|---|
| 1 | The ledger as a KB: four ships, three rates, the mooring fee, the rule for a due, and the day's total as a `findall` over every due summed by an `is` bridge | `kb!` | — |
| 2 | A certainty from 0 to 5 on every fact, the gull's log entry rated 4, under the `certainty` ring | `kb.tag`, `kb.ring` | — |
| 3 | Each ship's due asked by `kb.verdict`: a supported one with its `_tag`, the least certainty of its premises; an unfounded one with the call nothing answered | `kb.query`, `kb.verdict`, `++` | marta 140 at 5, gull 80 at 4, osprey 70 at 5; the heron unreckoned for want of `[ rate wool R ]` |
| 4 | The day's total, asked of the KB | `kb.once` | 290 |

## What changed from the draft

The draft's program is kept in what it does and what it prints, and
written in the words RFC-0024 accepted:

- **No `@` on a clause.** A certainty is put on a fact the `kb!` literal
  already holds, by `kb.tag`, and `"certainty" kb.ring` says how tags
  combine; the draft's `:certainty kb.with` is not a word.
- **No `agg`.** The total is `findall` and an `is` bridge in a rule body
  (RFC-0024 §S9), so `day_total` answers 290 under any ring.
- **`missing` holds NODATA.** The heron's missing call is
  `[ rate wool ∅ ]`, NODATA in place of the unbound R (§S6). The audit
  prints its second item, the cargo, and writes the rest of the call
  around it.

## Two idioms

- **A goal is built with `++`, and the top is the left operand.** `[ D ]
  "heron" [ due ] ++ ++` is `[ due heron D ]`: the first `++` puts
  `[ due ]` before "heron", the second that before `[ D ]`.
- **`if` runs its lambda when the value beneath is true.** The audit
  tests `status` twice, once for `supported` and once for `unfounded`,
  rather than branching with `ifthenelse`.
