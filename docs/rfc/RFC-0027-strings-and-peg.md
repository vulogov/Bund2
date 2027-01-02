# RFC-0027: Strings, and parsing expression grammars

- Status: **Draft** (2027-01-02), revision 19.
- Revision 19 answers the seventeenth review
  (`docs/rfc/reviews/RFC-0027-review-2027-01-02.md`), which needed no
  ruling:
  - `string.regex.replace` takes `try_replacen`'s two paths, `find_iter`
    when `r` holds no `$` and `captures_iter` when it does, since the two
    differ after an empty match; `string.regex.find_all` walks
    `find_iter` (G1).
  - The string words compare each size with a limit before they reserve,
    the test's seam, and their refusal of a failed reservation, which
    depends on the machine, is stated beside the engine's, which does not
    (G2); D338's check grows each buffer itself, to a capacity it
    computes, with `reserve_exact` or a hash table's `reserve` (G3).
  - Two bare citations are given their paths, hashbrown's chain and
    `write_expansion`'s feature are cited in full (W1, W2, I1–I3); the
    pads keep their report, "every" is narrowed, the equality's budget is
    the sum of two stored counts, the writer's error and the UTF-8 arm
    are stated, D337's rulings line records its superset (L1–L5).
  - The criteria reach the equality's budget with a control, fix the
    R × V case's size and steps, and count 18 problem STRINGs alive
    (C1–C4); the Preservation rows add the string words' refusal and a
    lookup past the budget (L6).
- Revision 18 answers the sixteenth review
  (`docs/rfc/reviews/RFC-0027-review-2027-01-01.md`):
  - It takes D339: `peg.check` answers at most its first 16 problems in
    code-point order, then `"…"`, kept by a bounded selection (D1).
  - Every new word that builds a STRING or a LIST reserves its answer
    first, as `*` does, and refuses `the result cannot be held`;
    `string.regex.replace` builds its answer itself, expanding `r` through
    a reserving writer, not `try_replacen` (G1).
  - D338 is met by a check before each growth, since stable Rust cannot
    tell `try_reserve`'s two errors apart (G2), and covers every
    allocation the grammar sizes, the check's hash tables among them
    (G3); the cache's equality compares by identity first and within a
    budget, a lookup past it a miss (G4); each row has one bound, so
    D337's report names the bound at fault (G5); §S1's order holds D337's
    and D338's refusals (G6); the hash and the equality refuse as D338
    says (G7).
  - L1–L7 are answered, the memo's rows given in closed form for the
    refusal; I1–I3 are cited in full. The criteria cover D339, G1, G4 and
    G5 and widen D338's (C1–C5); the Preservation rows are narrowed and
    extended.
- Revision 17 answers the fifteenth review
  (`docs/rfc/reviews/RFC-0027-review-2026-12-30-r2.md`):
  - It takes D338: the buffers the grammar sizes grow with `try_reserve`,
    and one that would pass `isize::MAX` on the running target is refused
    by the check, `the grammar is too large for this target` (D1).
  - The 32-bit `input` limit is 536 870 908, under the stated rule (G1);
    the components pass keeps a path bounded by `depth` and a component
    stack bounded by the vertices, and the analyses hold no path (G2);
    D337's refusal is placed: every formula checked, first of the word's
    own checks, as the setter's report, operands spent, `peg.try`
    refusing, and lowering qualified (G3); the order's root is a `silent`
    start rule's (L1, L2); `atomic` records its node under a plain caller
    (L3); a leaf's text is reserved in UTF-8 bytes (L4).
  - hashbrown's and `RawVec`'s limits are each allocator's own, at most 15
    below `isize::MAX` (W1, I1); hashbrown's path to its panic, the four
    groups, `b(e)`'s `min_cap` and `rep`'s cells are cited in full
    (I2–I6).
  - The criteria pin 536 870 908, D337's report, `peg.try` and the
    allocator, a finite set of lowered bounds, the order's `memo` case, a
    plain start rule's prefix at `nodes`, the stacks' entry sizes, the
    walk's grammar and D338 (C1–C7); the Preservation rows and A1–A6 are
    answered.
- Revision 16 answers the fourteenth review
  (`docs/rfc/reviews/RFC-0027-review-2026-12-30.md`):
  - It takes D337: every parse, `peg.match`, check and walk re-checks
    D336's formulas against the bounds it reads, on entry, so a value an
    embedder wrote into `os::Context` is refused as `peg.bound.*` refuses
    it (D1).
  - The memo key's `atomic` flag is the caller's atomicity on entry, and
    any non-`silent` rule entered inside an `atomic` body leaves nothing
    (G1); the order at a parse's end is stated: the top entry, the
    end-of-text check, then a `silent` start rule's root, which
    `peg.match` neither makes nor counts (G2); every stack bounded by
    `depth`, and the conversion's, is checked before each push, and the
    buffers the grammar sizes are stated (G3); the formulas use the
    stated sizes as constants (G4); the expansion stack holds at most the
    child list's length and the root (G5); the bounds' coupling, `steps`'
    type and the leaves' text are stated (L1–L3).
  - The memo formula's 16 is the widest group (W1); the toolchain's lock,
    the least capacity, both capacity-overflow paths, P12's guard, the
    `chars`, `rep` and `atomic` cells and small tables' buckets are cited
    in full (I1–I6).
  - The criteria pin D336's thresholds, the coupling, a lowered bound and
    D337; name the `depth` 4 grammar; bound the allocator window; give a
    case per form row; and cover G1, G2 and G3 (C1–C5). The Preservation
    rows, K1 and K2 are answered.
- Revision 15 answers the thirteenth review
  (`docs/rfc/reviews/RFC-0027-review-2026-12-29.md`):
  - It takes D336: the sizes are stated for a 64-bit target, and setting
    a bound refuses a value at which a table it sizes would pass
    `isize::MAX` on the running target, so a 32-bit build refuses where
    hashbrown or `RawVec` would panic (D1). D336's "about 2⁵⁶" is
    `memo`'s threshold on 64-bit; `depth`'s, past 2⁵³, is the lowest.
  - Every count is checked before what it counts is written, pushed,
    inserted or appended (G1); a `silent` start rule's root is a node
    written and counted against `nodes` (G2); the outcomes that leave
    nothing include a plain rule inside an `atomic` body (G3); the
    conversion's expansion stack is pushed one entry at a time (G4); and
    the check's two answers are given form by form, `SOI` and `EOI` not
    progressing (G5).
  - Each memory row is stated as a formula of the bounds, the memo's as a
    maximum over its entries (C1).
  - `track` runs also for a rule that succeeds inside a negative
    lookahead, against the twelfth review's own wording (W1); W2, I1–I3
    and U1–U4 are answered, P12 citing where the call limit is set. The JSON start rule stays, as an example.
  - The criteria set all four bounds and count the parse's live bytes,
    check the names' term from above, the engine's stack freed, the forms
    list's capacity, a bound that is a power of two and the silent root,
    and define `x` (C1–C4); the Preservation rows and research 10's
    ERRATA are answered (K2).
- Revision 14 answers the twelfth review
  (`docs/rfc/reviews/RFC-0027-review-2026-12-28-r3.md`):
  - It takes D335: the word's peak, turning the tree into values, is
    stated beside the parse's, about 2.1 GiB at the default bounds with
    the rule names besides, and D333 and D334 cover it (D4).
  - The child list and the stored forms' list, which grow by ranges, are
    reserved to the next power of two of the length they need, so every
    row stands at a power of two (D1); the conversion's peak counts its
    stack's growth (D2), and the values are `nodes` × (about 1.3 KiB and
    the rule's name) (D3).
  - Memoising a `silent` start rule is argued from the order of the
    evaluation, not from the check, and a key re-entered while it is
    being evaluated is stated (§2).
  - P12's guard covers pest's stack limit as well as its call limit (W1);
    `track`, `generate_patterns` and the positive lookahead are cited in
    full (I1–I3); the std facts cite hashbrown 0.16.1; the uncited JSON
    grammar and "every parser" are gone.
  - The criteria state their observable answers, compare memory with
    formulas of the bounds, run the bounds on the four-chain
    construction, and add a `not` case past 32 characters (C1–C6); the
    Preservation rows, K1–K3 and A1–A6 are answered.
- Revision 13 answers the eleventh review
  (`docs/rfc/reviews/RFC-0027-review-2026-12-28-r2.md`):
  - It takes D334: a parse whose tables the machine cannot allocate
    aborts, as any Rust allocation does, stated beside the memory table
    and in a Preservation row (D4).
  - The memo, its stored forms and the pending stack are dropped before
    the finished tree is turned into values, and the values' size, about
    1.1 KiB an inner node and 1.3 KiB a leaf, measured, is stated with the
    conversion's own peak (D1).
  - The memo and its forms are one row, about 660 MiB, since the map's
    cost is a step (D2); the pending stack is bounded by `nodes`, with its
    reason, and the child list by `nodes` + `memo`, each at its
    power-of-two capacity (D3); the peak is the steady total and the
    largest one table's growth, about 1.4 GiB (D5).
  - A failed rule's memo entry has its own kind, and the pending entry is
    stored flattened in the memo entry (L1); a case pins two `not`s shown
    alike (L2).
  - It states why memoising a `silent` start rule is safe (A1), corrects
    C1–C3, completes I1–I3, and says which std facts are measured.
- Revision 12 answers the tenth review
  (`docs/rfc/reviews/RFC-0027-review-2026-12-28.md`):
  - It takes D333: the memory a parse holds is stated in bytes at the
    default bounds, about 1.1 GiB once its tables are allocated and up to
    about 1.6 GiB while they grow, the memo's hash map, its load factor
    and growth included, and nothing in the engine changes (D1).
  - It gives the layout behind each stated size (A5): a memo entry with
    its key is 80 bytes, a pending entry 32, a node 48, a form 24, an
    engine stack entry at most 512. A `not` form holds only the span its
    body matched, since its shown text depends on nothing else, which is
    what lets a form fit 24 bytes.
  - Which forms are one is stated as the rule, "shown alike", with its
    cases as examples, the `chars` and the `…` cases among them (D2).
  - The bounds and the components pass count places, and an `atomic` or
    `silent` LIST compiles to no expression (D3).
  - The start rule is memoised like any other, and the refusal-order case
    is one that discriminates either way (D4, A1).
  - The toolchain's escaping is stated to decide the forms kept and the
    mark, not only how they are shown (§4, A4).
  - It cites the three uncited pest claims, puts the dev-dependency in the
    future tense, and corrects C1–C4.
- Revision 11 answers the ninth review
  (`docs/rfc/reviews/RFC-0027-review-2026-12-27.md`):
  - A frame keeps, orders and compares forms by their whole shown text,
    escaped, with its prefix and quotes, so the 16 it keeps are the first
    16 an error shows, as D331 rules (D1, A2).
  - An analysis counts an expression's operand places, an operand held
    twice counted twice, and carries each change along every edge, so a
    shared operand placed twice answers as the grammar unshared (D2).
  - The splice construction is given in full, with its driver, the node
    at the bottom and the step to the next position, and `atomic` and
    `silent` are stated to be marks of a rule, not vertices (D3).
  - A memo entry's size is stated, so the memo's bytes are (A1); a rule's
    node is counted before its memo entry (A3); and the JSON figure is
    replaced by the arithmetic it came from.
  - It corrects I1 and I2, C1 and C2, the "alike in their first 31"
    wording, and the criteria the review found loose, and adds cases for
    D1, D2, A3 and a parse tree deeper than `depth`.
  - It records, for the eighth review's A5, that revision 9 also answered
    the seventh review's A2, and revision 10 its A4.
- Revision 10 answers the eighth review
  (`docs/rfc/reviews/RFC-0027-review-2026-12-26.md`):
  - It takes D332: a memo entry stores only the forms its frame recorded,
    each counted against `memo`, so the memo and its forms are bounded by
    `memo` (D3); and a left-recursion chain of more than 32 names is shown
    as its first 31, then ` -> … -> <r>` (C1).
  - A farther frame replaces the one it is merged into, mark included,
    and merging into a frame that recorded nothing copies the frame merged
    (D1).
  - Splices, and a parse's tree, can nest deeper than `depth`, since a
    memo hit brings in what another chain of rules built. Expanding them
    and turning the tree into values are bounded by `nodes` + `memo`
    instead, and a walk of such a tree can be refused at `depth` (D2).
  - A frame keeps forms by their shown text (D4), compared on the cut text
    before escaping (A3) and read from the text held as characters (A2),
    and a form's size is stated (A1).
  - It corrects I1 and I2, the header's and §S5's claims of C2–C4, the
    analyses' count (A4), the doubling grammar's 195 heap values, the
    skip's criterion, the forms' criterion and two Preservation rows.
- Revision 9 answers the seventh review
  (`docs/rfc/reviews/RFC-0027-review-2026-12-25.md`):
  - It takes D331: a frame holds its position and at most 16 forms, the
    first 16 in code-point order, and the form arena is gone, so a
    parse's failures cost at most (`memo` + `depth`) × 16 forms (D1); an
    error shows at most 16 forms, then `…` (D6). A `chars` form is cut at
    32 characters, as P29 asks.
  - A `silent` rule's nodes are spliced into the child list by one
    reference, never copied again, so the child list is bounded by
    `nodes` + `memo` (D2).
  - The placement of `atomic` and `silent` is checked on the LIST that
    holds them, and a shared value's height is kept, so sharing changes
    neither a problem nor a depth refusal (D3).
  - The left-recursion search and the components pass run over the
    compiled graph, the components pass entering each vertex once and
    each search each rule once, every vertex entered and edge examined
    counted as a step (D4); the analyses propagate over compiled expressions, so they
    are linear in the grammar's distinct values (D5).
  - It states that the skip counts steps (A1) and that an empty frame
    merges nothing (A3), and corrects W1–W4, the criteria, the
    Preservation rows and U1–U3.
- Revision 8 answers the sixth review
  (`docs/rfc/reviews/RFC-0027-review-2026-12-24-r2.md`):
  - It takes D329: each node is written once and a memo hit refers to
    it, counting its subtree's size against `nodes`, so the memo's cost
    is linear (D1); and a fifth bound, `peg.bound.steps`, bounds a
    parse's time (D7). That adds a forty-second word.
  - It stores a frame as a position and a reference into an append-only
    arena of forms and unions, bounded by `steps` (D4), and states what
    the skip's `WHITESPACE` makes, as pest does (U1).
  - It counts the components pass's stack against `depth`, so criterion
    8's chain is refused (D2), and gives a problem in a shared value once
    for each rule that holds it (D6).
  - It bounds the walk of any tree by `nodes` (D8), and a pad's width as
    `*` bounds a repetition (U3).
  - It names the file again in three runs of bare line numbers (W1–W3),
    and corrects I1–I5 and C1–C3, A1–A3, U4–U7 and the P24 row.
  - It adds author's choices P27 (which rules a left-recursive grammar
    names), P28 (bounding the check) and P29 (bounding every shown name),
    ruled by D330 as recommended.
- Revision 7 answers the fifth review
  (`docs/rfc/reviews/RFC-0027-review-2026-12-24.md`):
  - It takes D327: a failed `not`'s text is cut at 32 characters (D6),
    and only an `and` that fails adds its body's failures (D7). Failures
    are collected in frames, and each memo entry keeps its rule's frame,
    so the memo can never change an error (D3). The memo key is back to
    four states.
  - It keeps a memo hit's nodes in a separate arena and copies a hit's
    whole subtree, so `nodes` bounds the finished tree (D1), and states
    the arenas' layout (D8).
  - It lets a bounded `rep` stop only where no skip can follow, as pest's
    measured `" x"` requires (D2).
  - It makes every pass over a grammar visit a shared value once (D4), and
    runs the left-recursion search only from rules on a cycle (D5).
  - It states exact-kind equality in the cache (D9), what enters the
    cache, the deduplication of equal problems (D10), `replace.with`'s
    texts and its tail, and that a stack is compared by name (U1–U4).
  - It corrects the seven imprecise citations and adds the five missing.
  - It adds author's choice P26 (a `not` inside a `not`), ruled by D328.
- Revision 6 answers the fourth review
  (`docs/rfc/reviews/RFC-0027-review-2026-12-23-r2.md`):
  - It takes D325: `nodes` counts every node the engine creates, amending
    Q8's "tree nodes" (D5).
  - It stops a bounded `rep`'s mandatory copies at the same fixed point
    as its optional ones (D1), defines "leaves no node" by the result,
    and says that a memo hit appends copies of the entry's top nodes,
    which count (D2).
  - It records a failed lookahead, so every failed parse has an error
    (D3), and keeps the depth each cached grammar's check needed, so a
    cache hit answers as an uncached check would (D4). P22's reasoning is
    restated against `Vm::rng`'s.
  - It states the check's analyses as the least fixed point from `false`,
    with a counted bound (D6).
  - It corrects R1 and R2, giving R2's structural argument, and the five
    imprecise citations.
  - It answers A1–A5, the two Preservation corrections, and U1–U11.
  - It adds author's choices P24 (what a failed lookahead shows) and P25
    (whether the implicit skip's failures are shown), ruled by D326 as
    recommended.
- Revision 5 answers the third review
  (`docs/rfc/reviews/RFC-0027-review-2026-12-23.md`):
  - It takes D323: the engine runs a grammar as written, and pest's
    rewrite of `(r ~ rest)* ~ r` is a listed difference (D1); `peg.try`
    always answers `ok`, and a failure carries `error` (D6).
  - It reports the farthest failure's position, not pest's, and lists the
    difference (D2).
  - It computes the check's analyses once per rule (D3), stops a bounded
    `rep` at a fixed point (D4), keeps spans and no text in the memo, and
    counts every node created against `nodes` (D5). The "linear" claim is
    replaced by the bound that holds.
  - It corrects R1 and R2, gives every refusal and problem text (A1),
    lists every difference from pest in one place (A2), and fixes A3–A5.
  - It states U1–U4, and drops §S7's leftover key refusal.
  - It adds author's choices P22 (where the caches live, the review's
    `Vm` row) and P23 (what a refused action leaves), ruled by D324 as
    recommended.
- Revision 4 answers the second review
  (`docs/rfc/reviews/RFC-0027-review-2026-12-22-r2.md`):
  - It takes D321: a parse node holds `text` only when it has no children
    (D2).
  - It keys the memo by the rule's state as well as its position (D1).
  - It states what `peg.try` refuses (D3), as author's choice P19.
  - It corrects six citations (R1–R6) and adds the missing ones.
  - It adds criteria for CRLF columns, the grammar cache, `peg.try`, a
    negative code and empty split pieces. It checks §S8's trees against
    pest itself, and puts criterion 17's grep into clippy.
  - It adds three Preservation rows: F234's reach, two Unicode versions,
    and where the caches live. It records F236.
  - It states what revision 3 assumed (U1–U5). P20 and P21 are the two of
    those that are choices.
  - P19–P21 are ruled by D322 as recommended.
- Revision 3 answered the first review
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
    refusals); F234 (Bund2's whitespace); F235 (a regex match error); F236
    (`0 at` on a LIST).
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
- **Ruling: D321** ("D2: B"). **RESOLVED** by the repository owner on
  2026-12-22. It amends Q4's node shape. Marked **[D321]**.
- **Rulings: D322, P19–P21**, the author's choices revision 4 adds.
  **RESOLVED** by the repository owner on 2026-12-22, every choice as
  recommended. Each dependent passage is marked **[P*n*]**.
- **Rulings: D323, D1 and D6**, the third review's two choices.
  **RESOLVED** by the repository owner on 2026-12-23, both as recommended
  (B and C). D6 amends Q9's keys. Marked **[D323]**.
- **Rulings: D324, P22 and P23**, the author's choices revision 5 adds.
  **RESOLVED** by the repository owner on 2026-12-23, both as recommended.
  Each dependent passage is marked **[P*n*]**.
- **Ruling: D325** ("A"), the fourth review's D5. **RESOLVED** by the
  repository owner on 2026-12-23. It amends Q8's "tree nodes". Marked
  **[D325]**.
- **Rulings: D326, P24 and P25**, the author's choices revision 6 adds.
  **RESOLVED** by the repository owner on 2026-12-24, both as recommended.
  Each dependent passage is marked **[P*n*]**.
- **Rulings: D327, D6 and D7**, the fifth review's refinements of P24.
  **RESOLVED** by the repository owner on 2026-12-24, both as recommended.
  It amends D326 P24. Marked **[D327]**.
- **Ruling: D328, P26**, the author's choice revision 7 adds.
  **RESOLVED** by the repository owner on 2026-12-24 as recommended ("A").
  Each dependent passage is marked **[P26]**.
- **Rulings: D329, D1 and D7**, the sixth review's two choices.
  **RESOLVED** by the repository owner on 2026-12-24, both as recommended
  ("D1: A; D7:C"). It amends D316 Q8 and P13. Marked **[D329]**.
- **Rulings: D330, P27–P29**, the author's choices revision 8 adds.
  **RESOLVED** by the repository owner on 2026-12-24, every choice as
  recommended ("A"). P28 amends D329. Each dependent passage is marked
  **[P*n*]**.
- **Rulings: D331, D1 and D6**, the seventh review's two choices.
  **RESOLVED** by the repository owner on 2026-12-25, both as recommended.
  It amends D323 and D329. Marked **[D331]**.
- **Rulings: D332, D3 and C1**, the eighth review's two choices.
  **RESOLVED** by the repository owner on 2026-12-27, both as recommended.
  It amends D330 P28 and D331 D1. Marked **[D332]**.
- **Rulings: D333, D1**, the tenth review's one choice. **RESOLVED** by
  the repository owner on 2026-12-28, as recommended. It confirms D332 D3
  at its true figure and amends that figure. Marked **[D333]**.
- **Rulings: D334, D1**, the eleventh review's one choice. **RESOLVED** by
  the repository owner on 2026-12-28, as recommended. It confirms the
  abort D332 and D333 imply. Marked **[D334]**.
- **Rulings: D335, D1**, the twelfth review's one choice. **RESOLVED** by
  the repository owner on 2026-12-28 ("D4: A"), as recommended. It extends
  D333's figure and D334's scope to turning the tree into values. Marked
  **[D335]**.
- **Rulings: D336, D1**, the thirteenth review's one choice. **RESOLVED**
  by the repository owner on 2026-12-29 ("D1: A"), as recommended. It
  amends D334: a table past `isize::MAX` is refused when its bound is set,
  never reached as a panic. Marked **[D336]**. Its register text gives
  the 64-bit threshold as "about 2⁵⁶", which is `memo`'s; `depth`'s, past
  2⁵³, is the least (§S6).
- **Rulings: D337, D1**, the fourteenth review's one choice. **RESOLVED**
  by the repository owner on 2026-12-30 ("D1: A"), as recommended. It
  amends D336: the refusal also runs when a bound is used. Marked
  **[D337]**. Its register text says a word checks the bounds it reads;
  every word checks all four, a superset, so a word is refused for a
  bound it does not read exactly as the setter would have refused that
  bound (§S6).
- **Rulings: D338, D1**, the fifteenth review's one choice. **RESOLVED**
  by the repository owner on 2026-12-31 ("D1: A"), as recommended. It
  amends D336: a grammar too large for the target is refused, as a bound
  too large for it is. Marked **[D338]**. Its register text says the
  buffers grow with `try_reserve`; stable Rust cannot tell that call's
  `CapacityOverflow` from its `AllocError`, so the size is checked before
  each growth instead, which is D338's refusal and D334's abort (§S5).
- **Rulings: D339, D1**, the sixteenth review's one choice. **RESOLVED**
  by the repository owner on 2027-01-01 ("D1: A"), as recommended:
  `peg.check`'s answer is capped as D331 caps `expected`. Marked
  **[D339]**.
- Reference SHA: `reference/Bund` 21b40b0213a7,
  `reference/bund_language_parser` 80377728f45b,
  `reference/rust_multistackvm` 4605832678d4, `reference/rust_dynamic`
  ceb27c96fa10, `reference/bundcore` 3b0b8ba219a6 (`reference/PINNED.txt`).
- Third-party sources read: `pest`, `pest_derive`, `pest_generator` and
  `pest_meta` 2.9.4, the oracle's (`reference/Bund/Cargo.lock:7009-7010`,
  `:7021-7022`, `:7031-7032`, `:7044-7045`),
  fetched into `~/.cargo/registry` on 2026-12-22; and `fancy-regex` 0.14.0,
  which both locks hold.
- Supersedes: nothing. Grounded on `docs/research/10-strings-and-peg.md`.

## Summary

Bund can recognise text but cannot take it apart. Its string words answer
whether a pattern matches, the whole matches, or the pieces between them.
None gives a position, a substring, a captured group or a parse.

This RFC adds forty-two words, all Bund2's own, in four milestones, without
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
  (`textwrap.rs:29-36`, `cast_int` at `:57`);
