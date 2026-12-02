# RFC-0022: Mixed models and MCMC — linear mixed-effects fits, random-walk Metropolis and slice sampling, effective sample size and R̂

- Status: **Draft** (2026-12-01).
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
  listed under §Open questions. No decision of the register is OPEN. No other OPEN decision blocks the draft:
  before D287 was raised the register held 286 entries, none OPEN.
- Depends on: RFC-0015 (the `biomath` family: operand readers, §S3's
  forms, §S11's refusals, §S15's lambda bridge), RFC-0016 (§S1's
  options-MAP rules), RFC-0017 (the frame, NONE as the missing marker),
  RFC-0018 (`model.matrix`'s coding, the design's `assign`), RFC-0019
  (§S7's `rng.derive`, §S10's ports of `vmmin`), RFC-0020 (§S1's grouped
  data and group order), RFC-0021 (§S2's autocorrelation, reused by
  §S8 here), RFC-0004 (effects)
- Decisions consumed: **D287** (X1–X14, as recommended), **D288** (the
  [author] choices, as written), D260 (C3 A, C4 D, C5 C, C6 C, C7 B with A, C8 A),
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
  `rng.rs`, the module doc). Normal draws are `rand_distr`'s `Normal`
  (`crates/bund2-stdlib/src/biomath/dist.rs`, `sd::Normal::new`).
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
- **The unvaried-operand audit** lists the fixed natives that consume
  three or more operands (`crates/bund2-stdlib/src/lib.rs`, `UNVARIED`).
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
  parametrisation (printed `Subject = pdLogChol(age)` on R 4.6.2).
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
  library's `nlminb` (`:313-318`, `:336-338`). Non-convergence stops
  with "convergence error code" unless `returnObject` (`:350-361`).
  With only the random-effects structure (no variance function or
  correlation), `needUpdate` is false and the loop runs once
  (`:349-362`).
- **The estimates.** `MEestimate` (`lme.R:685-740`) backsolves for β and
  the predicted random effects (`internal_estimate`,
  `nlmefit.c:415-431`), takes σ = |r|/√(N − p·REML), r the last
  residual element, and the log-likelihood
  (N′/2)(log N′ − (1 + log 2π)) plus the objective, N′ = N − p·REML
  (`:716-729`). `varFix` is σ times the inverse of the fixed block's R
  factor, crossed (`:735-737`, `:393-395`).
- **Degrees of freedom.** `getFixDF` (`lme.R:465-548`) gives each fixed
  column the containment df of the innermost level at which it varies:
  a column constant within every group of a level is estimated at the
  next level out. `inner_perc_table` (`nlmefit.c:1119`) measures it.
- **The log-likelihood's attributes.** `nobs` is N − p under REML and N
  under ML, and `df` is p plus the variance parameters plus 1 for σ
  (`logLik.lme`, `lme.R:1403-1427`; on R 4.6.2 for `Orthodont`'s
  `distance ~ age`, random `~ age | Subject`: `nobs` 106, `df` 6, AIC
  454.6367, BIC 470.6173).
- **What lme does not take.** An `offset()` term stops (`:272-273`);
  there are no prior weights, only variance functions (`weights` is a
  `varFunc`, `:130`, `:222`). Fewer observations than random effects in
  every group of a level stops unless `allow.n.lt.q` (`:292-298`).
- **The two optimisers agree to about 10⁻⁵.** On R 4.6.2, five fits of
  `nlme`'s data under each `opt`, compared:

  | Data, model | log-likelihood, nlminb | log-likelihood, optim | σ, relative difference |
  |---|---|---|---|
  | `Orthodont`, `distance ~ age`, `~ age \| Subject` | −221.31834294206399 | −221.31834295332672 | 2.65·10⁻⁶ |
  | `Rail`, `travel ~ 1`, `~ 1 \| Rail` | −61.088500404298749 | the same | 1.05·10⁻⁸ |
  | `ergoStool`, `effort ~ Type`, `~ 1 \| Subject` | −60.565394350999604 | the same | 3.12·10⁻⁹ |
  | `Orthodont`, `distance ~ age + Sex`, `~ 1 \| Subject`, ML | −217.42824254683151 | the same | 2.84·10⁻⁹ |
  | `Oats`, `yield ~ nitro`, `~ 1 \| Block/Variety` | −296.52087665768886 | −296.52087666305226 | 4.82·10⁻⁶ |

  The fixed effects agree to 10⁻¹⁵ in every case: β is solved exactly
  given the variance parameters, and only those differ.

