# RFC-0022: Mixed models and MCMC — linear mixed-effects fits, random-walk Metropolis and slice sampling, effective sample size and R̂

- Status: **Accepted** (2026-12-02) by the repository owner ("accept
  RFC-0022"), after three reviews and their amendments
  (`docs/rfc/reviews/RFC-0022-review-2026-12-01.md`, `-02`, `-02-2`).
  Its departures from research 07 are recorded in
  `docs/research/ERRATA.md` (§S10).
- Drafted 2026-12-01 on the owner's "go next", in 0.60.0, after
  `docs/research/07-statistical-research.md` (§3.3's mixed-models row,
  `:128`; §3.6's Bayesian computation, `:179-182`; §4, Phase H, `:223`;
  §5's C7, `:257-259`). D260's C8 rules one RFC per phase, so this RFC is
  Phase H alone. Phase H needs C, D and C7 first (`:223`): RFC-0018 built
  Phase C, RFC-0019 Phase D, and D260 ruled C7 (B, and A for what the
  names do not cover), saying its option C "is revisited at Phase H, if at
  all". §S10 revisits it.
- Its owner questions X1–X14 are D287, **RESOLVED 2026-12-01** as
  recommended ("rule them as recommended"). The draft was written
  against each recommended option and marks each dependent passage
  **[X*n*]**. Its **[author]** choices are D288, **RESOLVED 2026-12-01**
  as recommended ("D288 as recommended"), every choice as written,
  listed under §Open questions. Before D287 was raised the register held
  286 entries, none OPEN.
- **Amended 2026-12-02** after its first review
  (`docs/rfc/reviews/RFC-0022-review-2026-12-01.md`: 2 blocking, 11
  should-fix). The owner amended **X3 to C** ("X3:C", noted under D287):
  BFGS stays, with `reltol` 10⁻¹² by default, and the fixtures are R's
  at that tolerance. The review's other findings are answered in place.
  Where it found the RFC silent and nothing decides the answer, the
  choices are **D289**, marked **[D289 *n*]**, **RESOLVED 2026-12-02**
  as recommended ("D289: as recomended"), every choice as written.
- **Amended again 2026-12-02** after its second review
  (`docs/rfc/reviews/RFC-0022-review-2026-12-02.md`: 0 blocking, 8
  should-fix). The owner ruled **D290** ("A"): `mcmc.rhat` refuses
  chains of equal means and variances; D289 choice 4 is amended to
  E101, as R stops on an exact AIC tie; and X14 is amended to cap
  `fit.lme`'s variance parameters at `K_CAP`. The other findings are
  answered in place.
- **Amended a third time 2026-12-02** after its third review
  (`docs/rfc/reviews/RFC-0022-review-2026-12-02-2.md`: 1 blocking, 5
  should-fix). The owner ruled **D291** ("D291: E101"): `mcmc.ess`
  refuses a non-finite intermediate on finite chains with E101, as
  D290 1 does for `mcmc.rhat`. The other findings are answered in
  place. No decision of the register is OPEN.
- Depends on: RFC-0015 (the `biomath` family: operand readers, §S3's
  forms, §S11's refusals, §S15's lambda bridge), RFC-0016 (§S1's
  options-MAP rules), RFC-0017 (the frame, NONE as the missing marker),
  RFC-0018 (`model.matrix`'s coding, the design's `assign`), RFC-0019
  (§S7's `rng.derive`, §S10's ports of `vmmin`), RFC-0020 (§S1's grouped
  data and group order), RFC-0021 (§S2's autocorrelation, reused by
  §S8 here), RFC-0004 (effects)
- Decisions consumed: **D287** (X1–X14, as recommended, X3 as amended
  to C), **D288** (the [author] choices, as written), **D289**
  (every choice as written, choice 4 as amended), **D290** (all three
  A), **D291** (E101), D260 (C3 A, C4 D, C5 C, C6 C, C7 B with A, C8 A),
  D250 (B4, B10, B12), D252 (C2 C), D261 (K1, K5, as precedents), D266
  (N6, as precedent), D275 (`maxit` and `reltol` as `optim.bfgs` reads
  them), D277 (V2, as precedent), D278 (choice 1, the group order), D279
  (the licence of ports), D280 and D286 (fused multiply-adds, as
  precedent), D282 (W10, as precedent), D251 (A8, no crate added), D21,
  D36, D37, D38, D39, D72.
- Reference SHA: `reference/rust_multistackvm`
  4605832678d4792c2b8e0564b7757d5aee1539a4; `reference/Bund`
  21b40b0213a76f3f39bd6de0d2bdfdf0a53b0dca; `reference/rust_dynamic`
  ceb27c96fa10c4edb09106f3f904f22f94d63119. Bund2's own code is cited by
  file and symbol, at `development/0.60.0` 8689e63.
- R is cited as reasoning, never as a reference this RFC must match
  (D72):
  - **The `nlme` package 3.1-171**, read through the `cran/nlme` mirror at
    the tag `3.1-171`. It is the version the owner's R 4.6.2 loads
    (`installed.packages()`, run there), and is "GPL (>= 2)". Paths under
    `nlme/` below are that package's `R/` and `src/` files.
  - **The `coda` package 0.19-4.1**, read through the `cran/coda` mirror
    at the tag `0.19-4.1`, "GPL (>= 2)". It is **not installed** on the
    owner's R; §S8 and §S9 cite it as the definition of the statistics,
    and X12 says how its answers are checked.
  - **R 4.6.2's source**, read through the `wch/r-source` mirror at the
    tag `R-4-6-2`. Paths under `src/` below are R's.
  - The behaviour quoted from R was run on the owner's machine.
- **R is not a dependency** (CLAUDE.md; D72; D260 C4). No build, test,
  CI step, xtask or runtime path runs R, and nothing links it. R's
  answers are computed once on the owner's machine and committed as text
  fixtures beside the `.R` script that wrote them, with R's and each
  package's version recorded; tests read only that text. Every algorithm
  taken from R is ported into Bund2's own Rust (D279).
- Supersedes: nothing. Grounds and refines research 07's Phase H (§3.3,
  §3.6, §4).

## Summary

RFC-0018 fitted linear and generalised linear models to observations
that are independent given the covariates. Research 07's Phase H is
about the two things that assumption leaves out: observations that
share a group (repeated measures on one subject, plots in one block),
whose errors are correlated through the group, and models with no
closed form at all, whose posterior can only be sampled. This RFC adds,
as words of Bund2's own:

- **Linear mixed-effects models.** `fit.lme`, `nlme`'s `lme`: fixed
  effects with random intercepts and slopes for one grouping factor or
  several nested ones, each random-effects covariance unstructured
  (`pdLogChol`), by REML (the default) or maximum likelihood. It answers
  the fixed effects with standard errors, containment degrees of freedom,
  t and p; the variance components as standard deviations and
  correlations; σ; the log-likelihood, AIC and BIC; the predicted random
  effects; and fitted values and residuals at each level.
- **MCMC.** `mcmc.metropolis`, a random-walk Metropolis sampler, and
  `mcmc.slice`, a univariate slice sampler applied coordinate by
  coordinate (Neal, 2003), each over a log-density LAMBDA, drawing from
  the VM's generator so that a seeded chain repeats; `mcmc.ess`, the
  effective sample size as `coda`'s `effectiveSize`; and `mcmc.rhat`,
  the potential scale reduction factor as `coda`'s `gelman.diag`.

**No existing word changes** in operands, effect, answer, refusals or
cost. No data representation changes and no crate is added. Five words
are added: `fit.lme`, `mcmc.ess` and `mcmc.rhat` plain and `.`, the two
samplers plain only, as lambda-callers (B10), so eight names (§S1).

## Motivation

- **Grouped observations have no model.** `fit.lm` and `fit.glm` take
  a design whose rows are independent (RFC-0018 §S3). Repeated
  measurements on a subject, the commonest design in biology and
  medicine, are fitted today either by averaging each subject first,
  which discards the within-subject information, or by `fit.lm` with the
  subject as a factor, which estimates a fixed effect per subject and
  cannot generalise beyond them. Research 07 lists mixed models with
  "repeated measures, clustered designs" as their uses (`:128`).
- **Bayesian computation has no sampler.** `fit.mle` maximises a
  log-likelihood lambda and answers its curvature (RFC-0019 §S10).
  Research 07 asks for the next step, "a random-walk Metropolis or slice
  sampler over a log-density lambda, with effective sample size and R̂
  as diagnostics" (`:179-180`). Without one, a posterior with no closed
  form cannot be summarised.
- **The lambda's cost has been measured, not assumed.** C7 worried that
  "an MCMC chain of 10⁵ steps runs the lambda that often at Tier 0"
  (`:257-259`). On the release binary at 8689e63, `boot.sample` running
  the two-coordinate log-density `{ dup car dup * swap cdr car dup * +
  -0.5 * }` 10⁶ times takes 0.74–0.80 s across three runs (the owner's
  arm64 machine), about 0.75 µs per call with the resampling draws
  included. A chain of 10⁵ steps is a tenth of a second. §S10 takes this
  to C7's revisit.

## Current behaviour

### What the reference does

- **The reference has none of these words.** Its registry, read from
  every literal `register_inline("…")` and `register_alias("…")` in
  `reference/rust_multistackvm/src` and `reference/Bund/src` (573
  names), has no name beginning `fit.`, `mcmc`, `lme`, `mixed`,
  `metropolis`, `slice`, `rhat` or `ess`.
- **The names nearest this RFC's:**
  - `sample`, an alias of `metrics`
    (`reference/rust_multistackvm/src/stdlib/create_aliases.rs:37`), and
    `sample.analysis` and `sample.analysis.`, aliases of
    `forecast.estimate!` and its `.` form
    (`reference/Bund/src/stdlib/functions/create_aliases.rs:38-39`). No
    proposed name begins `sample`; the samplers are `mcmc.` names.
  - The `string.random.*` and `math.random.int` families, which draw
    from their own unseeded sources and which no proposed word touches
    (Bund2's `random.rs`; `biomath/rng.rs`, the module doc).
  X1 chooses names with these in view.

### What Bund2's own family does

- **The design** is RFC-0018's: `model.matrix` (`frame response terms
  opts -- design`) codes a frame's columns, numeric, logical and factor,
  with treatment contrasts and interactions, and answers a MAP of
  `matrix`, `names`, `assign`, `y`, `weights`, `offset`, `dropped` and
  `spec` (`crates/bund2-stdlib/src/biomath/model/design.rs`, `Design`
  and `Spec`; RFC-0018 §S2). `assign` gives each column's term, 0 for
  the intercept. `design::check` enforces the MAP's invariants on entry,
  each failure E101 naming the key (`design.rs`, the module doc).
- **Grouped data** is a LIST of labels, all INTEGERs or all STRINGs (E101
  otherwise), ordered INTEGERs ascending and STRINGs by bytes
  (`crates/bund2-stdlib/src/biomath/mva.rs`, `groups`; RFC-0020 §S1;
  D278 choice 1). RFC-0021 gave `groups` the operand's name and the
  phrase its E102 compares against as parameters (RFC-0021 §S1).
- **The minimiser.** `optim/minimise.rs` holds RFC-0019's line-for-line
  port of R's `vmmin` (`bfgs`, and `bfgs_outcome`, which answers its cap
  as a value), `fmingr`'s numerical gradient (`gradient`) and
  `optimhess` (`hessian`), each over an `Objective`, a Rust closure
  `FnMut(&[f64]) -> Result<f64, Error>`. `Settings` holds `reltol`,
  `ndeps` and `maxit`. `ts.arima` minimises a closure through them
  (RFC-0021 §S5), as `fit.lme` will.
- **The lambda bridge.** A lambda is run as RFC-0013's bridges run one
  (`crate::kb::bridge::ask`), on a scratch stack named per nesting depth,
  with its argument the only value there; the caller's stack is never
  visible to it (`crates/bund2-stdlib/src/biomath/dynamics.rs`, the
  module doc). `call1_on` reads the one value it leaves on top: a FLOAT,
  or an INTEGER converted, and finite; **anything else is E112**,
  including −∞ (`dynamics.rs`, `call1_on`). `Counted` counts a lambda's
  calls against `CALL_CAP`, 10⁷, E111 past it
  (`optim/minimise.rs`, `CALL_CAP` and `Counted::eval`).
- **The generator.** RFC-0015's drawing words draw from the VM's own
  `StdRng` through `with_rng`, which hands the closure the generator and
  not the VM, so a draw cannot re-enter the interpreter
  (`crates/bund2-stdlib/src/biomath/rng.rs`, `with_rng`). `rng.seed`
  reseeds it; `rng.derive` answers one `u64` from it, as an INTEGER, so
  a child seeded by `rng.seed` repeats its own stream (D260 C6;
  `rng.rs`, `rng_derive`). Within one Bund2 version every draw after a
  seed repeats, `rand`, `rand_distr` and `statrs` being pinned (D38;
  `rng.rs`, the module doc). Normal draws are `statrs`'s `Normal`
  (`crates/bund2-stdlib/src/biomath/dist.rs`, `sd::Normal::new`, `sd`
  being `statrs::distribution`), whose `sample` is `statrs` 0.18.0's own
  ziggurat (`distribution/normal.rs:354-357`, `sample_unchecked`, by
  `ziggurat::sample_std_normal`);
  `rand_distr` serves only the binomial and hypergeometric draws
  (`dist.rs:406`, `:436`).
- **Lambda-calling words are opaque and plain only** (B10;
  `optim.rs`'s and `dynamics.rs`'s module docs, "Effects").
  `boot.sample` also takes the names `"mean"`, `"median"`, `"sd"` and
  `"var"` where a lambda would go (D260 C7 B; `boot.rs`, the module doc).
- **Autocorrelation** is RFC-0021 §S2's `acf0` and `uni_pacf` ports in
  `ts.rs`, the latter Durbin–Levinson, each sum fused as R's compiled
  code fuses it (D286).
- **The missing marker** is NONE (D252, C2 ruled C).
- **Refusals** are RFC-0015 §S11's E101 to E115
  (`crates/bund2-stdlib/src/biomath/refuse.rs`, `Refusal`). E110 is an
  iterative method at its cap; E111 a cap on work the program's operands
  choose (`refuse.rs`, the module doc).
- **The unvaried-operand audit** lists the fixed (not opaque) natives
  that consume more operands than the palette varies: min(consumes, 2)
  for a plain name, 1 for a `.` or `,` form
  (`crates/bund2-stdlib/src/lib.rs`, `varied_of` and `UNVARIED`).
- **Cholesky.** `linalg.rs` has none. Lower Cholesky factors are private
  to the files that use them: `mvtest.rs`'s `cholesky`, with `fit/mle.rs`'s
  pivot test, and `surv/cox.rs`'s `cholesky2`.
- **Licences.** `bund2-stdlib`'s `license` is
  `Apache-2.0 AND GPL-3.0-or-later`, and each file holding a port of GPL
  R opens with `// SPDX-License-Identifier: GPL-2.0-or-later` and a line
  naming the source (D279).

### What R does, as reasoning

None of this is a reference Bund2 must match (D72). It is where the
algorithms and defaults below come from.

**`lme`** is `nlme/R/lme.R:125-461` (`lme.formula`), its numerics in
`nlme/src/nlmefit.c` and `nlme/src/matrix.c`:

- **Defaults.** `method` is `"REML"` or `"ML"`, REML first (`:132`,
  `:159-160`). `lmeControl` (`:2848-2874`): `maxIter` 50, `msMaxIter`
  50, `tolerance` 10⁻⁶, `niterEM` 25, `msMaxEval` 200, `msTol` 10⁻⁷,
  `returnObject` FALSE, `opt` `"nlminb"` or `"optim"`, `nlminb` first,
  `optimMethod` `"BFGS"`. A random-effects formula without a `pdMat`
  class is `pdLogChol`, the unstructured covariance in its log-Cholesky
  parametrisation (`reStruct`'s `pdClass = "pdLogChol"`,
  `nlme/R/reStruct.R:26`; printed `Subject = pdLogChol(age)` on R 4.6.2).
- **Ordering.** The data are sorted by the grouping factors, outermost
  first, by `order` on the factors, so by their levels' order
  (`:238-259`); the predicted random effects come out per level in the
  sorted order of the groups (`MEestimate`, `:708-715`). Nested groups
  are pasted outer/inner (`:247-252`).
- **The condensed model.** Z (the random-effects columns, by level), X
  and y are bound into one array `Xy` (`:284-291`). With only the
  random-effects structure to estimate, it is decomposed once by a QR
  per group (`MEdecomp`, `:632-651`; `internal_decomp`,
  `nlmefit.c:323-349`), so every later likelihood works on a block of at
  most q + p + 1 rows per group.
- **The parameters.** Each level's precision factor Δ, q × q upper
  triangular, Δ'Δ = σ²Ψ⁻¹, is parametrised by `logChol_pd`
  (`nlme/src/pdMat.c:42-52`): the q logs of the diagonal, then the
  above-diagonal entries by column. `generate_DmHalf`
  (`nlmefit.c:168-204`, case 4) expands the parameter vector level by
  level.
- **The start.** Each level's precision starts at
  diag(0.375²·Σ Z²ⱼ / ngroups) (`nlme/R/reStruct.R:259-265`), refined by
  `niterEM` EM iterations (`MEEM`, `nlme/R/lme.R:653-683`;
  `internal_EM`, `nlmefit.c:743-848`).
- **The objective.** `internal_loglik` (`nlmefit.c:352-413`) runs a QR
  of each group's block, augmented by Δ, through `QR_and_rotate`
  (`matrix.c`, LINPACK's `dqrdc2` with tolerance √ε, `matrix.c:29-31`,
  `:127`), accumulating each level's log |det| and the residual sum of
  squares, and answers the profiled (restricted) log-likelihood without
  its constant, −∞ as `-DBL_MAX` when a block is rank deficient
  (`:375-384`).
- **The optimiser.** With `opt = "optim"` the objective is minimised by
  `optim`'s BFGS with no gradient, `maxit` `msMaxIter` and `reltol`
  `msTol` (`lme.R:319-322`, `:339-346`); with `"nlminb"`, by the PORT
  library's `nlminb` (`:313-318`, `:336-338`). BFGS's line search
  rejects a trial point whose value is not below the last
  (`src/appl/optim.c:188`, `accpoint`), so −`DBL_MAX` steps it back;
  but `optim`'s numerical gradient stops with "non-finite
  finite-difference value" when a difference quotient overflows
  (`src/library/stats/src/optim.c:149-150`, `fmingr`), as it does when
  one side of it is −`DBL_MAX`. Non-convergence stops
  with "convergence error code" unless `returnObject` (`:350-361`).
  With only the random-effects structure (no variance function or
  correlation), `needUpdate` is false and the loop runs once
  (`:349-362`).
- **The estimates.** `MEestimate` (`lme.R:685-740`) backsolves for β and
  the predicted random effects (`internal_estimate`,
  `nlmefit.c:415-431`, which calls `backsolve` (`:422`), LINPACK's
  `dtrsl` at `:256`; `invert_upper`, also `dtrsl` (`:277`), is reached
  only through `internal_R_invert` (`:434-444`), which EM runs), takes σ = |r|/√(N − p·REML), r the last
  residual element, and the log-likelihood
  (N′/2)(log N′ − (1 + log 2π)) plus the objective, N′ = N − p·REML
  (`:716-729`). `varFix` is σ times the inverse of the fixed block's R
  factor, crossed (`:735-737`, `:393-395`); the inverse is R's `solve`
  (`:736`), LAPACK's `dgesv`, on that triangular block.
- **Degrees of freedom.** `getFixDF` (`lme.R:465-548`) gives each fixed
  column the containment df of the stratum at which it is estimated,
  `fixDF$X`, per column; `summary.lme`'s t and p use it (`:2522-2525`).
  Its rules:
  - a column is constant if every entry is strictly within √ε of its
    first relatively, or, when its first entry is 0, absolutely
    (`const`, `:477-482`, the test at `:481`), found numerically, not
    from `assign`;
  - each other column is estimated at the stratum just inside the
    innermost level within whose groups it varies, in **any** group,
    "ignoring fractional inner percentages" (`:497-510`), as
    `inner_perc_table` (`nlmefit.c:1119`) measures: `nitro`, varying
    within plots, is estimated at the residual stratum. Each stratum's
    df, the groups at that level less those outside it (N at the
    residual stratum), loses one per column estimated there;
  - the next adjustment runs only when some column varies (`:495`):
    then, if some column is constant, the outermost stratum loses one
    more, and if none is, every other stratum gains one (`:522-526`);
  - a constant column, the intercept, takes the largest stratum df
    (`:541-542`), unadjusted when no other column varies: `y ~ 1` with
    N 10 in 7 groups answers 7, where the outermost stratum is the
    larger.
  `assign` gives the per-term `fixDF$terms` (`:512-537`), which `anova`
  uses and this RFC does not answer. On `Oats`, `yield ~ nitro +
  Variety`, `~ 1 | Block/Variety`, R answers 53, 53, 10, 10: the
  Variety columns are estimated at the Variety-in-Block stratum.
- **The log-likelihood's attributes.** `nobs` is N − p under REML and N
  under ML, and `df` is p plus the variance parameters plus 1 for σ
  (`logLik.lme`, `lme.R:1403-1427`; on R 4.6.2 for `Orthodont`'s
  `distance ~ age`, random `~ age | Subject`: `nobs` 106, `df` 6, AIC
  454.6367, BIC 470.6173).
- **What lme does not take.** An `offset()` term stops (`:272-273`);
  there are no prior weights, only variance functions (`weights` is a
  `varFunc`, `:130`, `:222`). Fewer observations than random effects in
  every group of the innermost level stops unless `allow.n.lt.q`
  (`:292-298`): the test reads `ZXlen[[1]]` and `qvec[1]`, the first
  level in `dims`' order, which is the innermost (`MEdims`,
  `:775-776`); outer levels are not checked.
- **Standard errors under ML.** `summary.lme` scales √diag(varFix) by
  √(N/(N − p)) under ML (`adjustSigma`, `:2517-2519`), and its t and p
  use the scaled value (`:2522-2525`); `vcov` answers varFix unscaled.
- **The two optimisers agree when BFGS is run to a tight tolerance.** On
  R 4.6.2, seven fits of `nlme`'s data by `nlminb` (the default) and by
  BFGS (`opt = "optim"`) at R's `msTol` 10⁻⁷ and at 10⁻¹², `msMaxIter`
  50, every fit converging; the differences are relative to `nlminb`'s,
  the sd column the largest over every random-effects sd:

  | Data, model | log-likelihood, nlminb | log-likelihood, BFGS at 10⁻¹² | σ at 10⁻⁷ | σ at 10⁻¹² | sd at 10⁻⁷ | sd at 10⁻¹² |
  |---|---|---|---|---|---|---|
  | `Orthodont`, `distance ~ age`, `~ age \| Subject` | −221.31834294206399 | −221.31834294222344 | 2.65·10⁻⁶ | 1.32·10⁻⁷ | 2.91·10⁻⁵ | 4.76·10⁻⁶ |
  | `Rail`, `travel ~ 1`, `~ 1 \| Rail` | −61.088500404298749 | the same | 1.05·10⁻⁸ | 1.05·10⁻⁸ | 2.54·10⁻⁸ | 2.54·10⁻⁸ |
  | `ergoStool`, `effort ~ Type`, `~ 1 \| Subject` | −60.565394350999604 | the same | 3.12·10⁻⁹ | 3.12·10⁻⁹ | 1.15·10⁻⁸ | 1.15·10⁻⁸ |
  | `Orthodont`, `distance ~ age + Sex`, `~ 1 \| Subject`, ML | −217.42824254683151 | the same | 2.84·10⁻⁹ | 2.84·10⁻⁹ | 1.04·10⁻⁸ | 1.04·10⁻⁸ |
  | `Oats`, `yield ~ nitro`, `~ 1 \| Block/Variety` | −296.52087665768886 | −296.52087665763065 | 4.82·10⁻⁶ | 3.24·10⁻⁷ | 2.99·10⁻⁵ | 1.62·10⁻⁶ |
  | `Orthodont`, `distance ~ age`, `~ age \| Subject`, ML | −219.60580063392555 | −219.60580063391947 | **2.48·10⁻⁴** | 9.79·10⁻⁹ | **3.77·10⁻³** | 1.12·10⁻⁶ |
  | `Oats`, `yield ~ nitro + Variety`, `~ 1 \| Block/Variety` | −289.4458934790992 | −289.44589347851456 | 3.76·10⁻⁵ | 9.10·10⁻⁷ | 2.87·10⁻⁴ | 1.29·10⁻⁵ |

  At 10⁻⁷ BFGS stops early in a flat valley: on the ML slope fit
  `msVerbose` reports convergence after fewer than ten iterations, 3.77·10⁻³
  from `nlminb` in the intercept's sd (the first review's B1). At 10⁻¹²
  every fit is within 1.29·10⁻⁵ in sd, 9.1·10⁻⁷ in σ, 2·10⁻¹² in the
  log-likelihood, and three times ends above `nlminb`'s, so what
  remains is partly `nlminb`'s own stopping rule. The fixed effects
  agree to 2.3·10⁻¹⁵ in every case because these data are balanced,
  where the generalised least-squares β equals ordinary least squares'
  whatever the variance parameters. On unbalanced data it moves with
  them: `Orthodont` with seven rows dropped, `~ age | Subject`, differs
  between the optimisers by 8.6·10⁻⁹ (REML) and 7.2·10⁻⁹ (ML) relative.
  Relevelled to RFC-0020's order, as criterion 3 fits them, the worst
  differences are 6.5·10⁻¹⁵ in β, 9.70·10⁻⁷ in σ, 1.29·10⁻⁵ in sd and
  2.0·10⁻¹² in the log-likelihood.

