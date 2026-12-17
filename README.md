# Bund2

A JIT-capable reimplementation of the Bund concatenative language: multi-stack,
dynamically typed, metaprogramming, with a tiered execution model.

Bund syntax and logic are preserved 100%.

## Latest release: 0.62.0

The release of Bund as an operating-system shell (RFC-0025). Each VM has
its own working directory and environment, which every path word
resolves against and children inherit (`fs.cd`, `env.*`). `proc.run`
runs a program and answers its status as a value, `proc.exec` hands it
the terminal, and a new `--noexec` forbids starting processes. There are
filesystem and path words (`fs.list`, `fs.glob`, `fs.stat`,
`system.path.*`), pipes a LIST at a time (`filter`, `pipe`), and
decoration that follows the reporter's colour rule (`string.style`,
`console.table`, `term.*`). Forty words are Bund2's own and new; no
existing word changes what it answers, and `system.shell` is kept
exactly.

conform 143/159, CEILING 143/159; IMPLEMENTED 597/602, COVERAGE 577/602.

The notes are in `docs/release_notes/0.62.0.md`; the examples are in
`bund_examples/`, `bundsh` among them: a shell whose language is Bund,
in two stages.

## Layout

    crates/         the Bund2 workspace
    bund_examples/  example programs, each with a README
    books/          the books of Bund, Typst sources and PDFs
    docs/research/  the analysis that preceded the RFCs (immutable)
    docs/rfc/       the RFC series
    docs/registers/ decision and defect registers
    docs/release_notes/  one file per release
    reference/      the existing implementation, pinned — analysis only
    tests/golden/   expected state captured from the reference implementation
    xtask/          project tooling

## Execution tiers

    Tier 0   BundIR interpreter          mandatory, every target
    Tier 1   Cranelift JIT               optional, feature = "jit"
    AOT      withdrawn (D83): there is no native build

## Health metric

    cargo xtask conform
    cargo xtask coverage

`conform` prints passing goldens over total, with the CEILING that approved
deviations leave reachable; it is the regression number, and the JIT must
move it by exactly zero. `coverage` prints in-scope words that Bund2
implements and a golden runs (COVERAGE), beside those it implements
(IMPLEMENTED). Neither substitutes for the other.

## Building

    cargo build --workspace
    cargo build --workspace --features jit
    cargo build --release -p bund2-cli --features smysl

## License

Apache-2.0, except the files in `bund2-stdlib` that port R's GPL code line
for line, which are GPL-2.0-or-later and say so in their first line
(D279). `bund2-stdlib` is therefore `Apache-2.0 AND GPL-3.0-or-later`, and
a distributed binary carries GPL-3.0-or-later obligations, as it already
did by linking two GPL crates (D216).