- `string.distance.*` (`distance.rs:37-44`), `string.fuzzymatch`
  (`fuzzy_match.rs:28-35`), `string.wildcard` (`wildmatch.rs:27-34`) and
  `string.expressionmatch` (`textexpr_match.rs:27-34`).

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
(`reference/rust_dynamic/src/carcdr.rs:57-60`), which `at` refuses as `AT
returned: NO DATA` (`value_carcdr.rs:138-147`). Index 0 passes the guard
and panics the reference (F236; measured, exit 101). Measured,
`2 [ 10 20 30 ] at` is `20`, and `2 "hello" at` answers `hello`, the
STRING itself.

**The reference's own grammar** is `bund.pest`, 54 lines, built with `pest`
and `pest_derive` (`reference/bund_language_parser/Cargo.toml:15-16`) at
2.9.4 in the oracle's lock (`reference/Bund/Cargo.lock:7009-7010`,
`:7021-7022`). It
uses:

- ordered choice (`bund.pest:7-20`), sequence and repetition (`:22-33`);
- negative lookahead (`:25`, `:28`, `:45`, and `COMMENT`'s at `:54`);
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
parsing, each as `format!("{}\n", …)`:

- `reference/Bund/src/stdlib/helpers/eval.rs:8`;
- `reference/Bund/src/stdlib/functions/bund/bund_interpreter.rs:29`;
- `reference/Bund/src/stdlib/functions/debug_fun/debug_debug.rs:52`;
- `reference/bundcore/src/bundcore_eval.rs:8`.

The fifth, the parser crate's `compile`, does not
(`reference/bund_language_parser/src/compile.rs:14-15`), and no file in
`reference/Bund/src` calls it.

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
    `e ~ e*` (`:19`), in the default build: the rewrite is under
    `#[cfg(not(feature = "grammar-extras"))]` (`:18`), a feature the oracle
    does not enable. `e{n}` becomes `n` copies in a sequence (`:20-27`).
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
- **The stack.** 2.9.4 checks native stack headroom on entry to every
  non-silent rule and to the combinators. `state.rule` calls
  `inc_call_check_limit` (`pest-2.9.4/src/parser_state.rs:744`, defined at
  `:701-707`), and so do `sequence` (`:997`), `repeat` (`:1047`),
  `optional` (`:1090`), `lookahead` (`:1460`) and `atomic` (`:1535`).
  A choice is not a combinator: it compiles to a bare chain of `or_else`
  (`pest_generator-2.9.4/src/generator.rs:501-519`). That refuses when less
  than `REQUIRED_STACK_SPACE`, 64 KiB, remains (`parser_state.rs:145`,
  `:183-213`). The generator adds `check_stack_limit`
  (`parser_state.rs:709-717`), which checks the same headroom without
  counting a call (`:709`; its `enter(false)` at `:713`, against
  `enter(true)` at `:703`), to a silent rule whose body is a bare reference or a choice
  (`generator.rs:303-313`, used in the Silent arm at `:340-347`), since such
  a rule enters no combinator of its own. `WHITESPACE` and `COMMENT` are
  excepted by name (`generator.rs:309`), so `bund.pest:52`, a silent rule
  whose body is a choice, gets no check. Either way a checked rule fails the
  parse rather than overflowing.
- **Validation.** `validate_ast` runs four checks
  (`pest_meta-2.9.4/src/validator.rs:220-233`):
  - It refuses a `*`, `+` or `{n,}` of an expression that cannot fail
    or does not progress (`:511-550`, `:519-522`, `:532`). The bounded
    `{n}`, `{,m}` and `{n,m}` are not checked.
  - It refuses an alternative after one that cannot fail (`:555-590`,
    `:574`).
  - It refuses a `WHITESPACE` or `COMMENT` that cannot fail or does not
    progress (`:592-627`, `:599`, `:609`).
  - It refuses left recursion, as `rule a is left-recursive (a -> a);
    pest::pratt_parser might be useful in this case` (`:637-662`,
    `:656-657`; the test at `:1794`).

  A separate check, `rule <name> is undefined`, catches a reference to no
  rule (`:202-205`). The fifth check, `stack_loops` (`:230`), concerns
  `PUSH` and `POP`, which this RFC does not offer.

  The texts are `expression inside repetition cannot fail and will repeat
  infinitely` and `… is non-progressing and will repeat infinitely`
  (`:526`, `:536`), `expression cannot fail; following choices cannot be
  reached` (`:574`), and `<rule> cannot fail and will repeat infinitely` and
  `<rule> is non-progressing and will repeat infinitely` for `WHITESPACE`
  and `COMMENT` (`:603`, `:613`).

  - **Every analysis re-walks.** "Cannot fail" and "does not progress"
    carry only a `trace` of the rules on the current path, and keep no
    result per rule (`validator.rs:334-350`, `:430-438`). A rule reached
    by two paths is walked twice. A rule already on the trace answers
    `false` (`:373`, `:468`). The comment in "does not progress" says
    this happens only under left recursion (`:367-368`); the one in
    "cannot fail" says it is not known whether it can happen without
    (`:463-467`).
  - **It does happen only under left recursion.** Every reference either
    analysis follows is one the left-recursion search also follows:
    - A `Seq`'s right side is reached only after a left side that cannot
      fail (`:474-476`), or one that does not progress (`:375-377`). The
      search goes on past the left side in exactly those two cases
      (`:678-691`).
    - Both analyses enter the alternatives of a `Choice` (`:379-381`,
      `:477-478`), and the search enters every one (`:693-695`).
    - Each analysis enters the body of a repetition with a minimum, and
      of `+` (`:402-410`, `:491-500`). Only "cannot fail" also enters `&e`
      (`:501-502`). The search enters every body (`:696-705`).

    So a rule that comes back onto an analysis's trace lies on a cycle of
    references the search follows, which it reports as left recursion.
  - **Left recursion is searched from every rule** (`:714-720`), so a
    two-rule cycle is reported twice, once from each rule: `rule b is
    left-recursive (b -> a -> b)` and `rule a is left-recursive (a -> b ->
    a)` (the test at `:1810`, `:1817`).
- **The lister.** `optimize` runs, after the unroller, `lister::list`
  (`pest_meta-2.9.4/src/optimizer/mod.rs:41`), which turns `(r ~ rest)* ~
  r` into `r ~ (rest ~ r)*` when the two `r`s are equal
  (`optimizer/lister.rs:19-30`, the comment at `:24-25`). Under a greedy
  `*` the two are not equivalent. Measured on 2.9.4, `x = { ("a" ~ "b")* ~
  "a" }` on `ab` answers `Ok("a")`, where the written expression fails.
  - **Only where `r` ends the sequence.** The rotator first makes every
    sequence right-nested (`optimizer/rotator.rs:12-41`, the rotation at
    `:18-19`, run first at `mod.rs:36`). The lister then compares the
    first item inside the `*`'s sequence with the whole of what follows
    the `*` (`lister.rs:23`, `:26`). Measured, `z = { "c" ~
    ("a" ~ "b")* ~ "a" }` on `cab` answers `Ok("ca")`, rewritten; `y = {
    ("a" ~ "b")* ~ "a" ~ "b" }` on `ab` fails at `(1, 1)`, not
    rewritten.
  - **On a text the written form matches**, the two consume the same
    characters and make the same nodes.
  - **The rewrite only adds matches**, where the text ends in `r rest`
    with no `r` after it. The rewritten form then matches up to the last
    `r` and leaves `rest` to whatever follows. Measured, `outer = { SOI ~
    x ~ "b" ~ "c" ~ EOI }` accepts `abc`.
- **`NEWLINE`** is `"\n" | "\r\n" | "\r"`
  (`pest_generator-2.9.4/src/generator.rs:150-157`).
- **`LETTER` and `SYMBOL`** are `pest::unicode`'s tries
  (`pest-2.9.4/src/unicode/category.rs:788`, `:3299`), generated from
  **Unicode 18.0.0** (`:5`). `pest::unicode` is `#[doc(hidden)]`
  (`pest-2.9.4/src/lib.rs:375-376`).
- **Positions.** A pest `Position` is a byte offset, and `line_col`
  counts lines and columns from 1, the column in characters. `\r\n` is
  one line break, and a lone `\r` is a character of its line
  (`pest-2.9.4/src/position.rs:133-171`, tested at `:514-528`).
- **A parse error** names *rules*, not terminals, and its position is
  where those rules were attempted, not where a terminal failed.
  - **The rules.** `ParserState::rule` runs the rule's body, then, on
    failure, calls `track` (`parser_state.rs:781`, `:843`; `track` at
    `:918-958`). `track` records the rule at the farthest position at
    which a rule was attempted, `attempt_pos` (`:943-946`, `:955-956`),
    unless the rule's children added exactly one attempt there, which it
    keeps instead (`:933-936`). It runs for a rule that failed outside a
    negative lookahead (`:842-849`), and for one that succeeded inside one
    (`:797-806`); at an equal position it
    first truncates what the rule's children recorded, back to the index
    taken when the rule was entered (`:938-941`, `:750-755`), so the
    outermost failing rule at that position is the one named. The richer `parse_attempts` path runs only
    when `ERROR_DETAIL` is set, which it is not by default (`:123`, read
    into `parse_attempts.enabled` at `:375`; used at `:836`, `:850`).
  - **Atomic rules.** `track` returns at once while the state is atomic
    (`:926-928`). An atomic rule restores its caller's atomicity before it
    returns (`:1549-1561`), so an atomic rule called from a non-atomic
    place **is** recorded. Only the rules entered inside an atomic body are
    not.
  - **The position** is `attempt_pos` (`:614`, `:620`), which only `track`
    moves (its one assignment after the initialiser, `:946`). So it is the start of the farthest rule attempted outside an
    atomic body. Measured on 2.9.4: `kw = { SOI ~ ("a" ~ "b" ~ "c") }` on
    `abx` fails at `(1, 1)`, and `sw = { SOI ~ st ~ EOI }` with `st = @{
    "\"" ~ ASCII_ALPHA* ~ "\"" }` on `"abc` at `(1, 1)`.
  - pest's `EOI` is itself a rule and makes a node
    (`pest_generator-2.9.4/src/generator.rs:110-111`).

  Measured, `1<U+00A0>2` on line 2 gives `--> 2:2` and `expected EOI,
  integer, float, string, literal, atom, stack, name, ptr, command, lambda,
  list, or ctx`. Most of those are `@{` rules (`bund.pest:22-30`), called
  from `value`, which is silent and not atomic (`:7-20`).

**Nothing else.** No word takes a substring, finds an index, replaces,
trims, pads, reverses or joins, or converts a character to a code point
(research 10 §2). A grep of `reference/` `.rs` files finds none of this
RFC's forty-two names quoted.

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
  `filter_map(|m| m.ok())` and `filter_map(|p| p.ok())`
  (`library_string.rs`, `regex_matches` and `regex_split`) over an iterator that returns the same error forever.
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
  group expands to nothing, as its doc states
  (`fancy-regex-0.14.0/src/lib.rs:1294-1314`); `Expander::append_expansion`
  writes the expansion (`fancy-regex-0.14.0/src/expand.rs:144`).
- **`replacen` panics on an error**; `try_replacen` returns it
  (`fancy-regex-0.14.0/src/lib.rs:1062-1084`).
- A pattern that the analysis does not mark `hard` is delegated to the
  `regex` crate (`fancy-regex-0.14.0/src/lib.rs:657-659`), whose `is_match`
  cannot fail (`:710-712`, the `Wrap` arm). Only a hard pattern can reach
  the backtrack limit. `hard` is set by a backreference, a lookaround, an
  atomic group, `\K`, `\G`, a conditional, and a word-boundary assertion
  (`fancy-regex-0.14.0/src/analyze.rs:79-185`; `Assertion::is_hard`,
  `lib.rs:1573-1580`).

## Design

### S1. What this RFC adds, and the rules it keeps

**Forty-two words, all Bund2's own** (D72): twenty-seven in M1, five in M2,
nine in M3 and one in M4. None of their names is in `bund2 words` (1447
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
  do. M1's operand names are listed in §S3. M2's are `the text`, `the
  pattern`, `the replacement` and `the lambda`; M3's `the text`, `the
  start rule`, `the grammar` and, for the bound words, `the bound`; M4's
  `the tree` and `the actions`.
- **The order of its refusals.** The depth check comes first, then each
  operand's kind, top first, then the word's own checks in the order its
  section gives them. The first that fails is the one reported. For
  `peg.parse`, `peg.try` and `peg.match` that order is the bounds'
  formulas **[D337]**, the `input` bound, the grammar's check, whose
  refusals include a grammar too large for the target **[D338]**, the
  start rule, then the parse (§S6). For `peg.check` it is the bounds'
  formulas, then the check; for `peg.walk`, the bounds' formulas, then
  the walk (§S7).
- **A refusal after the depth check has spent the operands**, as the
  reference's words do and as `pattern_match`'s comment records **[P15]**.
  That includes a bound refusal (§S6).
- **It never panics** (D37). Every new word whose answer can take more
  memory than its operands, `string.replace`, `string.replace.n`,
  `string.join`, `string.split`, `string.chars`, `string.regex.find_all`,
  `string.regex.replace` and `string.regex.replace.with`, reserves its
  answer before it writes to it, as `*` does
  (`crates/bund2-stdlib/src/math.rs`, `repeat`). A size known in advance,
  in bytes for a STRING and in values for a LIST, is computed with checked
  arithmetic; an answer that grows match by match keeps a running total
  of the same kind, piece by piece. Each size is compared with a limit,
  `isize::MAX` in shipped code and a smaller value a unit test sets, which
  is criterion 11's seam, and only then reserved, with
  `try_reserve_exact`, or `try_reserve` for a piece. A size that overflows
  or passes the limit, or a reservation that fails, is refused as `the
  result cannot be held` (§S3). The pads reserve alike and keep their
  own report, `the width <w> cannot be held` (§S3), as `*` keeps its.
  The other new words answer no more than their operands hold,
  `string.regex.captures`, `string.slice`, `string.reverse` and the trims
  among them, and reserve nothing apart.
- **A string word's refusal depends on the machine.** A reservation fails
  when its size passes the target's limit, which is the same on every
  machine of the target, or when the allocator cannot give it, which is
  not. The string words refuse both, as `*` and the pads already do,
  since a string word has no bound a program could lower instead. The
  engine's tables have five, so the engine refuses only what D336 and
  D338 compute from the pointer width, and an allocation it cannot make
  aborts (D332, D334, §S6). On a system that overcommits memory a
  reservation can succeed and the process end later, when the memory is
  touched; no word can refuse that.
- **`string.regex.replace` does not go through `try_replacen`**
  (`fancy-regex-0.14.0/src/lib.rs:1084-1142`), which grows its answer
  with bare `push_str` (`fancy-regex-0.14.0/src/lib.rs:1104-1116`,
  `lib.rs:1126-1140`) and so panics or aborts past the limit. It takes
  `try_replacen`'s two paths itself, since they differ after an empty
  match:
  - When `r` holds no `$`, `try_replacen` walks `find_iter` and pushes
    `r` as it is (`lib.rs:1099-1117`; `no_expansion`,
    `fancy-regex-0.14.0/src/replacer.rs:124-131`), and so does the word.
  - Otherwise `try_replacen` walks `captures_iter` (`lib.rs:1122-1141`),
    and so does the word, expanding `r` with `Expander::write_expansion`
    (`fancy-regex-0.14.0/src/expand.rs:158-184`). `Captures::expand`
    (`lib.rs:1314-1316`) reaches it through `append_expansion`
    (`expand.rs:144-152`). It exists under fancy-regex's `std` feature
    (`expand.rs:157`), a default feature, which Bund2's
    `fancy-regex = "0.14"` keeps (`crates/bund2-stdlib/Cargo.toml`, its
    `fancy-regex` line).
  - The word's writer reserves each piece and, when it cannot, answers an
    `io::Error` of kind `Other`, never `Interrupted`, which `write_all`
    retries (rustc 1.95.0's `library/std/src/io/mod.rs:1875-1887`);
    `write_expansion` returns that error. The bytes become the answer
    through `String::from_utf8`, whose error, impossible since every
    piece is a `&str`, is an `Error::internal` (D37).

  So its answer is `try_replacen`'s on both paths. The paths differ:
  `find_iter` passes `OPTION_SKIPPED_EMPTY_MATCH` once past an empty
  match (`lib.rs:289-297`), and `CaptureMatches` runs with no flags
  (`lib.rs:360`, `lib.rs:912`), a flag `\G` tests
  (`fancy-regex-0.14.0/src/vm.rs:697-699`). So `\G` against `b` answers
  `Xb` with `r` `X`, and `XbX` with `r` `${0}X`, as `try_replacen` does.
  `string.regex.find_all` walks `find_iter`, as the first path does.
  `string.regex.replace.with` does not use
  `try_replacen` either: a `fancy_regex` `Replacer` cannot
  return an error, since the trait's `replace_append` returns `()`
  (`fancy-regex-0.14.0/src/replacer.rs:20`, in the trait at `:12`), so it could not carry a lambda's refusal or P16's and
  P23's checks. It walks `captures_iter`, whose items are each a `Result`
  (`lib.rs:833`, `:350-351`), and builds the answer itself, stopping at the
  first error (§S4).
- **It is ungated.** `--noio`, `--noeval` and `--noexec` leave every new
  word registered and working. `peg.walk` and `string.regex.replace.with`
  run lambdas the program passes, as `filter` does; neither evaluates text.
- **Platforms.** RFC-0025 §S1's rule is that a word is unit-tested on
  Linux in CI and on macOS by the owner, and its doc comment says which
  (`RFC-0025-os-shell.md:515-516`). Here the tests run in CI, and each doc
  comment says "Linux, in CI; reads nothing from the system". No word reads
  the system, so its answers cannot differ between the two.
- **Names** **[P21]**. A dot separates a family from its variants
  (`string.pad.left`, `string.replace.n`, `string.trim.start`), as in
  `string.wrap.english` and `string.distance.*`. An underscore joins the
  words of one part (`char.from_code`, `char.is_alpha`,
  `string.regex.find_all`), as in `convert.to_int` and `clear_stacks`.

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
  line's start. These are pest's rules (`pest-2.9.4/src/position.rs:133-171`):
  in `"c\r\nd"`, `\n` is at line 1, column 3, and `d` at line 2, column
  1.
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
| `string.trim.start`, `string.trim.end` | `s` → 1 | One side only **[P21]**. |
| `string.pad.left`, `string.pad.right` | `s w c` → 1 | Padded to `w` characters with `c`, which must be one character. A text already `w` or longer is unchanged, never cut. |
| `string.reverse` | `s` → 1 | Its scalar values reversed (§S2). |
| `string.join` | `l t` → 1 | A LIST's items joined by `t`. Every item must be a STRING **[P4]**: `the item at <n> is <kind>, not a STRING`, with `n` counted from 1, as `at` counts. |
| `string.split` | `s t` → 1 | A LIST of the pieces between each `t`, a literal, empty pieces kept, as `string.regex.split` keeps them (measured: `"," ",a,,b," string.regex.split` answers five pieces, three empty, on both engines). An empty `t` is refused, with a pointer to `string.chars`. |
| `string.chars` | `s` → 1 | A LIST of one-character STRINGs. |
| `char.code` | `c` → 1 | The scalar value of a one-character STRING. Any other length is refused. |
| `char.from_code` | `n` → 1 | The one-character STRING. A negative value, a surrogate, or a value past U+10FFFF is refused: `<n> is not a Unicode scalar value`. |
| `char.is_alpha`, `.is_digit`, `.is_space`, `.is_upper`, `.is_lower`, `.is_alnum`, `.is_punct` | `c` → 1 | A BOOL, for a one-character STRING. Any other length is refused **[P5]**. |

**The refusal texts.** Each follows `<NAME> returns: ` (§S1). An operand of
the wrong kind is refused as §S1 says, naming the operand as the tables
name it: `the text`, `the index`, `the start`, `the count`, `the needle`,
`the replacement`, `the width`, `the pad`, `the list`, `the separator`,
`the character` and `the code`.

| Refusal | Words | Text |
|---|---|---|
| An index outside the text | `string.at` | `the index <i> is outside the text's <len> characters` |
| A start outside the text | `string.slice` | `the start <i> is outside the text's <len> characters` |
| A negative count | `string.slice`, `string.replace.n` | `the count <n> is negative` |
| An empty needle | `string.count`, `string.replace`, `string.replace.n` | `the needle is empty` |
| An empty separator | `string.split` | `the separator is empty; string.chars splits a text into characters` |
| A pad of another length | `string.pad.left`, `string.pad.right` | `the pad is <k> characters, not one` |
| A padded text that cannot be held | `string.pad.left`, `string.pad.right` | `the width <w> cannot be held` |
| An answer that cannot be held | `string.replace`, `string.replace.n`, `string.join`, `string.split`, `string.chars`, and §S4's `string.regex.find_all`, `string.regex.replace` and `string.regex.replace.with` | `the result cannot be held` (§S1) |
| A character of another length | `char.code`, `char.is_*` | `the character is <k> characters, not one` |
| A LIST item not a STRING | `string.join` | `the item at <n> is <kind>, not a STRING` |
| Not a scalar value | `char.from_code` | `<n> is not a Unicode scalar value` |

`string.replace.n` refuses an empty needle as `string.replace` does. A
width of 0 or less leaves a text unchanged, as any width the text already
reaches does. A width whose padded text cannot be allocated is refused,
not aborted on (D37), as `*` refuses a repetition it cannot hold: its size
is computed with a checked multiplication and reserved with
`try_reserve_exact` first (`crates/bund2-stdlib/src/math.rs`, `repeat`).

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

**Two Unicode versions.** The class words use `std`'s properties, so their
Unicode version is the toolchain's. The grammar's `LETTER` and `SYMBOL`
are fixed at pest 2.9.4's, Unicode 18.0.0 (§S5), because a name must parse
as it does on the oracle. A character assigned between the two versions
can be a `LETTER` and not `char.is_alpha`, or the reverse. `char.is_alpha`'s
doc comment says so.

**`UNVARIED`.** `string.slice`, `string.replace`, `string.replace.n` and the
two pads take three or four operands, so each enters `UNVARIED` in sorted
order (`crates/bund2-stdlib/src/lib.rs`, `UNVARIED`).

The audit's comments give, for each RFC's entries, what the operands the
palette does not vary are, and how each is refused, so that none is a
stack's name (the comments above `UNVARIED`). This RFC's comment, under
"RFC-0027 §S3, §S4, §S6", says:

- `string.slice`'s deepest operand is `n`, a count refused when negative;
- `string.replace`'s is `r`, a replacement STRING, and `string.replace.n`'s
  are `r` and `n`, a count refused when negative;
- `string.pad.left`'s and `.right`'s is `c`, a pad refused unless one
  character;
- `string.regex.replace`'s is `r`, a replacement STRING expanded as §S4
  says;
- `peg.parse`'s, `peg.try`'s and `peg.match`'s is `g`, a grammar refused
  unless it passes §S5's check.

None has a `.` form (§S1).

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
| `string.regex.captures` | `s p` → 1 | The first match's captures MAP, or an **empty MAP** when nothing matches, as `string.grok` answers no match: its MAP is made empty (`grok.rs:43`), no match leaves it so (`:55-57`), and it is pushed (`:64`). |
| `string.regex.find` | `s p` → 1 | The first match's span MAP, or an empty MAP. |
| `string.regex.find_all` | `s p` → 1 | A LIST of every match's span MAP, the matches `find_iter` finds (§S1). |
| `string.regex.replace` | `s p r` → 1 | Every match replaced by `r`, expanded as `Captures::expand` reads it, since a `&str` replacer calls `expand` (`fancy-regex-0.14.0/src/replacer.rs:74-76`): `$1`, `$name`, `${1}`, `$$` (`fancy-regex-0.14.0/src/lib.rs:1294-1314`). The matches are those `try_replacen` finds, `find_iter`'s when `r` holds no `$` and `captures_iter`'s when it does (§S1). |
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
    hang in Bund2 **[D318]** (F235).
  - Every word that iterates matches stops at the first error, so none
    loops: `.matches`, `.split`, `find_all`, `replace` and `replace.with`.
- **The cache** **[Q6, P8]**. Every regex word takes its compiled pattern
  from one cache of at most 64 entries, keyed by the pattern's text, with
  the least recently used entry evicted. That covers the new words, the
  existing words, and their `.` forms (`library_string.rs` and `singles.rs`,
  `pattern_match`). The cache changes no answer and no error text. A
  pattern that fails to compile is not cached.
- **Where it lives** **[P22]**. Each thread has its own cache, a
  `thread_local!` in `bund2-stdlib`, so the `bund2_api::Vm` trait is
  unchanged.
  - **This is not `Vm::rng`'s reasoning, but its opposite case.** That
    generator is one per VM "rather than one per thread", because a shared
    one "would let `rng.seed` in one change the other's draws"; the
    generator per thread is only the fallback for a `Vm` that keeps none
    (`crates/bund2-api/src/lib.rs`, `Vm::rng`'s doc comment). Sharing is
    safe exactly when it cannot be observed. A generator's state is
    observable. A cache's is not: every answer and every refusal equals an
    uncached compile's or check's, the grammar cache's depth included
    (§S6). So the caches can be shared where the generator could not.
  - A VM spawned by RFC-0007's host runs on its own thread
    (`RFC-0007-concurrency-and-the-two-buses.md:124`), so it starts
    with an empty cache, no lock is taken, and nothing is shared between
    threads.
  - Two VMs an embedder runs on one thread share it. The cache changes no
    answer, so they cannot observe each other through it.
  - It is not part of `os::Context`, which a spawned VM inherits.
- **No cache is borrowed while a lambda runs.** The cache holds each
  compiled pattern as an `Rc<Regex>`, and a word clones the `Rc` out, so a
  `replace.with` lambda that calls another regex word, or `peg.parse`,
  finds the cache free. Cloning the `Regex` itself would copy its compiled
  program (`fancy-regex-0.14.0/src/lib.rs:223-241`: the derived `Clone` of
  `Regex` and of `RegexImpl`, whose `Fancy` arm holds a `Prog`).
- **Reaching it never panics.** Each cache is a `thread_local!` reached
  with `LocalKey::try_with`. While the thread's locals are being destroyed
  it answers an error, and the word then compiles or checks without the
  cache, so the answer is the same (D37).
- **Its memory.** At most 64 patterns, of any length, stay alive on a
  thread after the program that compiled them has dropped them. The cache
  bounds their number, not their size.
- **`replace.with`** walks the matches with `captures_iter` (§S1). For each
  match it runs the lambda, applies P16's check and the STRING check, and
  appends the unmatched text before the match and then the answer. After
  the last match it appends the rest of the subject, from that match's end
  to the text's end. A match error, a lambda's failure or a refused answer
  stops it at once.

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

- A test in `bund2-syntax`, which gains `pest = "=2.9.4"` as a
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
    where pest skips it. In particular `rep e 0 m` is `m` copies of `opt e`
    (`unroller.rs:42-49` for `{,m}`, and `:50-63` for `{n,m}`, which is
    how `{0,m}` parses: `repeat_max` is `{,m}` and `repeat_min_max`
    `{n,m}`, `pest_meta-2.9.4/src/grammar.pest:140`, `:143`, and the latter
    becomes `RepMinMax`, `pest_meta-2.9.4/src/parser.rs:598-642`), so an `e` that matches nothing still makes its
    nodes `m` times, as pest's does.
  - **A bounded `rep` stops at a fixed point.** The engine does not build
    the copies. It counts them, and stops early after copy `k` once copy
    `k` consumed nothing **and left no node in the result**, and either no
    skip can run, because the state is atomic or the grammar defines
    neither `WHITESPACE` nor `COMMENT`, or `k ≥ 2` and the skip before
    copy `k` consumed nothing too. That holds for the `n` mandatory copies
    of `e` and for the `opt e` copies after them alike.
    - **Why the first copy is not enough.** No skip runs before copy 1,
      since the skip runs only between items, but one runs after it. So
      with `WHITESPACE` `[ "chars" " " ]`, an empty copy 1 of `[ "opt" "x"
      ]` on `" x"` is followed by a skip over the space and a copy 2 that
      matches `x`. pest accepts `" x"` with `"x"{0,3}` and `("x"?){2}`
      (measured on 2.9.4), and so does this rule.
    - **Why stopping is safe.** Every later copy then starts at the same
      position in the same state, after a skip that consumes nothing, so
      it does the same: a mandatory copy succeeds again, and an optional
      one matches nothing again. Stopping
      changes neither the match, the tree nor `expected`, since a later
      copy would add the same failures at the same positions to the same
      frame, and a shown form appears once (§S6).
    - **"Leaves no node in the result"** means the copy's successful match
      added no node to the tree being built. Nodes it created and then
      abandoned, on an alternative that failed, do not count here, though
      they count against `nodes` (§S6) **[D325]**. So `k = "a"` and `[ "rep"
      [ "opt" [ "seq" [ "ref" "k" ] "z" ] ] 0 9223372036854775807 ]` stop
      after one copy on `a`.
    - A copy that leaves a node is never skipped. Its nodes count against
      `nodes`, which bounds the work.

    So `[ "rep" [ "opt" "x" ] 0 9223372036854775807 ]` costs one copy more
    than the `x`s it matches, and `[ "rep" [ "opt" "x" ]
    9223372036854775807 9223372036854775807 ]` and `[ "rep" "" N N ]` cost
    one copy each where no skip can run. Where one can, they cost two at a
    position the skip cannot advance, and one more for each skip that
    consumed something: `[ "rep" "" N N ]` on two spaces, with
    `WHITESPACE` `[ "chars" " " ]`, runs three, since the skip before copy
    2 consumes both.
- **A grammar means what it says** **[D323]**. pest's lister rewrites `(r
  ~ rest)* ~ r`, where `r` ends a sequence, into `r ~ (rest ~ r)*`
  (§"Current behaviour"). This engine does not: `[ "seq" [ "star" [ "seq"
  r rest ] ] r ]` is run as written. On a text both forms match, the two
  agree; the rewritten form also matches a text that ends in `r rest`. A
  grammar that wants pest's meaning writes the rewritten form, and §S8's
  grammars do. The later pest-text front end (§S10) applies the rewrite
  as it translates, so pest text keeps pest's meaning.
- **`atomic`** records the rule's node, when its caller is not atomic,
  and nothing inside it, and suspends
  skipping in everything it calls. A plain rule inherits its caller's
  state. Inside an `atomic` body no rule records a node, an `atomic` one
  included, as pest's `rule` records a token only when its caller is not
  atomic (`pest-2.9.4/src/parser_state.rs:757`), and an atomic rule is
  `state.rule(…, state.atomic(Atomic, …))`
  (`pest_generator-2.9.4/src/generator.rs:348-357`).
- **`silent`** records no node. Its children become its parent's.
- **The start rule always makes the root node**, silent or not, so a parse
  answers one tree **[P11]**. pest makes no node for a silent start rule,
  since its silent arm calls no `state.rule`
  (`pest_generator-2.9.4/src/generator.rs:340-347`), and the derived
  `parse` wraps the start rule in nothing: it is `::pest::state(input,
  |state| { match rule { #patterns } })` (`generator.rs:86-90`), with
  `patterns` from `generate_patterns` (`generator.rs:45`), each of
  whose arms is `Rule::#rule => rules::#rule(state)`
  (`generator.rs:278-288`, `EOI`'s at `:290-293`). A start rule such as
  `json = _{ SOI ~ value ~ EOI }` therefore answers its children with no
  root; the difference is listed in §S10. A `silent` start rule's root is
  a node written like any other, spanning the match, with the splice's
  entries as its children, or none when the rule left nothing. At the end
  of a parse with a `silent` start rule the order is: the start rule's
  memo entry, counted against `memo` as the top call returns; then, in
  `peg.parse` and `peg.try`, the end-of-text check **[P12]**, so a prefix
  fails with `end of input` and makes no root; then the root, counted
  against `nodes`. So a matched parse is refused at `nodes` when that one
  node would pass the bound, and a `silent` start rule whose finish would
  pass both bounds is refused at `memo`. `peg.match` answers no tree and
  makes no `silent` start rule's root, so it does not count one. A plain
  start rule's root is its own node, so its order is: its node, counted
  against `nodes`, then its memo entry, then the end-of-text check, and
  no root besides. The node is written and counted as the rule
  returns, before its memo entry, as every rule's node is counted before
  its entry (§S6); so a plain start rule's prefix whose node
  would pass `nodes` is refused at `nodes`, in `peg.try` as in
  `peg.parse`, where a `silent` one fails with `end of input`.
- **`WHITESPACE` and `COMMENT` are atomic** themselves, as pest makes them
  (`generator.rs:316-323`). The skip runs them as rules (pest's skip
  calls `super::visible::WHITESPACE(state)` and `COMMENT`,
  `generator.rs:393`, `:401`, `:411-416`), so each match makes a node
  unless the rule is `silent`, as pest's do: a plain rule records through
  `state.rule` (`:331-339`), and a silent one does not (`:340-347`). With
  `WHITESPACE = { " " }` and `e = { "x"? }`, `e{0,3}` on `" x"` gives `e`
  at 0..0, `WHITESPACE` at 0..1, `e` at 1..2 and `e` at 2..2 (measured on
  2.9.4). A grammar that wants no such node writes them `silent`.

**Checking** (`peg.check`, and before every parse) refuses the problems
below. Each problem is one STRING. `<r>` is the rule the problem is in, and
quoted names are written in double quotes. The semantic texts are pest's
(§"Current behaviour"), with the rule named in front where pest names it
by a source span.

| Problem | Text |
|---|---|
| An empty LIST | `rule <r>: an expression is an empty LIST` |
| A LIST whose head is not a STRING | `rule <r>: an operator is <kind>, not a STRING` |
| An unknown operator | `rule <r>: unknown operator "<op>"` |
| A wrong count of operands | `rule <r>: "<op>" takes <n> operands, not <k>`, with `1 operand` for one, or for `seq` and `choice` `rule <r>: "<op>" takes at least one operand` |
| A `ref` to no rule | `rule <x> is undefined (referred to by <r>)`, pest's text (`validator.rs:205`) with the referrer |
| `atomic` or `silent` not outermost | `rule <r>: "<op>" is allowed only as a rule's whole expression` |
| A `ref`, `class`, `range` or `chars` operand not a STRING | `rule <r>: the "<op>" operand is <kind>, not a STRING` |
| An unknown class | `rule <r>: unknown class "<name>"` |
| A `range` bound not one character | `rule <r>: the range bound "<b>" is not one character` |
| A `range` whose start comes after its end | `rule <r>: the range "<a>".."<b>" is empty` |
| An empty `chars` | `rule <r>: "chars" is empty` |
| A `rep` bound not an INTEGER | `rule <r>: the "rep" minimum is <kind>, not an INTEGER`, or `maximum` |
| A bad `rep` `min` | `rule <r>: the "rep" minimum <v> is not an INTEGER of 0 or more` |
| A bad `rep` `max` | `rule <r>: the "rep" maximum <v> is neither -1 nor an INTEGER of at least <min>` |
| An expression not a STRING or a LIST | `rule <r>: an expression is <kind>, not a STRING or a LIST` |
| A repetition over what cannot fail | `rule <r>: expression inside repetition cannot fail and will repeat infinitely` (`validator.rs:526`) |
| A repetition over what does not progress | `rule <r>: expression inside repetition is non-progressing and will repeat infinitely` (`:536`) |
| An alternative after one that cannot fail | `rule <r>: expression cannot fail; following choices cannot be reached` (`:574`) |
| A `WHITESPACE` or `COMMENT` that cannot fail | `<r> cannot fail and will repeat infinitely` (`:603`) |
| A `WHITESPACE` or `COMMENT` that does not progress | `<r> is non-progressing and will repeat infinitely` (`:613`) |
| Left recursion **[Q5]** | `rule <r> is left-recursive (<r> -> … -> <r>)`, pest's text (`:656-657`) without the clause after its semicolon, which names a pest API |

`<kind>` is the value's type name, as §S1's operand refusals give it.

**Every shown name is cut** **[P29]**. A rule's name, an operator, a class
name, a range bound and a `chars` operand, wherever a problem or a refusal
in §S5, §S6 or §S7 shows one, is cut at 32 characters and marked `…`, as a
failed `not`'s text is (§S6), counting before quoting. Cut at 32
characters means 32 in all, the mark included: a longer string shows its
first 31 characters, then `…`, as `bund2-value`'s `truncate` cuts one
(`crates/bund2-value/src/lib.rs`, `truncate`). So no problem and no
refusal grows with the grammar's strings, as D36 asks of a diagnostic, and
an error shows at most 16 forms (§S6) **[D331]**. pest shows them whole
(`validator.rs:205`, `format!("rule {name} is undefined")`, and `:656-659`,
the span's text and the whole chain); §S10 lists it.

- **What is checked where.** A repetition is a `star`, a `plus`, or a `rep`
  with `max` −1. The bounded `rep` is not checked, as pest does not check
  `{n,m}` (`validator.rs:519-521`); §S5's fixed point stops it. A
  `WHITESPACE` or `COMMENT` that cannot fail or does not progress would make
  the skip, which is a `star` (§S6), loop forever, so the check refuses it,
  as pest refuses such a rule (`validator.rs:599`, `:609`).
- **One problem per repetition.** A repetition over what cannot fail is
  reported as that, and only otherwise as one that does not progress, as
  pest's `if … else if` does (`validator.rs:519-536`). So `[ "star" [ "opt"
  "x" ] ]` gives one string, the first.
- **Each form's two answers** are pest's for the expression it stands for
  (`pest_meta-2.9.4/src/validator.rs`, `is_non_progressing` and
  `is_non_failing`):

  | Form | Does not progress | Cannot fail |
  |---|---|---|
  | a STRING | when empty (`:340`) | when empty (`:436`) |
  | `seq` | every item does not (`:375-377`) | every item cannot (`:474-476`) |
  | `choice` | some alternative does not (`:379-381`) | some alternative cannot (`:477-479`) |
  | `star`, `opt` | yes (`:389`) | yes (`:471-472`) |
  | `plus` | its body's answer (`:410`) | its body's answer (`:500`) |
  | `rep` | `min` 0, or its body's answer (`:402-405`, pest's `RepMinMax`, which `e{0,n}` parses to, `pest_meta-2.9.4/src/parser.rs:642`; `e{,n}`, pest's `RepMax`, `parser.rs:594`, answers the same, `validator.rs:389`) | `min` 0, or its body's answer (`:491-494`; `RepMax` at `:473`) |
  | `and` | yes (`:388`) | its body's answer (`:501-502`) |
  | `not` | yes (`:388`) | no (`:499`) |
  | `ref` | the rule's answer (`:346-352`) | the rule's answer (`:438-444`) |
  | `range` | no (`:392`) | no (`:482`) |
  | `chars` | no: a choice of non-empty literals (`:340`, `:379-381`) | no (`:436`, `:477-479`) |
  | `class` `SOI`, `EOI` | yes (`:342-344`) | no (`:456-460`) |
  | any other `class` | no (`:364`, `:373`) | no (`:456-460`) |
  | `atomic`, `silent` | its body's answer, as pest's `Ident` reaches a modified rule's body whatever its type (`:346-352`) | its body's answer (`:438-444`) |

  A `chars` is a choice of one-character literals, none empty, since an
  empty `chars` is a shape problem. So `[
  "star" [ "class" "EOI" ] ]` is refused as non-progressing, as pest
  refuses `EOI*`.
- **Shape first.** The rows above the repetition row are shape problems,
  found by one walk over every rule. If there is any, the analyses below
  do not run, and `peg.check` answers the shape problems alone. pest
  likewise stops at an undefined rule before it validates the rest
  (`pest_meta-2.9.4/src/lib.rs:79-80`: `validate_pairs` returns with `?`
  before `consume_rules` runs `validate_ast`, `parser.rs:213-215`). The
  path `pest_derive` takes has the same order
  (`pest_generator-2.9.4/src/lib.rs:111-113`). `validate_pairs` also
  refuses pest's keywords and a rule defined twice (`validator.rs:107-108`),
  which a MAP's keys cannot express. So
  `peg.parse`'s first problem is a structural one whenever one exists,
  even though code-point order puts `WHITESPACE …` and `COMMENT …` before
  every `rule …`.
- **A rule's name needs no check.** It is always a STRING, since a Bund
  MAP's keys are (`bund2-value`'s `Map` variant holds a `BTreeMap<String,
  BundValue>`).
- **Left recursion is reported per rule**, as pest reports it: each rule
  whose own search returns to it gives one string. So a two-rule cycle
  gives two, `rule a is left-recursive (a -> b -> a)` and `rule b is
  left-recursive (b -> a -> b)`, as pest's test shows (`validator.rs:1810`,
  `:1817`). A rule's search is depth-first and follows the references
  pest's follows, in the order its expression holds them: into every
  alternative, repetition, option and lookahead, and in a `seq` past an
  item only when that item cannot fail or does not progress
  (`validator.rs:678-705`). It enters each rule at most once. pest's
  search blocks only the rules on its current path (`if
  !trace.contains(&other)`, with the push and pop, `validator.rs:666-670`),
  so it may re-enter a rule by another path, and the chain the two name
  can differ; §S10 lists it **[P27]**.
  - **Only from rules on a cycle.** pest's search reports a rule only when
    it comes back to the rule it started from (`trace[0] == other`,
    `validator.rs:645`), and it follows every simple path from the rule
    (`:666-670`). So a rule reports exactly when it lies on a cycle of
    first-position references. The check first finds the strongly
    connected components of that graph, iteratively, and runs a rule's
    search only when its component has a cycle, more than one rule or a
    reference to itself. The search from such a rule stays inside its
    component, since nothing outside it leads back.
  - **Over the compiled graph.** Both run over the compiled form (below),
    whose vertices are the rules and the distinct compiled expressions.
    Its first-position edges go from a rule to its expression, from a
    `ref` to its rule, and from an expression to the operands the search
    follows: every alternative, the body of a repetition, an option or a
    lookahead, and a `seq`'s items up to the first that can fail and
    progresses. A cycle among rules is a cycle of this graph, since a Bund
    value cannot hold itself. The components pass enters each vertex once,
    so it is linear in the grammar's distinct values and their places
    (below), however often an expression is shared.
  - **A search re-walks only what it has not finished.** A search enters
    each rule at most once **[P27]**. Within a search, a compiled
    expression it has already walked to the end is not walked again: that
    walk examined every `ref` the expression reaches without entering a
    rule, none of them was the start, and every rule it reached is now
    entered, so a second walk would find nothing. An expression still being
    walked, on the search's own path, is walked again from its start, as
    an unshared copy would be, so a shared grammar names the same chain as
    the same grammar unshared.
  - **Its time** **[P28]**. Every vertex a search or the components pass
    enters, and every edge either examines, counts one step against
    `peg.bound.steps` (§S6), as every expression the shape walk and the
    analyses visit does. A search over an unshared component costs at most
    its vertices and edges, and the searches together cost at most the
    cyclic rules × that. A cycle of `N` bare `ref` rules costs about 4`N`², so a cycle
    of 30 000 rules is refused at `steps`. Re-walking an expression on the
    path can cost more: one `choice` of `N` `ref`s, shared as the whole
    expression of all `N` rules, examines about `N`³ / 6 edges, each
    counted, so 2 000 such rules are refused at `steps` and a program can
    catch it (D39).
  - **Its answer.** A chain names the rules from `<r>` back to `<r>`, so a
    cycle of `N` rules names `N + 1`. A chain of more than 32 names, from a
    cycle of 32 rules or more, is shown as its first 31 names, then ` -> …
    -> <r>`: a cycle of 40 rules from `r0` shows `r0 -> r1 -> ` and so on
    to `r30`, then ` -> … -> r0`. So each string shows at most 32 names,
    and the answer grows with the rules, not their square **[P28,
    D332]**. A cycle of `N` rules gives `N` strings, as pest does, of
    which `peg.check` answers the first 16 and `"…"` when `N` is more
    **[D339]**: its
    search runs from every rule (`validator.rs:714-720`), each giving at
    most one string (`:717`), and exactly the rules on a cycle report
    (`:645`, `:666-670`, "Only from rules on a cycle" above).
  - **The stacks' depth.** The components pass and each search are
    depth-first walks whose heap stacks hold the vertices on their path,
    and each counts them against `peg.bound.depth` like the check's other
    stacks. The components pass, as Tarjan's algorithm does, keeps a
    second stack besides its path, of the vertices visited and not yet
    placed in a component, which holds no path and at most the compiled
    grammar's vertices. A grammar whose path of first-position references, through
    rules and expressions, is longer than the bound, 65 536 by default, is
    refused at `depth` however shallow each rule is, whether or not the
    path closes a cycle. A bare `ref` rule puts two vertices on the path,
    the rule and its `ref`.
- **The analyses are a least fixed point, per compiled expression.**
  pest's re-walk a rule on every path that reaches it (§"Current
  behaviour"), which is exponential in a grammar that references a rule
  twice in each of forty rules. This check keeps, for every rule and every
  compiled expression, one answer for "cannot fail" and one for "does not
  progress", and from them the first-position edges the search above
  follows.
  - **From `false`.** Every rule's two answers start `false`, which is
    what pest's trace cut answers (`validator.rs:373`, `:468`). Both
    analyses are monotone, built from `and`, `or` and constants with no
    negation (`:340`, `:342-344`, `:375-410`, `:436`, `:471-502`), so an
    answer changes at most once, from `false` to `true`, and the result
    is the least fixed point.
  - **Over compiled expressions.** Each analysis keeps an answer for every
    vertex of the compiled graph, rule and expression alike, not only for
    each rule. An expression's operands are **places**: an operand held
    twice, as `e` is in `[ "seq" e e ]` when `at` or `dup` placed one value
    twice (§S5), is two places, two edges into one vertex. An `and` keeps a
    count of its places still `false`, and an `or` turns `true` with its
    first place that does. Each vertex is evaluated once; when its answer
    turns `true`, the change is carried along every edge into it, once per
    edge, so every place that holds it, in an expression or as a `ref` to
    a rule, is told. So `[ "seq" e e ]` is told twice and counts down from
    2 to 0, as the unshared `[ "seq" e e′ ]` does. A shared expression is
    evaluated once, not once per place that holds it, and answers as the
    same grammar unshared.
  - **The bound.** Each vertex is evaluated once and each edge carries at
    most one change, so the two analyses take at most 2 × (vertices +
    edges) steps, linear in the grammar's distinct values and their
    places. A step is a vertex evaluated or a change carried along an
    edge. An `and`'s count starts at its number of places when the graph
    is built, so evaluating a vertex reads none of its operands. Each step
    counts against `steps` **[P28]**.
  - **Equal to pest's** wherever the references the analyses follow form
    no cycle, since an acyclic system has one fixed point. By §"Current
    behaviour"'s argument such a cycle is always left recursion, which
    the check refuses. On a left-recursive grammar the other problems can
    differ from pest's, whose cut depends on the path; the grammar is
    refused either way, and §S10 lists the difference.
  - **Which rules are left-recursive** can differ too **[P27]**. pest's
    search passes a `seq` item by an answer computed afresh on each path
    (`validator.rs:679`, `:683`); this check's graph takes the least fixed
    point's. Measured on `pest_meta` 2.9.4, `s = { m }`, `m = { p ~ s | ""
    }`, `p = { m }` answers `rule p is left-recursive (p -> m -> p)`,
    `expression cannot fail; following choices cannot be reached` and
    `rule m is left-recursive (m -> p -> m)`. Here `m` cannot fail, by its
    `""`, so neither can `p`, and the search also passes `p` to `s`: the
    check names `s` as well, `rule s is left-recursive (s -> m -> s)`. The
    grammar is refused either way, and §S10 lists it.
  - The components pass and the left-recursion searches then run over the
    first-position graph (above), which these answers decide.
- **No Rust recursion.** Every pass of the check, the shape walk, the
  compilation, the analyses, the components pass and the searches, runs
  on an explicit heap stack or work list. The stacks that hold a path, of
  the shape walk, the compilation, the components pass's depth-first walk
  and the searches, are bounded by `peg.bound.depth`, each entry checked
  before it is pushed (§S6). The components pass's second stack and the
  analyses' work list hold no path, and at most the compiled grammar's
  vertices. A grammar nested deeper than `depth` is refused by the check,
  before any parse. The buffers the grammar sizes, the compiled form,
  those two and the cache's hash and equality stacks, are bounded by no
  bound: each is at most a small multiple of the grammar's own
  expressions, which the program already holds.
- **A grammar too large for the target** **[D338]**. The program's
  grammar is many small allocations and each of those buffers is one,
  grown by doubling, so on a 32-bit target a grammar that fits in the
  address space could grow one past `isize::MAX` and reach `RawVec`'s
  capacity-overflow panic (§S6), and a std `HashMap`, which reserves
  infallibly (§S6), hashbrown's. D338 covers every allocation the check,
  the compilation and the cache's hash and equality make whose size the
  grammar sets: the compiled form; the stacks and the work list above;
  the shape walk's map of the values walked; the hash's set of values
  hashed and the equality's set of pairs compared; the per-vertex
  answers, counts, reverse edges, indices and marks of the analyses, the
  components pass and the searches; and the problems kept, at most 17,
and the one being compared,
  **[D339]**. Each is grown by the check itself, not by std's amortised
  rule, which is private to it (rustc 1.95.0's
  `library/alloc/src/raw_vec/mod.rs:517-522`): a `Vec` that is full is
  given a capacity the check computes, twice its length and at least 4,
  with `reserve_exact`, which requests exactly the length plus the amount
  added (`library/alloc/src/vec/mod.rs:1475-1476`,
  `library/alloc/src/raw_vec/mod.rs:783-798`); a hash table that is full
  is given `reserve` of its capacity, at least 1, which hashbrown resizes
  to the buckets of `usize::max(new_items, full_capacity + 1)`, twice its
  entries, since the check's tables never delete
  (`hashbrown-0.16.1/src/raw/mod.rs:2794-2826`), that is `b(2e)` (§S6).
  That capacity, before the growth, is turned into bytes with checked arithmetic and
  compared with `isize::MAX` − 15, as D336's formulas are. A size past it
  is refused by the check, as `<NAME> returns: the grammar is too large
  for this target` under the word that checks, `peg.check`, or the parse
  word whose grammar it is, in the grammar's place in the order of
  refusals (§S1), the operands spent. Only then does the buffer grow,
  with `reserve_exact` or the table's `reserve`, so an allocation the machine cannot make aborts, as
  D334 says (§S6). D338's register text says `try_reserve`
  (rustc 1.95.0's `library/alloc/src/vec/mod.rs:1512`); on stable Rust
  its error cannot be told apart but by its message text
  (`library/alloc/src/collections/mod.rs:172-187`), which is no interface,
  since `TryReserveError`'s `kind` is
  unstable (`library/alloc/src/collections/mod.rs:82-88`), and refusing
  either error would refuse a failed allocation by the machine, against
  D332. The check before growth depends on the pointer width alone, so
  it is the same on every machine of a target (D332).
- **The compiled form.** A grammar whose shape passes is compiled, before
  the analyses, which run over the compiled form, into flat `Vec`s:
  one of expressions, each referring to its operands and to rules by
  index, and one of rules. A shared value is compiled once (below). `atomic` and `silent` are marks
  of the rule they wrap, not vertices: `[ "silent" e ]` compiles to a
  silent rule whose expression is `e`, so it adds no vertex to a search's
  path and no entry to the engine's stack (§S6). No compiled expression owns another, so
  dropping one of any depth never recurses, as the memo's and the node
  arena's drops do not (§S6).

The problems are listed in code-point order (§S6's `peg.check`), each
once, and at most 16 of them, then the STRING `"…"` when there are more
**[D339]**, as D331 caps a parse error's forms. The check keeps the 17
least problems found so far, a bounded selection: each problem found is
formatted, compared with the greatest kept, and dropped or put in its
place, so at most 18 problem STRINGs are alive at once and its memory does
not grow with the problems; the parse words keep only the least, which is
their refusal. Two problems with the same text are one string: `[ "star" [ "star" [
"opt" "x" ] ] ]` is two errors in pest, one per repetition, at two source
spans (`filter_map_top_down`, `validator.rs:516-518`, which records a
match and still descends into it, `pest_meta-2.9.4/src/parser.rs:64-96`),
and one string
here, since a grammar here has no spans to tell them apart. §S10 lists it.

**A grammar of shared values.** A LIST is held through `Rc`s
(`bund2-value`, `BundValue::Heap`), so a program can build a grammar that
holds one sub-expression in two places, `dup` then a list builder, and
doubling that sixty-four times gives a value of 65 levels, the leaf and 64
doublings, whose tree holds 2⁶⁴ copies of the leaf. Every pass over a grammar therefore visits each shared value
once:

- **The hash and the equality check** (§S6) remember, by the pointer of a
  value's `Rc<HeapValue>`, the heap values already hashed, and the pairs
  already compared equal. The equality takes two equal pointers as equal
  without descending, and compares at most as many pairs as the two
  values hold distinct heap values together, the sum of the counts their
  hashes made; each cache entry keeps its grammar's count beside its
  hash, so the stored side's is not walked again. Two
  grammars of one tree shared differently can pair each value of one
  with many of the other, so past that budget the lookup is a miss and
  the grammar is checked anew, which `steps` and D338 bound; a miss
  changes no answer (§S6). `dup` makes a fresh `HeapValue` that shares the
  payload (`crates/bund2-value/src/lib.rs`, `BundValue::dup`), so the
  payload's items are the same `Rc`s. The leaf is one LIST, and each
  doubling adds two, the new level and the `dup` of the one below, so 129
  LISTs in all. A STRING is a heap value too (`bund2-value`,
  `Payload::Str`), so each level's `"seq"` is one more unless the program
  shares it, and the leaf's `"opt"` and `"x"` two more: 66 STRINGs, and
  at most 195 heap values, not counting the grammar's MAP.
- **The shape walk** checks each heap value once, and keeps each problem
  it finds with the value, not the rule. Each problem is then given once
  for every rule whose expression holds that value, as an unshared grammar
  gives it. Finding those rules takes at most rules × distinct values
  steps **[P28]**, and of the problems so given only the 17 least are
  kept **[D339]**.
  - **A problem of place belongs to the LIST that holds it.** Whether
    `atomic` or `silent` is allowed depends on where a value stands, not
    on the value: the same `[ "atomic" "x" ]`, taken twice from one LIST
    with `at`, which answers the same `Rc` (`bund2-stdlib`'s `singles.rs`,
    `head_tail_at`), can be one rule's whole expression and an operand in
    another. So "`atomic` is allowed only as a rule's whole expression" is
    kept with the LIST that holds the `atomic` as an operand, which is the
    same wherever that LIST stands, and a rule's whole expression, held by
    the grammar's MAP, never raises it. With `a` that value and `b` `[
    "seq" <it> "y" ]`, the check answers `rule b: "atomic" is allowed
    only as a rule's whole expression` alone, as the unshared grammar
    does. Every other shape problem is a property of the value itself.
- **Compilation** gives each heap value that stands in an expression's
  place one compiled expression, which every place that holds it refers
  to by index (below). An operator STRING, and a STRING that is a `ref`,
  `class`, `range` or `chars` operand, are read into the expression that
  holds them and compile to none of their own. An `[ "atomic" e ]`
  or `[ "silent" e ]` LIST gives none: it marks its rule (below). So the compiled
  grammar is a graph of shared expressions, and its size is the number of
  distinct values, not the size of their tree.
- **The analyses** run over the compiled form, so the vertices and edges
  in their bound (above) are the distinct values and their places. A
  problem in a shared compiled expression is likewise given for every
  rule that holds it.

So a grammar answers the same problems whether its values are shared or
not. Within one rule, two places of a shared value give the same text,
which is one string (above). Every pass is linear in the distinct values
and their places but two: the shape walk's attribution of a problem to
the rules that hold its value, at most rules × distinct values steps and
only for a value with a problem, and the left-recursion searches, which
run only over cyclic components (above). So checking and caching a
doubling grammar costs no more than its 129 LISTs.

**The grammar's nesting is refused exactly.** The shape walk keeps, with
each heap value it has walked, its height: how many levels lie below it.
Meeting a walked value again at depth `d`, it refuses at `depth` when `d`
plus that height passes the bound, as walking the value again would. So
a grammar nested deeper than `depth` is refused whether its values are
shared or not, whichever path reaches a shared value first.

**Elsewhere, sharing never adds to a bound.** The other passes count the
work they do and the stacks they hold, and over a shared value they do at
most what they do over the same value unshared: a finished value is not
walked again, and a stack holds no more than the unshared walk's would.
So their `steps` and their stacks' `depth` refuse a shared grammar only
where the same grammar unshared would be refused too, and may pass one
where that is refused. Their order is fixed, rules in their `BTreeMap`
order and operands in order, so the answer is the same on every run.

**Parsing it is another matter.** The engine memoises rules, not
expressions, so it runs a shared expression in each place that holds it.
A rule whose expression is 64 doublings of `[ "opt" "x" ]` would run 2⁶⁴
`opt`s on the empty text, making no node and no memo entry. Each counts a
step, so the parse is refused at `steps` **[D329]**, after 1 073 741 824
by default, and a program can catch that with `?try`, where it could not
catch a hang (D39). A grammar that shares a sub-expression and wants it
run once makes it a rule.

### S6. M3: parsing **[Q4, Q8, Q9]**

Operands are top first (§S1). `s` is the text, `r` the start rule's name
and `g` the grammar.

| Word | Effect | Answers |
|---|---|---|
| `peg.check` | `g` → 1 | A LIST of the problems in §S5's list, as STRINGs, sorted by code point (D106): at most the first 16, then `"…"` when there are more **[D339]**. Empty when the grammar is sound. |
| `peg.parse` | `s r g` → 1 | The tree for the whole of `s` from rule `r`, or a refusal. |
| `peg.try` | `s r g` → 1 | `{ ok true tree <node> }`, or `{ ok false error position line column expected }` when the text does not parse **[D323]**. `error` is the reason `peg.parse` would give, without `PEG.PARSE returns: `. Everything else is refused, as `peg.parse` refuses it **[P19]**: a grammar that fails its check or is too large for the target **[D338]**, a bad start rule, a bound passed or too large for the target **[D337]**, an operand of the wrong kind. |
| `peg.match` | `s r g` → 2 | The number of characters `r` matched from the start, beneath a BOOL. On no match, 0 beneath `false`. It does not ask for the whole text. |
| `peg.bound.input`, `peg.bound.nodes`, `peg.bound.memo`, `peg.bound.depth`, `peg.bound.steps` **[D329]** | `n` → 0 | Each sets a bound for this VM and the VMs it spawns from now on, as `pipe.bound` does (`pipes.rs`, `pipe_bound`). Anything but a positive INTEGER is refused, and so is a value whose tables would pass `isize::MAX` − 15 on the running target (§S6) **[D336]**. |

`peg.parse`, `peg.try` and `peg.match` each take three operands, so each
enters `UNVARIED` (§S3).

- **The start rule.** `r` must be a STRING naming a rule of `g`. Otherwise
  the parse is refused, before any text is read, as `<NAME> returns: the
  start rule is <kind>, not a STRING`, or `<NAME> returns: the start rule
  "<r>" is not in the grammar`.
- **A node** is `{ rule start end children }`, with `text` as well when
  `children` is empty **[D321]**: the rule's name, its span (§S2), a LIST
  of the nodes of the rules it matched inside, in order, and for a leaf the
  text it matched. No leaf contains another node, so a tree holds at most
  its text's length in `text`, however deep it is. An inner node's text is
  `s`'s characters from `start` to `end`, and `string.slice` gives it. An
  atomic rule makes a leaf, since nothing inside it records a node. Its
  span includes everything its body consumed, the trailing `WHITESPACE+`
  of `bund.pest`'s `name` included.
- **The whole text** **[P12]**. `peg.parse` and `peg.try` succeed only when
  `r` matches all of `s`.
- **Where a parse fails** **[P18]**. The engine keeps the farthest position
  at which something failed, and what failed there. A match that stops
  short of the end adds, at the position where it stopped, the expectation
  `end of input`. The error's position is the farthest of these, and its
  expected set is everything recorded there, so `end of input` joins the
  terminals that failed at the same position. What is recorded:
  - **Frames.** Failures are collected in frames. A frame keeps the
    farthest position at which something failed inside it, and the shown
    forms that failed there. Merging a frame into another keeps the
    farther position, and the union of the forms at an equal one. The
    parse's outermost frame is the error.
  - **How a frame is held** **[D331]**. A frame is its position and at
    most 16 forms, the 16 first in code-point order of their shown text
    (below), each once, and a mark that says whether the frame saw more.
    A form is a terminal's expression index, `end of input`, or the span
    a `not`'s body matched, its text read from `s` when it is compared or
    shown. A `not` form's shown text depends on that text alone, so it
    holds no expression. A form is `Copy`, holds no text, and takes at
    most 24 bytes: a tag and at most two 8-byte words. The engine holds `s` as its characters, a
    `Vec<char>` of at most `input` entries, so a `not`'s text is read from
    a position in constant time. The shown text of every terminal is
    worked out once, when the grammar is compiled, cut at 32 characters
    **[P29]** and escaped.
    - **A form is its shown text.** The frame orders, compares and keeps
      forms by their whole shown text, as an error shows it: its prefix,
      `one of ` or `not `, its quotes, and its text cut at 32 characters
      and then escaped ("What was expected", below). So the 16 a frame
      keeps are the first 16 an error shows, as D331 rules, and two forms
      are one exactly when they are shown alike. For example, two
      literals, two `not` texts or two `chars`, longer than 32 characters
      and alike in their first 31, are one; so are a text of exactly 32
      characters whose last is `…` and a longer one with the same first
      31, which `truncate` cuts to the same text. `"ab"` and `not "ab"`,
      or the literal `"ASCII_DIGIT"` and the class `ASCII_DIGIT`, are
      two. A terminal's shown text is stored
      when the grammar is compiled; a `not` form's is produced as it is
      compared, character by character from `s`, and never stored. A shown
      text is at most 329 characters: `one of `, a quote, 32 characters
      escaped at up to 10 each (`\u{10ffff}`), and a quote. So comparing
      two forms reads at most 329 characters of each, a constant.
    - **Adding and merging.** A failure behind the frame's position adds
      nothing. One farther than it replaces the frame's forms and clears
      its mark. One at the same position joins them: the forms are merged
      in order, a form already there is not added twice, and if more than
      16 remain the rest are dropped and the mark is set.
    - **Merging a frame into another** compares their positions first. A
      frame that recorded nothing has no position: merging it changes
      nothing, and merging a frame into it makes it a copy of that frame,
      mark included. A frame farther than the receiver replaces its
      position, its forms and its mark. A frame behind it changes nothing.
      At an equal position the forms are joined as above, and the mark is
      set when either frame's was or more than 16 forms remain.
    - **Exact.** The 16 first forms of a union are the 16 first of the
      union of each side's 16 first, so a frame shows what an unbounded
      set would show, and the mark is set exactly when the set has more
      than 16 forms: when either side had more, or their union does. The
      memo still cannot change an error (below) **[D327]**.
    - **Where frames live** **[D332]**. The open frames are held in the
      engine's stack, one for each rule, `and`, `not` and skip being
      evaluated, each with room for 16 forms. A rule's frame is written
      once, when the rule finishes, to the memo entry that keeps it: its
      position and mark in the entry, and its forms appended to one shared,
      growing list of forms, of which the entry keeps the range. Only the
      forms the frame recorded are stored, at most 16, and each counts one
      against `peg.bound.memo`, as the entry does. So the memo's entries and
      stored forms together never pass `memo`, and the open frames hold at
      most `depth` × 16 forms more, both bounds the program already sets. The
      shared list's bytes are counted with the memo's, in one row
      (§"Memory", below). A
      form takes at most 24 bytes, so the open frames' forms take at most
      `depth` × 384 bytes, 24 MiB at the default. A merge costs at most 31
      comparisons, each of at most 329 characters.
  - **A terminal that fails** adds its form to the current frame, at the
    position where it started, as "Adding and merging" says. A literal
    therefore fails at its first character, not at the first one that
    differs.
  - **An `and`** runs its body in a new frame. If the `and` fails, the
    frame is merged into the enclosing one; if it succeeds, the frame is
    discarded **[D327]**. So a lookahead that succeeded adds nothing, and
    an error never points past the real failure because of one.
  - **A `not`** runs its body in a new frame, which is always discarded.
    If the `not` fails, because its body matched, it adds to the
    enclosing frame, at its own position, the form `not "<text>"`, the
    text its body matched **[P24, D327]**. The text is cut at 32
    characters, counted before quoting, and marked `…`, as `bund2-value`'s
    `truncate` marks a cut (`crates/bund2-value/src/lib.rs`, `truncate`).
    A literal shown in `expected` is cut the same way **[P29]**.
    An empty match shows `not ""`. This applies to a `not` inside a `not`
    as well; pest's flipped lookahead state is not modelled **[P26]**.
  - **Not the implicit skip** **[P25]**. The `WHITESPACE` and `COMMENT`
    skip between items runs in a new frame, which is always discarded, so
    an error at a token boundary does not list every whitespace
    character. pest names the rule there: with `WHITESPACE = { " " }`, `u
    = { SOI ~ "a" ~ ("b" ~ "c")? ~ EOI }` on `a b` gives `--> 1:4` and
    `expected WHITESPACE` (measured on 2.9.4). §S10 lists it.
  - **A rule** runs its body in a new frame, which the memo entry stores
    and which is merged into the caller's frame, on the first evaluation
    and on every hit alike. So a rule's contribution to an error is the
    same whoever calls it and whichever caller came first: the memo never
    changes an error **[D327]**. A `WHITESPACE` reached by the skip and
    by an explicit `ref` at the same position share one entry, and the
    `ref` still adds its failures.
  - **Every failed parse records something.** The start rule fails only
    when an expression in its own frame fails, outside any `not` and any
    skip. Followed down, that is a terminal or a class, which adds its
    form; a `not` whose body matched, which adds `not "…"`; an `and` that
    failed, which merges its body's frame, the same question one level
    down; or a rule, whose frame is merged, the same question again. A
    skip never fails, since it is a `star`. So the position and the set
    are never empty.
  - **This is not pest's position.** pest reports the start of the
    farthest *rule* attempted outside an atomic body (§"Current
    behaviour"). On `abx` against `kw = { SOI ~ ("a" ~ "b" ~ "c") }`,
    pest says column 1 and this engine column 3. The farthest failure is
    the more useful one, P18 already departs from pest here, and §S10
    lists it.
- **What was expected**. Each terminal is shown as follows:

  | Terminal | Shown as |
  |---|---|
  | a literal | itself in double quotes, cut at 32 characters **[P29]** |
  | a range | its two bounds in double quotes, `"a".."z"` |
  | `chars` | `one of` and its characters in double quotes, cut at 32 characters **[P29]**, `one of "abc"` |
  | a class | its name; a failed `EOI` is `end of input` |
  | the end of the text | `end of input` |
  | a `not` whose body matched **[P24, D327]** | `not` and the text it matched, cut at 32 characters, in double quotes, `not "x"` |

  - **Quoting.** Inside the double quotes, each character is written as
    Rust's `char::escape_debug` writes it. Measured on the workspace's
    toolchain: `"` is `\"`, `'` is `\'`, `\` is `\\`, a newline is `\n`,
    U+001F is `\u{1f}`, U+00A0 is `\u{a0}`, and the combining U+0301 is
    `\u{301}`, while `é` and `日` are written as themselves. So
    `bund_grammar`'s `"'"` literal is shown as `"\'"`. A future toolchain
    may escape other characters, and criterion 10 pins the measured ones.
    Since a frame orders and keeps forms by their shown text, such a
    toolchain could also change which 16 forms an error shows and whether
    it ends `…`. For one toolchain both are fixed.
  - **The order.** The shown forms are sorted by code point (D106), and
    each appears once, so a failed `EOI` and a short match give one `end
    of input`. Two forms whose shown texts are equal are one form
    (above). A frame keeps forms in this order (above), so the first 16
    shown are the first 16 of every form recorded there.
  - **At most 16** **[D331]**. An error shows the first 16 forms in that
    order, and then `…` when its frame's mark is set (above). Every form
    begins with an ASCII character, so `…`, U+2026, sorts after them all. A quoted form starts with `"` and sorts before a class
    name, which is upper case, and both sort before `end of input` and
    `not "…"`, which are lower case.
  - pest reports rules instead (§"Current behaviour"). This is Bund2's
    form, and the README of `bund_examples/peg/` says so.
- **The refusal** joins the shown forms with `, ` and the last with ` or
  `: for example, `PEG.PARSE returns: line 3, column 7: expected ")", "-"
  or ASCII_DIGIT`. A single form is `expected <form>`. When the mark is
  set, the 16 forms are joined with `, ` and followed by `, …`, with no
  `or` **[D331]**.
- **`peg.try`'s failure MAP** **[D323]** holds the same facts. `error` is
  the refusal's reason, `line 3, column 7: expected ")", "-" or
  ASCII_DIGIT`. `position` is the character position (§S2), `line` and
  `column` are as in the text, and `expected` is a LIST of the shown
  forms, as STRINGs, in the same order: at most 16, then the STRING `"…"`
  when the mark is set **[D331]**. The keys are D323's.
- **Memoisation.** A rule's result depends on its position and on the
  state it is entered in. The caller's atomicity decides whether a plain
  rule skips `WHITESPACE` and `COMMENT` inside it, and whether any rule,
  an `atomic` one included, records its node (§S5). Inside a lookahead no
  node is recorded (as pest records none, `parser_state.rs:757`). The
  key's `atomic` flag is therefore the caller's atomicity on entry, not
  the rule's own. Failures are kept per rule evaluation (above),
  whoever the caller. So the memo key is `(rule, position, atomic,
  lookahead)`, where `lookahead` says only whether the rule runs inside
  one: four states for each rule and position. The top call is entered
  plain and outside any lookahead, as pest's state starts
  (`pest-2.9.4/src/parser_state.rs:638`, `:642`, `:646`), so an `atomic`
  start rule records its node. The start rule's
  evaluation is memoised like any other's. That is safe for a `silent`
  start rule, whose entry holds a splice where the root node belongs, by
  the order of the evaluation alone: a hit needs a finished entry, the
  top call's entry is written only when the top call returns, and nothing
  is evaluated after that. A key reached again while it is still being
  evaluated is not a hit, since no entry exists yet: it is evaluated
  again, as a recursion. That recursion is left recursion, which the
  check refuses (§S5); were one to pass the check, it would be refused at
  `depth`. The root's entry is read off the pending stack before that
  stack is dropped (§"Memory"): the start rule's node, or, for a `silent`
  start rule, the root made over its splice, or over nothing (§S5).
  - **Spans, not text.** A node is `(rule, start, end, size, children)`,
    and holds no text. `size` is the number of nodes in its subtree, the
    node included, counting each shared subtree once for every place that
    holds it. `children` is a range of the **child list** (below), whose
    entries may be splices. Text is
    made only when the final tree is turned into Bund values, and then
    only for leaves (D321).
  - **The node arena** only grows **[D329]**. Each node is written to it
    once, when its rule succeeds, and never moved or copied.
  - **The pending stack** holds the entries made so far that have no
    parent yet. An entry is a node's index, or a **splice**: a range of the
    child list, with the total `size` of what it holds, standing for a
    `silent` rule's top nodes. A rule that succeeds moves the entries
    pushed since it started into the child list, as one range, and pushes
    its own node's index. A `silent` rule moves them the same way and
    pushes one splice of that range, so its parent receives them by one
    entry, and a `silent` rule inside another is spliced once more, never
    copied. A `silent` rule that left no entry pushes nothing. When an
    alternative, an `opt` or a repetition's copy fails, the pending stack
    is cut back to where it stood before it. The node arena is not: an
    abandoned node stays where it is, unreferenced, and still counts. So a
    memo entry's node, made inside an alternative that later failed, is
    still there for a hit.
  - **The child list** only grows, and holds entries. A node's children
    are one range of it; a splice in that range stands for its own range,
    read in place, so a node's children in order are its range with each
    splice expanded.
    - **Splices can nest deeper than `depth`.** A memo hit pushes a
      splice made earlier, under another chain of open rules, and a
      `silent` rule that closes over it nests it once more. The
      construction, criterion 12's fixture, runs on the text `aaaa` in a
      grammar with no `WHITESPACE` or `COMMENT`:
      - **Four chains**, `k` = 1 … 4, of 20 000 `silent` rules,
        `c<k>_1` … `c<k>_20000`. Each but the last is `[ "silent" [ "ref"
        "c<k>_<i+1>" ] ]`. The last steps to the next position and calls
        the next chain: `[ "silent" [ "seq" "a" [ "ref" "c<k+1>_1" ] ] ]`.
      - **A node at the bottom.** Chain 4's last rule is `[ "silent" [
        "seq" "a" [ "ref" "n" ] ] ]`, and `n` is a plain rule `""`, which
        writes the one node the splices hold.
      - **The driver.** The start rule runs the deepest chain first, each
        inside an `opt` whose body fails: `[ "seq" [ "opt" [ "seq" "aaa" [ "ref"
        "c4_1" ] "!" ] ] [ "opt" [ "seq" "aa" [ "ref" "c3_1" ] "!" ] ] [
        "opt" [ "seq" "a" [ "ref" "c2_1" ] "!" ] ] [ "ref" "c1_1" ] ]`.
        Each `opt`'s body fails at `"!"`, so the `opt` matches nothing
        and leaves its chain's entries in the memo. So chain 3, at position 2, ends in a hit on `c4_1` at 3;
        chain 2 ends in a hit on `c3_1`; and chain 1, run last from 0, in
        a hit on `c2_1`, and the parse matches the whole text.

      Only one chain is open at a time. A rule and its `ref` are two
      entries on the engine's stack, and `silent` adds none (§S5's
      compiled form), so the stack stays near 40 000, within the default
      `depth`, while the splices nest 80 000 deep over `n`'s node. A splice
      holds a range of entries made before it, so the nesting is at most
      the child list's length. Expanding splices, and turning the tree into
      values, therefore run on heap stacks bounded by `nodes` + `memo`
      (below), not by `depth`, and are never refused.
    - **So can a parse's tree.** The same grammar with every `silent`
      removed makes a tree 80 002 nodes deep, the root, the 80 000 chain
      rules and `n`, with the same stack. The tree has at most `nodes`
      nodes, which bounds its depth, so it is turned into values with no
      refusal; a walk of it is refused at the default `depth` (§S7).
  - **A memo entry** **[D332]** holds its end position, its frame's
    position, mark and range of stored forms (above), and the rule's
    outcome, one of four kinds: a success that left one node index, one
    that left one splice, one that left nothing (a `silent` rule with no
    entries, a success inside a lookahead, or any non-`silent` rule that
    succeeded inside an `atomic` body), or a failure, whose end is
    unused. With its key it takes 80 bytes. Every bound is any positive INTEGER
    (above), so positions, sizes and indices are 8-byte words:
    - the key is the rule's index and the position, with the two flags,
      24 bytes;
    - the entry is the end, the frame's position (`u64::MAX` when the
      frame recorded nothing), the start of its stored forms, and three
      words for the pending entry (a node index, or a splice's start,
      length and size), with three bytes for the outcome's kind, the
      count of stored forms and the mark: 56 bytes. The pending entry is
      stored flattened, its words and kind as fields of the entry: held
      as its own 32-byte type, it would make the pair 88 bytes.

    A pending or child-list entry is a tag and those three words, 32
    bytes, and a node, `(rule, start, end, size, children)` with
    `children` as a start and a length, 48.
  - **Every count is checked before what it counts is written.** A node
    is counted against `nodes`, and refused if it would pass the bound,
    before it is pushed to the arena; a memo entry and its forms are
    counted against `memo` before the entry is inserted and the forms
    appended; a hit before its entry is pushed (below); an entry of the
    engine's stack, the check's path stacks or the walk's stack against
    `depth` before it is pushed; and the conversion's two stacks against
    their bounds below. So no buffer grows
    past the power of two its bound reaches, which the figures below
    assume: `nodes` and `depth` default to exact powers of two, and one
    push past either would double its buffer. When a rule succeeds, its
    node is counted before its memo entry and forms, so a rule that would
    pass both bounds is refused at `nodes`.
  - **A memo hit** pushes that entry onto the pending stack and copies no
    node and no entry. So a subtree may be held in several places, and the tree is
    a graph until it is turned into values. With `e` `[ "opt" "x" ]`,
    `[ "rep" [ "ref" "e" ] 0 3 ]` on the empty text makes three `e`
    children, two of them hits on the first's node, as pest's `e{0,3}`
    makes three `e` pairs, measured on 2.9.4.
  - **What `nodes` counts** **[D325, D329]**. Every node written counts
    against `peg.bound.nodes`, abandoned ones included, and every memo hit
    counts the whole `size` of what it pushes, a splice's total included.
    A hit is checked against the bound before its entry is pushed. `peg.match`, which
    answers no tree, runs the same engine and counts the same, but for a
    `silent` start rule's root, which it does not make (§S5). So a parse
    writes at most `nodes` nodes, and the finished tree, expanded, has at
    most `nodes` nodes too: the values it becomes and a walk of it are
    bounded by `nodes`, whatever the grammar. A grammar that doubles its
    tree at each of sixty rules is refused at `nodes`, where expanding its
    shared subtrees would have built a tree of 2⁶⁰ leaves from a few
    hundred nodes.
  - **Linear in the tree.** A node is written once, a hit costs one push,
    and every entry is moved into the child list once, so the node arena,
    the pending stack and the child list grow with the nodes made, not
    with the tree's depth or the nesting of `silent` rules: 100 000 nested
    `(` write 100 000 nodes.
  - **Time** **[D329]**. Each key is evaluated at most once, so a parse
    makes at most rules × (length + 1) × 4 rule evaluations. That does
    not make it linear. A rule's own expression is not memoised inside it, so a
    repetition in a rule evaluated at every position can scan to the end
    each time:
    - `s = [ "star" [ "choice" [ "seq" [ "ref" "w" ] "!" ] [ "class" "ANY"
      ] ] ]` with `w = [ "atomic" [ "plus" [ "class" "ASCII_ALPHA" ] ] ]`
      takes time quadratic in a run of letters.
    - Within one rule, with no rule call at all, `[ "star" [ "seq" [ "and"
      [ "star" [ "class" "ANY" ] ] ] [ "class" "ANY" ] ] ]` is already
      quadratic, and each further nesting of that shape adds a power.

    So a parse takes time polynomial in the text's length, with a degree up
    to the grammar's nesting, and a grammar of shared values can make it
    exponential in the grammar's size (§S5). `peg.bound.steps` bounds it:
    every expression the engine evaluates, a memo hit's `ref` included,
    counts one step, so a parse that would run longer is refused at
    `steps`, which a program can catch. The implicit skip counts too: each
    repetition of its `star` and each `WHITESPACE` or `COMMENT` it runs,
    first evaluation or memo hit, is one step. The count is deterministic: the
    same grammar and text pass or fail the bound on every machine. A
    grammar that needs a linear parse puts what it repeats in rules of its
    own, which the memo then covers.
  - Each entry is kept for the length of the parse. When the parse ends,
    the root's entry is read off the pending stack, and then the memo,
    its stored forms, the pending stack and the engine's stack are
    dropped before the finished tree is turned into values; only the
    node arena, the child list and the text are needed for that, and they
    are dropped when the word returns. All are flat `Vec`s or a map of
    `Copy` pairs whose entries refer to each other by
    index or by position, so dropping them never recurses, however deep
    the tree.
  - **Memory** **[D333, D334]**. The engine's stack is bounded by `depth`,
    and the node arena by `nodes`. Every pending entry is backed by node
    counts no other pending entry shares: a node written counts 1, a hit
    counts its size, at least 1, and a splice replaces the entries it
    holds, at least one, since a `silent` rule that left nothing pushes
    nothing. A hit on a failure, or on a success that left nothing,
    pushes nothing. Entries cut back keep their counts, which are never
    returned. So the pending stack holds at most `nodes` entries. Each entry
    moved into the child list is a node written, a hit, or the splice of a
    `silent` rule's first evaluation, at most one per memo entry, and each
    is moved once, so the child list holds at most `nodes` + `memo`. The
    memo, its entries and the forms they store together, is bounded by
    `memo` **[D332]**, and the open frames' forms by `depth` × 16. Every
    node, entry, memo entry and form is `Copy` and holds no text. The text
    is counted as characters by the `input` check and collected into a
    `Vec` made `with_capacity` that count, so it never grows; the operand
    STRING, up to 64 MiB of UTF-8, is the program's and not counted here.

    In bytes, at the default bounds, with the sizes above, on a 64-bit
    target **[D336]**, as bytes requested of the allocator, whose own
    footprint is a few percent more. A `Vec` grows to `max(2 × capacity,
    length + added)`, with a least capacity of 4 for entries this size
    (rustc 1.95.0's `library/alloc/src/raw_vec/mod.rs:517-522`, the 4
    at `:158-166`), so one
    pushed an entry at a time stays at a power of two, but one extended by ranges
    does not: a first range of 655 359 entries would leave the child list
    at 10 485 744 places, 320 MiB, past the length 5 242 873 (measured on
    rustc 1.95.0). The child list and the stored forms' list grow by
    ranges, so when either must grow the engine reserves it exactly to the
    next power of two of the length it needs. Every `Vec` is then counted
    at the power of two its length reaches, and while it grows the old
    buffer is alive beside the new. std's `HashMap` is hashbrown 0.16.1 on
    rustc 1.95.0 (its `library/Cargo.lock:127-128`,
    `library/std/Cargo.toml:23`), the toolchain
    `rust-toolchain.toml:2` pins: it keeps at
    most 7/8 of its buckets full (`hashbrown-0.16.1/src/raw/mod.rs:184-191`),
    in a power of two of them (`:158-163`), with one control byte a bucket
    and a group's width more (`:2691-2692`), at most 16 bytes: the group
    is one of four (`hashbrown-0.16.1/src/control/group/mod.rs:1-40`),
    16 bytes with SSE2 (`sse2.rs:21`, `WIDTH` at `:27`) or LSX
    (`lsx.rs:18`, `:24`), 8 with NEON (`neon.rs:17`, `:22`), and
    otherwise a `u64` or a `u32` (`generic.rs:15`, `:18`, `:42`, `:51`);
    and grows to the next table
    past that (`:2799`, `:2826`), so 3 670 017 entries already take
    8 388 608 buckets. The memo never deletes, so the map never rehashes
    in place (`:2799`).

    | Held during the parse | Counted by | Once allocated | While it grows |
    |---|---|---|---|
    | The memo, a std `HashMap` of 80-byte pairs, with its stored forms' list | `memo`: 8 388 608 buckets of 81 bytes once 3 670 017 entries are stored, and the 524 287 forms `memo` still admits then, a `Vec` of 524 288 places of 24 bytes | 660 MiB | 984 MiB, the old table of 4 194 304 buckets alive beside the new |
    | The child list | `nodes` + `memo`: 5 242 880 entries of 32 bytes, in 8 388 608 places | 256 MiB | 384 MiB |
    | The pending stack | `nodes`: 1 048 576 entries of 32 bytes | 32 MiB | 48 MiB |
    | The node arena | `nodes`: 1 048 576 nodes of 48 bytes | 48 MiB | 72 MiB |
    | The text as characters | `input`: 16 777 216 of 4 bytes | 64 MiB | 64 MiB |
    | The engine's stack, its frames included | `depth`: 65 536 entries of at most 512 bytes | 32 MiB | 48 MiB |

    So a parse at the default bounds holds at most about 1.1 GiB once its
    tables are allocated (1 092 MiB). The parse runs on one thread and
    only one table grows at a time, so its peak is that total and the
    largest growth, the memo's 324 MiB: about 1.4 GiB (1 416 MiB). D333
    confirmed D332's choice at "about 1 GiB"; this is that figure with the
    forms, the capacities and one table's growth counted, and D332's
    "about 200 MiB" counted the entries alone.

    At other bounds each row is a formula of them. With `p(x)` the least
    power of two at or above `x` (0 for 0), and `b(e)` the buckets
    hashbrown holds for `e` entries: 4 for fewer than 4, 8 for fewer than
    8, 16 for fewer than 15 (`raw/mod.rs:110`, `:133-149`, whose
    `min_cap` is 3 for an 80-byte pair), and otherwise
    the power of two at or above 8`e`/7 (`:158-163`). The sizes are the
    64-bit ones above, used as constants: they bound every target's from
    above, whatever a `u64`'s alignment or the group's width there **[D336]**:

    | Row | Once allocated, in bytes |
    |---|---|
    | The memo with its forms | the largest, over `e` entries from 1 to `memo`, of 81 × `b(e)` + 16 + 24 × `p(min(16e, memo − e))` |
    | The child list | 32 × `p(nodes + memo)` |
    | The pending stack | 32 × `p(nodes)` |
    | The node arena | 48 × `p(nodes)` |
    | The text | 4 × `input` |
    | The engine's stack | 512 × `p(depth)` |

    The refusal (below) checks each allocation on its own, in closed form,
    not the memo's row as a maximum over `e`: the memo's table at its
    largest, 81 × `b(memo)` + 16, and the forms' list at its largest,
    24 × `p(m)`, where `m`, the largest `min(16e, memo − e)`, is the larger
    of 16⌊`memo`/17⌋ and `memo` − ⌊`memo`/17⌋ − 1. So each word's check on
    entry is a few multiplications (D337).

    While a row grows, its old buffer is alive beside the new: half the
    row more, or for the memo the old table's 81 × `b(e)` / 2 + 16 or the
    forms' old list, whichever is larger; the text never grows. At the
    default bounds the memo's largest falls at `e` = 3 670 017; at other
    bounds it may fall where fewer entries leave room for more forms:
    with `memo` at 3 670 016 it is about 372 MiB, at between about 1.8
    and 2.6 million entries.

    **Turning the tree into values** **[D335]** runs after the memo, its
    forms, the pending stack and the engine's stack are dropped. It holds
    the node arena, the child list and the text, at most 368 MiB, and two
    heap stacks of its own: one 32-byte entry for each node or splice
    open in the expansion, at most the child list's length and the root,
    and so at most `nodes` + `memo`, since the root's own count never
    enters the child list; pushed one entry at a time, each checked
    against that bound before it is pushed, so at a power of two, at most 256 MiB, and
    384 MiB while it grows; and one 16-byte value for each
    node built and not yet placed in its parent, at most `nodes`, 16 MiB.
    The values it builds are the word's answer and outlive it. Each
    node's MAP, with its `HeapValue`, its `BTreeMap` of four or five keys,
    its rule-name STRING and its children LIST or its `text`, takes about
    1.1 KiB for an inner node and 1.3 KiB for a leaf, with one-character
    names and text, in bytes requested, measured on rustc 1.95.0; each
    node's own rule-name STRING adds its name's length, and a leaf its
    text's. So the values take `nodes` × (about 1.3 KiB and the longest
    rule name), about 1.3 GiB at the default `nodes` with short names,
    and their leaves' text at most 64 MiB of UTF-8 more. The conversion
    peaks, with nearly every value built, while its expansion stack
    grows: 368 + 272 + 128 + 1 330 + 64 MiB, about 2.1 GiB at the default
    bounds, more by the rule names. That is the word's peak, above the
    parse's 1.4 GiB, and D335 confirms that D333 and D334 cover it: it is
    set by `nodes` and the grammar's names, and the answer's size needs
    it anyway.

    **An allocation the machine cannot make aborts the process** **[D334]**,
    as any Rust allocation does by default (`handle_alloc_error`, rustc
    1.95.0's `library/alloc/src/alloc.rs:503-506`), or the system's out-of-memory killer ends
    it, and the program's state is lost with it. Nothing reserves the
    tables ahead or refuses a failed allocation, since such a refusal would
    depend on the machine (D332). The bounds are what a program sets
    instead: a program on a smaller machine lowers `memo` and `nodes`,
    which bound every row but the text, the stack and the leaves' text,
    and `input` and `depth`, which bound those. The rule names are the
    grammar's, and no bound sets them. Memory that grows with the grammar,
    the compiled grammar, each terminal's stored shown text and the
    cache's 16 grammars (below), is outside the table.

    **A bound past the target's tables is refused when it is set, and
    when it is used** **[D336, D337]**. A table larger than `isize::MAX` is
    not an allocation that fails. hashbrown refuses a layout past
    `isize::MAX` − (`ctrl_align` − 1)
    (`hashbrown-0.16.1/src/raw/mod.rs:225-231`), `ctrl_align` being the
    larger of the pair's alignment and the group's width (`:205-215`), so
    at most 15 below; `new_uninitialized` turns that into a capacity
    overflow (`:1608-1610`); std's `HashMap` insert reserves one slot
    (`hashbrown-0.16.1/src/map.rs:1841-1843`, through the map's
    `find_or_find_insert_index`, `:1855-1867`, to `raw/mod.rs:1161-1167`)
    through `reserve`, which is `Fallibility::Infallible` (`:955-962`) and
    passes that on through `reserve_rehash` (`:999`),
    `reserve_rehash_inner` (`:1013`, `:2781`), whose overflowing count is
    a capacity overflow (`:2794-2797`), `resize_inner` (`:2824`, `:2923`),
    `prepare_resize` (`:2724-2755`) and `fallible_with_capacity`
    (`:1653-1672`), which overflows in `capacity_to_buckets`
    (`:1668-1669`) or in `new_uninitialized` (`:1672`); std's `HashMap` is hashbrown's, its `insert` calling
    `self.base.insert` (rustc 1.95.0's
    `library/std/src/collections/hash/map.rs:1295-1296`),
    so its growth panics, "Hash table capacity overflow"
    (`hashbrown-0.16.1/src/raw/mod.rs:37`). `RawVec`
    grows through `finish_grow` (rustc 1.95.0's
    `library/alloc/src/raw_vec/mod.rs:542-547`), whose `layout_array`
    (`:894-904`), through `repeat_packed` (`library/core/src/alloc/layout.rs:526-533`),
    `from_size_alignment` (`:109-119`) and `is_size_alignment_valid`
    (`:74-76`), turns a layout past core's `max_size_for_alignment`,
    `isize::MAX` − (align − 1) (`library/core/src/alloc/layout.rs:79-97`),
    into `CapacityOverflow`, which `handle_error`
    (`library/alloc/src/raw_vec/mod.rs:885-890`) turns into the panic
    "capacity overflow" (`:27-28`). Each limit is at least
    `isize::MAX` − 15 on every target, the least being the 16-byte
    group's. So `peg.bound.input`,
    `nodes`, `memo` and `depth` refuse a value at which a row above, at the
    other bounds' current values, or one of the conversion's stacks, would
    take more than `isize::MAX` − 15 bytes in any one of its allocations
    on the running target, computed
    with checked arithmetic, an overflow of which is a refusal, as
    `PEG.BOUND.<NAME> returns: the bound is too large for this target`.
    The five fields are `u64`s on every target, so any positive INTEGER is
    held and the refusal, not the field's type, keeps a 32-bit table
    within its limit. Every parse, `peg.match`, `peg.check` and
    `peg.walk` checks every formula against the four bounds, on entry,
    and refuses with the same report **[D337]**. It checks all four,
    though `peg.check` and `peg.walk` read neither `input` nor `memo`,
    so that one field out of range is refused by every word
    alike, and a `Context` the check accepts is one every parse accepts.
    Each row has one bound: the text `input`; the pending stack, the node
    arena and the conversion's value stack `nodes`; the memo and its
    forms `memo`; the engine's, the check's and the walk's stacks
    `depth`. The report names the first bound, in the order `input`,
    `nodes`, `memo`, `depth`, whose own rows pass; only when none does,
    and the child list or the expansion stack, `p(nodes + memo)`, passes,
    it names the larger of `nodes` and `memo`, `memo` when they are
    equal. It is the setter's report, whose word's name says which bound
    is at fault, which the running word's name would not. It is the
    first of the word's own checks, after the depth check and the
    operands' kinds (§S1), and spends the operands (P15). `peg.try`
    refuses it, as it refuses a bound passed **[P19]**. So a value an
    embedder wrote into `os::Context`'s fields, which are public, is
    refused as `peg.bound.*` refuses it. The check's and the walk's stack
    entries are no larger than the engine's 512 bytes, so the engine's
    stack's row covers them. A node's children LIST in the conversion, at
    most `nodes` values of 16 bytes, is smaller than the node arena's row,
    which covers it, as it covers the walk's result stack and the
    children LISTs the walk passes to its lambdas, each at most `nodes`
    values (§S7). The bounds are coupled through the child
    list, `p(nodes + memo)`: with `nodes` high, raising `memo` can be
    refused. The setter accepts a value at which every formula, with the
    other fields' current values, stays within the limit. Every formula
    grows with each bound, so lowering a bound is never refused while
    every formula was within it before. With a field an embedder wrote
    past its own rows' limit, every other bound is refused until that
    field is lowered; with `nodes` and `memo` each within their own rows
    and only their sum past the child list's, a value of either that
    brings the sum within it is accepted. `steps` sizes no table and is
    outside the refusal. Each leaf's text STRING is reserved
    exactly, at its span's length in UTF-8 bytes. The refusal depends on the pointer width and not on the
    machine's memory, so it is the same on every machine of a target
    (D332). On a 32-bit target, `isize::MAX` being 2³¹ − 1, the values
    accepted, with the other bounds at their defaults, are:

    | Bound | Largest accepted on 32-bit | Set by |
    |---|---|---|
    | `input` | 536 870 908 | the text, 4 bytes a character, within `isize::MAX` − 15 |
    | `nodes` | 29 360 128, with `memo` at its default | the child list, `p(nodes + memo)` at most 2²⁵ |
    | `memo` | 14 680 064 | the memo's table, at most 2²⁴ buckets |
    | `depth` | 2 097 152 | the engine's stack, 512 × 2²¹ |

    On a 64-bit target, with the other bounds at their defaults, the least
    such value is `depth`'s, past 2⁵³, and `memo`'s is past 7 × 2⁵³; a machine's memory runs out long before,
    so the refusal is reached only by a bound no parse could fill.
- **No Rust recursion** **[Q8]**. The engine is a loop over an explicit
  stack on the heap. Its depth is the number of rules and expressions open
  at once. The check (§S5), the cache's hash and equality (below), turning
  the finished tree into values, and the walk (§S7) each run on a heap
  stack of their own. Dropping and rendering a deep tree are already
  iterative (F115, F119).
- **Bounds.** Each is refused as `<NAME> returns: the <name> bound of <n>
  was passed`, by the parse, the check or the walk, whichever passed it.
  The operands are spent **[P15]**.

  | Bound | Default **[P13]** | Counts |
  |---|---|---|
  | `input` | 16 777 216 | characters of `s`, checked before parsing |
  | `nodes` | 1 048 576 | nodes written to the node arena, abandoned ones included, and the whole size of what each memo hit pushes (above), the same default as `pipe.bound`'s (`os.rs`, `DEFAULT_PIPE_BOUND`) |
  | `memo` | 4 194 304 | memo entries and the forms they store **[D332]** |
  | `depth` | 65 536 | the engine's stack, the check's, and the walk's |
  | `steps` **[D329]** | 1 073 741 824 | expressions a parse evaluates, a memo hit's `ref` included; and, counted apart, the expressions and rules the check visits **[P28]** |

  - **Which binds first.** A grammar that makes `e` memo entries a
    character, each storing `k` forms on average **[D332]**, reaches the
    default `memo` after about 4 194 304 ÷ (`e` × (1 + `k`)) characters:
    about 350 000 at `e` = 4 and `k` = 2, long before `input`'s sixteen
    million. A JSON grammar's `value` rule records several forms at most
    positions, `"{"`, `"["`, `"\""`, `"true"` and the rest, so the text it
    admits is smaller than its entries alone would allow. A program that
    parses larger texts raises `memo`, and `nodes` with it.
    P13's defaults are kept (D325 did not reopen them); `input` is the
    bound on what is read, the other two on the work a grammar makes of
    it. `steps` admits a parse of the whole `input` at up to 64 steps per
    character; a grammar that does more work per character, or the
    polynomial grammars above, are refused at `steps` first.

  `os::Context` gains the five fields, with these defaults, and every
  shipped `Context` literal names them. `Context::default()` and
  `Context::inherited()` fill them in. A struct literal that an embedder
  wrote must add them.
- **The grammar cache** **[Q6, P17]**. Checked grammars are kept, at most
  16, with the least recently used evicted. The key is a **structural
  hash** of the grammar, computed on a heap stack. A MAP's keys are
  visited in their `BTreeMap` order, so equal grammars hash alike however
  they were built. A hit is confirmed by structural equality with the
  stored grammar, so a collision cannot answer another grammar's check.
  - **Exact, not coercing.** The hash and the equality cover each value's
    kind and payload exactly, with no conversion between kinds. So `[ "rep"
    e 4.0 4 ]`, whose FLOAT minimum the check refuses, never equals a
    cached `[ "rep" e 4 4 ]`.
  - **What enters the cache.** A grammar enters it when its check passes,
    whether `peg.check` or a parse ran the check. A grammar that fails is
    not cached; each word that receives it checks it again and answers the
    same problems.
  D30's `Hash` is not used, because it hashes a MAP by identity
  (§"Current behaviour").
  - **A hit answers as the check would.** Each entry keeps, beside the
    compiled grammar, the steps its check took **[P28]** and, for each
    stack depth the check first reached, the step at which it did, a list
    as long as the greatest depth; a walked value the shape walk meets
    again reaches, for this record, its depth plus the value's height
    (§S5). On a hit, the word is refused at
    `depth` or at `steps`, whichever the check would have passed first
    under the current bounds, exactly as an uncached check would be. So a grammar
    checked under a raised bound is not admitted once the bound is
    lowered, by the same VM or by another on the same thread **[P22]**. The
    check's answer depends on nothing else but the grammar, so the cache
    changes no answer and no refusal.
  - **The hash and the equality check** run on heap stacks and count
    against no bound. Each stack holds at most one entry per level of the
    value's nesting, memory the value itself already occupies. The hash
    visits a distinct heap value once, and the equality compares at most
    as many pairs as the two values hold distinct heap values, a lookup
    past that a miss (§S5), so the time of each is linear in the values.
    Neither answers `depth` or `steps`; only the check, or a hit's stored
    record, does. Each refuses, as D338 says, a buffer too large for the
    target, as `the grammar is too large for this target` in the
    grammar's place in the order (§S1).
  - **Its memory.** At most 16 grammars, of any size, stay alive on a
    thread after the program and its VM have dropped them. The cache
    bounds their number, not their size.
  - **A grammar cannot change in place.** A Bund value's payload is
    written in place only when nothing else refers to it (`bund2-value`,
    the `Rc::get_mut` calls), and the cache refers to every grammar it
    holds. A program that edits a grammar it parsed with edits a copy, and
    a modified copy no longer equals the stored grammar, so it is checked
    again.
  - The cache holds Bund values, which are `Rc`s and cannot cross
    threads. Like the regex cache (§S4), it belongs to the thread
    **[P22]**, and a VM spawned on its own thread starts with an empty
    one. A word clones the cached grammar's `Rc` out, so no borrow is held
    while it parses.

### S7. M4: from a tree to a value **[Q4]**

| Word | Effect | Answers |
|---|---|---|
| `peg.walk` | `t a` → opaque(2) | Tree `t`, on top, folded bottom-up by `a`, a MAP from a rule's name to a lambda. Written `actions tree peg.walk`. |

The walk visits each node children first, left to right:

1. The node's `children` become the LIST of their results.
2. If `a` has a lambda for the node's `rule`, the lambda runs with that
   node MAP pushed, and its answer is the node's result.
3. Otherwise the node itself, with its new `children`, is the result.

**A lambda's answer** **[P16, P20]**. Before the MAP is pushed, the walk
records which stack is current and its depth `d`. After the lambda, that
stack must still be current and exactly `d + 1` deep, and the value on top
is the answer. A lambda that never touches the MAP therefore answers the
MAP.

- A lambda that leaves another stack current is refused: `PEG.WALK
  returns: the action for "<rule>" changed the current stack`.
- If the depth is below `d` when the lambda returns, it is refused as `the
  action for "<rule>" took values it was not given`.
- At any other depth but `d + 1`, it is refused as `the action for
  "<rule>" left <n> values`, where `n` is the depth after it, minus `d`.
- The check compares depths when the lambda returns, and nothing else.
  A lambda that pops the MAP and a value beneath it, then pushes two,
  ends at `d + 1` and is not caught. Catching it would need the VM to
  track the lowest depth a lambda reaches, on every pull. That is P20's
  alternative.
- **What a refusal leaves** **[P23]**. The word's operands are spent
  (P15). Whatever the refused lambda left above depth `d` on the recorded
  stack is removed, so that stack is `d` deep again, as it was once the
  word's operands had been pulled. A lambda that took values from beneath
  `d` has removed them, and they are not restored.
  Values it left on another stack, after "changed the current stack",
  stay there, and the recorded stack is made current again before the
  refusal is reported.
  - **A lambda that dropped the recorded stack** (`drop_stack`) has also
    changed the current stack, since dropping the current stack moves the
    ring (`crates/bund2-interp/src/stacks.rs`, `drop_named`). It is refused
    as "changed the current stack", unless it made a stack of that name
    current again (below). No stack is made anew to restore: the stacks
    are left as the lambda left them.

`string.regex.replace.with` follows the same contract, and its answer must
also be a STRING. It has no rule to name, so its four refusals, after
`STRING.REGEX.REPLACE.WITH returns: `, are:

- `the lambda changed the current stack`;
- `the lambda took values it was not given`;
- `the lambda left <n> values`;
- `the lambda's answer is <kind>, not a STRING`.

After the last, the answer is removed, so the recorded stack is `d` deep
again, as P23 leaves it.

**"The same stack" means the same name.** Bund's stacks are addressed by
name, and the check compares the current stack's name with the recorded
one. A lambda that drops the recorded stack, makes a new stack of the
same name, makes it current and leaves `d + 1` values there passes the
check: `drop_named` gives a fresh name only when the ring empties
(`crates/bund2-interp/src/stacks.rs`, `drop_named`). What it leaves is
then the answer, as for any lambda that leaves the right depth.

The walk is a loop over a heap stack, bounded by `peg.bound.depth`. A tree
a parse answered can be deeper than the engine's stack ever was, since a
memo hit brings in a subtree built under another chain of rules (§S6), so
its walk can be refused at `depth` where the parse was not; a program that
walks such a tree raises `depth`. Every
node it visits counts against `peg.bound.nodes`, so a tree a program built
whose `children` share a node, 64 levels of them holding 2⁶⁴ nodes, is
refused at `nodes` and does not abort on allocation (D37). A tree a parse
answered has at most `nodes` nodes (§S6), so its walk passes the `nodes`
bound unless that bound was lowered after the parse; only `depth`, above,
can refuse it. A
value of `a` that is not a lambda is refused before the walk starts, as
`PEG.WALK returns: the action for "<rule>" is <kind>, not a LAMBDA`.

**A tree the walk cannot read** is refused when the walk reaches the node,
with `PEG.WALK returns: ` and:

| Fault | Text |
|---|---|
| A node, or an item of `children`, that is not a MAP | `a node is <kind>, not a MAP` |
| A node with no `rule` | `a node has no "rule"` |
| A `rule` that is not a STRING | `a node's "rule" is <kind>, not a STRING` |
| A node with no `children` | `a node has no "children"` |
| A `children` that is not a LIST | `a node's "children" is <kind>, not a LIST` |

So a tree that a walk has already turned into other values is refused
when walked again, unless its actions answered node MAPs. The walk reads
only `rule` and `children`; `start`, `end` and `text` are passed to the
lambdas as they are. A key
of `a` is always a STRING (§S5), so it needs no check. A lambda's own
failure is reported inside the word's, as `filter_word` reports one
(`inside`), and leaves the stack as P23 says.

### S8. M4: examples

`bund_examples/peg/`, with a README that states §S6's error form and §S10's
omissions:

- `json.bund`: a JSON grammar, and a walk to Bund values. Its output is
  compared with `json.to_value` on the same texts.
- `csv.bund`: RFC 4180 records, with quoted fields.
- `arith.bund`: `+ - * /` and parentheses, with precedence by rule layering
  (no left recursion, §S5). It is walked to an INTEGER.
- `bund_grammar.bund`: `bund.pest` in §S5's form, rule for rule. It is a
  Bund program that leaves the grammar MAP on the stack.
  - **The literals.** A Bund string keeps its escapes as written, on both
    engines: `"a\"b" println` prints `a\"b`. A `"…"` literal therefore
    cannot hold a lone `"` or `\`. `bund_grammar.bund` writes those two as
    `'…'` literals, `'"'` and `'\'` (measured on both engines), and `'` as
    `"'"`.
  - **The control characters.** `bund.pest:45` excludes exactly two
    characters, `"\u{0000}"` and `"\u{001F}"`, not the range between
    them. `bund_grammar.bund` builds both with `0 char.from_code` and `31
    char.from_code`, and keeps the two-character exclusion as it is.

The README also says:

- **Whitespace at the edges.** Implicit `WHITESPACE` and `COMMENT` are
  skipped only between the items of a `seq` (§S5), never before its first
  item or after its last. So under P12 a grammar that defines `WHITESPACE`
  refuses `"a b "` unless its start rule writes `SOI` and `EOI` as items of
  its `seq`, where the skip between items covers both edges, as
  `bund.pest:1` does.
- **pest's rewrite.** A grammar runs as written (§S5, D323). None of the
  four has the shape `(r ~ rest)* ~ r` with `r` ending a sequence; each
  writes the form pest would rewrite it to, `r ~ (rest ~ r)*`.

### S9. M4: Bund's grammar against Bund2's parser **[Q10]**

A test in `bund2-cli` runs `bund_grammar.bund` once and takes the grammar
it leaves. No pest text is read or translated. It compares `peg.parse`
from `program` with
`bund2_syntax::parse` (`crates/bund2-syntax/src/lib.rs`, `parse`) for every
`.bund` file in three places:

- `reference/Bund`: 132 files, of which 120 are in `examples` and 12 in
  `tests`;
- `tests/probes`: 100 files;
- `bund_examples`: 29 files today, and 33 once M4 adds §S8's four in
  `bund_examples/peg/`, so 265 in all at M4.

The test finds the files at run time and compares every one. It asserts
that it found at least 265, and that §S8's four are among them, so an
example added later is compared too and does not break the count.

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
  Rust source, and `pest` becomes a dev-dependency only.
- RFC-0003 gains an amendment note that lists both fixes, since its module
  doc promises "the deviations RFC-0003 states and no others".

**The grammar fuzzer** (D218, `cargo xtask fuzz`) compares generated
programs with the oracle. It never found F232 or F234, because it generates
only what each rule accepts. §S9's test complements it. Once the table
exists, the fuzzer draws `element` characters from it.

### S10. Not in this RFC

- **pest text as a grammar's syntax** (D316 Q3 D): a later front end that
  reads pest text into §S5's form. It applies pest's lister rewrite as it
  translates, so pest text keeps pest's meaning (D323).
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

**Where this engine differs from pest 2.9.4.** These are all the
differences, each chosen; criterion 10 allows exactly these.

| Difference | pest | This engine | Why |
|---|---|---|---|
| `EOI` | a rule that makes a node | a class that makes none | `EOI` is a terminal here, as `SOI` is |
| A silent start rule | no root node | a root node **[P11]** | a parse answers one tree |
| `(r ~ rest)* ~ r` with `r` ending a sequence | rewritten to `r ~ (rest ~ r)*` | run as written **[D323]** | a grammar means what it says; the two agree on every text the written form matches |
| A parse error's position | the start of the farthest rule attempted outside an atomic body | the farthest terminal failure (§S6) | it points at the character that failed |
| A parse error's expected set | rules | terminals **[P18]** | the same reason |
| A prefix match | a success, unless the grammar asks for `EOI` (`pest-2.9.4/src/parser_state.rs:591-594`) | a failure in `peg.parse` and `peg.try` **[P12]** | `peg.match` is the prefix word |
| The left-recursion check's message | ends `; pest::pratt_parser might be useful in this case` | without that clause (§S5) | it names a pest API |
| The other problem texts | located by a source span | prefixed `rule <r>: `, and an undefined rule's text adds `(referred to by <r>)` (§S5) | a grammar here has no source text to point into |
| Other problems in a left-recursive grammar | cut where a path revisits a rule, so they depend on the path | the least fixed point (§S5) | a per-rule answer; the grammar is refused either way |
| Which rules a left-recursive grammar names, and the chain shown | a `seq` item passed by an answer computed on each path (`pest_meta-2.9.4/src/validator.rs:679`, `:683`), and a search that blocks only its current path (`:666-670`) | the least fixed point's graph, each rule entered once; `s = { m }`, `m = { p ~ s \| "" }`, `p = { m }` names `s` too (§S5) **[P27]** | each rule entered once per search, where pest's may enter it once per path; the grammar is refused either way |
| A left-recursion chain of more than 32 names | named whole | its first 31 names, then ` -> … -> <r>` **[P28, D332]** | the answer grows with the rules, not their square |
| A name, a literal or a `chars` operand of more than 32 characters in a problem or an error | shown whole | cut at 32 characters and marked `…` **[P29]** | a diagnostic is bounded (D36) |
| More than 16 forms in an error | every expected rule, joined whole by `enumerate` (`pest-2.9.4/src/error.rs:596-614`) | the first 16 in code-point order, then `…` **[D331]** | a diagnostic is bounded (D36) |
| Two forms shown alike, failing at one position: for example two literals, two `not` texts or two `chars`, longer than 32 characters and alike in their first 31 | the rules that failed there, each named: `track`, run for a rule that failed outside a negative lookahead (`pest-2.9.4/src/parser_state.rs:842-849`) as for one that succeeded inside one (`:797-806`), truncates its children's attempts at that position (`:938-941`) and pushes the rule (`:955-956`), so the outermost failing rule is named; except while the state is atomic, when it returns at once (`:926-928`), and when the rule's children made exactly one attempt, which is kept instead (`:933-936`) | one form **[P29, D331]** | a form is its shown text (§S6) |
| A long parse | runs to its end, unless the process-wide call limit is set, which is off by default (`pest-2.9.4/src/parser_state.rs:91`, `:116-121`, `:163-165`) and counts a repetition's entry, not each iteration (`:93-99`) | refused at `steps`, per VM, every expression evaluation counted **[D329]** | a hang cannot be caught (D39) |
| A deep text | refused once less than 64 KiB of native stack remains | accepted within `depth`, on the heap (§S6) | the bound is the program's to set |
| The implicit skip in an error | `expected WHITESPACE`, naming the rule, measured on 2.9.4 | not shown **[P25]** | an error at a token boundary names the token |
| A failed negative lookahead in an error | the rules that matched inside it, tracked on success (`pest-2.9.4/src/parser_state.rs:799-806`) and shown as `unexpected …; expected …` (`pest-2.9.4/src/error.rs:584-591`); with nothing tracked, `unknown parsing error` (`:592`) | `not "<text>"` in the expected set, cut at 32 characters **[P24, D327]**, which is never empty (§S6) | it names the text, and keeps `peg.try`'s keys (D323) |
| A positive lookahead in an error | the rules that failed inside it, tracked as outside one (`pest-2.9.4/src/parser_state.rs:842-849`, `:949-953`), and not undone when the lookahead returns, whether it succeeds or fails (`lookahead`, `:1477-1490`, whose `checkpoint` and `restore` touch only the stack, `:1854-1857`, `:1869-1872`) | only an `and` that fails adds its body's failures **[D327]** | an error never points past the real failure because of a lookahead that succeeded |
| A `not` inside a `not` | the lookahead flips back to positive (`pest-2.9.4/src/parser_state.rs:1463-1473`), so its body's failing rules are tracked (`:842-849`, `:949-953`) | its body adds nothing, like any `not`'s **[P26]** | one rule for every `not` |
| Two equal problems at two places | two errors, one per source span (`pest_meta-2.9.4/src/validator.rs:516-518`) | one string (§S5) | a grammar here has no spans to tell them apart |
| More than 16 problems | every error | the first 16 in code-point order, then `"…"` **[D339]** | a small grammar of shared values can hold rules × values problems (§S5) |

## Preservation analysis

| Behaviour | Disposition |
|---|---|
| `string.regex.matches`, `.split` and their `.` forms: operands, answers, compile refusals, F73's destinations | **Preserved exactly.** The cache (§S4) changes when a pattern is compiled, not what any word answers. |
| `string.regex` and `string.regex.`: operands, answers, F73's destination | **Preserved exactly.** |
| `string.regex`'s compile and match refusals | **Changed to the reference's** (F233, FIX): `compile returns:` and `matching returns:` (`regex.rs:49-55`). A program that tested the old text, or relied on `false` for a match error, sees the reference's behaviour. |
| A match error in `.matches` and `.split` | **Changed**: refused (D318, F235). The reference panics and Bund2 hung, so no program could rely on either. |
| `string.grok`: gated, answers | **Preserved exactly** **[Q7]**. |
| `len` counting bytes; `at` counting from 1 | **Preserved exactly** **[Q2]**. `string.len` and `string.at` are new words with their own units, and each doc comment names the difference. |
| `0 [ … ] at` and `at.` on a LIST | **Fixed** (F236, FIX): the reference panics, and Bund2 already refuses as the reference refuses every other index outside the list. This RFC changes nothing there; criterion 5 pins it. |
| `+`, `*` and the other operations on strings (F64) | **Preserved exactly.** |
| `format`, the case words, the tokenizers, `string.prefix`, `.suffix`, `.wildcard`, `.distance.*`, `.fuzzymatch`, `.deunicode`, `.wrap.english`, `.expressionmatch` (F75) | **Preserved exactly**; untouched. `string.wildcard` shares `pattern_match` but cannot fail. |
| The string words' operand order | **Kept by the new words** **[D319]**: the subject on top, as every reference string word has it. |
| `bund2-syntax`'s `LETTER` and `SYMBOL` | **Changed to the reference's** (F232, FIX). Programs holding `ͅ`, `Ⅷ` or `‐` in a name stop parsing, as on the reference. |
| `bund2-syntax`'s whitespace | **Changed to the reference's** (F234, FIX). Programs separating terms with U+00A0, U+2003 or another non-grammar space stop parsing, as on the reference. That holds wherever `bund2_syntax::parse` is called: scripts, `bund2 check`, the REPL, and every word that parses a run-time string (F116's path), so code a program builds with such a space, `160 char.from_code` once M1 lands, is refused too. The same reach applies to F232's row. |
| `bund2-syntax`'s S1 and F63 deviations, F49, F50, F51, F61, `MAX_NESTING` | **Preserved exactly.** §S9's test lists the files they affect. |
| `os::Context` | **Extended** by five bound fields (§S6). A value an embedder writes into them directly, past what D336 accepts on the target, is refused when a parse, `peg.match`, check or walk reads it **[D337]**. |
| A parse's memory, time and the finished tree | **New**, and bounded **[D329, D331, D332]**. Every node written counts against `nodes`, and a memo hit counts its subtree's whole size, so the tree, the values it becomes and its walk are bounded by `nodes` (§S6). A walk of any tree counts its nodes too (§S7). The pending stack is bounded by `nodes`, and the child list by `nodes` + `memo`, however deep `silent` rules nest, and so are the stacks that expand splices and turn the tree into values; the memo, with the forms its entries store, by `memo` **[D332]**; the open frames' forms by `depth` × 16; in bytes, about 1.1 GiB at the default bounds once allocated, and about 1.4 GiB at the parse's peak; the memo, its forms, the pending stack and the engine's stack are dropped before the tree becomes values, which take `nodes` × (about 1.3 KiB and the longest rule name), measured, about 1.3 GiB at the default `nodes` with short names, so the word peaks at about 2.1 GiB while it turns the tree into values (§S6) **[D333, D335]**; and the time by `steps`, the check's too, every vertex, edge and evaluation of its passes counted **[P28]**: a polynomial grammar on a long text, or a grammar of shared values (§S5), is refused at `steps`. `peg.match` makes no `silent` start rule's root, so it can match at a `nodes` at which `peg.parse` and `peg.try` are refused (§S5). |
| A parse whose tables the machine cannot hold | **New** **[D334, D335, D336, D337, D338]**. A parse word within the default bounds needs up to about 1.4 GiB while it parses, and up to about 2.1 GiB, more by the rule names, while it turns the tree into values, the parse's tables but the node arena, the child list and the text dropped by then (§S6). A machine that cannot allocate that aborts the process, as any Rust allocation does, and the program's state is lost; no word refuses it. A program on a smaller machine lowers the bounds: `memo` and `nodes` bound every row but the text and the stack, which `input` and `depth` bound, and no bound sets the rule names. A bound whose tables would pass `isize::MAX` − 15 on the running target is refused when it is set **[D336]** and when a word uses it **[D337]**, and a grammar whose own buffers, hash tables included, would pass it is refused by the check or the cache's lookup **[D338]**, so neither hashbrown's nor `RawVec`'s capacity-overflow panic is reached by a PEG word; on a 32-bit target that refuses values and grammars a 64-bit one accepts. Elsewhere this RFC keeps D37: every new word that builds a STRING or a LIST reserves it first and refuses `the result cannot be held`, as `*` does (§S1), and a walk is refused at `nodes` rather than abort. The existing words this RFC leaves unchanged keep their own behaviour. |
| Memory a thread holds | **Extended** by two caches, per thread **[P22]**: at most 64 compiled patterns (§S4) and 16 checked grammars (§S6). Each bounds the number of entries, not their size, so a thread keeps up to 16 grammars of any size alive after the program and its VM have dropped them. A VM spawned on its own thread starts with both empty; two VMs an embedder runs on one thread share them. Neither changes an answer or a refusal: a grammar hit is refused at `depth` or `steps`, whichever its check would pass first (§S6). |
| `bund2_api::Vm` | **Unchanged** **[P22]**. The caches are `thread_local!`s in `bund2-stdlib`, so the trait gains no method and `bund2-api` names no `fancy_regex` type. Sharing them is unobservable, unlike `Vm::rng`'s generator, which is why that one is per VM (§S4). P22's alternative, a defaulted `Vm` method, would extend this embedder-facing trait beside `os::Context`. |
| Unicode versions | **New**: the class words follow the toolchain's `std`, and `LETTER` and `SYMBOL` follow pest 2.9.4's Unicode 18.0.0 (§S3). The two can disagree on a recently assigned character, and the doc comments say so. A form's shown text follows the toolchain's `char::escape_debug`, and a frame keeps forms by that text, so a toolchain that escaped other characters could change which 16 forms an error shows and whether it ends `…`, not only how they look (§S6). |
| A grammar of shared values | **New**: checked, hashed and compared once per distinct value, and answering the same problems as the same grammar unshared, a misplaced `atomic` or `silent` included, since that problem belongs to the LIST that holds it (§S5). A grammar nested deeper than `depth` is refused, shared or not: at `depth`, or at `steps` if a pass passes that bound first. Elsewhere sharing never adds to a bound: the other passes refuse a shared grammar at `depth` or `steps` only where the same grammar unshared would be refused too, and may pass one where that is refused. |
| `peg.check`'s answer | **New**, and bounded **[D339]**: at most 16 problems in code-point order, then `"…"`, whatever the grammar; the check's memory for them is at most 18 STRINGs, the 17 kept and one being compared (§S5). pest reports every error (§S10). |
| `string.regex.replace`'s answer | **New**, and `try_replacen`'s: when `r` holds no `$` the word walks `find_iter` and pushes `r`, as `try_replacen`'s fast path does; otherwise it walks `captures_iter` and expands `r` with the same `Expander`, into a reserving writer. The two paths differ after an empty match, `\G` the case, as they do in `fancy_regex`; an answer too large to hold is refused, not a panic (§S1). |
| A string word's answer too large to hold | **New**: refused as `the result cannot be held`, whether its size passes the target's limit or the allocator fails, so one program can be refused on one machine and answered on another, as `*` and the pads already are (§S1). The engine refuses only by the pointer width (§S6). |
| A cache lookup past the equality's budget | **New**: a miss, so the grammar is checked and compiled anew and stored beside the equal entry, the least recently used of the 16 evicted; each later lookup of it misses alike. Time and the cache's contents change, never an answer or a refusal (§S5, §S6). |
| A parse error's expected set | **New**, and bounded **[D331]**: at most 16 forms, then `…`, in the refusal and in `peg.try`'s `expected`; a `chars` form is cut at 32 characters, and two forms with the same shown text are one, for example two literals longer than 32 characters and alike in their first 31 (§S6). pest lists every rule attempted (§S10). |
| `UNVARIED` | **Extended**, in sorted order, by the nine new fixed-effect words with three or more operands. |
| `bund2 words` | **Extended** by exactly the forty-two names. |
| `Cargo.lock` | **Changed**: `pest`, `pest_derive`, `pest_generator` and `pest_meta` move from 2.9.0 to 2.9.4 for the whole workspace, because the dev-dependencies pin `=2.9.4` (`pest` in `bund2-syntax`; `pest` and `pest_derive` in `bund2-cli`, for criterion 10's reference trees) and Cargo keeps one compatible version. `jsonpath-rust` 0.7.5 asks for `pest = "2.0"`, so it accepts 2.9.4. Its tests, and the JSONPath words' tests, must pass unchanged. |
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
words added so far. Criteria 9 and 10 are checked at M3 on grammars of
their own, written in the tests; their parts marked *(M4)* use §S8's
grammars and are checked when M4 ships them. Criterion 13 is M4's.

1. **Numbers unchanged** *(per milestone)*. `cargo xtask conform` reads
   143/159, CEILING 143/159. `cargo xtask coverage` reads `IMPLEMENTED`
   597/602 and `COVERAGE` 577/602.
2. **Names and effects** *(per milestone)*.
   - `bund2 words` gains exactly the milestone's names: 27 after M1, 32
     after M2, 41 after M3 and 42 after M4.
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
   - `0 [ 10 20 ] at` and its `.` form refuse as `AT returned: NO DATA`
     (F236);
   - `"(\d)(\d)" "a12" string.regex.matches` is `[ "12" ]`;
   - `"(a" "x" string.regex.matches`'s compile refusal text;
   - `string.grok` is absent from the default build.

   The existing `library_string` tests pass, except those that M2
   deliberately changes under criterion 7.
6. **M1's primitives.**
   - Fixed cases for every row of §S3, on ASCII, on `"héllo"`, on
     `"日本語"`, and on a text with `e` and U+0301.
   - Every row of §S3's refusal texts, by its text, for each word the row
     names; and the operand-kind refusal of each word's first operand.
   - `string.find` and `rfind` with an empty needle.
   - `string.replace.n` with `n` 0.
   - `string.pad.left` of a text already too long.
   - `string.pad.left` with a width of 4 611 686 018 427 387 904 is
     refused as `the width 4611686018427387904 cannot be held`, and the
     process does not abort.
   - `char.from_code` of −1, of 55296 (a surrogate) and of 1114112, each
     refused.
   - `"," ",a,,b," string.split` answers five pieces, three of them empty.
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
     INTEGER, and when it takes a value it was not given. After the
     INTEGER refusal, the recorded stack is as deep as it was once the
     operands were pulled, the INTEGER gone **[P23]**.
   - A `replace.with` lambda that fails on the second of three matches is
     reported inside the word's refusal, and is not run a third time.
   - **F233**: `"(a" "x" string.regex` and its `.` form refuse with
     `STRING.REGEX compile returns: …` and `STRING.REGEX. compile returns:
     …`, as the oracle does.
   - **F235 and D318**: the pattern `(a|aa)*(?=b)\\1`, against forty `a`s,
     is refused as `<NAME> matching returns: …` by `string.regex`,
     `.matches`, `.split` and each new regex word. Each refusal is returned
     within ten seconds, so the test cannot hang.
   - A word-boundary pattern, `\bx\b`, is matched and answered, since a
     hard pattern errs only when it backtracks past the limit.
8. **The caches.**
   - A test compiles 65 distinct patterns and then the first again, and
     asserts that the answers equal an uncached compile's. A unit test of
     the cache asserts that its size never passes 64. A pattern that fails
     to compile is refused the same way twice.
   - The grammar cache never holds more than 16 grammars.
   - A modified copy of a cached grammar, a rule added with `set` between
     two `peg.parse`s, is checked again, and the second parse follows the
     copy.
   - With its hash replaced by a constant in a unit test, two different
     grammars still answer their own parses.
   - With `[ "rep" [ "ref" "e" ] 4 4 ]` cached, the same grammar with `4.0`
     as the minimum is checked anew and refused for its FLOAT minimum.
   - A grammar of 2 000 rules, whose check takes more than 2 000 steps,
     cached with `peg.bound.steps` at its default, is refused at `steps`
     when the bound is lowered to 1 000, as it is in a fresh VM
     **[P28]**.
   - A VM spawned on its own thread after a parse starts with both caches
     empty **[P22]**.
   - A `replace.with` lambda that calls `string.regex` and `peg.parse` runs
     to its answer, so no cache is borrowed while it runs. A unit test
     asserts the regex cache's entry type is `Rc<Regex>`.
   - **A hit respects `depth`** (§S6). 100 000 rules `r_i`, each `[ "choice"
     "x" [ "ref" "r_i+1" ] ]` and the last `"x"`, pass `peg.check` with
     `peg.bound.depth` at 1 000 000. With the bound then lowered to 65 536,
     `peg.parse` of `x` is refused at `depth`, by the components pass's
     path (§S5), as it is in a fresh VM on a fresh thread, and as it is
     from a second VM on the same thread.
9. **Grammars checked.**
   - `peg.check` answers `[]` for each grammar in §S8 *(M4)*.
   - For each row of §S5's problem table but left recursion, a grammar
     with only that problem answers exactly one STRING, the row's text,
     `WHITESPACE` of `[ "not" "x" ]` included, and `"<op>" takes 1
     operand, not 2` in the singular.
   - `[ "star" [ "opt" "x" ] ]` answers one STRING, the "cannot fail" one.
   - A grammar with an undefined `ref` and a `WHITESPACE` of `[ "opt" "x"
     ]` answers only `rule <x> is undefined (referred to by <r>)`, since
     the analyses do not run over a grammar with a shape problem.
   - `{ "a" [ "seq" [ "ref" "a" ] "x" ] }` answers `[ "rule a is
     left-recursive (a -> a)" ]`. A two-rule cycle between `a` and `b`
     answers two STRINGs, `rule a is left-recursive (a -> b -> a)` and
     `rule b is left-recursive (b -> a -> b)`, as pest's test has them
     (`validator.rs:1810`, `:1817`).
   - `[ "rep" [ "opt" "x" ] 4 4 ]` passes, as pest passes `("x"?){4}`.
   - `{ "s" [ "star" [ "class" "EOI" ] ] }` answers `[ "rule s: expression
     inside repetition is non-progressing and will repeat infinitely" ]`,
     as pest refuses `s = { EOI* }`; `[ "star" [ "not" "x" ] ]` and `[
     "star" [ "class" "SOI" ] ]` the same; `[ "star" [ "and" [ "opt" "x" ]
     ] ]`, `[ "star" [ "rep" "x" 0 3 ] ]`, `[ "star" [ "plus" [ "opt" "x"
     ] ] ]` and `[ "star" [ "ref" "a" ] ]` with `a` a `ref` to `b` and `b`
     `[ "star" "x" ]` the "cannot fail" one; `[ "star" [ "plus" [ "and"
     "x" ] ] ]` the non-progressing one; and `[ "star" [ "chars" "ab" ] ]`
     and `[ "star" [ "class" "NEWLINE" ] ]` pass: one case per row of
     §S5's table.
   - **Once per rule.** The forty-one-rule grammar `r0` … `r40`, with
     `r_i` a `seq` of two `ref`s to `r_i+1`, `r40` `[ "opt" "x" ]`, and a
     rule `s`, a `star` over `[ "ref" "r0" ]`, answers its one problem,
     `rule s: expression inside repetition cannot fail and will repeat
     infinitely`. An instrumented Rust test asserts that the two analyses
     take at most 2 × (vertices + edges) steps of the compiled graph
     (§S5), where pest's walk would take about 2⁴⁰ steps.
   - Under `a = [ "ref" "a" ]` and `s = [ "star" [ "ref" "a" ] ]`, `peg.check`
     answers the left-recursion string and no repetition problem, the
     least fixed point's answer (§S5).
   - The left-recursion texts are pinned by hand against `pest_meta`'s
     source and tests (`validator.rs:656-657`, `:1794`, `:1810`, `:1817`),
     since `pest_derive` refuses a left-recursive grammar at compile time
     (`pest_generator-2.9.4/src/lib.rs:113`, whose `consume_rules` runs
     `validate_ast`) and no test crate holding one would build.
   - **Left-recursive grammars** **[P27]**. `s = [ "ref" "m" ]`, `m = [
     "choice" [ "seq" [ "ref" "p" ] [ "ref" "s" ] ] "" ]`, `p = [ "ref" "m"
     ]` answers, in code-point order, `rule m is left-recursive (m -> p ->
     m)`, `rule m: expression cannot fail; following choices cannot be
     reached`, `rule p is left-recursive (p -> m -> p)` and `rule s is
     left-recursive (s -> m -> s)`. pest's three answers for the same
     grammar, measured on `pest_meta` 2.9.4, are pinned beside them by
     hand.
   - **The answer's bound** **[P28, D332, D339]**. A cycle of 31 rules
     gives 31 strings, each showing its whole chain of 32 names, and
     `peg.check` answers the first 16 of them in code-point order, then
     `"…"`. A cycle of 32 rules and one of 40 give 32 and 40 strings, each
     showing its first 31 names, then ` -> … -> <r>`, so `rule r0 is
     left-recursive (r0 -> r1 -> ` and so on to `r30 -> … -> r0)`, and
     answer their first 16 and `"…"` likewise. A cycle of 16 rules answers
     its 16 strings and no `"…"`. A cycle of 30 000 bare `ref` rules, 60 000 vertices on a
     search's path and so within the default `depth`, is refused at
     `steps`, and the process does not abort.
   - **A shared `choice` on the search's path** (§S5). `N` rules `r_i`,
     each holding one shared `[ "choice" [ "ref" "r0" ] … [ "ref" "rN-1" ]
     ]` as its whole expression, answer for `N` = 200 the same strings as
     the same grammar built unshared, and for `N` = 2 000 are refused at
     `steps`. An instrumented test asserts that every vertex entered and
     every edge examined counts a step, and that no search walks an
     expression again once it has walked it to the end.
   - **Shared values** (§S5). One `[ "bogus" ]` value held, through `dup`,
     as rules `a` and `b`, answers `rule a: unknown operator "bogus"` and
     `rule b: unknown operator "bogus"`, as the same grammar built unshared
     does. A rule of 64 doublings of `[ "opt" "x" ]`, each level `[ "seq"
     v v′ ]` with `v′` a `dup` of `v`, passes the check. An instrumented
     test asserts that the shape walk, the hash and the equality each
     visit at most 195 heap values, 129 LISTs and 66 STRINGs, not
     counting the grammar's MAP, and that
     the analyses take at most 2 × (vertices + edges) steps.
   - **A shared operand placed twice** (§S5). With `e` `[ "opt" "x" ]`,
     placed twice with `at` into rule `s`'s `[ "star" [ "seq" e e ] ]`,
     `peg.check` answers `rule s: expression inside repetition cannot fail
     and will repeat infinitely`, as the same grammar built unshared does.
   - **A problem of place** (§S5). One `[ "atomic" "x" ]`, taken twice
     from a LIST with `at`, as rule `a`'s whole expression and as the
     first item of `b`'s `[ "seq" … "y" ]`, answers only `rule b: "atomic"
     is allowed only as a rule's whole expression`, as the same grammar
     built unshared does, and so does the grammar with the rules' roles
     swapped.
   - **The nesting is refused exactly** (§S5). A value nested 40 000
     deep, held by rule `a` directly and by rule `b` under 40 000 further
     levels, is refused at `depth` with the default bound, built shared and
     built unshared alike, though the shape walk meets it first through
     `a`; with `depth` at 100 000 both pass. An instrumented test asserts
     that the shared value is walked once.
   - `[ "star" [ "star" [ "opt" "x" ] ] ]` answers one STRING, where pest
     gives two errors (§S10).
   - **Every shown name is cut** **[P29]**. A rule named with 40 `a`s that
     refers to no rule `b` answers `rule b is undefined (referred to by
     …)`, the referrer shown as 31 `a`s and `…`.
   - `peg.parse` refuses each bad grammar with the first problem in
     `peg.check`'s order.
10. **Parsing.**
    - *(M4)* For each grammar in §S8, there are texts that parse, and texts that
      fail at a stated line, column and expected set. They are committed as
      fixtures with their expected trees and errors (D21).
    - **The trees have an independent oracle** *(M4)*. The JSON, CSV and
      arithmetic grammars are also written as `.pest` files in a
      `bund2-cli` test, compiled by `pest_derive` 2.9.4. Each fixture's
      `peg.parse` tree equals pest's pairs, mapped node for node, except
      where §S10's table lists a difference: pest's `EOI` node, and the
      root of a silent start rule (P11). No `.pest` file has the shape
      pest's lister rewrites (§S8). The error positions, lines, columns
      and `expected` sets are written by hand, by §S6's rules, since
      pest's differ by design (§S10).
    - **Each difference in §S10's table has one fixed case** in that test.
      The rows about a grammar's problems, the left-recursion message, the
      other problem texts, the problems and the names of a left-recursive
      grammar, a long chain, and two equal problems at two places, are
      pinned by hand against `pest_meta`'s source and measurements, as
      criterion 9 says, since `pest_derive` refuses each grammar at compile
      time. Every other row runs on both engines. Among them, `[ "seq" [ "star" [ "seq" "a" "b" ]
      ] "a" ]` refuses `ab`, where pest's `("a" ~ "b")* ~ "a"` answers
      `a`, and `kw` on `abx` fails at column 3, where pest says column 1.
    - **`expected`'s form.** `")"`, `"-"` and `ASCII_DIGIT` failing at one
      position are shown in that order. A literal holding `"`, `'`, `\`, a
      newline, U+00A0 and U+0301 is shown escaped as §S6 measures it. A
      short match beside a failed `EOI` shows `end of input` once.
    - **Lookaheads** **[P24]**. `{ "s" [ "seq" [ "not" "x" ] [ "class" "ANY"
      ] ] }` on `x` is refused as `line 1, column 1: expected not "x"`, and
      `peg.try` answers `position` 0 and `expected` `[ "not \"x\"" ]`. A
      `[ "seq" [ "and" "ab" ] [ "class" "ANY" ] ]` on `ax` fails at column
      1 with `expected "ab"`.
    - **Which lookaheads record** **[D327]**. `[ "seq" [ "and" [ "star" [
      "class" "ANY" ] ] ] "a" "b" ]` on `ax` fails at column 2 with
      `expected "b"`: the successful `and` adds nothing. `[ "seq" [ "not" [
      "not" "x" ] ] [ "class" "ANY" ] ]` on `y` fails at column 1 with
      `expected not ""` **[P26]**. `[ "not" [ "star" [ "class" "ANY" ] ] ]`
      ahead of a 100-character text shows the first 31 characters and `…`
      in its quotes.
    - **The memo cannot change an error.** `{ "WHITESPACE" [ "chars" " " ]
      "s" [ "seq" "a" [ "ref" "WHITESPACE" ] ] }` on `a`, where the skip
      reaches `WHITESPACE` at 1 before the `ref` does, fails at column 2
      with `expected " "`, as it does with the memo disabled in a unit
      test. For each fixed case of this criterion, that test also asserts
      the same error with the memo disabled.
    - **The skip** **[P25]**. With `WHITESPACE` `[ "chars" " " ]`, `[ "seq"
      [ "class" "SOI" ] "a" [ "opt" [ "seq" "b" "c" ] ] [ "class" "EOI" ]
      ]` on `a b` fails at column 4 with `expected "c"`, where pest says
      `expected WHITESPACE`.
    - Column counting after `\r\n` and after a lone `\r` matches
      `pest::Position::line_col` on the same texts.
    - An inner node has no `text`, and a leaf's `text` is its span's
      characters (D321).
    - A plain rule called at one position from an `atomic` rule and from a
      non-atomic one answers each caller as an unmemoised parse would
      (§S6's memo key).
    - `peg.try` refuses, as `peg.parse` does, a bound passed, a start rule
      not in the grammar and a start rule that is not a STRING **[P19]**.
    - `peg.try` answers `ok` `true` and the tree for a text that parses.
      For one that does not, it answers `ok` `false`, an `error` equal to
      `peg.parse`'s reason for the same text, and `position`, `line`,
      `column` and `expected` as §S6 gives them **[D323]**.
    - `peg.match` on a prefix answers its length and `true`; on no match,
      `0` and `false`.
    - Implicit `WHITESPACE` and `COMMENT`, `atomic`, `silent`, the root
      node, and skipping inside `plus` and `rep` behave as §S5 says, with
      one fixed case each. A grammar with `WHITESPACE` and no `SOI` or
      `EOI` items refuses `"a b "` (§S8's README).
    - **`rep` and the skip.** With `WHITESPACE` `[ "chars" " " ]`, `[ "rep"
      [ "opt" "x" ] 0 3 ]` and `[ "rep" [ "opt" "x" ] 2 2 ]` each accept `"
      x"`, as pest's `"x"{0,3}` and `("x"?){2}` do, and with `e` `[ "opt"
      "x" ]`, `[ "rep" [ "ref" "e" ] 0 3 ]` on `" x"` makes `e` at 0..0,
      `WHITESPACE` at 0..1, `e` at 1..2 and `e` at 2..2, as pest's `e{0,3}`
      does (all measured on 2.9.4). With `WHITESPACE` `[ "silent" [ "chars"
      " " ] ]`, it makes the three `e` nodes alone.
    - **A long literal** **[P29]**. A literal of 40 `a`s failing at column
      1 is shown as its first 31 characters and `…`, in its quotes, and so
      is a `chars` of 40 characters, after `one of`.
    - **At most 16 forms** **[D331]**. A `choice` of 20 literals `"a00"` …
      `"a19"`, all failing at column 1, is refused with the first 16 in
      code-point order joined by `, `, then `, …`, and `peg.try`'s
      `expected` is those 16 STRINGs and `"…"`. A `choice` of 16 is shown
      whole, the last after ` or `, with no `…`. A unit test runs each
      fixed case of this criterion against frames that keep every form,
      and asserts the same first 16 forms and the same mark.
    - **A marked frame moves farther** **[D331]**. `s` `[ "choice" "b" [
      "seq" "a" [ "ref" "w" ] ] ]`, with `w` a `choice` of the 20 literals
      above, on `az` is refused at column 2 with the first 16 and `, …`,
      and `peg.try`'s `expected` ends with `"…"`.
    - **Kept in the order shown** **[D331]**. A `choice` of the literal of
      U+0022 alone (`34 char.from_code`) and the 16 literals `"#0"` …
      `"#f"`, all failing at column 1, is refused with `"#0"` … `"#f"`,
      then `, …`: shown, `"\""` sorts after them all, though `"` comes
      before `#`. A `choice` of the literal of U+00A0 alone and `"a00"` …
      `"a15"` is refused with `"\u{a0}"` and `"a00"` … `"a14"`, then `, …`.
    - **Equal shown texts take one place.** A `choice` of two 40-character
      literals, 31 `c`s then 9 `x`s and 31 `c`s then 9 `y`s, and the 15
      literals `"b00"` … `"b14"`, all failing at column 1, is shown whole:
      16 forms, the cut `"ccc…"` last, after ` or `, with no `…`. Two forms
      kept by their whole text would be 17, and the error would end `, …`.
      So is the same `choice` with the two long literals replaced by 31
      `c`s and `…`, 32 characters, and 31 `c`s and 9 `x`s.
    - **Two `not`s shown alike are one.** With `s` `[ "choice" [ "not"
      "ab" ] [ "not" [ "seq" "a" "b" ] ] ]` the start rule, in a grammar
      with no `WHITESPACE` or `COMMENT`, `peg.try` on `ab` answers `ok
      false`, position 0, and `expected` `["not \"ab\""]`: both are
      recorded at 0 as one form. With `s` `[ "choice" [ "not" [ "seq" [
      "rep" "c" 31 31 ] [ "rep" "x" 9 9 ] ] ] [ "not" [ "seq" [ "rep" "c"
      31 31 ] [ "rep" "x" 10 10 ] ] ] ]` on 31 `c`s and 10 `x`s, the two
      bodies match spans of 40 and 41 characters alike in their first 31,
      whose shown texts are built from `s` when they fail, and `expected`
      holds the one form `not "` and 31 `c`s and `…"`.
    - **`rep`'s fixed point.** `[ "rep" [ "opt" "x" ] 0
      9223372036854775807 ]` passes the check and parses `xx`, with an
      instrumented count of three copies. `[ "rep" [ "opt" "x" ]
      9223372036854775807 9223372036854775807 ]` and `[ "rep" "" 1000000000
      1000000000 ]` each parse the empty text in one copy, in a grammar with
      no `WHITESPACE` or `COMMENT`. With `k` `"a"`,
      `[ "rep" [ "opt" [ "seq" [ "ref" "k" ] "z" ] ] 0 9223372036854775807
      ]` stops after one copy on `a`, in the same kind of grammar, and
      fails at once, not at `nodes`.
      With `e` `[ "opt" "x" ]`, `[ "rep" [ "ref" "e" ] 0 3 ]` on the empty
      text makes three `e` children, two of them memo hits on the first's
      node, as pest's
      `e{0,3}` does (`unroller.rs:50-63`); with `max` 9223372036854775807
      the same parse is refused at `nodes`.
    - **Refusal order.** A wrong-kind operand beside a bad grammar is
      refused for the operand; a text past `input` beside a bad grammar
      for `input`; a bad grammar beside a missing start rule for the
      grammar (§S1).
11. **Bounds.**
    - For each of the five bounds, a parse that passes it is refused with
      its text and with its operands spent. The same parse succeeds after
      the bound is raised.
    - **`steps`** **[D329]**. A rule of 64 doublings of `[ "opt" "x" ]` is
      refused at `steps` on the empty text, and `?try` catches the
      refusal. With `WHITESPACE` `[ "chars" " " ]`, `[ "seq" "a" "b" ]`
      parses `a`, 1 000 spaces and `b`, and an instrumented count of the
      skip's steps, each repetition of its `star` and each `WHITESPACE` it
      runs, is at least 2 000; with `steps` lowered to 1 000 the same parse
      is refused at `steps`. §S6's quadratic grammar on 10 000 letters, with `steps` at
      1 000 000, is refused at `steps`, and passes at the default. A unit
      test asserts the same count of steps for the same parse twice.
    - A grammar that doubles its tree at each of sixty rules is refused at
      `nodes` (§S6).
    - A VM spawned after `peg.bound.*` inherits the value.
    - **[D336]** A unit test of the formulas, given `isize::MAX` as an
      argument, asserts §S6's 32-bit table at 2³¹ − 1: each value there
      accepted and the next refused, `input`'s 536 870 908 and
      536 870 909 among them. On the CI's 64-bit build,
      `peg.bound.depth` at 2⁵³ is accepted and at 2⁵³ + 1 refused with
      `PEG.BOUND.DEPTH returns: the bound is too large for this target`,
      and the bound keeps its value; `peg.bound.memo` at 7 × 2⁵³ is
      accepted and at 7 × 2⁵³ + 1 refused likewise; with `nodes` at
      2⁵⁷ − 4 194 304, `memo` raised by one is refused; and each bound,
      set to its 64-bit threshold, is accepted lowered to 1, as each is,
      in the unit test, from its 32-bit limit.
    - **[D337]** A `Context` whose `depth` field is written directly to
      2⁵³ + 1, on the 64-bit build, makes `peg.parse`, `peg.try`,
      `peg.match`, `peg.check` and `peg.walk` each refuse with
      `PEG.BOUND.DEPTH returns: the bound is too large for this target`,
      the operands spent, and, with a counting allocator, before any of
      the word's tables is allocated; with a grammar operand that fails
      its check as well, the report is still the bound's. With the field
      so, `peg.bound.nodes 1` is refused and `peg.bound.depth 65536`
      accepted.
    - **[D338]** A unit test of the check's growth, given a limit in place
      of `isize::MAX`, as D336's is, through the same check before growth
      that ships, refuses a grammar whose compiled form would pass it,
      with `PEG.CHECK returns: the grammar is too large for this target`
      from `peg.check`, and with `PEG.PARSE`, `PEG.TRY` and `PEG.MATCH`
      from the parse words, the operands spent, and no panic; so does a
      grammar whose shape walk's map of values would pass it, a hash
      table's case; and so does a cache lookup whose equality's pairs
      would.
    - **[D339]** `peg.check` of a grammar with 17 problems answers the
      first 16 and `"…"`, and with 16 answers them without `"…"`. The
      R × V grammar, one shared `seq` of 20 000 LISTs, each an operator
      of its own unknown name, made the expression of 20 000 rules with
      `dup`, `steps` set to 2³⁰, answers 16 STRINGs and `"…"`: its
      4 × 10⁸ problem strings are distinct, and its steps, even counting
      each of its about 40 000 distinct values once for every rule, are
      about 8 × 10⁸, under 2³⁰. An instrumented count of the problem
      STRINGs alive never passes 18, the 17 kept and the one compared; `peg.parse` refuses it with
      the least.
    - **[D337]** In D336's unit test at 2³¹ − 1, a `Context` whose `memo`
      is 2²⁵, `nodes` at its default, is refused naming
      `PEG.BOUND.MEMO`; one whose `nodes` and `memo` are each within their
      own rows and whose sum passes the child list's names the larger.
    - **Answers that cannot be held** (§S1). With §S1's limit set by the
      test in place of `isize::MAX`, each of `string.replace`,
      `string.replace.n`, `string.join`, `string.split`, `string.chars`,
      `string.regex.find_all`, `string.regex.replace` and
      `string.regex.replace.with` refuses an answer past it with `the
      result cannot be held`, the operands spent, and the process
      survives; among them `"a"` 2²⁰ times, each replaced by a 4 KiB
      `r`, and `r` `"$0$0"`. `string.regex.replace` answers the same as
      `try_replacen` on §S4's cases and on `$1`, `${name}`, `$$` and an
      undefined group, and on `\G` against `b`: `Xb` with `r` `X`, `XbX`
      with `r` `${0}X`.
    - **The cache's equality is bounded** (§S5). Two equal grammars, one
      tree of forty levels of 64 distinct LISTs each, shared differently,
      are looked up one after the other: each level's 64 LISTs
      alike in content and each holding the 64 of the level below, in an
      order that differs between the two so that every pair of a level
      is compared. An instrumented count shows the pairs compared reach
      the budget, the sum of the two values' distinct heap values, and
      stop there; the lookup misses, and the second's answers equal an
      uncached check's. As a control, the first grammar looked up again,
      and an equal one shared alike, are hits within the budget.
    - A grammar nesting 1 000 000 `seq`s deep, built at run time, is
      refused by `peg.check` at `depth`.
    - A text of 1 000 000 `(` against a recursive rule is refused by the
      parse at `depth`.
    - The process does not abort in either case (F116).
12. **Each key once.** The grammar `a ← "x" a "y" / "x" a "z" / "x"` takes
    exponential time without memoisation. Against thirty-one `x`s followed
    by thirty `z`s, which it parses in full, a Rust unit test asserts two
    things:
    - each `(rule, position, atomic, lookahead)` key is evaluated at most
      once;
    - the memo never holds more than rules × (length + 1) × 4 entries.

    No wall-clock bound is asserted, and none is claimed (§S6).
    - **Memory is bounded by the bounds.** The engine's node, entry, memo
      entry and form types are `Copy`, which a unit test asserts, so none
      holds text. Instrumented tests assert:
      - that no frame holds more than 16 forms, that a memo entry stores
        only the forms its frame recorded, and that the memo's entries
        and stored forms together never pass `memo`, on `w` a `choice` of
        the 1 000 literals `"y000"` … `"y999"` and then `"x"`, and `s` a
        `star` of `[ "ref" "w" ]`, over 1 000 `x`s **[D331, D332]**; with `memo` set above the
        entries alone and below the entries and forms, the same parse is
        refused at `memo`;
      - that §S6's construction on `aaaa`, whose splices nest 80 000
        deep while the engine's stack stays below 41 000, parses and is
        turned into values at the default bounds, with no refusal, and
        that the expansion's stack never passes the child list's length
        and one;
      - that the same construction with every `silent` removed answers a
        tree 80 002 nodes deep at the default bounds, which `peg.walk`
        refuses at the default `depth` and walks with `depth` at 100 000;
      - by `size_of`, that the memo's `(key, entry)` pair takes at most
        80 bytes, a pending entry 32, a node 48, a form 24, an engine
        stack entry 512, the check's and the walk's stack entries at most
        512, the conversion's expansion entry 32 and a value 16;
      - that a failed rule's memo entry is a hit that fails, with no
        entry pushed, on `s` `[ "choice" [ "seq" [ "ref" "t" ] "x" ] [
        "seq" [ "ref" "t" ] "y" ] ]` the start rule, `t` `"b"`, on `y`:
        `peg.try` answers `ok false`, position 0, `expected` `["\"b\""]`,
        and an instrumented count shows `t` evaluated once and hit once.
        A failure stored as a success that left nothing would let the
        second alternative match;
      - with a counting allocator, in a test binary of its own run on one
        thread, that the parse of the 100 `silent` rules case below, with
        `input`, `nodes`, `memo` and `depth` each set just above what it
        needs, holds at its peak, counting live bytes from the engine's
        start, after the check, the compilation and the cache's insert,
        to the drop of its tables, no more than §S6's formulas give at
        those bounds with the largest one row's growth; and,
        instrumented, that the memo, its forms, the pending stack and the
        engine's stack are freed before the first value is built;
      - with the same allocator, in bytes requested, that the values of a
        tree of 100 000 leaves with one-character names and text take at
        most 1.5 KiB a node, of a chain of 100 000 inner nodes at most
        1.25 KiB a node, and that a grammar whose rule names are 1 000
        characters adds at least 1 000 bytes a node and its values take at
        most 1.5 KiB and 1 000 bytes a node;
      - that the child list, extended first by a range of 655 359
        entries, and the stored forms' list, appended 16 forms at a time,
        each have a power-of-two capacity, by `Vec::capacity`;
      - each `Vec` starting empty, that `s` `[ "plus" [ "ref" "a" ] ]`
        and `a` `"a"`, on `aaaaa`, refused at `nodes` set to 4, leaves the
        node arena's `Vec::capacity` at 4; that `p` `[ "seq" "(" [ "ref"
        "p" ] ]`, which passes the check at `depth` 4, on ten `(`, refused
        by the parse at `depth` 4, leaves the engine's stack's at 4; and
        that a walk at `depth` 4 of a tree ten nodes deep, `q` `[ "seq"
        "(" [ "opt" [ "ref" "q" ] ] ]` on ten `(`, parsed at the default
        bounds, leaves its stack's at 4: each count was checked
        before its push;
      - that `w` `[ "atomic" "a" ]`, `t` `[ "atomic" [ "ref" "w" ] ]` and
        `s` `[ "choice" [ "seq" [ "ref" "t" ] "!" ] [ "ref" "w" ] ]`, the
        start rule, on `a`, answers `s` with one child `w`, as pest does:
        `w`'s entry from inside `t` is not a hit for `s`;
      - that the silent root case below, on `aab` with `nodes` at 2,
        fails in `peg.try` with `end of input` at column 3, not at
        `nodes`; that `peg.match` on `aa` with `nodes` at 2 answers 2 and
        `true`, making no root; and that `s` `[ "silent" [ "opt" "x" ] ]`
        on the empty text answers a root `s` with no children;
      - that `s` `[ "silent" [ "rep" [ "ref" "x" ] 2 2 ] ]`, the start
        rule, and `x` `"a"`, on `aa`, parses with `nodes` at 3, the two
        `x` nodes and the root, and is refused at `nodes` at 2; and with
        `nodes` at 2 and `memo` at 2 is refused at `memo`, the two `x`
        entries filling it before the top entry;
      - that a plain start rule `s` `[ "seq" [ "ref" "x" ] ]`, `x` `"a"`,
        on `ab` with `nodes` at 1, is refused at `nodes` by `peg.try`,
        `s`'s node counted as it returns, while the same grammar with `s`
        `[ "silent" [ "seq" [ "ref" "x" ] ] ]` answers `ok false` with
        `end of input` at column 2;
      - that the pending stack never holds more entries than the nodes
        counted, and the child list never more than the nodes counted
        plus the memo entries, on §S6's four-chain construction, whose
        splice hits run the splice arm of both arguments, a regression
        case, since every entry pushed is counted;
      - that `s` `[ "seq" [ "ref" "t" ] [ "ref" "u" ] ]`, `t` `"a"` and
        `u` `"b"`, on `ab`, with `nodes` and `memo` both at 1, is refused
        at `nodes`: `u`'s node and memo entry would each pass, and the
        node is counted first;
      - that the child list never holds more than the nodes counted plus
        the memo entries, on 100 `silent` rules each holding the next and
        the last a `star` of `[ "ref" "x" ]`, with `x` `"x"`, over
        10 000 `x`s, with a plain start rule whose expression is a `ref`
        to the first.
    - **Linear in the tree** **[D329]**. `p` `[ "seq" "(" [ "opt" [ "ref"
      "p" ] ] ")" ]` on 100 000 nested `(` and their `)`, with `depth`
      raised, writes exactly 100 000 nodes, which an instrumented test
      asserts, and parses within the default `nodes`.
    - §S6's quadratic example on 10 000 letters, with `peg.bound.nodes`
      at 5 000, is refused at `nodes`, though its finished tree has one
      node: abandoned and memoised nodes count.
13. **The walk.**
    - `arith.bund`'s walk answers 7 for `1 + 2 * 3`.
    - A node with no action passes through, with its `children` replaced.
    - An action leaving 0 or 2 values is refused, and so is one that takes
      a value it was not given.
    - On ten committed texts, `json.bund` walked equals `json.to_value`. A
      Rust test compares the two values structurally, since `==` refuses
      LISTs.
    - With `peg.bound.depth` raised to 1 000 000, and `nodes` at its
      default, a tree 100 000 deep, from 100 000 nested `(`, walks to its
      answer, and the process does not abort. The tree's `text` totals at
      most the input's 200 000 characters (D321), which the test asserts.
    - A tree a program built, 64 levels of MAPs whose `children` hold one
      node twice through `dup`, is refused by the walk at `nodes`, and the
      process does not abort.
    - An action that switches the current stack is refused **[P20]**.
    - After each of the three refusals, the recorded stack is current and
      as deep as it was once the operands were pulled; what the lambda
      left above that is gone **[P23]**.
    - An action that drops the recorded stack is refused as "changed the
      current stack", and the stacks are as it left them.
    - Each row of §S7's table of trees the walk cannot read is refused
      with its text. A tree whose leaves an action turned into INTEGERs,
      the root passed through, is refused when walked again, as `a node
      is <kind>, not a MAP` with the INTEGER's kind name.
14. **Bund's grammar** (§S9). The differential test passes over every
    file it finds, at least 265, §S8's four included. Its allowed differences are listed by file and cause, each one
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
    - `clippy.toml`'s `disallowed-methods` lists
      `fancy_regex::Regex::replace`, `replace_all` and `replacen`, so the
      clippy run above refuses any call to them. Shipped code has no new
      `unwrap` or `expect`, which the workspace lints already deny.
18. **Dependencies** (M3). `Cargo.lock` holds `pest`, `pest_derive`,
    `pest_generator` and `pest_meta` 2.9.4 and no other version of them. `bund2-syntax`'s `[dependencies]` is still
    `bund2-value` alone. The `jsonpath` words' tests pass.
19. **Release notes.** The notes in `docs/release_notes/` for each release
    that ships a milestone list its words. The release that ships M2 also
    lists F233's and F235's changed behaviour. The one that ships M4 also
    lists the five bounds, `Context`'s new fields for embedders, and the
    fixes for F232 and F234, with the characters they affect.

## Implementation plan

| Milestone | Words | Also |
|---|---|---|
| M1 | 27: §S3 | a new module, `text`, in `bund2-stdlib` **[P14]** |
| M2 | 5: §S4 | the regex cache, over the existing words too; F233; F235 (D318) |
| M3 | 9: §S5, §S6 | the engine, the class table and its generator (§S5), `Context`'s bounds, the lock's move to pest 2.9.4 |
| M4 | 1: §S7 | §S8's examples, §S9's test, the fixes for F232 and F234, RFC-0003's amendment note, the fuzzer's `element` table, the release notes |

## Open questions

**Author's choices ruled by D317** (2026-12-21, P1–P14), every one as
recommended. P2 is superseded by D319 (2026-12-22). The table keeps the
alternatives for the record.

| | Choice | Ruled | Alternative |
|---|---|---|---|
| **P1** | Where positions start | 0, half-open spans, as `fancy_regex` and pest count; lines and columns from 1 | From 1, as `at` counts a LIST |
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
| **P12** | `peg.parse` and the end of the text | Must match all of it | As pest, a prefix is a success unless the grammar asks for `EOI`: pest's `state` answers `Ok` wherever the rule stopped, when neither its call limit nor its stack limit was reached (`pest-2.9.4/src/parser_state.rs:591-594`, the guard `limit_reached` at `:172-174`, set for `LimitKind::Call` or `LimitKind::Stack`, `:140-143`: Call by `enter` at `:187-194`, and by `enter_with_stack` at `:203-216`, which also sets Stack) |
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
| **P18** | What `expected` names | **A.** The terminals that failed at the farthest position (§S6) | **B.** As pest does: the outermost non-silent rules that failed there, or a lone child attempt (`pest-2.9.4/src/parser_state.rs:933-941`) |

**Author's choices added by revision 4, ruled by D322** (2026-12-22,
P19–P21), every one as recommended. The table keeps the alternatives for
the record.

| | Choice | Ruled | Alternative |
|---|---|---|---|
| **P19** | What `peg.try` answers besides a parse failure | **A.** Only a text that does not parse answers the error MAP. A bad grammar, a bad start rule, a bound passed and a wrong operand are refused, as by `peg.parse`, so the MAP always means "this text is not in the language" (§S6) | **B.** Every failure after the depth check answers a MAP, with a `reason` key for the ones that have no position |
| **P20** | What the walk checks of a lambda's stack | **A.** That the same stack is current, and that its depth is exactly `d + 1` when the lambda returns. A lambda that pops beneath the MAP and pushes back is not caught (§S7) | **B.** The VM also tracks the lowest depth reached during the lambda, so any pull beneath `d` is caught, at a cost on every pull |
| **P21** | How the new names are spelled | **A.** A dot before a variant, an underscore within a part, as Bund's existing names do. That renames revision 3's `string.trim_start` and `trim_end` to `string.trim.start` and `.end`, beside `string.pad.left` (§S1) | **B.** Revision 3's names, unchanged |

**The third review's choices, ruled by D323** (2026-12-23, D1 and D6),
both as recommended.

| | Choice | Ruled | Alternatives |
|---|---|---|---|
| **D1** | pest's rewrite of `(r ~ rest)* ~ r` | **B.** Run as written; the rewrite is listed in §S10, §S8's grammars write the rewritten form, and the later pest-text front end applies it | **A.** Apply it in the engine. **C.** B, with a note from `peg.check` on the shape |
| **D6** | `peg.try`'s keys | **C.** `ok` always; a failure adds `error`, the reason `peg.parse` gives, beside `position line column expected` (§S6). Amends Q9 | **A.** Q9's `{ok <tree>}` or `{error …}`. **B.** Revision 4's keys, with no `error` |

**Author's choices added by revision 5, ruled by D324** (2026-12-23,
P22 and P23), both as recommended. The table keeps the alternatives for
the record.

| | Choice | Ruled | Alternative |
|---|---|---|---|
| **P22** | Where the regex and grammar caches live | **A.** A `thread_local!` in `bund2-stdlib`, so `bund2_api::Vm` is unchanged. A spawned VM has its own thread and starts empty; VMs an embedder runs on one thread share the caches, which changes no answer (§S4) | **B.** Per VM, through a defaulted `Vm` method answering `Option<&mut Caches>`. The caches' type would live in `bund2-api`, which would then name `fancy_regex::Regex`, as it names `rand`'s `StdRng` for `Vm::rng` |
| **P23** | What a refused `peg.walk` or `replace.with` action leaves | **A.** What the lambda left above `d` is removed and the recorded stack made current again, so the word leaves only its spent operands behind (§S7) | **B.** The stacks are left as the lambda left them, so a program can inspect what the action did |

**The fourth review's D5, ruled by D325** (2026-12-23), as recommended.
Amends Q8.

| | Choice | Ruled | Alternatives |
|---|---|---|---|
| **D5** | What `nodes` counts | **A.** Every node the engine creates, abandoned and memo-held ones and a memo hit's copies included; P13's default of 1 048 576 unchanged (§S6) | **B.** A, with the default raised to 4 194 304. **C.** Only the finished tree's nodes, leaving the rest unbounded. **D.** Live nodes, a failed alternative's freed |

**Author's choices added by revision 6, ruled by D326** (2026-12-24,
P24 and P25), both as recommended. The table keeps the alternatives for
the record.

| | Choice | Options | Ruled |
|---|---|---|---|
| **P24** | What a failed lookahead shows (the fourth review's D3: `[ "seq" [ "not" "x" ] [ "class" "ANY" ] ]` on `x` records nothing, so the error has no position or form) | **A.** pest's lookahead state (none, positive, negative, with `not` flipping it). Failures inside an `and` are recorded, as pest records rules in a positive lookahead; a `not` whose body matched records `not "<text>"` at its position. Every failed parse then records something, and the memo key's lookahead takes three values (§S6). **B.** Nothing inside any lookahead is recorded; a parse that records nothing fails at position 0 with an empty expected set, `line 1, column 1: no match`, as pest answers `unknown parsing error`. **C.** A, but a failed `not` is shown as pest shows it, `unexpected "<text>"; expected …`, which needs an `unexpected` key in `peg.try`'s MAP and amends D323 | **A**; amended by D327 and D328, so the memo key's lookahead takes two values, four states in all (§S6) |
| **P25** | Whether the implicit `WHITESPACE` and `COMMENT` skip's failures are shown (the fourth review's A3) | **A.** Not recorded: an error at a token boundary names the token, and §S10 lists the difference. **B.** Recorded by rule, as pest does, so `expected "c" or WHITESPACE`. **C.** Recorded by terminal, as revision 5 read, so every boundary in `bund_grammar` lists `" "`, `"\t"`, `"\n"` and `"\r"` | **A** |

**The fifth review's D6 and D7, ruled by D327** (2026-12-24), both as
recommended. Amends D326 P24.

| | Choice | Ruled | Alternatives |
|---|---|---|---|
| **D6** | What `not "<text>"` shows | **A.** The text its body matched, cut at 32 characters and marked `…` as `truncate` marks a cut; an empty match shows `not ""` (§S6) | **B.** A, with a `ref` body shown as `not <rule>`. **C.** The body as an expression |
| **D7** | Which `and`s add their body's failures | **A.** Only one that fails; each memo entry keeps its own frame, so the memo cannot change an error (§S6) | **B.** Every `and`, as P24 was ruled. **C.** None; a failed `and` records one form |

**Author's choice added by revision 7: RESOLVED** by D328, 2026-12-24, as
recommended. Each passage that depends on it is marked.

| | Choice | Options | Ruled |
|---|---|---|---|
| **P26** | A `not` inside a `not`. D326's P24 named pest's lookahead state, in which a `not` inside a `not` is positive again (`parser_state.rs:1463-1473`), so its body's failures would be recorded. Under D327's frames that means passing failures out of a frame the outer `not` discards | **A.** One rule for every `not`: its body's frame is discarded wherever it is, and a failed `not` adds only `not "<text>"`. So `[ "not" [ "not" "x" ] ]` on `y` gives `expected not ""` (§S6). **B.** pest's flip: a `not` directly inside a `not` passes its body's frame out as an `and` that failed would, through the outer `not`, so the same case gives `expected "x" or not ""` | **A** |

**The sixth review's D1 and D7, ruled by D329** (2026-12-24), both as
recommended. Amends D316 Q8 and P13.

| | Choice | Ruled | Alternatives |
|---|---|---|---|
| **D1** | How a memo entry holds a rule's nodes | **A.** Subtrees shared: each node written once, a hit referring to its node and counting the subtree's whole size against `nodes`; the tree expanded only when turned into values (§S6) | **B.** Copies, with a higher `nodes` default. **C.** A hit re-runs the rule. **D.** A hit counts its top node only |
| **D7** | Whether a parse's time is bounded | **C.** `peg.bound.steps`, every expression evaluation one step, default 1 073 741 824 (§S6) | **A.** Memoise shared expressions. **B.** Refuse a grammar's expanded size. **D.** No bound |

**Author's choices added by revision 8: RESOLVED** by D330, 2026-12-24,
every one as recommended. Each passage that depends on one is marked.

| | Choice | Options | Ruled |
|---|---|---|---|
| **P27** | Which rules a left-recursive grammar names (the sixth review's D3). pest passes a `seq` item by an answer computed on each path (`pest_meta-2.9.4/src/validator.rs:679`, `:683`), so `s = { m }`, `m = { p ~ s \| "" }`, `p = { m }` names `p` and `m`, measured on 2.9.4; the least fixed point also names `s` | **A.** The search runs over the least fixed point's graph, each rule entered once per search, and the difference in names and chains is listed in §S10 (§S5). **B.** The search computes pest's per-path answer at each `seq`, which is exponential in a grammar that references a rule twice in each of forty rules, as pest's analyses are | **A** |
| **P28** | Bounding the check (the sixth review's D5). A cycle of `N` rules takes about `N²` to search and answers `N` strings of `N + 1` names | **A.** The check counts each expression and rule it visits against `peg.bound.steps`, apart from the parse's count, amending D329, and a chain of more than 32 rules is shown as its first 31, then `… -> <r>` (§S5). **B.** One string per cyclic component, naming its first rule in code-point order, with the chain cut, so a two-rule cycle answers one string where pest answers two. **C.** As revision 7: every chain whole, the time and the answer stated | **A**; the cut amended by D332 to more than 32 names |
| **P29** | Bounding every shown name (the sixth review's U2) | **A.** A rule's name, an operator, a class name, a range bound and a literal, wherever a problem or a refusal shows one, are cut at 32 characters and marked `…`, as D327 cuts a `not`'s text (§S5, §S6). **B.** Cut only in refusals, and whole in `peg.check`'s LIST and `peg.try`'s `expected`, which are data. **C.** Shown whole, as pest shows them | **A** |

**The seventh review's D1 and D6, ruled by D331** (2026-12-25), both as
recommended. Amends D323 and D329.

| | Choice | Ruled | Alternatives |
|---|---|---|---|
| **D6** | Capping the expected forms | **A.** At most 16 forms, the first 16 in code-point order, then `…`: the refusal ends `, …`, and `peg.try`'s `expected` holds the 16 STRINGs and `"…"`; the keys are unchanged (§S6) | **B.** The same cap with a count, `and <n> more`. **C.** The whole set kept, the refusal's text cut by length. **D.** No cap, as pest |
| **D1** | The form arena's memory | **A.** A frame holds its position and at most 16 forms, the 16 first in code-point order, exact; the arena removed, so forms cost at most (`memo` + `depth`) × 16 (§S6). Requires D6 A; amended by D332. D331's text has a merge compare at most 16 forms of at most 32 characters; under D6's order of shown texts it is at most 31 comparisons of at most 329 characters (§S6) | **B.** The arena kept, counted against a sixth bound, `peg.bound.forms`. **C.** The arena kept, counted against `nodes`. **D.** `steps`' default lowered to about 2²⁶ |

**The eighth review's D3 and C1, ruled by D332** (2026-12-27), both as
recommended. Amends D330 P28 and D331 D1.

| | Choice | Ruled | Alternatives |
|---|---|---|---|
| **D3** | The error frames' memory | **A.** A memo entry keeps a range of one shared list of forms, holding only the forms its frame recorded, at most 16, each counted against `memo`; the open frames keep 16 places each, bounded by `depth` (§S6). D332 reckoned about 200 MiB; the true figure, about 1 GiB at the default bounds, is confirmed by D333, and stated as about 1.1 GiB once allocated and 1.4 GiB at the parse's peak, the word peaking at about 2.1 GiB while it turns the tree into values (D335, §S6) | **B.** 16 forms in every entry, refused when an allocation fails. **C.** 16 in every entry, `memo`'s default lowered to 524 288 |
| **C1** | Where a long left-recursion chain is cut | **B.** At more than 32 names: the first 31, then ` -> … -> <r>`, so no chain shows more than 32 names (§S5) | **A.** At more than 32 rules, as D330's text read. **C.** At more than 32 rules, keeping the first 32 |

**The tenth review's D1, ruled by D333** (2026-12-28), as recommended.
Amends D332 D3's figure, not its choice.

| | Choice | Ruled | Alternatives |
|---|---|---|---|
| **D1** | The memo's memory at the default bounds | **A.** D332 D3 A confirmed at its true figure, stated in bytes with the hash map's load factor and growth and the engine's other buffers, nothing in the engine changed (§S6) | **B.** Entries in chunked storage, the map holding an index, about 0.7 GiB. **C.** `memo`'s default lowered to 1 048 576, amending P13 |

**The eleventh review's D4, ruled by D334 D1** (2026-12-28), as recommended.

| | Choice | Ruled | Alternatives |
|---|---|---|---|
| **D1** | A parse whose tables the machine cannot allocate | **A.** The abort confirmed as D332's and D333's consequence, stated beside the memory table and in a Preservation row; a program on a smaller machine lowers the bounds; nothing in the engine changed (§S6) | **B.** The tables reserved with `try_reserve`, a failure refused, a refusal that depends on the machine. **C.** `memo` 1 048 576 and `nodes` 262 144 by default, amending P13 |

**The twelfth review's D4, ruled by D335 D1** (2026-12-28, "D4: A"), as
recommended. Extends D333's figure and D334's scope.

| | Choice | Ruled | Alternatives |
|---|---|---|---|
| **D1** | The memory a parse word holds while it turns the tree into values | **A.** D333 and D334 cover the conversion at its stated figure: the values are the word's answer, bounded by `nodes` (D329), and the abort applies to them as to the tables; the RFC states the word's peak beside the parse's, nothing in the engine changed (§S6) | **B.** `nodes`' default lowered to 262 144, amending P13. **C.** Each rule's name STRING built once and shared, its identity then observable, the rest as A |

**The thirteenth review's D1, ruled by D336 D1** (2026-12-29, "D1: A"), as
recommended. Amends D334.

| | Choice | Ruled | Alternatives |
|---|---|---|---|
| **D1** | A bound whose tables would pass `isize::MAX` on the running target | **A.** The sizes are stated for a 64-bit target; setting a bound refuses, with a report, a value whose table formula passes `isize::MAX` on the running target, deterministic per target (§S6) | **B.** 64-bit targets only; a 32-bit bundle may panic on a raised bound. **C.** The panic confirmed as D334's abort on 32-bit, against D37 |

**The fourteenth review's D1, ruled by D337 D1** (2026-12-30, "D1: A"), as
recommended. Amends D336.

| | Choice | Ruled | Alternatives |
|---|---|---|---|
| **D1** | A bound past the target's tables that reaches the engine without `peg.bound.*` | **A.** Every parse, `peg.match`, check and walk re-checks D336's formulas against the bounds it reads, on entry, and refuses with the same report; no API change (§S6) | **B.** The five fields private behind a validating setter. **C.** Embedders responsible; a 32-bit embedder can panic, against D37 |

**The fifteenth review's D1, ruled by D338 D1** (2026-12-31, "D1: A"), as
recommended. Amends D336.

| | Choice | Ruled | Alternatives |
|---|---|---|---|
| **D1** | A buffer the grammar sizes that would pass `isize::MAX` on the running target | **A.** The grammar-sized buffers grow with `try_reserve`, and `CapacityOverflow` is refused by the check, `the grammar is too large for this target`, under the word that checks; no new bound (§S5) | **B.** A new bound, or `steps`, caps the compiled size. **C.** The panic accepted on 32-bit, against D37 |

**The sixteenth review's D1, ruled by D339 D1** (2027-01-01, "D1: A"), as
recommended.

| | Choice | Ruled | Alternatives |
|---|---|---|---|
| **D1** | The size of `peg.check`'s answer | **A.** Capped as D331 caps `expected`: the first 16 problems in code-point order, found by a bounded selection, then `"…"`; the parse words compute only the least (§S5) | **B.** Each problem counted against `nodes`, refused past it. **C.** A shared value's problem given once, under the first rule that holds it. **D.** The abort accepted and stated |

**Not grounded**: none.

- Every claim about the reference cites `reference/`.
- Every claim about `pest`, `pest_derive`, `pest_generator` and `pest_meta`
  cites their 2.9.4 source, the oracle's.
- Every claim about `fancy_regex` cites 0.14.0, the version both locks
  hold.
- `pest_vm` (under Alternatives) was not read, and nothing here depends on
  it.