**MCMC.** Base R has no sampler. `coda` summarises chains:

- **`effectiveSize`** (`coda/R/heidel.R:93-109`) is n·var(x)/S(0) per
  variable, S(0) the spectral density at frequency zero from
  `spectrum0.ar` (`:71-91`): an AR model fitted by `ar` with
  `aic = TRUE`, S(0) = var.pred/(1 − Σ ar)². A series whose residuals
  from a linear trend have sd `all.equal` to 0 has S(0) = 0 and ESS 0.
  With target sd and current 0, `all.equal.numeric` compares relatively
  only when sd exceeds its tolerance, giving 1 and so FALSE; otherwise
  absolutely, and is TRUE when xy ≤ tolerance (`all.equal.R:159-176`).
  So the test is sd ≤ √ε = 1.4901161193847656·10⁻⁸, inclusive. Over a list of chains the ESS is the sum of each chain's
  (`:95-100`).
- **`ar`'s Yule–Walker fit** (`src/library/stats/R/ar.R:42-160`,
  `ar.yw.default`): the series demeaned; `order.max` min(n − 1,
  ⌊10·log₁₀ n⌋) (`:62-65`); the autocovariances by `acf` (`:66-67`);
  Levinson's recursion by `eureka` (`:134-137`); AIC
  n·log(var.predₘ) + 2m + 2 at each order m (`:141`, with `demean`
  TRUE); the order every minimiser (`:142-146`), so a vector on an
  exact tie, on which the next line, `if (order)`, stops on R ≥ 4.2
  ("the condition has length > 1", `:147`); var.pred scaled by
  n/(n − (order + 1)) (`:150`). A zero-variance series stops (`:132`).