**MCMC.** Base R has no sampler. `coda` summarises chains:

- **`effectiveSize`** (`coda/R/heidel.R:93-109`) is n·var(x)/S(0) per
  variable, S(0) the spectral density at frequency zero from
  `spectrum0.ar` (`:71-91`): an AR model fitted by `ar` with
  `aic = TRUE`, S(0) = var.pred/(1 − Σ ar)². A series whose residuals
  from a linear trend have sd 0 (`all.equal` to 0) has S(0) = 0 and ESS
  0. Over a list of chains the ESS is the sum of each chain's
  (`:95-100`).
- **`ar`'s Yule–Walker fit** (`src/library/stats/R/ar.R:42-160`,
  `ar.yw.default`): the series demeaned; `order.max` min(n − 1,
  ⌊10·log₁₀ n⌋) (`:62-65`); the autocovariances by `acf` (`:66-67`);
  Levinson's recursion by `eureka` (`:134-137`); AIC
  n·log(var.predₘ) + 2m + 2 at each order m (`:141`, with `demean`
  TRUE); the order the first minimiser (`:142-146`); var.pred scaled by
  n/(n − (order + 1)) (`:150`). A zero-variance series stops (`:132`).
- **`gelman.diag`** (`coda/R/gelman.R:1-99`): at least two chains
  (`:14-15`); with `autoburnin` TRUE (the default) the first half
  discarded (`:18-19`); W the mean within-chain variance, B/n the
  variance of the chain means (`:34-38`); the point estimate
  √(df.adj·((n − 1)/n + (1 + 1/m)·(b/w)/n)) and the upper bound with
  the F quantile at (1 + confidence)/2 on (m − 1, 2w²/var.w) df
  (`:66-94`), df.adj = (df.V + 3)/(df.V + 1), the Brooks–Gelman
  correction. With more than one variable, the multivariate PSRF from
  the largest eigenvalue of W⁻¹B (`:40-57`).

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
  stops unless `returnObject`. A work cap reached is E111 before the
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
    INTEGERs or all STRINGs, E101 naming `random.groups` otherwise;
  - `terms`: the random-effects terms, a LIST in `model.matrix`'s form,
    `[ ]` for a random intercept only; coded by the same function over
    the same rows;
  - `intercept`: BOOL, default true, whether the random part has an
    intercept column, R's `~ 1 + …` against `~ 0 + …`.
  One `terms` and `intercept` applies to every level, as R's single
  formula with nested groups does **[X5]**.
- The rows are the frame's after `model.matrix`'s `na` handling, which
  `fit.lme` applies once to every column the fixed part, the random part
  and the groups name, so the three agree row for row. `na` defaults to
  `"refuse"`, as `model.matrix`'s.
- `model.matrix`'s `weights` and `offset` options are E101 naming the
  key: `lme` has neither (§What R does) **[X4]**.

