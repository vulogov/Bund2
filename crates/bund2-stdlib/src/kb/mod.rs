//! Logic programming over knowledge bases: a family of Bund2's own
//! (RFC-0013, D226).
//!
//! **None of this is the reference's.** No reference word is named `query` or
//! `kb.…`, so `conform`, `IMPLEMENTED` and `COVERAGE` move by zero (D72), and
//! what checks the family is its unit tests rather than a golden.
//!
//! The engine is built in the RFC's milestones, in order. Phase 1, M1 to
//! M6, is here, Phase 2's M7 to M11, and Phase 3's M12:
//!
//! - [`term`]: the arena, the atoms' interner, and conversion from a Bund
//!   value and back (§S1);
//! - [`unify`]: unification with the occurs check always on (L7), the
//!   trail, and the wake-ups a binding runs (§S4);
//! - [`store`]: reading, validating and writing a KB's MAP (§S2);
//! - [`solve`]: the loop, its choicepoints, control, indexing and caps
//!   (§S4, §S6, §S7);
//! - [`words`]: the building words and their `.` forms, `kb.askable` and
//!   `kb.table` among them, and the asking words `kb.query`, `kb.once`,
//!   `kb.holds`, `kb.prove` and `kb.saturate` (§S9);
//! - [`proof`]: proof trees, kept only when asked for (§S15, M7);
//! - [`dif`]: `dif/2`, a disequality suspended on the variables that could
//!   still make its sides one term, and reported in `_residual` (§S17, §S8,
//!   M9);
//! - [`table`]: tabling's tables, variants and completion stack, which
//!   `solve.rs`'s `Leader` and `Consumer` choicepoints drive (§S18, M10);
//! - [`chain`]: forward chaining, semi-naive and stratum by stratum, each
//!   round a [`solve`] activation over the facts (§S19, M11);
//! - [`fd`]: CLP(FD), domains as attributes and the propagators over them,
//!   run from the wake-up queue (§S20, §S21, M12);
//! - [`bridge`]: running a bridge's λ, or the `ask` lambda, on a scratch
//!   stack, and substituting into a λ (§S5, §S16);
//! - [`query`]: the `query` conditional and its runner, with its `ask` and
//!   `known` slots (§S11, §S16, M8).
//!
//! `kb.call` and `kb.word` are in [`words`] (§S9, §S10).
//!
//! This is the crate's first subdirectory. Every source scan in `lib.rs`
//! walks subdirectories, criterion 25's among them since M1 (§S6).

pub mod bridge;
pub mod chain;
pub mod dif;
pub mod fd;
pub mod proof;
pub mod query;
pub mod ring;
pub mod solve;
pub mod store;
pub mod table;
pub mod term;
pub mod unify;
pub mod words;

/// Register the family's words.
pub fn register(r: &mut bund2_api::Registry) {
    words::register(r);
    query::register(r);
}

#[cfg(test)]
mod ring_tests;
#[cfg(test)]
mod verdict_tests;