- **`gelman.diag`** (`coda/R/gelman.R:1-99`): at least two chains
  (`:14-15`); with `autoburnin` TRUE (the default) the first half
  discarded (`:18-19`); W the mean within-chain variance, B/n the
  variance of the chain means (`:34-38`); the point estimate
  √(df.adj·((n − 1)/n + (1 + 1/m)·(b/w)/n)) and the upper bound with
  the F quantile at (1 + confidence)/2 on (m − 1, 2w²/var.w) df
  (`:66-94`), df.adj = (df.V + 3)/(df.V + 1), the Brooks–Gelman
  correction. With more than one variable, the multivariate PSRF from
  the largest eigenvalue of W⁻¹B (`:40-57`), through `chol(W)`, which
  stops when W is not positive definite (`:45`). Its details:
  - the multivariate PSRF is √((1 − 1/n) + (1 + 1/Nvar)·λ/n), with
    1 + 1/Nvar, the variables', where Brooks and Gelman's paper has
    (m + 1)/m over the chains (`:53`);
  - `autoburnin` keeps the last ⌊n/2⌋ draws, and only when
    start < end/2, so not for n ≤ 2 (`:18-19`): `window.mcmc` snaps a
    non-integral start to the next time and keeps
    `use >= trunc((start − xstart)/xthin + 1.5)` (`coda/R/mcmc.R:172-179`),
    so n = 5 keeps draws 4 and 5, and n = 3 draw 3 alone;
  - when every chain has the same variance and the same mean, var.V is
    0 (`gelman.R:73-74`), so df.V is infinite (`:75`) and df.adj is
    ∞/∞, NaN (`:87`): `coda` answers NaN on finite chains;
  - one draw a chain after burn-in makes `var` NA and every answer NaN;
  - var.w is 0 when every chain has the same variance (`:64`), so W.df
    is infinite (`:89`). `qf` answers qchisq(p, df1)/df1 when
    df1 ≤ df2 and df2 > 4·10⁵, infinite df2 included
    (`src/nmath/qf.c:43-48`), and df2/qchisq(p, df2, upper) when
    df1 > 4·10⁵ (`:49-50`).

**Samplers**, from their papers, not R:

- **Random-walk Metropolis** (Metropolis et al., 1953; Hastings, 1970):
  from x, propose x′ = x + ε, ε symmetric; accept with probability
  min(1, π(x′)/π(x)), else stay.