**Options:** `method` (`"reml"`, the default, or `"ml"`), `na`,
`intercept`, `maxit` (INTEGER ≥ 1, default 50, R's `msMaxIter`),
`reltol` (FLOAT > 0, default 10⁻⁷, R's `msTol`), `niter.em` (INTEGER ≥
0, default 25, R's `niterEM`).

### S3. The mixed model's fit: `fit.lme` [X3]

A port of `nlme`'s `lme` for the random-effects structure alone, with
`lmeControl(opt = "optim")` **[X3]**, line for line where the answer
depends on it:

1. **Order.** Rows are sorted by the groups, outermost first, each
   level's labels in RFC-0020's order (D278 choice 1). Nested labels are
   joined `outer/inner`, as R pastes them. Fitted values and residuals
   are answered in the frame's row order, as R answers them in the
   original order (`lme.R:400-404`).
2. **The condensed model and its decomposition** are `MEdims`,
   `MEdecomp` and `internal_decomp`, with `QR_and_rotate` over a port of
   LINPACK's `dqrdc2` (R's `src/appl/dqrdc2.f`) and `dqrsl`, tolerance
   √ε, in `fit/lme/qr.rs`.
3. **The start** is `Initialize.reStruct`'s diagonal and `niter.em` EM
   iterations by `internal_EM`.
4. **The objective** is `internal_loglik` over `generate_DmHalf`'s
   `logChol_pd` expansion, minimised negated by `minimise.rs`'s `bfgs`
   with `maxit` and `reltol` as given, `ndeps` 10⁻³ and `parscale` 1,
   as `optim` calls `vmmin` with no gradient. A block that is rank
   deficient answers −`f64::MAX`, as R's `-DBL_MAX`, so BFGS steps back
   from it as R's does.
5. **At its cap** BFGS is E110 for "BFGS" at `maxit` (W10's precedent),
   where `lme` stops ("convergence error code = 1").
6. **The estimates** are `MEestimate`'s: β and the random effects by
   backsolving, σ, the log-likelihood with its constant, and `varFix`.
7. **Degrees of freedom** are `getFixDF`'s, by term, through the
   design's `assign`, with `inner_perc_table`'s measure of which columns
   vary within groups.
8. **Fused as R compiles it.** Where `clang` on the owner's arm64
   contracts a·b + c in `nlmefit.c`, `matrix.c` or `dqrdc2.f`/`dqrsl.f`,
   the port uses `f64::mul_add`, each site marked, as D286 ruled for
   RFC-0021's ports of `stats.so` **[author]**. The sites are read from
   the disassembly of the owner's `nlme.so` and `libR.dylib` at M1, as
   Q70 was answered for RFC-0021. If the disassembly cannot be read, the
   port is left unfused and criterion 3's tolerance is the only claim.

**The answer** is a MAP:

| Key | Value |
|---|---|
| `method` | `"REML"` or `"ML"`, R's |
| `coef` | the fixed effects, a LIST in the design's column order |
| `names` | their names, `model.matrix`'s |
| `se`, `df`, `t`, `p` | per fixed effect: √diag(varFix), `getFixDF`'s df, β/se, 2·P(T > \|t\|) on that df |
| `vcov` | varFix, a MATRIX |
| `sigma` | σ |
| `random` | per level, outermost first, a MAP: `group` (the column name, or `outer/inner`), `names` (the random-effects column names), `sd` (a LIST), `corr` (a MATRIX, 1 on the diagonal), `levels` (the group labels in order), `effects` (a MATRIX, one row per label) |
| `loglik`, `aic`, `bic` | the log-likelihood; AIC = −2ℓ + 2·df; BIC = −2ℓ + log(nobs)·df, `nobs` N − p under REML and N under ML |
| `df.loglik` | p + the variance parameters + 1 |
| `n`, `ngroups` | N, and per level the number of groups, a LIST |
| `fitted`, `residuals` | per row, MATRICES with one column per level 0 (fixed only) to Q (innermost), in the frame's row order |
| `iterations`, `evaluations` | BFGS's counts |

`sd` and `corr` come from Ψ = σ²(Δ'Δ)⁻¹, as `VarCorr.lme` reports them.

**Refusals.** Fewer observations than random effects in every group of
a level is E101 naming `random`, as `lme` stops by default
(`lme.R:292-298`). A fixed design that is rank deficient is E106 naming
its first dependent column, as `fit.lm` refuses one. σ that is 0 (an
exact fit, `internal_EM`'s "Overfitted model!") is E101 naming
`response`. A singularity in the final backsolve (`internal_estimate`'s
`error`) is E106.

**Work [X14].** No cap beyond `maxit`: after the decomposition each
evaluation works on at most q + p + 1 rows per group, so its cost is
linear in the number of groups, and the decomposition's in N, as
`fit.lm`'s QR is uncapped.

### S4. The Metropolis sampler: `mcmc.metropolis` [X6] [X7] [X8]

`mcmc.metropolis` (`logdensity start opts -- chain`):

- `logdensity` is a LAMBDA `x -- y`: x a LIST of k FLOATs, y the log of
  the target density up to a constant, run by the bridge as `fit.mle`'s
  lambda is (`call1_on`).
- **What the lambda may answer [X8].** A finite number, an INTEGER
  converted; or −∞ (`float.-Inf`), meaning the point has density 0: the
  proposal is rejected. NaN, +∞ and anything else are E112, as
  `call1_on`'s. The start must answer a finite value, else E101 naming
  `start`.
- `start` is a LIST of k finite numbers, k ≥ 1.
- **Options:** `steps` (INTEGER ≥ 1, default 1000), `burnin` (INTEGER ≥
  0, default 0), `thin` (INTEGER ≥ 1, default 1), `scale` (a positive
  number, or a LIST of k, default 1), `cov` (a k × k symmetric positive
  definite MATRIX; with it, `scale` is E101) **[X7]**.
- **A step.** ε = scale ⊙ z, or ε = Lz with L the lower Cholesky factor
  of `cov`, z k standard normal draws from the VM's generator, in
  coordinate order (`rand_distr`'s `Normal`, as `dist.sample`). Then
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
  reproducible.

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
  1. y = ℓ(x) − e, e an Exp(1) draw (`rand_distr`'s `Exp1`);
  2. u uniform; L = x₀ − w·u, R = L + w;
  3. v uniform; J = ⌊m·v⌋, K = (m − 1) − J; step L left by w while J > 0
     and ℓ(L) > y, and R right while K > 0 and ℓ(R) > y;
  4. draw x₁ = L + u′·(R − L); accept if ℓ(x₁) > y, else shrink L or R
     to x₁ on x₁'s side of x₀ and draw again.
- **Options:** `steps`, `burnin`, `thin` as §S4; `width` (w, a positive
  number or a LIST of k, default 1); `max.steps` (m, INTEGER ≥ 1,
  default 100 **[author]**); `max.shrink` (INTEGER ≥ 1, default 10⁴
  **[author]**). Shrinkage that has not accepted after `max.shrink`
  draws is E110 for "the slice's shrinkage": it can only happen when
  the density is 0 almost everywhere near x₀, which ℓ(x₀) finite rules
  out except by rounding.
- **The answer:** `draws`, `logdensity` as §S4, and `evaluations`, the
  count of lambda calls.

### S6. The samplers' work [X9]

- **The call cap.** Each sampler counts its lambda calls against
  `minimise.rs`'s `CALL_CAP`, 10⁷, E111 when a call would exceed it, as
  `Counted` does for `fit.mle` **[X9]**. For `mcmc.metropolis` the count
  is known before any step, `burnin + steps·thin + 1`, so the refusal
  comes first, before any draw (D39); for `mcmc.slice` it depends on the
  draws, so the refusal comes mid-chain, consuming the operands and
  pushing nothing (D36).
- **The draw cap.** `(burnin + steps·thin)·(k + 1)` above 10⁸ is E111
  before any draw, as `boot.sample`'s R·n (`boot.rs`, `DRAW_CAP`).
- **The answer's size.** `steps·k` cells above 10⁸ is E111 before any
  draw.

### S7. Chains as operands

`mcmc.ess` and `mcmc.rhat` read chains:

- **One chain** is a LIST of numbers (one variable), or a MATRIX, rows
  the draws and columns the variables, as `mcmc.metropolis`'s `draws`.
- **Several chains** are a LIST of chains, every one the same shape,
  E102 otherwise.
- A non-finite cell is E101 and a NONE E103, as the family's readers
  refuse them.

### S8. Effective sample size: `mcmc.ess` [X10]

`mcmc.ess` (`chains -- ess`) is `coda`'s `effectiveSize` **[X10]**: per
variable, n·var(x)/S(0), S(0) from `spectrum0.ar`'s AR fit; over several
chains, the sum of each chain's. It answers a LIST, one per variable.

- `ar`'s Yule–Walker fit is ported as `ar.yw.default`'s univariate
  branch: demeaned, `order.max` = min(n − 1, ⌊10·log₁₀ n⌋), the
  autocovariances by RFC-0021's `acf0`, Levinson's recursion as
  `eureka` (`src/library/stats/src/eureka.f`), AIC as R computes it,
  the first minimising order, var.pred scaled by n/(n − (order + 1)).
- `spectrum0.ar`'s constant test is `all.equal(sd(residuals of x on
  1..n), 0)`, all.equal's mean relative difference against 0, which is
  the sd itself compared to 1.5·10⁻⁸ **[author]**; then ESS is 0.
- n < 2 is E101 naming `chains`: `ar` stops on `order.max` < 1.
- **Fixtures by definition [X12].** `coda` is not installed on the
  owner's R. The R script defines `spectrum0.ar` and `effectiveSize` from
  `coda`'s text (seven and nine lines) over R's own `ar` and `lm`, and
  records R's answers.

### S9. R̂: `mcmc.rhat` [X11]

`mcmc.rhat` (`chains opts -- rhat`) is `coda`'s `gelman.diag`
**[X11]**:

- **Options:** `confidence` (FLOAT in (0, 1), default 0.95),
  `autoburnin` (BOOL, default true), `multivariate` (BOOL, default true).
  `coda`'s `transform` is not taken **[author]**.
- Fewer than two chains is E101 naming `chains`, where `coda` stops.
- **The answer:** `psrf`, a LIST per variable of the point estimate;
  `upper`, the upper bound; and `mpsrf`, the multivariate PSRF, when
  there are two or more variables and `multivariate` is true, else
  absent.
- The F quantile is RFC-0015's `dist.quantile` for the F family; W's
  Cholesky and the symmetric eigenvalue are `linalg.rs`'s.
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
  the bridge, as `fit.mle` does; they join the opaque lambda-callers'
  list, and every existing audit is unchanged.
- **PROMOTABLE and the unvaried-operand audit.** `fit.lme` consumes five
  operands, `mcmc.rhat` two, `mcmc.ess` one; each fixed native joins
  `UNVARIED` where it consumes three or more (`fit.lme`), and
  `tests/golden/PROMOTABLE.txt` is regenerated by the owner, as it was
  for RFC-0021.
- **Goldens.** None. The words are Bund2's own, so no golden can hold
  them, and coverage, joined against the reference's registry, does not
  count them; conformance stays 143/159.

### S11. Assumptions the implementation checks first

1. **The disassembly** of the owner's `nlme.so` can be read for its
   fused multiply-adds, as `stats.so` and `survival.so` were (§S3 step 8).
2. **`lme` under `opt = "optim"` with `nlme`'s own data** converges
   within 50 BFGS iterations for every criterion-3 case; the table in
   §What R does shows all five did.
3. **`dqrdc2`'s port** reproduces R's pivoting: a column whose norm
   falls below √ε of its original is moved to the end, which changes
   `internal_loglik`'s rank test, not its value for a full-rank block.
4. **`rand_distr`'s `Exp1`** is pinned with the crate (D38), so a
   seeded slice chain repeats.

## Preservation analysis

| Behaviour | Disposition |
|---|---|
| Every existing word's operands, effect, answer, refusals and cost | **Preserved exactly.** No existing function's behaviour changes. `mva.rs`'s `groups` and `model.matrix`'s coding are called, not changed |
| `minimise.rs`'s `bfgs` | **Preserved exactly.** Called with a new closure |
| `CALL_CAP` | **Preserved exactly.** Shared, not changed |
| The generator's streams | **Preserved exactly** for every existing word; the samplers draw from the same generator, so a program that calls them advances it, as any drawing word does |
| The reference's names | **Preserved.** No name is shadowed (§What the reference does) |
| Conformance 143/159, ceiling 143/159 | **Preserved exactly** (criterion 1) |
| Licences | **As D279.** The ports of `nlmefit.c`, `matrix.c`, `pdMat.c`, `dqrdc2.f`, `dqrsl.f`, `eureka.f` and `coda`'s functions are `GPL-2.0-or-later`, each file naming its source; the crate's `license` is unchanged |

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
  library's `nlminb`, several thousand lines of Fortran. The table in
  §What R does shows it and BFGS agree to about 5·10⁻⁶ in σ and 10⁻¹⁵ in
  β on `nlme`'s own data. Fixtures run with `opt = "optim"` are R's
  answer to the same algorithm, and agree with R's default within
  criterion 3's second tolerance.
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
2. **`fit.lme`'s operands and refusals** (§S2, §S3): each E101 key, the
   E102 lengths, E106 on a rank-deficient fixed design, E101 on fewer
   observations than random effects, E110 at `maxit` 1 on `Orthodont`'s
   slope model, each with its text pinned.
3. **`fit.lme` against R**: `nlme` 3.1-171 on R 4.6.2, `lmeControl(opt =
   "optim")`, groups relevelled to RFC-0020's order, over the five fits
   of §What R does and one ML fit with a random slope. `coef`, `se`,
   `sigma`, `sd`, `corr`, `loglik`, `effects` and `fitted` within 10⁻⁶
   relative, and `df` exactly. A second check against R's default
   (`nlminb`): `coef` within 10⁻⁹ and `sigma`, `sd` and `loglik` within
   10⁻⁴ relative. The data (`Orthodont`, `Rail`, `ergoStool`, `Oats`) and
   R's answers are committed fixtures beside the `.R` script that wrote
   them; R is not a dependency.
4. **`mcmc.metropolis`**: after `rng.seed`, a chain repeats exactly; a
   hand-computed chain of five steps over a one-dimensional standard
   normal, its draws replayed from the same seeded `StdRng` in the
   test, matches `draws` and `accepted` exactly; −∞ rejects; NaN is
   E112; the call and draw caps are E111 before any draw; `cov` and
   `scale` together are E101.
5. **`mcmc.slice`**: repeats after `rng.seed`; a hand-computed step
   matches; `max.shrink` 1 on a narrow target is E110.
6. **Sampling is correct in distribution**: over a seeded chain of 10⁵
   kept draws from a two-dimensional normal with correlation 0.8, the
   sample mean and covariance lie within five Monte Carlo standard
   errors (from `mcmc.ess`) of the truth, for both samplers. The seed is
   fixed, so the test is deterministic.
7. **`mcmc.ess`** against R's `ar` with `coda`'s `spectrum0.ar` and
   `effectiveSize` written into the script: one and several chains, a
   chain of AR order 0 and one of order above 3, within 10⁻⁹ relative;
   a constant chain answers 0.
8. **`mcmc.rhat`** against `coda`'s `gelman.diag` written into the
   script: two and four chains, one and three variables, `autoburnin`
   both ways, within 10⁻⁹ relative; one chain is E101.
9. **The forms and audits**: `fit.lme.`, `mcmc.ess.` and `mcmc.rhat.`
   exist and the samplers' `.` forms do not; the opaque list, `UNVARIED`
   and `PROMOTABLE.txt` updated; no panic path (clippy's denials).
10. **The example**: `bund_examples/mixed_mcmc/` fits `Orthodont`'s
    growth curves by `fit.lme`, then samples the posterior of a small
    Bayesian model by both samplers, four seeded chains each, and reports
    `mcmc.ess` and `mcmc.rhat`; a test compares its output with
    `expected.txt`.

## Implementation plan

| Milestone | Scope | Criteria |
|---|---|---|
| M1 | §S2, §S3: `fit.lme`, with `dqrdc2` and `dqrsl` ported, after the disassembly | 2, 3 |
| M2 | §S4, §S6: `mcmc.metropolis` | 4, 6 |
| M3 | §S5: `mcmc.slice` | 5, 6 |
| M4 | §S7, §S8: `mcmc.ess`, with `eureka` ported | 7 |
| M5 | §S9: `mcmc.rhat` | 8 |
| M6 | the example | 10 |

Each milestone ends with criteria 1 and 9, and with CI checked after its
push. M6's criterion 6 tolerance uses M4's `mcmc.ess`, so criterion 6 is
completed at M4 for both samplers.

## Open questions

**Ruled 2026-12-01 (D287):** the owner accepted every recommendation,
"rule them as recommended". The "Recommended" column below is what was
ruled. The **[author]** choices that follow were not part of that
ruling.

| | Question | Options | Recommended |
|---|---|---|---|
| **X1** | Names | **A** `fit.lme`; `mcmc.metropolis`, `mcmc.slice`, `mcmc.ess`, `mcmc.rhat`. **B** `mixed.lme` for the fit, `mcmc.` for the rest. **C** everything under `stat.` | **A**: another fit is `fit.`, and a chain is a new kind of operand (D260 C5) |
| **X2** | The source of the mixed-model port | **A** `nlme` 3.1-171's `lme`, installed with R. **B** `lme4`'s penalised least squares. **C** Bund2's own | **A**: installed, C over LINPACK, and its BFGS path is already ported |
| **X3** | `fit.lme`'s optimiser | **A** BFGS by `minimise.rs`, as `lmeControl(opt = "optim")`; fixtures under it, R's default a second check. **B** port `nlminb` | **A**: the two agree to about 5·10⁻⁶ in σ on `nlme`'s data |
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
| **X14** | The cap on `fit.lme`'s work | **A** none beyond `maxit` and the design's own n × k, as `fit.lm`. **B** an E111 cap on N·q² per likelihood | **A**: the work per evaluation is linear in N |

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