- **The slice sampler** (Neal, 2003, *Annals of Statistics* 31(3),
  §4, Figures 3 and 5): for one coordinate at x₀, draw the level
  y = log π(x₀) − Exp(1); place an interval of width w around x₀ at a
  uniform offset; step it out by w at each end while the end is above
  the level, at most m steps in all; then draw uniformly in the
  interval, shrinking it toward x₀ on each rejection, until a point
  above the level is found.

## Design

### S1. Shape

- **Bund2's own (D72)**, in the default build, adding no crate (D251
  A8), under the names X1 rules. **X1's recommended option A** is used
  throughout this draft:
  - `fit.lme`, beside `fit.lm`, `fit.glm` and `fit.mle`: another fit,
    so `fit.` (D260 C5);
  - `mcmc.` for the words whose operand or answer is a chain, a new kind
    of thing: `mcmc.metropolis`, `mcmc.slice`, `mcmc.ess`, `mcmc.rhat`.
    No reference name begins `mcmc`.
- **Additive, strictly.** No existing word changes; §Preservation
  analysis lists what could.
- **Refusals** are RFC-0015 §S11's codes; no new code and no new text.
  B12 holds: no word answers NaN or ±∞ from finite operands. **Where R
  only warns about a failure, Bund2 refuses**, as W10 ruled for
  RFC-0021: `fit.lme`'s optimiser at its cap is E110, where `lme`
  stops unless `returnObject`. The one exception is R's warning at a
  trial point BFGS rejects (D289 2): it is not a failure of the
  answer, which is computed elsewhere. A work cap reached is E111 before the
  work (D39). Every E101 is `Refusal::Domain`.
- **Lambdas.** `mcmc.metropolis` and `mcmc.slice` call a log-density
  lambda through the bridge, so they are opaque and plain only (B10).
  `fit.lme`, `mcmc.ess` and `mcmc.rhat` call none, and are plain and
  `.`.
- **Options MAPs** follow RFC-0016 §S1: STRING keys; an unknown key or a
  value of the wrong type or range is E101 naming the key; NONE as a
  value is a value of the wrong type; `{}` for the defaults. A key a
  word takes is checked whenever it is given.
- **Method strings are lower-case** **[author]**: `"reml"`, `"ml"`,
  where R writes `"REML"`; the `method` a fit answers is R's.
- **Coefficients are LISTs with `names`**, as RFC-0018's fits answer them.
- **Names.** Each of `fit.lme`, `mcmc.ess` and `mcmc.rhat` has its `.`
  form; the samplers have none.

### S2. The mixed model's operands: `fit.lme` [X2] [X4] [X5]

`fit.lme` (`frame response fixed random opts -- fit`) **[X4]**:

- `frame`, `response` and `fixed` are `model.matrix`'s `frame`,
  `response` and `terms` (RFC-0018 §S2), coded by the same function, with
  the intercept `intercept` says (default true).
- `random` is a MAP **[X4]**:
  - `groups`: a STRING, one column, or a LIST of STRINGs, nested
    grouping columns, outermost first, as R's `~ … | a/b` **[X5]**. Each
    column's cells are read as RFC-0020's `groups` reads labels, all
    INTEGERs or all STRINGs, E101 naming `random.groups` otherwise, a
    column of FLOATs included, where R takes a numeric grouping
    **[D289 10]**;
  - `terms`: the random-effects terms, a LIST in `model.matrix`'s form,
    `[ ]` for a random intercept only; coded by the same function over
    the same rows, so a term reading the response is refused as
    `model.matrix` refuses it;
  - `intercept`: BOOL, default true, whether the random part has an
    intercept column, R's `~ 1 + …` against `~ 0 + …`.
  One `terms` and `intercept` applies to every level, as R's single
  formula with nested groups does **[X5]**. A random part with no
  columns (`intercept` false, `terms` `[ ]`) is E101 naming `random`
  **[D289 9]**.
- The rows are the frame's after `model.matrix`'s `na` handling, which
  `fit.lme` applies once to every column the fixed part, the random part
  and the groups name, so the three agree row for row; `code.rs`'s
  `kept` takes any column indices, so this needs no change to it. `na`
  defaults to `"refuse"`, as `model.matrix`'s. The random design's cells
  count against `model.matrix`'s 10⁸ (`code.rs`, `CAP`) with the fixed
  design's, E111 before either is built.
- `model.matrix`'s `weights` and `offset` options are E101 naming the
  key: `lme` has neither (§What R does) **[X4]**.

**Options:** `method` (`"reml"`, the default, or `"ml"`), `na`,
`intercept`, `maxit` (INTEGER ≥ 1, default 50, R's `msMaxIter`),
`reltol` (a positive number, read as `optim.bfgs` reads it, D275;
default 10⁻¹², R's `msTol`) **[X3]**, `niter.em`
(INTEGER ≥ 0, default 25, R's `niterEM`).

**A departure from R's default.** R's `msTol` is 10⁻⁷. At that tolerance
BFGS can stop 4·10⁻³ from the optimum in an sd (§What R does). `reltol`
defaults to 10⁻¹², at which the seven fits there agree with R's default
optimiser to 1.3·10⁻⁵, and `maxit` 50 is enough for every one. A program
that sets `reltol` 10⁻⁷ gets R's `lmeControl(opt = "optim")`, up to
the rounding of step 2.

### S3. The mixed model's fit: `fit.lme` [X3]

A port of `nlme`'s `lme` for the random-effects structure alone, with
`lmeControl(opt = "optim", msTol = 1e-12)` **[X3]**, line for line where
the answer depends on it. `fit.lme` answers `lme` under BFGS, not `lme()`
under its default `nlminb`; criterion 3 holds it to both.

1. **Order.** Rows are sorted by the groups, outermost first, each
   level's labels in RFC-0020's order (D278 choice 1), by a stable sort,
   as R's `order` is, so rows within a group keep the frame's order
   (`lme.R:246`). Nested labels are joined `outer/inner`, as R pastes
   them after the sort (`:248-252`); the inner level's `levels` are
   those STRINGs in (outer, inner) order, as `MEestimate` reads them
   (`:713`), not the joined STRINGs sorted by bytes. Fitted values and
   residuals are answered in the frame's row order, as R answers them in the
   original order (`lme.R:400-404`).
2. **The condensed model and its decomposition** are `MEdims`,
   `MEdecomp` and `internal_decomp`, with `QR_and_rotate` over a port of
   LINPACK's `dqrdc2` (R's `src/appl/dqrdc2.f`), `dqrsl` and `dtrsl`,
   tolerance √ε, in `fit/lme/qr.rs`. The level-1 BLAS they call (`dnrm2`,
   `ddot`, `daxpy`, `dscal`, and `dcopy`, which `dqrsl` calls to move
   values and which does no arithmetic) is ported as the reference BLAS
   computes it.
   The owner's R links OpenBLAS 0.3.34, whose kernels sum in their own
   order, so the port is not bit-identical to R. The second review
   measured how much that can matter at the fixtures' `msTol` 10⁻¹²:
   perturbing the response by 10⁻¹³ relative, over 20 draws, moved R's
   own answer by up to 2.1·10⁻⁸ in σ and 1.45·10⁻⁷ in sd (`Oats`,
   `yield ~ nitro + Variety`), inside criterion 3's 10⁻⁶. The level-1
   BLAS is ported from R's sources at the tag `R-4-6-2`: `daxpy`,
   `dcopy`, `ddot` and `dscal` from `src/extra/blas/blas.f` (`:219`,
   `:364`, `:510`, `:3363`), and `dnrm2` from
   `src/extra/blas/blas2.f90:88-199`, the reference BLAS 3.9.1's
   safe-scaling version (Anderson 2017; Blue 1978), not the classic
   scaled sum. `dnrm2` computes `dqrdc2`'s column norms and so sets its
   pivoting tolerance. Each file's licence is read at M1 and recorded
   in the port's header.
3. **The start** is `Initialize.reStruct`'s diagonal and `niter.em` EM
   iterations by `internal_EM`.
4. **The objective** is `internal_loglik` over `generate_DmHalf`'s
   `logChol_pd` expansion, minimised negated by `minimise.rs`'s `bfgs`
   with `maxit` and `reltol` as given, `ndeps` 10⁻³ and `parscale` 1,
   as `optim` calls `vmmin` with no gradient. A block that is rank
   deficient answers −`f64::MAX`, as R's `-DBL_MAX`; a trial point there
   is rejected by the line search and BFGS steps back as R's does, and R's
   warning for it is not reported **[D289 2]**. A difference quotient
   that overflows against it is E114, as `gradient` refuses one, where
   R's `fmingr` stops ("non-finite finite-difference value"). Each
   objective call, and each EM iteration, counts against `CALL_CAP`,
   10⁷, E111 past it, as `ts.arima`'s does (`ts/arima.rs`,
   `Problem::count`). The parameters, Σ qᵢ(qᵢ + 1)/2 over the levels,
   are at most `K_CAP`, 100, E111 before the decomposition, as every
   other caller of `bfgs` reads them through `start`
   (`minimise.rs:586-600`) **[X14, D290 3]**.
5. **At its cap** BFGS is E110 for "BFGS" at `maxit` (W10's precedent),
   where `lme` stops ("convergence error code = 1").
6. **The estimates** are `MEestimate`'s: β and the random effects by
   backsolving, σ, the log-likelihood with its constant, and `varFix`,
   inverting the fixed block's upper-triangular R factor by
   back-substitution (the `dtrsl` port), where R calls `solve`; the
   two differ in rounding only, inside criterion 3's tolerance.
   `se`, `t` and `p` are `summary.lme`'s, the se scaled by √(N/(N − p))
   under ML; `vcov` is `varFix`, unscaled **[D289 1]**.
7. **Degrees of freedom** are `getFixDF`'s `fixDF$X`, per column, by the
   four rules of §What R does, with `inner_perc_table`'s measure of which
   columns vary within groups; `assign` is not consulted.
8. **Fused as R compiles it.** Where the owner's arm64 compilers
   contract a·b + c, `clang` for `nlmefit.c` and `matrix.c` and
   `gfortran` for `dqrdc2.f`, `dqrsl.f`, `dtrsl.f` and `eureka.f`, and
   in the arithmetic R runs for `coda`'s functions (`var` is `stats.so`'s
   `C_cov`), the port uses `f64::mul_add`, each site marked, as D286
   ruled for RFC-0021's ports of `stats.so` **[author]**. The sites are
   read from the disassembly of the owner's `nlme.so` and `libR.dylib`
   (`dqrdc2`, `dtrsl`) at M1, and of `stats.so` (`eureka`, `C_cov`) at
   M4, as Q70 was answered for RFC-0021. If the disassembly cannot be read, the
   port is left unfused and criterion 3's tolerance is the only claim.

**The answer** is a MAP:

| Key | Value |
|---|---|
| `method` | `"REML"` or `"ML"`, R's |
| `coef` | the fixed effects, a LIST in the design's column order |
| `names` | their names, `model.matrix`'s |
| `se`, `df`, `t`, `p` | per fixed effect: √diag(varFix), times √(N/(N − p)) under ML **[D289 1]**; `fixDF$X`; β/se; 2·P(T > \|t\|) on that df |
| `vcov` | varFix, a MATRIX |
| `sigma` | σ |
| `random` | per level, outermost first, a MAP: `group` (the column name, or `outer/inner`), `names` (the random-effects column names), `sd` (a LIST), `corr` (a MATRIX, 1 on the diagonal), `levels` (the group labels in order), `effects` (a MATRIX, one row per label) |
| `loglik`, `aic`, `bic` | the log-likelihood; AIC = −2ℓ + 2·df; BIC = −2ℓ + log(nobs)·df, `nobs` N − p under REML and N under ML |
| `df.loglik` | p + the variance parameters + 1 |
| `n`, `ngroups` | N, and per level the number of groups, a LIST |
| `fitted`, `residuals` | per row, MATRICES with one column per level 0 (fixed only) to Q (innermost), in the frame's row order |
| `iterations`, `evaluations` | BFGS's iterations; every call of the objective, the numerical gradient's included, as counted against `CALL_CAP` |

`sd` and `corr` come from Ψ = σ²(Δ'Δ)⁻¹, as `VarCorr.lme` reports them.

**Refusals.** Fewer observations than random effects in every group of
the innermost level is E101 naming `random`, as `lme` stops by default
(`lme.R:292-298`); outer levels are not checked, as R does not. A fixed
design that is rank deficient is E106 where R stops, "Singularity in
backsolve at level 0, block 1" (`nlmefit.c:426`), naming the first
fixed column `dqrdc2` pivots out (the first index past `rank` in its
`pivot`), as RFC-0018 §S8's `SingularColumn` names "the first column
that depends on those before it" (`refuse.rs:38-40`). R's message names
no column, and `dtrsl`'s `info` is not that column: `QRstoreR` copies
the pivoted R back into the original column order (`matrix.c:185-191`),
so with X = [1, a, 2a, b] the first zero diagonal is `b`'s, not `2a`'s.
`fit.lm`'s check is not used, since
its rank test and its refusal of a perfect fit differ from `nlme`'s. σ that is 0 (an exact fit) is E101 naming
`response`, wherever it is found: in EM, as `internal_EM`'s "Overfitted
model!" (`nlmefit.c:763-765`), or, with `niter.em` 0, where the
objective would take log 0. A singularity in the final backsolve
(`internal_estimate`'s `error`) is E106.

**Work [X14, as amended by D290 3].** The variance parameters are at
most `K_CAP` (step 4), so BFGS's matrix is at most 100 × 100. The work
is bounded by `CALL_CAP` over the objective's calls and the EM
iterations (step 4), which bounds any `maxit` and `niter.em`, and by
`CAP` over the designs' cells (§S2).
After the decomposition each evaluation is a QR per group of at most
q + p + 1 rows and columns, G·(q + p + 1)³ in all, and the
decomposition's cost is in N, as `fit.lm`'s QR is uncapped.

### S4. The Metropolis sampler: `mcmc.metropolis` [X6] [X7] [X8]

`mcmc.metropolis` (`logdensity start opts -- chain`):

- `logdensity` is a LAMBDA `x -- y`: x a LIST of k FLOATs, y the log of
  the target density up to a constant, run by the bridge as `fit.mle`'s
  lambda is. Its answer is read by a new sibling of `call1_on` that
  admits −∞ and nothing else non-finite, with the samplers' own count
  against `CALL_CAP`; `call1_on` and `Counted` are unchanged, so
  `boot.sample`, `stat.test.permutation`, the `optim.` words and
  `fit.mle`, which read through them, still refuse −∞.
- **What the lambda may answer [X8].** A finite number, an INTEGER
  converted; or −∞ (`float.-Inf`), meaning the point has density 0: the
  proposal is rejected. NaN, +∞ and anything else are E112, as
  `call1_on`'s. At the start, NaN and +∞ are E112 as anywhere, and −∞
  is E101 naming `start` **[D289 8]**.
- `start` is a LIST of k finite numbers, k ≥ 1.
- **Options:** `steps` (INTEGER ≥ 1, default 1000), `burnin` (INTEGER ≥
  0, default 0), `thin` (INTEGER ≥ 1, default 1), `scale` (a positive
  number, or a LIST of k, default 1), `cov` (a k × k symmetric positive
  definite MATRIX; with it, `scale` is E101) **[X7]**.
- **A step.** ε = scale ⊙ z, or ε = Lz with L the lower Cholesky factor
  of `cov`, z k standard normal draws from the VM's generator, in
  coordinate order (`statrs`'s `Normal`, as `dist.sample`). A proposal
  x′ with a coordinate that is not finite is E114 naming "a proposal"
  **[D289 6]**. Then
  one uniform draw u on [0, 1), `gen::<f64>()`, and acceptance when
  log u < ℓ(x′) − ℓ(x) **[author]**: the comparison on the log scale,
  with no exponential to overflow. The uniform is drawn on every step,
  whatever the difference, so that the stream advances by k + 1 draws a
  step and a chain's draws do not depend on its acceptances.
- **The chain** is `burnin + steps·thin` steps from `start`; the first
  `burnin` are discarded, then every `thin`-th kept.
- **Draw order.** Each step's normals, then its uniform, then the
  lambda at x′. The lambda may itself draw from the same generator; its
  draws interleave, and the chain still repeats after the same
  `rng.seed` **[author]**.
- **One chain per call [X6].** Several chains are several calls, each
  after `rng.derive`'s seed and `rng.seed`, as D260 C6 makes a study
  reproducible. Gelman and Rubin (1992), which `gelman.R:3-5` cites,
  assume independent chains. That chains seeded this way are
  independent rests on open question Q66
  (`docs/registers/open-questions.md`), whether successive
  `rng.derive` outputs seed streams that do not overlap; §S11 9.

**The answer** is a MAP: `draws`, a MATRIX of `steps` rows and k
columns; `logdensity`, a LIST of the kept ℓ values; `accepted`, the
count of accepted proposals over all `burnin + steps·thin` steps;
`rate`, that count over the steps.

### S5. The slice sampler: `mcmc.slice` [X6] [X7] [X8]

`mcmc.slice` (`logdensity start opts -- chain`), with `logdensity` and
`start` as `mcmc.metropolis` reads them:

- **A step** updates each coordinate in order, by Neal's stepping-out
  and shrinkage procedures (Neal 2003, Figures 3 and 5) on the
  univariate conditional, ℓ evaluated with the other coordinates fixed:
  1. y = ℓ(x₀) − e, e an Exp(1) draw by `statrs`'s `Exp`, as
     `dist.sample`'s exponential (`dist.rs`, `sd::Exp::new`); ℓ(x₀) is
     the value carried from the last accepted point, not evaluated
     again, as Neal's procedures take f(x₀) as known. A draw of e = 0,
     of probability near 2⁻⁵³, makes y = ℓ(x₀), and the step may end at
     `max.shrink` with E110;
  2. u by `gen::<f64>()`; L = x₀ − w·u, R = L + w;
  3. v by `gen::<f64>()`; J = ⌊m·v⌋, K = (m − 1) − J; step L left by w
     while J > 0 and ℓ(L) > y, all of the left steps first, then R
     right while K > 0 and ℓ(R) > y;
  4. u′ by `gen::<f64>()`, x₁ = L + u′·(R − L), ℓ(x₁); accept if
     ℓ(x₁) > y, carrying ℓ(x₁) to the next coordinate, else shrink L or
     R to x₁ on x₁'s side of x₀ and repeat this step.
  So each coordinate draws e, u and v, then one uniform per point tried,
  each followed by one call; a lambda's own draws interleave after each
  call (D288 choice 4). A point that is not finite is E114 **[D289 6]**.
- **Options:** `steps`, `burnin`, `thin` as §S4; `width` (w, a positive
  number or a LIST of k, default 1); `max.steps` (m, INTEGER ≥ 1,
  default 100 **[author]**); `max.shrink` (INTEGER ≥ 1, default 10⁴
  **[author]**). Shrinkage that has not accepted after `max.shrink`
  draws is E110 for "the slice's shrinkage". For a deterministic ℓ it
  can only happen when the density is 0 almost everywhere near x₀, which
  ℓ(x₀) finite rules out except by rounding; for a lambda that draws, ℓ
  is not a function of x, and the cap is what ends the step.
- **The answer:** `draws`, `logdensity` as §S4, and `evaluations`, the
  count of lambda calls.

### S6. The samplers' work [X9]

- **The call cap.** Each sampler counts its lambda calls against
  `minimise.rs`'s `CALL_CAP`, 10⁷, E111 when a call would exceed it, as
  `Counted` does for `fit.mle` **[X9]**. For `mcmc.metropolis` the count
  is known before any step, `burnin + steps·thin + 1`, so the refusal
  comes first, before any draw (D39). For `mcmc.slice` at least
  k·(burnin + steps·thin) + 1 calls are certain, and that count above
  the cap is E111 before any draw; past it the count depends on the
  draws, so the refusal comes mid-chain, consuming the operands and
  pushing nothing (D36).
- **The draw cap.** For `mcmc.metropolis`, `(burnin + steps·thin)·(k +
  1)` above 10⁸ is E111 before any draw, as `boot.sample`'s R·n
  (`boot.rs`, `DRAW_CAP`). `mcmc.slice` has none of its own: its draws
  are three a coordinate plus one a call (§S5), and every coordinate
  makes a call, so they are at most 4·`CALL_CAP`.
- **The dimension.** k above `minimise.rs`'s `K_CAP`, 100, is E111
  before any draw, as the minimisers refuse it **[D289 7]**; `cov`'s Lz
  costs k² a step.
- **The answer's size.** `steps·k` cells above 10⁸ is E111 before any
  draw.
- **Counts saturate.** `burnin + steps·thin` and the products above are
  computed saturating, as `boot.rs`'s `saturating_mul` (`boot.rs:448`),
  so an overflow is a count above the cap, not a wrap.

### S7. Chains as operands

`mcmc.ess` and `mcmc.rhat` read chains:

- **One chain** is a LIST of numbers (one variable), or a MATRIX, rows
  the draws and columns the variables, as `mcmc.metropolis`'s `draws`.
- **Several chains** are a LIST of chains, every one the same shape,
  E102 otherwise.
- A non-finite cell is E101 and a NONE E103, as the family's readers
  refuse them. A METRICS or any other kind is E101 naming `chains`
  **[D289 11]**. The operand is not a series in RFC-0015 §S3's sense,
  so `mcmc.ess` has the plain and `.` forms only, as `linalg.det` has
  for its one non-series operand.

### S8. Effective sample size: `mcmc.ess` [X10]

`mcmc.ess` (`chains -- ess`) is `coda`'s `effectiveSize` **[X10]**: per
variable, n·var(x)/S(0), S(0) from `spectrum0.ar`'s AR fit; over several
chains, the sum of each chain's. It answers a LIST, one per variable.

- `ar`'s Yule–Walker fit is ported as `ar.yw.default`'s univariate
  branch: demeaned, `order.max` = min(n − 1, ⌊10·log₁₀ n⌋), the
  autocovariances by RFC-0021's `acf0`, Levinson's recursion as
  `eureka` (`src/library/stats/src/eureka.f`), AIC as R computes it;
  an exact tie for the minimum is E101 naming `chains`, where R stops
  (`ar.R:147`) **[D289 4, as amended by D290 2]**; var.pred scaled by
  n/(n − (order + 1)). The series is centred twice, as R centres it:
  once by `ar.yw.default`'s sweep (`ar.R:56-58`), then by `acf`'s
  `demean` (`:66-67`); `acf0` does not centre, so the port calls
  `ts.rs`'s `centred` twice.
- `spectrum0.ar`'s constant test is `all.equal(sd(residuals of x on
  1..n), 0)`, as `all.equal` computes it (D288 choice 6): sd ≤ √ε,
  1.4901161193847656·10⁻⁸, inclusive (§What R does); then ESS is 0.
- n < 2 is E101 naming `chains`: `ar` stops on `order.max` < 1.
- Any intermediate that is not finite on finite chains is E101 naming
  `chains` **[D291]**, as D290 1 refuses for `mcmc.rhat`. Short chains
  reach it: for n from 3 to 11, `order.max` is n − 1, and when AIC
  selects that order `ar.R:150` divides by n − (order + 1) = 0, where R
  answers an infinite or NaN var.pred; S(0) = var.pred/(1 − Σ ar)²
  (`heidel.R:86`) is also infinite when Σ ar = 1; and a selected
  var.pred at or below 0 from rounding makes the AIC NaN (`ar.R:141`).
  R's `effectiveSize` answers 0 or NaN in these cases (`heidel.R:106`).
  The port computes n − (order + 1) in floating point and tests var.pred,
  each AIC and S(0) for finiteness before using them.
- **Fixtures by definition [X12].** `coda` is not installed on the
  owner's R. The R script defines `spectrum0.ar` and `effectiveSize` from
  `coda`'s text (21 and 17 lines, `heidel.R:71-91`, `:93-109`) over R's
  own `ar` and `lm`, and records R's answers as committed text. Carrying
  `coda`'s text, the script opens with `# SPDX-License-Identifier:
  GPL-2.0-or-later` and names `coda` 0.19-4.1 **[D289 5]**.

### S9. R̂: `mcmc.rhat` [X11]

`mcmc.rhat` (`chains opts -- rhat`) is `coda`'s `gelman.diag`
**[X11]**:

- **Options:** `confidence` (FLOAT in (0, 1), default 0.95),
  `autoburnin` (BOOL, default true), `multivariate` (BOOL, default true).
  `coda`'s `transform` is not taken **[author]**.
- Fewer than two chains is E101 naming `chains`, where `coda` stops.
- `autoburnin` keeps the last ⌊n/2⌋ draws when n ≥ 3, and all of them
  otherwise, as `coda`'s `window.mcmc` does (`gelman.R:18-19`,
  `mcmc.R:172-179`). Fewer than two draws a chain after it is E101
  naming `chains`, where `coda` answers NaN **[D289 3]**.
- Chains of equal means and equal variances, where `coda` answers NaN
  (§What R does), are E101 naming `chains`, and so is any other
  intermediate that is not finite on finite chains **[D290 1]**.
- The multivariate PSRF is `coda`'s, with 1 + 1/Nvar (`gelman.R:53`).
  W not positive definite, a Cholesky pivot at or below 0 as R's
  `chol` (LAPACK `dpotrf`) tests it, is E101 naming `chains`, where
  `chol(W)` stops **[D289 3, D290 1]**.
- **The answer:** `psrf`, a LIST per variable of the point estimate;
  `upper`, the upper bound; and `mpsrf`, the multivariate PSRF, when
  there are two or more variables and `multivariate` is true, else
  absent.
- The F quantile is R's `qf`: when m − 1 ≤ df2 and df2 > 4·10⁵,
  infinite df2 included (var.w = 0), qchisq(p, m − 1)/(m − 1); when
  m − 1 > 4·10⁵, df2/qchisq(p, df2, upper) (`qf.c:43-50`), each by
  RFC-0015's chi-square quantile; otherwise RFC-0015's `dist.quantile`
  for the F family. W's Cholesky is `mvtest.rs`'s `cholesky` with
  `floor` 0, made visible to the crate (§Preservation), and the symmetric eigenvalue is
  `linalg.rs`'s `sym_eigen`.
- A variable with no within-chain variance (w = 0) is E101 naming
  `chains`, where `coda` answers NaN **[author]**.

### S10. The tiers, C7, the audits and the generated files [X13]

- **C7's revisit [X13].** D260 ruled C7 B, named statistics where a
  lambda goes, with A, Tier 0, for what names do not cover, and left C,
  waiting for Tier 1 to compile lambdas called from native words, to be
  "revisited at Phase H, if at all". A log-density is the program's
  model, so no name covers it. At 0.75 µs per call (§Motivation) a chain
  of 10⁵ steps costs 0.1 s for Metropolis and a few times that for the
  slice sampler. **Recommended: A stands; C is not taken up.** No sampler
  takes a named density.
- **The re-entry audits.** The samplers re-enter the interpreter through
  the bridge, as `fit.mle` does. They are registered with
  `StackEffect::opaque`, which the registration tests check, and every
  existing audit is unchanged: `every_reentering_function_is_named`
  scans for `.apply(`, `.scoped_call(` and the like, not `bridge::ask`
  (`lib.rs:1888-1899`).
- **PROMOTABLE and the unvaried-operand audit.** `fit.lme` consumes five
  operands, `mcmc.rhat` two, `mcmc.ess` one. By `varied_of`'s rule,
  `fit.lme` and `fit.lme.` join `UNVARIED`, each with its reason in the
  comment block; `mcmc.rhat`, `mcmc.rhat.`, `mcmc.ess` and `mcmc.ess.`
  do not, and the samplers are opaque, which the audit skips. A `.`
  form declares one stack operand fewer than its plain word
  (`wb.rs:176-190`), so `mcmc.rhat.` consumes 1, which `varied_of`
  varies (`lib.rs:1000-1003`), as `fit.lm.` is not listed today.
  `tests/golden/PROMOTABLE.txt` is regenerated by the owner, as it was
  for RFC-0021.
- **ERRATA.** At acceptance, `docs/research/ERRATA.md` records where this
  RFC departs from research 07, as RFC-0020 and RFC-0021 did: §3.3 names
  penalised least squares with a sparse Cholesky (`:128`), where this RFC
  ports `nlme`'s per-group QR (X2); crossed random effects, which that
  method handles, are not taken; and Phase H's two halves, mixed models
  and MCMC, are one RFC, where `:128` offered "a phase of its own, or an
  RFC of its own".
- **Goldens.** None. The words are Bund2's own, so no golden can hold
  them, and coverage, joined against the reference's registry, does not
  count them; conformance stays 143/159.

### S11. Assumptions the implementation checks first

1. **The disassembly** of the owner's `nlme.so` can be read for its
   fused multiply-adds, as `stats.so` and `survival.so` were (§S3 step 8).
2. **`lme` under `opt = "optim"`, `msTol = 1e-12`, with `nlme`'s own
   data** converges within 50 BFGS iterations for every criterion-3
   case; the table in §What R does shows all seven did, none stopping
   with a convergence error.
3. **`dqrdc2`'s port** reproduces R's pivoting: a column whose norm
   falls below √ε of its original is moved to the end, which changes
   `internal_loglik`'s rank test, not its value for a full-rank block.
4. **`statrs`'s `Exp`** is pinned with the crate (D38), so a seeded
   slice chain repeats.
5. **`rand` 0.8's `gen::<f64>()`** is on [0, 1), so log u can be −∞ and
   accept any proposal with a finite ℓ(x′), as D288 choice 3 intends.
6. **The log-density is deterministic in x** for the slice's
   termination argument (§S5) and for `evaluations` to repeat; a lambda
   that draws is bounded by `max.shrink` instead.
7. **RFC-0015's F quantile** agrees with R's `qf` to criterion 8's
   10⁻⁹ at df2 ≤ 4·10⁵, non-integer included; if it does not, M5 says
   so before porting further.
8. **The criteria's replayed streams** are `statrs`'s ziggurat for the
   normals and its `Exp` for the slice's level, and `rand`'s
   `gen::<f64>()`, each
   pinned (D38).
9. **Chains seeded from successive `rng.derive` outputs are
   independent** (X6, criterion 10). This is open question Q66, raised
   by RFC-0019 §S7 and not answered; the design takes it as RFC-0019
   does, and `mcmc.rhat`'s answers on such chains are only as sound as
   it is.

## Preservation analysis

| Behaviour | Disposition |
|---|---|
| Every existing word's operands, effect, answer, refusals and cost | **Preserved exactly.** No existing function's behaviour changes. `mva.rs`'s `groups` and `model.matrix`'s coding are called, not changed |
| `call1_on` and `Counted` | **Preserved exactly.** The samplers read the lambda through a new sibling that admits −∞ (§S4); every word that reads through `call1_on` still refuses −∞ with E112 |
| `minimise.rs`'s `bfgs` and `gradient` | **Preserved exactly.** Called with a new closure |
| `CALL_CAP`, `K_CAP`, `DRAW_CAP`, `code.rs`'s `CAP` | **Preserved exactly.** Shared, not changed; `fit.lme` and the samplers are capped by `K_CAP` as the minimisers are |
| `ts.rs`'s `centred` | **Visibility only.** Private today (`ts.rs:134`); becomes `pub(crate)` for §S8. Its body is unchanged |
| `tests/golden/PROMOTABLE.txt` | **Regenerated by the owner** (§S10), as for RFC-0021; the eight names are Bund2's own, so its counts of the reference's natives do not move |
| `ts.rs`'s `acf0` | **Visibility only.** Private today (`ts.rs:142`); §S8 calls it from another module, so it becomes `pub(crate)`. Its body is unchanged |
| `mvtest.rs`'s `cholesky` | **Visibility only.** Becomes `pub(crate)` for §S9; its body is unchanged |
| The generator's streams | **Preserved exactly** for every existing word; the samplers draw from the same generator, so a program that calls them advances it, as any drawing word does |
| `UNVARIED` | **Grows** by `fit.lme` and `fit.lme.`, each with its reason (§S10); no entry changes |
| Registration tests and the families' `WORDS` lists | **Grow** by the eight names (`fit::WORDS`, asserted in `model/tests.rs:992`, and the new `mcmc` module's) |
| `bund2 effects` and `docs/arity.md` | **Regenerated**, as for RFC-0021, gaining eight rows and changing none |
| A program that defines one of the eight names, or asks `?word` of it | **Changed, as for every new word.** A program's own definition still shadows a native; `?word` now finds the native's help where it found nothing |
| The reference's names | **Preserved.** No name is shadowed (§What the reference does) |
| Conformance 143/159, ceiling 143/159 | **Preserved exactly** (criterion 1) |
| Coverage, IMPLEMENTED 597/602 and COVERAGE 577/602 | **Preserved exactly.** The eight names are not in the reference's registry, so the join does not count them (criterion 1) |
| Licences | **As D279.** The ports of `nlmefit.c`, `matrix.c`, `pdMat.c`, `nlme`'s R code (`MEestimate`, `getFixDF`, `Initialize.reStruct`, from `lme.R` and `reStruct.R`, its `DESCRIPTION`'s `License`, "GPL (>= 2)"), `dqrdc2.f`, `dqrsl.f`, `dtrsl.f`, `eureka.f`, `ar.yw.default` (`ar.R:42-160`), `qf.c`'s branches and `coda`'s functions are `GPL-2.0-or-later`, each file naming its source; the fixture script carrying `coda`'s text says so too **[D289 5]**; the level-1 BLAS from `src/extra/blas/blas.f` and `blas2.f90` carries the licence each file states, read at M1; the crate's `license` is unchanged |

## Alternatives considered

- **`lme4` in place of `nlme` (X2 B).** `lme4` fits by penalised least
  squares with a sparse Cholesky, which research 07 named (`:128`), and
  handles crossed random effects. It is not installed on the owner's R,
  needs `Matrix` and `RcppEigen`, is C++ over Eigen, and optimises by
  BOBYQA, which Bund2 has no port of. `nlme` is installed with R, is C
  over LINPACK, and its `opt = "optim"` path is BFGS, which
  `minimise.rs` already holds. Crossed random effects are the one thing
  lost; a later RFC can add them.
- **Porting `nlminb` (X3 B).** `lme`'s default optimiser is the PORT
  library's `nlminb`, several thousand lines of Fortran. At R's own
  `msTol` BFGS can stop 4·10⁻³ from it in an sd (§What R does), so the
  first draft's claim that the two agree to 10⁻⁵ held only for the five
  fits it chose. At `reltol` 10⁻¹² they agree to 1.3·10⁻⁵ in sd over
  seven fits, which criterion 3's second check holds.
- **BFGS at R's default `msTol` (X3 A, as first ruled).** It answers
  exactly R's `lme(opt = "optim")`, but that answer can be 4·10⁻³ from
  the optimum, so a program would get a different fit from R's default
  call with no warning. 10⁻¹² is a departure from R that moves Bund2's
  answer toward the optimum, and a program can still ask for 10⁻⁷.
- **A named density for C7's option B.** A Metropolis sampler over
  `"normal"` would only sample what `dist.sample` already draws; the use
  of MCMC is the model the program writes.
- **Vehtari et al.'s rank-normalised split-R̂ and bulk ESS (X10 C,
  X11 B).** The current recommendation in Stan and the `posterior`
  package. It is more robust to heavy tails, but it is not what `coda`
  answers, and no R installed here computes it. It can come later as an
  option.
- **Several chains per call (X6 B).** A `chains` option could run k
  chains from k starts, each seeded by an internal `rng.derive`. One
  chain per call keeps a sampler's operands small and makes the program
  state the seeding, as D260 C6 chose for `vm.spawn`.
- **Adaptive Metropolis (X7 C).** Haario et al.'s adaptation makes the
  chain non-Markov until adaptation stops; a program can tune `scale` or
  `cov` from a pilot chain with `stat.var` and `stat.cov`.

## Acceptance criteria

1. **Conformance unchanged** at 143/159, ceiling 143/159, and coverage at
   IMPLEMENTED 597/602, COVERAGE 577/602 (the words are Bund2's own).
2. **`fit.lme`'s operands and refusals** (§S2, §S3): each E101 key,
   E106 on a rank-deficient fixed design, naming the aliased column,
   including X = [1, a, 2a, b], which names `2a`, E101 on fewer observations
   than random effects, E101 on a random part with no columns and on a
   FLOAT grouping column, E110 at `maxit` 1 on `Orthodont`'s slope
   model, E111 on 14 random columns (105 variance parameters), each
   with its text pinned.
3. **`fit.lme` against R**: `nlme` 3.1-171 on R 4.6.2,
   `lmeControl(opt = "optim", msTol = 1e-12)`, groups relevelled to
   RFC-0020's order and every fixed-effect factor relevelled to byte
   order, as `frame.factor` orders STRINGs (D278 choice 1), so that
   `model.matrix`'s baseline is R's: `Orthodont`'s `Sex` appears stored
   as `Male`, then `Female`, which unrelevelled would make R's baseline
   `Male` and Bund2's `Female`; the script records each factor's levels
   as R holds them before relevelling, over the seven fits of §What R does, which include
   the ML random-slope fit (`Orthodont`, `distance ~ age`, `~ age |
   Subject`, ML) and `Oats`' `yield ~ nitro + Variety`, whose `df` is
   53, 53, 10, 10, and one committed synthetic fit, `y ~ 1` with N 10
   in 7 groups, whose `df` is 7.
   - Each value a within |a − b| ≤ 10⁻⁶·|b| + 10⁻⁶·s of R's b, s the
     largest |b| of that key in that fit, for `coef`, `se` (as
     `summary.lme`'s `tTable` reports it, **[D289 1]**), `sigma`, `sd`,
     `loglik`, `aic`, `bic`, `effects`, `fitted`, `residuals` and
     `vcov`; `corr` within 10⁻⁶ absolute; `df`, `df.loglik`, `n`,
     `ngroups` and each level's `levels` exactly.
   - A second check against R's default (`nlminb`): `coef` within 10⁻⁷,
     `loglik` within 10⁻⁹, `sigma` within 10⁻⁵ and `sd` within 10⁻⁴
     relative. Relevelled, the measured worst are 6.5·10⁻¹⁵, 2.0·10⁻¹²,
     9.70·10⁻⁷ and 1.29·10⁻⁵; `coef`'s tolerance is set from the
     unbalanced `Orthodont` fit's 8.6·10⁻⁹ (§What R does), not from
     these balanced data.
   - The data (`Orthodont`, `Rail`, `ergoStool`, `Oats`) and R's answers
     are committed text fixtures beside the `.R` script that wrote them,
     with R's and `nlme`'s versions recorded; R is not a dependency.
4. **`mcmc.metropolis`**: after `rng.seed`, a chain repeats exactly; a
   hand-computed chain of five steps over a one-dimensional standard
   normal, its draws replayed from the same seeded `StdRng` in the
   test, matches `draws` and `accepted` exactly; −∞ rejects; NaN is
   E112; at the start NaN and +∞ are E112 and −∞ is E101 naming
   `start`; a proposal that overflows is E114; the call and draw caps
   and k = 101 are E111 before any draw; `cov` and `scale` together are
   E101.
5. **`mcmc.slice`**: repeats after `rng.seed`; a hand-computed step over
   a one-dimensional standard normal, its draws replayed in §S5's order
   from the same seeded `StdRng`, matches `draws` and `evaluations`
   exactly; `max.shrink` 1 on a narrow target is E110; the certain call
   count above `CALL_CAP` is E111 before any draw; k = 101 is E111; a
   slice point that overflows is E114.
6. **Sampling is correct in distribution**: over a seeded chain of 10⁵
   kept draws from a two-dimensional normal with unit variances and
   correlation 0.8, for both samplers:
   - each mean within five Monte Carlo standard errors of 0, the MCSE
     sd/√ESS, ESS by `mcmc.ess` of that coordinate;
   - each variance and the covariance within five MCSEs of the truth,
     the MCSE sd(p)/√ESS(p) of the series p of centred products
     (xᵢ − μᵢ)(xⱼ − μⱼ) about the true means.
   The seed is fixed, so the test is deterministic. It is in the crate's
   ordinary suite.
7. **`mcmc.ess`** against R's `ar` with `coda`'s `spectrum0.ar` and
   `effectiveSize` written into the script: one and several chains, a
   chain of AR order 0 and one of order above 3, within 10⁻⁹ relative;
   a constant chain answers 0, and so does one whose residual sd from
   its trend is 0.5·√ε, while one at 2·√ε does not; a METRICS is E101;
   a chain of n ≤ 11 whose AIC selects order n − 1 is E101 **[D291]**;
   the order selection, handed AIC values equal at two orders in a unit
   test, is E101. R's answers are committed text fixtures
   beside the script, with R's version and the `coda` version whose
   text it carries; R is not a dependency.
8. **`mcmc.rhat`** against `coda`'s `gelman.diag` written into the
   script: two and four chains, one and three variables, `autoburnin`
   both ways and n = 5, within 10⁻⁹ relative, the script transcribing
   `window.mcmc` as it transcribes `gelman.diag`; chains of equal
   variance and different means (W.df infinite) answered as R's `qf`;
   one chain, three draws with `autoburnin`, equal means and variances,
   and W not positive definite are each E101. R's answers are committed
   text fixtures beside the script, as criterion 7's; R is not a
   dependency.
9. **The forms and audits**: `fit.lme.`, `mcmc.ess.` and `mcmc.rhat.`
   exist and the samplers' `.` forms do not; the samplers'
   `StackEffect::opaque` in the registration tests; `UNVARIED` gains
   exactly `fit.lme` and `fit.lme.`; `PROMOTABLE.txt`
   regenerated; every existing word reading through `call1_on` still
   E112 on −∞; no panic path (clippy's denials).
10. **The example**: `bund_examples/mixed_mcmc/` fits `Orthodont`'s
    growth curves by `fit.lme`, then samples the posterior of a small
    Bayesian model by both samplers, four seeded chains each, and reports
    `mcmc.ess` and `mcmc.rhat`; a test compares its output with
    `expected.txt`.

## Implementation plan

| Milestone | Scope | Criteria |
|---|---|---|
| M1 | §S2, §S3: `fit.lme`, with `dqrdc2`, `dqrsl` and `dtrsl` ported, after the disassembly | 2, 3 |
| M2 | §S4, §S6: `mcmc.metropolis` | 4, 6 |
| M3 | §S5: `mcmc.slice` | 5, 6 |
| M4 | §S7, §S8: `mcmc.ess`, with `eureka` ported | 7 |
| M5 | §S9: `mcmc.rhat` | 8 |
| M6 | the example | 10 |

Each milestone ends with criteria 1 and 9, and with CI checked after its
push. Criterion 6 belongs to M2 and M3, but its tolerance uses M4's
`mcmc.ess`, so it is completed at M4 for both samplers.

## Open questions

**Ruled 2026-12-01 (D287):** the owner accepted every recommendation,
"rule them as recommended". The "Recommended" column below is what was
ruled, except X3, which the owner amended to C on 2026-12-02 ("X3:C")
after the first review. The **[author]** choices that follow were not
part of that ruling.

| | Question | Options | Recommended |
|---|---|---|---|
| **X1** | Names | **A** `fit.lme`; `mcmc.metropolis`, `mcmc.slice`, `mcmc.ess`, `mcmc.rhat`. **B** `mixed.lme` for the fit, `mcmc.` for the rest. **C** everything under `stat.` | **A**: another fit is `fit.`, and a chain is a new kind of operand (D260 C5) |
| **X2** | The source of the mixed-model port | **A** `nlme` 3.1-171's `lme`, installed with R. **B** `lme4`'s penalised least squares. **C** Bund2's own | **A**: installed, C over LINPACK, and its BFGS path is already ported |
| **X3** | `fit.lme`'s optimiser | **A** BFGS by `minimise.rs`, as `lmeControl(opt = "optim")`; fixtures under it, R's default a second check. **B** port `nlminb`. **C** as A, `reltol` 10⁻¹² by default, fixtures at `msTol = 1e-12` | **C**, amended 2026-12-02: at R's 10⁻⁷ BFGS can stop 4·10⁻³ from `nlminb` in an sd; at 10⁻¹² seven fits agree to 1.3·10⁻⁵ |
| **X4** | `fit.lme`'s operands | **A** `frame response fixed random opts`, `random` a MAP of `groups`, `terms` and `intercept`; `weights` and `offset` refused. **B** two design MAPs and a groups LIST | **A**: one `na` pass over every column keeps the parts row for row |
| **X5** | The random structure | **A** one or more nested levels, one `terms` for all, `pdLogChol` only. **B** also `pdDiag`, `pdIdent` and `pdCompSymm`. **C** one level only | **A**: B's classes are each a few lines in `generate_DmHalf` and EM, and can come later |
| **X6** | Chains | **A** one chain per call; several by `rng.derive` and `rng.seed`. **B** a `chains` option | **A**: the program states its seeding (D260 C6) |
| **X7** | Samplers | **A** random-walk Metropolis with `scale` or `cov`, and the coordinate-wise slice sampler. **B** Metropolis only. **C** also adaptive Metropolis | **A**: research 07 names both |
| **X8** | A log-density of −∞ | **A** accepted, as zero density: the proposal rejected. **B** E112, as every lambda today | **A**: a support constraint is the commonest use |
| **X9** | The samplers' call cap | **A** `CALL_CAP`, 10⁷, shared with `fit.mle`. **B** a cap of its own | **A** |
| **X10** | ESS | **A** `coda`'s `effectiveSize`. **B** Geyer's initial monotone sequence. **C** Vehtari et al.'s bulk ESS | **A**: R's de facto answer, checkable by `ar` |
| **X11** | R̂ | **A** `coda`'s `gelman.diag`, with Brooks–Gelman's correction and the multivariate PSRF. **B** Vehtari et al.'s rank-normalised split-R̂. **C** both | **A**: as X10 |
| **X12** | Which words take R fixtures (D260 C4 D) | **A** `nlme` 3.1-171 on R 4.6.2 for `fit.lme`; `coda`'s functions written into the script for `mcmc.ess` and `mcmc.rhat`; the samplers by definition. **B** install `coda` on the owner's R. **C** definitions only | **A**: R arrives where the answer depends on an algorithm; the samplers draw from Bund2's generator, which R does not have |
| **X13** | C7's revisit | **A** C7's ruling stands, Tier 0 for the log-density. **B** wait for Tier 1 to compile lambdas called from native words | **A**: 0.75 µs a call makes a 10⁵-step chain a tenth of a second |
| **X14** | The cap on `fit.lme`'s work | **A** none beyond `maxit` and the design's own n × k, as `fit.lm`. **B** an E111 cap on N·q² per likelihood | **A**, amended 2026-12-02 by D290 3: the variance parameters at most `K_CAP`, since BFGS's matrix is their square; the work per evaluation is G·(q + p + 1)³ |

**[author]** choices, D288, **RESOLVED 2026-12-01** as recommended
("D288 as recommended"), every choice as written:

1. **Lower-case method strings (§S1).**
2. **Fused multiply-adds in the `nlme` port (§S3).** D286's rule applied
   to `nlme.so`.
3. **Acceptance on the log scale, a uniform drawn every step (§S4).**
4. **A lambda's own draws interleave with the sampler's (§S4).**
5. **`mcmc.slice`'s `max.steps` 100 and `max.shrink` 10⁴ (§S5).**
6. **`spectrum0.ar`'s constant test as `all.equal` computes it (§S8).**
7. **`mcmc.rhat` without `transform`, and E101 on w = 0 (§S9).**

**[D289]** choices, raised 2026-12-02 by the first review's findings,
**RESOLVED 2026-12-02** as recommended ("D289: as recomended"), every
choice as written, each marked **[D289 *n*]** where it applies:

1. **`se`, `t` and `p` as `summary.lme`'s under ML; `vcov` unscaled
   (§S3).**
2. **R's "Singular precision matrix" warning at a trial point not
   reported (§S3).**
3. **`mcmc.rhat`: too few draws after burn-in, or W not positive
   definite, E101 naming `chains` (§S9).**
4. **`ar`'s order on an exact tie: the smallest (§S8).** Amended by
   D290 2 to E101, as R stops.
5. **The fixture script carrying `coda`'s text is GPL-2.0-or-later
   (§S8).**
6. **A proposal or slice point not finite: E114 (§S4, §S5).**
7. **The samplers' k capped at `K_CAP`, 100 (§S6).**
8. **A start whose log-density is NaN or +∞: E112; −∞: E101 (§S4).**
9. **A random part with no columns: E101 (§S2).**
10. **A grouping column of FLOATs: E101 (§S2).**
11. **`mcmc.ess`'s operand: a LIST or MATRIX, METRICS refused (§S7).**

**D290**, raised 2026-12-02 by the second review, **RESOLVED** the same
day, all three as recommended ("A"):

1. **`mcmc.rhat` on equal means and variances, or any non-finite
   intermediate: E101; W positive definite when every pivot is above 0
   (§S9).**
2. **D289 4 amended: an exact AIC tie is E101, as R stops (§S8).**
3. **X14 amended: `fit.lme`'s variance parameters at most `K_CAP`, 100
   (§S3).**

**D291**, raised 2026-12-02 by the third review (SF2), **RESOLVED** the
same day ("D291: E101"):

1. **`mcmc.ess` on any intermediate that is not finite on finite
   chains: E101 naming `chains`, as D290 1 for `mcmc.rhat` (§S8).**
