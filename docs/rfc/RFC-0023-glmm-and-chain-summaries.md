# RFC-0023: Generalised linear mixed models and chain summaries — `fit.glmm` by penalised quasi-likelihood, and `mcmc.summary`, `mcmc.hpd` and `mcmc.geweke`

- Status: **Accepted** (2026-12-05) by the repository owner ("accept
  RFC-0023"), after three reviews and their amendments
  (`docs/rfc/reviews/RFC-0023-review-2026-12-04.md`, `-05`, `-05-2`).
  Its extension of research 07's Phase H is recorded in
  `docs/research/ERRATA.md` [Y13].
- Drafted 2026-12-04 in 0.61.0, on the owner's "go with option 2", given
  after RFC-0022 was implemented (M1 to M6, 450a0ad). Option 2 was:
  logistic and Poisson mixed models, and `coda`'s `summary`,
  `HPDinterval` and `geweke.diag` beside `mcmc.ess` and `mcmc.rhat`.
- **Revised 2026-12-04** against its first review
  (`docs/rfc/reviews/RFC-0023-review-2026-12-04.md`, 2 blocking, 10
  should-fix). The PQL start now takes `glm.fit`'s weights as R returns
  them (B1); the logit arithmetic of the start and updates is owner
  question Y14, **D294** (SF7); criteria 3, 4 and 6 to 8 state each
  tolerance's form (B2, SF10); `mcmc.summary` and `mcmc.geweke` port R's
  mean, variance and quantile, read in R's C (SF5). The new [author]
  choices 11 to 14 are **D295**.
- **Revised 2026-12-05** against its second review
  (`docs/rfc/reviews/RFC-0023-review-2026-12-05.md`, 1 blocking, 10
  should-fix). A negative working weight W is now answered as R answers it,
  by √|W|, ruled as **D296** (B1); R's `logit` and `var` are cited from
  the code R runs (SF1, SF2); the fixed-weights path and the `logit`
  variant name what they reach (SF5, SF6); criteria 4 to 6 gain the keys
  and cases the review found missing (SF8, SF10).
- **Revised 2026-12-05** against its third review
  (`docs/rfc/reviews/RFC-0023-review-2026-12-05-2.md`, 0 blocking, 3
  should-fix). R's `mean` is ported with its overflow branch, and
  `mcmc.geweke`'s overflow refusal names m₁ − m₂ and z (SF1);
  `mcmc.ess`'s variance is **D297**, ruled B (SF2); a
  LIST holding one chain answers a LIST for `mcmc.geweke` too, read
  from the operand's form (SF3); notes N1–N8 and assumptions A1–A4 are
  applied.
- **Scope against research 07.** Research 07's needs table has no row
  for generalised mixed models or chain summaries
  (`07-statistical-research.md:120-130`): its mixed-models row is
  "repeated measures, clustered designs" (`:128`) and its plan's Phase H
  is mixed models and MCMC (`:223`), which RFC-0022 built. This RFC
  extends Phase H; `ERRATA.md` recorded the extension at acceptance,
  as RFC-0022 §S10 recorded Phase H's [X13] (`RFC-0022:837`, `:863-869`) [Y13].
- Its owner questions Y1–Y13 are **D292** and Y14 is **D294**; its
  **[author]** choices are **D293** (1 to 10) and **D295** (11 to 14).
  All four were **RESOLVED** by the owner on 2026-12-05, every question
  and choice as recommended ("D292–D295: recommendations"). The draft
  was written against those options, so its text stands; the markers
  **[Y*n*]** and **[author *n*]** now name rulings.
- Depends on: RFC-0022 (`fit.lme`'s port of `nlme`, §S2 and §S3; the
  chain reader, §S7; `spectrum0`, §S8; `mcmc.rhat`'s burn-in window,
  §S9), RFC-0018 (`model.matrix`'s coding and its `weights` and `offset`,
  §S2; `fit.glm`'s families, links and IRLS, §S4), RFC-0015 (the
  `biomath` family's operand readers, §S3's forms, §S11's refusals),
  RFC-0016 (§S1's options-MAP rules), RFC-0017 (the frame, NONE as the
  missing marker), RFC-0004 (effects)
- Decisions consumed: **D292** (Y1–Y13, each A), **D293** (the [author]
  choices 1 to 10, as written), **D294** (Y14 A), **D295** (the [author]
  choices 11 to 14, as written), **D296** (a negative W answered by √|W|), D287 (X2, X3 as amended to C, X4, X5, X12 as
  precedent), D288 (choice 6), D289 (choice 1), D290 (items 1 and 3),
  D291, D261 (K11, K15), D278 (choice 1), D260 (C4, C5, C7, C8), D250
  (B10, B12), D251 (A6, A8), D279 (the licence of ports), D286 (fused
  multiply-adds), D282 (W6 and W10, as precedents), D21, D36, D37, D38,
  D39, D72, D111.
- Reference SHA: `reference/Bund` 21b40b0213a7,
  `reference/bund_language_parser` 80377728f45b, `reference/bundcore`
  3b0b8ba219a6, `reference/rust_dynamic` ceb27c96fa10,
  `reference/rust_multistack` 9a97675ee5d8, `reference/rust_multistackvm`
  4605832678d4. Bund2 at 06008c3.
- Sources read for §What R does, none a reference (D72): MASS 7.3-66's
  `R/glmmPQL.R` (`License: GPL-2 | GPL-3`); `nlme` 3.1-171's `R/lme.R`,
  `R/reStruct.R`, `R/varFunc.R`, `R/modelStruct.R`, `R/pdMat.R` and
  `src/nlmefit.c`; `coda` 0.19-4.1's `R/output.R`, `R/mcmclist.R`,
  `R/HPDinterval.R`, `R/geweke.R`, `R/heidel.R` and `R/mcmc.R`
  (`License: GPL (>= 2)`); R 4.6.2's `src/nmath/fround.c`,
  `src/appl/optim.c`, `src/library/stats/R/glm.R`,
  `src/library/stats/R/quantile.R`, `src/library/stats/src/family.c`,
  `src/library/stats/src/cov.c` and `src/main/summary.c`; `coda`'s
  `R/mcmclist.R:70-73` for `mcmc.list`'s equal-length rule. R's
  `src/library/stats/R/family.R` was not read: §S3 says what that leaves
  ungrounded. MASS and
  `nlme` are installed with the owner's R 4.6.2 (MASS 7.3-66, `nlme`
  3.1-171); `coda` is not (D287 X12).
- Supersedes: nothing.

## Summary

RFC-0022 fitted linear mixed models, whose response is normal given the
random effects, and sampled posteriors, judging the chains by their
effective sample size and R̂. This RFC adds the two things a user of
those words asks for next:

- **Generalised linear mixed models.** `fit.glmm` is MASS's `glmmPQL`:
  a binomial or Poisson response with random intercepts and slopes, one
  grouping factor or several nested ones, fitted by penalised
  quasi-likelihood. PQL starts from the ordinary GLM, then alternates
  between a linear mixed model of the working response, fitted by
  `nlme`'s `lme` under fixed variance weights, and an update of the
  working response and weights from that model's linear predictor,
  until the predictor stops moving. It is `fit.lme` and `fit.glm`, both
  already ported, joined as MASS joins them, plus one new piece of
  `lme`: fixed variance weights (`varFixed`) [Y2].
- **Chain summaries.** `mcmc.summary` is `coda`'s `summary`: per
  variable, the mean, sd, naive standard error, time-series standard
  error and quantiles. `mcmc.hpd` is `coda`'s `HPDinterval`, the
  shortest interval holding a given share of the draws. `mcmc.geweke` is
  `coda`'s `geweke.diag`, Geweke's z-score comparing the means of a
  chain's first tenth and last half [Y8] [Y9] [Y10].

**No existing word changes** in operands, effect, answer, refusals or
cost. `fit.lme` is unchanged: its fixed-weights path is internal and its
`weights` option stays E101 [Y12]. `fit.glm` is unchanged: its IRLS
keeps one more vector for `fit.glmm`, and answers nothing new. No data
representation changes and no crate is added. Four words are added,
each plain and `.`, so eight names (§S1) [Y1].

## Motivation

- **Counts and binary outcomes are grouped too.** RFC-0022's `fit.lme`
  fits `nlme`'s `lme` (`crates/bund2-stdlib/src/biomath/fit/lme.rs`'s module doc),
  whose model is a normal response given the random effects. RFC-0018's
  `fit.glm` takes a binomial or Poisson response, among others
  (`crates/bund2-stdlib/src/biomath/model/glm.rs`, `Family`), by
  `glm.fit`'s IRLS (`model/glm.rs:1-11`), whose one
  weighted least-squares problem treats the rows as independent. Data
  such as MASS's `epil`, seizures counted per patient per visit, are
  both: a Poisson response with observations correlated within a
  patient. Research 07 gives count data and rates as why `fit.glm` is
  needed (`07-statistical-research.md:122`) and repeated measures and
  clustered designs as why mixed models are (`:128`); `fit.glmm` is
  where the two meet.
- **A chain needs more than ESS and R̂.** `mcmc.ess` and `mcmc.rhat`
  say whether chains have mixed (`crates/bund2-stdlib/src/biomath/mcmc.rs`'s module doc).
  What a user then reports is the posterior: its means and their Monte
  Carlo error, its quantiles, and a credible interval. Today that takes
  `stat.mean`, `stat.sd`, `stat.quantile` and a hand-written interval
  over the columns of every chain, and the Monte Carlo error by
  `mcmc.ess`. `mcmc.summary` and `mcmc.hpd` answer it in one word each.
  `mcmc.geweke` is the single-chain check that does not need several
  chains, as `mcmc.rhat` does.
- **The pieces are ported.** PQL is `glm` once and `lme` a few times;
  `fit.glm` ports `glm.fit` and `fit.lme` ports `lme`. The three chain
  words are `coda`'s, over `spectrum0.ar`, which `mcmc/ess.rs` ports
  (`crates/bund2-stdlib/src/biomath/mcmc/ess.rs`, `spectrum0`).

## Current behaviour

### What the reference does

The reference registers 603 names (`register_inline` and
`register_alias` across `reference/`). None begins `fit.`, `mcmc`,
`glm`, `hpd`, `geweke`, `summary` or `quantile`. The nearest are
`sample`, an alias of `metrics`
(`reference/rust_multistackvm/src/stdlib/create_aliases.rs:37`), and
`sample.analysis`, an alias of `forecast.estimate!`
(`reference/Bund/src/stdlib/functions/create_aliases.rs:38-39`). The
four new words shadow nothing, and no golden can hold them (D21).

### What Bund2's own family does

- **`fit.lme`** (RFC-0022 §S2, §S3) fits a linear mixed model as
  `nlme`'s `lme` under `lmeControl(opt = "optim", msTol = 1e-12)`
  (`fit/lme.rs:9-11`). It refuses `weights` and `offset` with E101
  (`fit/lme.rs:114`). Its module doc gives the reason as "`lme` has
  neither" (`fit/lme.rs:22-23`), which is true of an offset, which `lme`
  stops on (`nlme` `R/lme.R:272-273`), but not of weights: `lme` takes a
  variance function (`R/lme.R:221-222`), the path this RFC ports. M1
  corrects the comment; the refusal and its text, "lme takes no
  weights" (`fit/lme.rs:118`), which RFC-0022's criterion 2 pins, stay
  as they are [Y12]. Every refusal in `fit/lme.rs` names the constant
  word `"fit.lme"` (`fit/lme.rs:58`).
- **`fit.lme`'s fit** is `nlme`'s, step for step: the rows sorted by the
  groups, the start as `Initialize.reStruct`'s 0.375² rule
  (`fit/lme.rs:645`), the EM iterations (`fit/lme.rs:662-664`), then
  `MEdecomp` in place on the condensed model (`fit/lme.rs:678-679`),
  which `decompose` skips when it would not shrink the model
  (`fit/lme/nlme.rs:457-459`), so `loglik`, `estimate` and `em` already
  run on an undecomposed model, and
  BFGS over the negated profiled log-likelihood (`:680-692`), BFGS's
  gradient by `optim`'s numerical arm with `ndeps` 10⁻³
  (`fit/lme.rs:65-66`). One counter ticks for every EM iteration and
  every objective call against `CALL_CAP` (`fit/lme.rs:649-664`), a
  local of the fit's `run`, and
  `niter.em` above `CALL_CAP` is refused before any work (`:532`). Its
  log-likelihood is `MEestimate`'s, with no variance-function constant
  (`fit/lme.rs:738`). Its answer carries `iterations` and `evaluations`,
  BFGS's iterations and objective calls (`fit/lme.rs:904-905`), and
  `df.loglik` (`:893`).
- **`fit.glm`** (RFC-0018 §S4) is `glm.fit`'s IRLS
  (`model/glm.rs:1-11`) for the families and links of R's `make.link`
  (`model/glm.rs:54-64`), the binomial's response a proportion with its
  trials as `weights` and its start `(w·y + 0.5)/(w + 1)`
  (`model/glm.rs:312`). Its `logit` is K15's: g⁻¹ clamps η at ±36.04
  (`model/glm.rs:43-44`, `:124-126`) and μ′ is μ(1 − μ) with no floor
  (`:146-150`); probit, cauchit, cloglog and log floor μ′ at ε
  (`:163-170`). On a 0/1 response under `logit` with every weight 1 and
  every offset 0, its arithmetic is `fit.logistic`'s: W = μ(1 − μ), z
  from the clamped η, the deviance in softplus form (`model/glm.rs:13-17`,
  `:473-476`, `:894-898`). It answers the linear predictor, the working
  weights and the prior weights (`model/glm.rs:1039-1059`); its working
  weights are computed at the returned estimate (`model/glm.rs:958-972`),
  and its iteration keeps no other W (`Converged`, `model/glm.rs:439-446`).
  Where R warns, it refuses: an unconverged fit (E110), separation,
  fitted Poisson rates numerically 0 (E101) (`model/glm.rs:19-22`). It
  stops at most at 100 iterations (`model/glm.rs:49-50`, K11). Under
  the binomial, a converged fit is separated where |η| ≥ 36.04 under
  `logit`, and where μ leaves (10ε, 1 − 10ε) under every other link
  (`model/glm.rs:630-636`), R's own warning rule (R 4.6.2 `glm.R:322-325`).
  Its probit computes Φ by `libm`'s `erfc`, Φ⁻¹ by `statrs`, and φ as
  e^(−η²/2)/√(2π) (`model/glm.rs:97-100`, `:151`, `:186-194`).
- **`fit.glm`'s iteration is shared.** `converge`, `Problem::iterate`
  and `Converged` (`model/glm.rs:439-446`, `:516-624`, `:886-928`) also
  serve `fit.glm`'s null-model refit (`:1107-1121`) and `model.anova`
  and `model.compare` (`model/compare.rs:349`, `:407`); `Link::inverse`
  and `Link::mu_eta` serve `model.predict` (`model/predict.rs:397-400`);
  `Link::parse` serves the fit reader (`model/reading.rs:171`) and every
  model word's options. `converge` takes the word its refusals name
  (`model/glm.rs:886-888`).
- **`model.matrix` refuses a prior weight ≤ 0**
  (`model/design.rs:341-343`), where `glm` accepts a zero weight.
- **`model.matrix`'s options** include `weights` and `offset`, each a
  column's name (`model/opts.rs:45-48`, `:109`, `:121`).
- **Chains** are read by `read_chains` (`mcmc.rs:563`): one chain is a
  LIST of numbers or a MATRIX, rows the draws; several are a LIST of
  chains of one shape (RFC-0022 §S7).
- **`spectrum0`** (`mcmc/ess.rs:171`) is `coda`'s `spectrum0.ar`: S(0)
  from `ar`'s Yule–Walker fit, 0 for a series whose residuals from a
  linear trend have sd `all.equal` to 0 (D288 choice 6), and E101 for a
  non-finite intermediate on finite chains (D291,
  `mcmc/ess.rs:27-30`).
- **`stat.mean`** is a sum over a count, one pass
  (`crates/bund2-stdlib/src/biomath/describe.rs`, `mean`).
  **`stat.quantile`** is Hyndman and Fan's type 7, R's default, by
  x₍⌊h⌋₎ + (h − ⌊h⌋)(x₍⌊h⌋+1₎ − x₍⌊h⌋₎) (`describe.rs:16-17`).
- **The families' word lists**: `fit::WORDS` holds plain and `.` names
  (`fit.rs:392`); `mcmc::WORDS` holds plain names only, the `.` forms
  registered beside them (`mcmc.rs:680-682`).
- **The unvaried-operand audit** varies at most two operands of a plain
  word and one of a `.` form (`crates/bund2-stdlib/src/lib.rs`, `varied_of`);
  a fixed-effect native that consumes more is on `UNVARIED`
  (`lib.rs:885`), as `fit.lme` and `fit.lme.` are (`lib.rs:898-899`).
- **`tests/golden/PROMOTABLE.txt`** counts every fixed-effect native,
  Bund2's own included: "549 promotable of 558 reached, of 931
  fixed-effect natives" (`tests/golden/PROMOTABLE.txt:16`), listing
  `mcmc.ess` (`:328-329`) and, as not reached, `fit.lme` (`:644-645`).
  The 931 is stale: `mcmc.rhat` and `mcmc.rhat.`, fixed-effect natives
  since 2cc0881 (`mcmc.rs:674`), are in no section, and the `promotable`
  test compares only the non-comment lines, so CI passes. The binary has
  933 such natives, counted as the test counts them
  (`crates/bund2-stdlib/src/lib.rs`,
  `every_fixed_effect_native_keeps_its_pair_over_the_promotable_palette`): `bund2 effects`' rows
  not marked opaque, less `ACTS_ON_HOST` and `FEATURE_GATED`
  (`lib.rs:650`, `:709`): 946 such rows in the default build, 13 of them on those lists.
- **`mcmc.ess`'s variance** is `describe::variance`, Bund2's one-pass
  mean and unfused sum (`mcmc/ess.rs:40`, `:166`, `:224`), not R's `var`;
  **D297** (ruled B) records it against RFC-0022 §S3 8.
- **`docs/arity.md`** is generated from the oracle and lists reference
  words only (`docs/arity.md:3-8`); `bund2 effects` lists Bund2's own.

### What R does, as reasoning

None of this is a reference Bund2 must match (D72). It is where the
algorithms and defaults below come from.

**`glmmPQL`** (MASS 7.3-66, `R/glmmPQL.R:17-120`):

- **Arguments.** `fixed`, `random`, `family`, `data`, `correlation`,
  `weights`, `control`, `niter = 10`, `verbose = TRUE` (`:17-18`). A
  family is any `family` object (`:23-28`).
- **The offset** is kept in `fixed` for `glm` and dropped from `fixed2`,
  the formula `lme` is given (`:58-66`, `:81-82`): `lme` stops on an
  offset (`nlme` `R/lme.R:272-273`).
- **The start.** An ordinary `glm` of `fixed` with the prior weights
  (`:70`): η its linear predictor, z = η + `fit0$residuals` − offset, W
  = `fit0$weights` (`:71-74`). One level down, in `glm.fit`, W is the
  weight formed at the top of the last IRLS iteration, from the η
  *before* that iteration's solve (R 4.6.2 `glm.R:245`); η and μ are
  then updated (`:263-264`) and the loop stops on the deviance test
  (`:308-311`). The residuals are formed after the loop at the final η
  (`:338`), but `weights` is that last pre-update W (`:358-359`,
  `:384`). **So z is at the final η and W one IRLS step behind it.**
- **The linear mixed model.** `lme` of z on `fixed2`, with the given
  `random`, **`method = "ML"`** always (`:85`), and **`weights =
  varFixed(~invwt)`** with invwt = 1/W (`:88`, `:90`). `control` is
  passed through (`:77-79`).
- **The iteration** (`:93-106`), at most `niter` times: fit `lme`; η =
  `fitted(fit)` + offset (`:98`), `fitted.lme`'s default level the
  innermost (`nlme` `R/lme.R:1223-1239`), its rows in the data's order
  (`R/lme.R:398-402`); stop if Σ(η − η_old)² < 10⁻⁶·Ση² (`:99`);
  otherwise μ = g⁻¹(η), z = η + (y − μ)/μ′(η) − offset, W =
  w·μ′(η)²/V(μ), each by the family's functions (`:100-104`), and again.
  **Reaching `niter` is silent**: no warning, no flag; the last fit is
  returned (`:93-107`).
- **The family's arithmetic** is `make.link`'s. Its `logit` is C: g⁻¹
  is t/(1 + t) with t = e^η, t replaced by ε below η = −30 and by 1/ε
  above 30 (`family.c:31-32`, `:57`, `:84-86`); μ′ is e^η/(1 + e^η)², or
  ε beyond ±30 (`:103`). So μ′ > 0 for every finite η. Its other links
  are R code in `family.R`, which this RFC has not read.
- **A negative W is answered.** The update forms W = w·μ′²/V(μ) and invwt =
  1/W with no check (`glmmPQL.R:103-104`), and `varFixed`'s weight is
  1/√|invwt| (`R/varFunc.R:238`). Under the binomial's `log` link, η > 0
  makes μ > 1 and V(μ) = μ(1 − μ) < 0; under the Poisson's `identity`,
  μ = η can be negative and V(μ) = μ < 0. W is then finite and negative,
  and R fits with the weight √|W|, silently. The answer's μ is then
  outside the family's range, above 1 or below 0, and R returns it.
- **An infinite W stops R.** μ exactly 1 under the binomial's `log`, or
  0 under the Poisson's `identity`, makes V(μ) = 0 and W infinite;
  invwt = 0 makes `varFixed`'s weight ∞, `logLik.reStruct` answers −∞
  at every parameter (`R/reStruct.R:281`), and `optim` stops on a
  non-finite initial value.
- **Each `lme` fit starts afresh.** Every iteration evaluates `mcall`
  anew (`glmmPQL.R:95`), so `lme` builds a new `reStruct`, which
  `Initialize.reStruct` starts from 0.375² and EM
  (`R/reStruct.R:256-274`); nothing is carried from the previous fit.
- **η_old** for the first iteration is the start's η, offset included
  (`glmmPQL.R:72`, `:96`).
- **The answer** is the last `lme` fit, its log-likelihood set to NA
  (`:110`), its class `c("glmmPQL", "lme")` (`:118`). `logLik.glmmPQL`
  answers NA with `df` p + (the variance parameters) + 1 (`:159-169`)
  and `anova.glmmPQL` stops (`:171-172`), so there is no AIC, BIC or
  likelihood-ratio test of a PQL fit. `summary` of it is
  `summary.lme`'s, whose standard errors under ML are scaled by
  √(N/(N − p)) (D289 1).
- **The offset** is added back to the fitted values (`:111-117`).
- **σ** is `lme`'s residual scale, estimated, for a binomial or Poisson
  response too: `lmeControl`'s `sigma` defaults to NULL, made 0
  (`nlme` `R/lme.R:2857`, `:2861-2862`), so `MEestimate` takes its
  second branch (`R/lme.R:723-729`).

**`varFixed`** (`nlme` 3.1-171, `R/varFunc.R:199-240`) has no
parameters (`:221-225`). `Initialize.varFixed` takes the covariate from
the sorted data (`:236`; `R/lme.R:259-260`), sets each row's weight to
1/√|covariate| (`:238`) and the log-likelihood's constant to Σ log of
those weights (`:237-238`), summed over the rows in sorted order. With
invwt = 1/W the weight is 1/√|1/W|, √|W| to rounding, and the constant
Σ log of those weights.

**`lme` with a variance function** (`R/lme.R`):

- **No single decomposition.** `MEdecomp` is used only when the model
  structure is the random effects alone (`:306-311`); with `varFixed`
  it is not.
- **The objective.** The structure is not `lmeStructInt`, which is set
  only for a lone `reStruct` (`:2789-2794`), so the objective is
  `logLik.lmeStruct` (`:2804-2809`): `recalc.modelStruct` over the parts
  in reverse (`R/modelStruct.R:80-83`). `recalc.varFunc` multiplies every
  row of the condensed model, Z, X and y, by its weight and adds the
  constant (`R/varFunc.R:166-172`); then `logLik.reStruct`
  (`R/reStruct.R:279-303`) answers −∞ for any non-finite cell (`:281`)
  and otherwise calls `mixed_loglik` with `pdFactor` from `logChol_pd`
  (`R/pdMat.R:748-756`), the factor `generate_DmHalf` builds on the
  unweighted path (`src/nlmefit.c:195-198`).
- **The constant moves BFGS.** `vmmin` stops on
  |f − f_min| ≤ reltol·(|f_min| + reltol) (R 4.6.2 `src/appl/optim.c:196`),
  so Σ log √W, though constant, changes where BFGS stops.
- **The start is unweighted.** `Initialize.lmeStruct` initialises each
  part from the raw condensed model (`:2774-2778`): the random effects'
  0.375² start and their EM iterations read the unweighted Z and y
  (`R/reStruct.R:258-274`), before `varFixed`'s weights exist.
- **One optimisation.** `varFixed` needs no update (`R/varFunc.R:235`),
  so the loop (`:333-389`) runs BFGS once and stops (`:349-361`); a
  BFGS failure stops `lme` under the default `returnObject` FALSE
  (`:352-357`).
- **The estimates** (`MEestimate`, `:685-739`) are computed on the
  weighted model, and the log-likelihood includes the constant
  (`:723-729`). The fitted values are computed from the unweighted model
  (`:398-402`), so they are on the scale of z.

**R's `mean`, `var` and `quantile`**, which `coda`'s functions call:

- **`mean`** of doubles is two-pass: s = Σx/n, then s += Σ(x − s)/n
  (R 4.6.2 `src/main/summary.c:479-507`). Where Σx overflows it sums
  x/n instead (`:487`, `:491-499`) and takes its second pass as
  t = Σ(x − s)/n, s += t (`:508-516`), so R's mean of finite draws is
  finite. **`sum`** is `rsum`: one left-to-right `LDOUBLE` accumulation,
  ±∞ beyond ±`DBL_MAX` (`summary.c:152-170`).
- **`var`** is compiled C, `cov.c`'s `corcov`. `coda` calls it once per
  column, by `apply(…, 2, var)`, on a vector with no `use`
  (`mcmclist.R:155`, `output.R:498`), which is
  "everything" and dispatches to `cov_na_1` (`src/library/stats/src/cov.c:706-707`,
  `:723-727`): its mean is its own, `MEAN_`, the same two passes
  (`cov.c:221-240`) but with no overflow branch, so where Σx overflows
  it is ±∞ while `mean`'s is finite; and its loop sums
  `(LDOUBLE)(xx[k] - xxm) * (yy[k] - yym)` over n − 1 (`:332-333`).
  `summary.mcmc` on a single-variable chain calls `var(x, na.rm = TRUE)`
  (`output.R:504`), which reaches `cov_complete1`, `MEAN` (`:200-218`)
  and the loop at `:262-266`. With no NA the two compute the same values
  in the same order.
- `LDOUBLE` is `long double`. On arm64 macOS, where the owner's R runs,
  `long double` is the 64-bit double by the platform's ABI, not by
  anything in R's source, so both sums accumulate in double there, and
  the fixtures inherit that.
- **`quantile`**, type 7, is index = 1 + (n − 1)p, lo = ⌊index⌋, hi =
  ⌈index⌉, and (1 − h)·x[lo] + h·x[hi] with h = index − lo, applied only
  where index > lo and x[hi] ≠ x[lo] (`src/library/stats/R/quantile.R:57-67`).
  It is the same quantile as `stat.quantile`'s by a different formula.

**`summary.mcmc`** (`coda` 0.19-4.1, `R/output.R:487-523`) answers,
per variable, the mean, the sd, the naive standard error √(var/n), the
time-series standard error √(S(0)/n), and quantiles, by default 0.025,
0.25, 0.5, 0.75 and 0.975, by R's `quantile`, type 7. S(0) is
`safespec0` (`:477-485`): `spectrum0.ar`'s, or **NA where it raises an
error**. Where `spectrum0.ar` does not stop but its arithmetic overflows
(`R/heidel.R:86`), S(0) is Inf or NaN, and so is the standard error.
Over several chains (`summary.mcmc.list`, `R/mcmclist.R:134-170`) the
draws are pooled for the mean, sd and quantiles; the time-series
variance is the mean of each chain's S(0), without `na.rm`
(`R/mcmclist.R:156`), itself R's two-pass `mean`, so one chain's NA
makes the variable's NA; both
standard errors divide by n·m, n draws a chain and m chains.

**`HPDinterval.mcmc`** (`R/HPDinterval.R:3-19`): per variable, the
draws sorted; gap = max(1, min(n − 1, round(n·prob))), so any `prob` is
answered (`:10`); the interval [x₍ᵢ₎, x₍ᵢ₊gap₎] with i the first index
minimising x₍ᵢ₊gap₎ − x₍ᵢ₎; and the probability it holds, gap/n. It
stops for n < 2 (`:7`). Over several chains it answers one per chain
(`:21-22`). R's `round` with no digits is `nearbyint`, ties to even
(`src/nmath/fround.c:49-50`).

**`geweke.diag`** (`R/geweke.R:1-28`): `frac1` 0.1 and `frac2` 0.5,
each in [0, 1] and their sum at most 1, else it stops (`:3-11`). With
draws numbered 1 to n, the first window is draws 1 to
⌈1 + frac1·(n − 1)⌉ and the second ⌊n − frac2·(n − 1)⌋ to n
(`:16-17`, by `window.mcmc`, `R/mcmc.R:140-185`). Per variable,
z = (m₁ − m₂)/√(S₁(0)/n₁ + S₂(0)/n₂), each mean R's `mean`, and S(0) and
length its window's (`:19-24`), S(0) by `spectrum0.ar` (`R/heidel.R:71-91`).
Where a window's S(0) is +∞, as when a short window's AIC picks order
n − 1 (`R/heidel.R:86`), R answers z = 0 silently (`geweke.R:22-24`).
Over several chains it answers one per chain (`:12-14`). It answers z
and the fractions, not a p-value.

## Design

### S1. Shape

- **Bund2's own (D72)**, in the default build, adding no crate (D251
  A8), under the names Y1 rules. **Y1's recommended option A** is used
  throughout:
  - `fit.glmm`, beside `fit.lme` and `fit.glm`: another fit, so `fit.`
    (D260 C5);
  - `mcmc.summary`, `mcmc.hpd` and `mcmc.geweke`, beside `mcmc.ess` and
    `mcmc.rhat`: their operand is a chain.
- **Additive, strictly.** No existing word changes; §Preservation
  analysis lists what could.
- **Refusals** are RFC-0015 §S11's codes; no new code and no new text.
  B12 holds: no word answers NaN or ±∞ from finite operands. Where R
  only warns, Bund2 refuses, as W10 ruled; **where R is silent, Bund2
  answers what R answers** and says so in the answer (Y6), a negative W
  among them (D296). The exceptions are each B12's or a ruling's, and each
  is named where it falls: `spectrum0`'s refusals, D291's
  (§S4, §S6); a mean, variance or quantile that overflows from finite
  draws (§S4, §S6); `prob` outside (0, 1] ([author 4]); and the start's
  refusals ([author 9]).
- **Lambdas.** None of the four calls one. Each is plain and `.`
  (D111: the `.` form takes its top operand, the options, from the
  workbench).
- **Options MAPs** follow RFC-0016 §S1 (`RFC-0016:199-204`): STRING
  keys; an unknown key, or a value of the wrong type or range, is E101
  naming the key. As RFC-0022's words read them, NONE as a value is a
  value of the wrong type, and `{}` gives the defaults.
- **Family and link strings are lower-case** **[author 1]**, as
  `fit.glm` reads them.
- **Coefficients are LISTs with `names`**, as RFC-0018's and
  RFC-0022's fits answer them.

### S2. `fit.glmm`'s operands [Y2] [Y3] [Y7]

`fit.glmm` (`frame response fixed random opts -- fit`) takes
`fit.lme`'s operands (RFC-0022 §S2): `frame`, `response` and `fixed`
are `model.matrix`'s, and `random` is the MAP of `groups`, `terms` and
`intercept`, nested levels outermost first, one `terms` for every
level, `pdLogChol`.

- **The response** is read as `fit.glm` reads it for the family: for
  the binomial, a proportion in [0, 1] with its trials as `weights`, or
  0/1; for the Poisson, a count ≥ 0. A response R holds as a two-level
  factor, or a term R writes inline such as `I(week > 2)`, is a column
  the program builds first (`frame.with`); its coefficient is then named
  by that column, not as R names the term.
- **Options:**
  - `family`: `"binomial"` (the default) or `"poisson"` **[Y3]**;
  - `link`: any link `fit.glm` takes for that family, its canonical
    link by default (`logit`, `log`) **[Y3]**;
  - `weights` and `offset`: `model.matrix`'s, column names, as
    `fit.glm` reads them **[Y7]**. The offset enters the start and the
    updates and is excluded from every linear mixed fit, as `glmmPQL`
    drops it from `fixed2` (`glmmPQL.R:58-66`);
  - `niter`: the PQL iterations, an INTEGER ≥ 1, default 10, R's;
  - `maxit`, `reltol`, `niter.em`, `na`, `intercept`: `fit.lme`'s, the
    same defaults (50, 10⁻¹², 25, `"refuse"`, true). They apply to each
    linear mixed fit;
  - `method` is E101 naming it **[author 8]**: PQL fits by ML always
    (`glmmPQL.R:85`).
- A family other than these two is E101 naming `family` (Y3's option A;
  B would admit every family `fit.glm` takes).
- `fit.glmm` reads its options with its own reader, which takes
  `fit.lme`'s keys by the same rules; `fit.lme`'s reader, and its
  "lme takes no …" refusal (`fit/lme.rs:114-118`), are unchanged.

### S3. `fit.glmm`'s fit [Y2] [Y4] [Y6] [Y14]

Step for step as `glmmPQL` (§What R does):

1. **The rows** are `model.matrix`'s after `na`, over every column the
   fixed part, the random part, the groups, the weights and the offset
   name, as `fit.lme` does (RFC-0022 §S2).
2. **The start.** `fit.glm`'s IRLS on the fixed part with the family,
   link, weights and offset, internally, its refusals its own
   **[author 9]**: a start R only warns about, such as separation in
   the fixed part, is refused, as `fit.glm` refuses it, and so is one
   that needs more than K11's 100 iterations, where R's `glm.control()`
   stops at 25 (`glm.R:135`) and warns. A prior weight of 0, which
   `glm` accepts, is refused by `model.matrix` (`model/design.rs:341-343`). From it, as `glmmPQL.R:71-74` takes them from
   `glm.fit`:
   - η at the final coefficients, and z = η + (y − μ)/μ′(η) − offset at
     that η;
   - **W the weight of the last IRLS iteration, formed from the η before
     that iteration's solve** (`glm.R:245`, `:358-359`, `:384`), not W
     at the final η, and formed as R forms it, the square of
     √(w·μ′²/V(μ)). `fit.glm`'s iteration keeps that W beside its
     estimate; `fit.glm`'s own answer is unchanged. W is lagged by whole
     IRLS steps, so the start is R's only if both ports' deviance tests
     stop at the same iteration (`glm.R:308`, `model/glm.rs:606`);
     `fit.glm` solves by `nalgebra`'s Householder QR where R uses
     LINPACK's `dqrdc2`, and §S11 4 checks the outcome.
3. **The linear mixed fit.** `fit.lme`'s fit, by ML, of z on the fixed
   part without the offset, with the random part, under fixed variance
   weights √W — the new path in `fit/lme.rs`, as `nlme` takes it with
   `varFixed` **[author 3]**:
   - the rows in `fit.lme`'s sorted order, each row's W carried with it
     (`R/varFunc.R:236`, `R/lme.R:259-260`), the weight 1/√|1/W| as
     `varFixed` forms it, and the constant its logarithms summed in that
     order;
   - the start and the EM iterations on the **unweighted** condensed
     model, as `Initialize.lmeStruct` reads it, afresh in every PQL
     iteration, not from the previous fit's estimates, as R builds a
     new `reStruct` each time;
   - then no `MEdecomp`: each objective call multiplies every row of Z,
     X and z by √W, answers −∞ for a non-finite cell as
     `logLik.reStruct` does, and otherwise evaluates `nlme::loglik` on
     the weighted model plus the constant Σ log √W; BFGS minimises its
     negation. −∞ is +∞ to BFGS, whose line search rejects it as
     `vmmin` does (RFC-0022 §S3). The objective's model is not decomposed
     in place, as `fit.lme`'s may be (`fit/lme.rs:679`,
     `fit/lme/nlme.rs:457-459`); `nlme.rs`'s functions are called as
     they stand, on the undecomposed model they already take; the fitted values are
     formed from x, z, β and b, as `fit.lme` forms them;
   - the estimates on the weighted model, the log-likelihood with the
     constant, and the fitted values from the unweighted model.
4. **The update.** η = the innermost level's fitted values + offset, in
   the frame's row order; η_old the start's η on the first iteration. Stop if Σ(η − η_old)² < 10⁻⁶·Ση², each sum a
   plain left-to-right sum over the rows in the frame's order, as R's
   `rsum` (`summary.c:152-170`), unfused
   **[author 2]** **[author 14]**. Otherwise μ = g⁻¹(η),
   z = η + (y − μ)/μ′(η) − offset, W = w·μ′(η)²/V(μ), and step 3 again.
   A finite W < 0 is answered as R answers it, by the weight √|W|
   **[D296]**; the answer's `mu` may then lie above 1 or below 0, as
   R's does.
5. **At most `niter` fits.** Reaching `niter` without stopping answers
   the last fit, as R does, with `converged` false **[Y6]**.

**The arithmetic of g⁻¹ and μ′ [Y14].** Y14, ruled A: in steps 2 and
4, `fit.glmm` takes `glm.fit`'s path always, never `fit.logistic`'s, and
under `logit` `family.c`'s arithmetic (`:31-32`, `:57`, `:84-86`,
`:103`).
- **Where the variant lives.** A flag on `fit.glm`'s internal
  `Problem`, set only by `fit.glmm`, selects `family.c`'s `logit` in
  g⁻¹, μ′, the working response and the weight; it is not a `Link` arm,
  so `Link::parse` cannot produce it and `model.predict`, the fit
  reader and every exhaustive `match` on `Link` are untouched. Under the
  flag the separation test is R's own, μ outside (10ε, 1 − 10ε)
  (`glm.R:322-325`), which `fit.glm` already applies to every other link
  (`model/glm.rs:630-636`), not K15's |η| ≥ 36.04.
- **What the flag leaves alone already agrees.** g at the start,
  `(mu / (1.0 - mu)).ln()` (`model/glm.rs:110`), is `family.c:68`'s
  `log(x/(1 - x))`; the binomial deviance off the logistic path
  (`model/glm.rs:289-292`, via `:453-458`) is `family.c`'s
  `binomial_dev_resids` with `y_log_y` (`family.c:109-146`). Both
  decide where the start's IRLS stops, and so which lagged W it keeps.
- **The other links** keep `fit.glm`'s arithmetic. For `log`, `identity`
  and `sqrt` that is R's expression for expression as far as `fit.glm`'s
  own citations go; for `probit`, `cauchit` and `cloglog` it agrees with
  R's `pnorm`, `qnorm` and `dnorm` to rounding, not bit for bit
  (`model/glm.rs:97-100`, `:151`, `:186-194`), and R's `family.R` has
  not been read. §S11 4 therefore holds the probit start to criterion
  4's tolerance, not to 10⁻¹⁰.
- `fit.glm`, `fit.logistic` and K15 are unchanged. Under option B the
  `bacteria` start would be `fit.logistic`'s IRLS and its last bits not
  R's; past |η| = 30, R's μ′ is ε where K15's is continuous to ±36.04.

**σ** is estimated, as `lme` estimates it under the weights; for a
binomial or Poisson response it is the dispersion's square root, near 1
when the variance function is right **[Y4]**.

**The answer** is `fit.lme`'s (RFC-0022 §S3), with these changes
**[author 13]**:

- `loglik`, `aic` and `bic` are NONE, as R answers NA (W6) **[Y5]**;
  `df.loglik` is kept, p + (the variance parameters) + 1, as
  `logLik.glmmPQL` keeps its `df` (`glmmPQL.R:166`);
- `effects`, `vcov`, `corr`, `df`, `n`, `ngroups` and `levels` are
  `fit.lme`'s, of the last linear mixed fit;
- `fitted` and `residuals` are `lme`'s, on the scale of the working
  response, the offset added to `fitted` only, as R adds it
  (`glmmPQL.R:113`): `residuals` are z − the linear mixed fit's fitted
  values, formed before the offset is added, so with an offset
  fitted + residuals ≠ z, as in R;
  and `mu`, the innermost level's fitted values on the response scale,
  g⁻¹(η) **[author 7]**;
- `se` is `summary.lme`'s, scaled under ML as D289 1 scales `fit.lme`'s;
- `iterations` and `evaluations` keep `fit.lme`'s meaning, for the last
  linear mixed fit: its BFGS iterations and objective calls;
- `family`, `link`, `pql.iterations` (the linear mixed fits made) and
  `converged` are added;
- `method` is `"ML"`.

**Refusals**: `fit.lme`'s for each linear mixed fit, E110 among them
where BFGS does not converge, as `lme` stops (`R/lme.R:352-357`);
`fit.glm`'s for the start; E101 for an operand or option; and E114 for
a μ, μ′(η), V(μ) or W that is not finite from finite operands (B12),
where R stops too (§What R does). A
finite W < 0 is not refused (D296). W = 0/0, as at η = 0 under the
Poisson's `sqrt` (μ = η², μ′ = 2η, V = η²), is E114, where R's invwt is
NaN and its fit fails too. A W of exactly 0 would make R's weight 0 by
1/√∞; with prior weights refused at 0 and μ′ floored at ε under `log`
and `logit`, Bund2 answers the weight 0 there as `varFixed` computes
it, should a link reach it.

**Which word a refusal names.** Every refusal of a `fit.glmm` call
names `fit.glmm`: `converge` already takes the word
(`model/glm.rs:886-888`), and M1 threads the word through `fit/lme.rs`'s
refusals, which today name the constant `"fit.lme"` (`fit/lme.rs:58`).
`fit.lme`'s own texts are unchanged; RFC-0022's criterion 2 pins them.

**What is not ported.** `lme` computes `apVar` on every fit
(`R/lme.R:420-428`); `fit.lme` does not (RFC-0022 §S3), and neither
does `fit.glmm`, so `apVar`'s warnings have no counterpart.

**Work.** Each linear mixed fit is capped as `fit.lme`'s (RFC-0022
§S3, D290 3). One counter, ticking for every EM iteration and every
objective call of all `niter` fits, counts against `CALL_CAP`, so that
`niter` cannot multiply the cap **[author 10]**; `niter`·`niter.em`
above `CALL_CAP` is refused before any work, as `fit.lme` refuses
`niter.em`, the product computed without overflow (both are INTEGERs
≥ 0, checked in u128 or by a division). The counter, today a local of
`fit.lme`'s `run` (`fit/lme.rs:649`), becomes a parameter M1 passes in;
`fit.lme` passes a fresh one. An objective call reads the full weighted model, N rows of
Q·q + p + 1 cells for Q levels of q random columns (the condensed
model's width, `fit/lme.rs:599-626`), where `fit.lme` reads the
decomposed one; §S11 2 measures it.

### S4. `mcmc.summary` [Y9]

`mcmc.summary` (`chains opts -- summary`) reads `chains` as `read_chains`
does (RFC-0022 §S7).

- **Options:** `quantiles`, a LIST of numbers in [0, 1], default
  `[0.025 0.25 0.5 0.75 0.975]`.
- **Per variable**, over m chains of n draws each, as
  `summary.mcmc.list` computes it (`summary.mcmc` when m is 1, the same
  arithmetic) **[author 6]**, by R's arithmetic, ported **[author 11]**:
  - `mean`, R's `mean` over the pooled m·n draws, both branches
    (`summary.c:479-516`), and `sd`, √ of R's `var` about its own mean
    (`cov.c:221-240`, `:332-333`, as `cov_na_1` computes it), the same
    value as `mean`'s wherever Σx is finite;
  - `naive.se`, √(var/(n·m));
  - `ts.se`, √(S̄(0)/(n·m)), S̄(0) R's two-pass mean of each chain's
    S(0) by `spectrum0` (`mcmclist.R:156`);
  - `quantiles`, type 7 over the pooled draws by `quantile.R`'s
    formula and guard (`quantile.R:57-67`).
- **Where `spectrum0` refuses** for any chain and a variable, that
  variable's `ts.se` is NONE **[Y9]**. R answers NA there where
  `spectrum0.ar` stops (n < 2 in a chain, the AIC tie of D290 2), and Inf
  or NaN where it does not stop but overflows (D291's cases,
  `R/heidel.R:86`); W6 maps all three to NONE. One chain's refusal makes
  the variable's `ts.se` NONE, as R's mean over chains without `na.rm`
  makes it NA (`mcmclist.R:156`).
- **Overflow.** Finite draws near ±10³⁰⁸ can overflow R's `var`
  (its mean by `MEAN_` included), or a quantile's interpolation, to ±∞;
  R answers it, B12 forbids it, and Bund2 refuses with E114 naming the
  variable. R's `mean` itself never overflows on finite draws. Every
  other cell is answered.
- **The answer** is a MAP: `mean`, `sd`, `naive.se`, `ts.se` (LISTs, one
  per variable), `quantiles` (a LIST of LISTs, one per variable, in the
  order of `probs`), `probs`, `draws` (n) and `chains` (m).
- **Refusals:** n·m < 2 is E101 naming `chains`, where R's `var` is NA
  (B12).

### S5. `mcmc.hpd` [Y8]

`mcmc.hpd` (`chains opts -- intervals`):

- **Options:** `prob`, a number in (0, 1], default 0.95 **[author 4]**.
  This refuses input R answers: R clamps any `prob` through
  max(1, min(n − 1, …)) (`HPDinterval.R:10`), so a `prob` of 0 or 2
  answers there. The refusal is the choice's.
- **Per variable of one chain**, `HPDinterval.mcmc`'s: the draws
  sorted; gap = max(1, min(n − 1, round(n·prob))), `round` ties to
  even, as `nearbyint` **[author 4]**, as D251 A6 rounds; i the first
  index with the least x₍ᵢ₊gap₎ − x₍ᵢ₎; the interval [x₍ᵢ₎, x₍ᵢ₊gap₎].
- **The answer** for one chain is a MAP: `lower` and `upper` (LISTs, one
  per variable) and `prob`, gap/n. "One chain" is the operand's form,
  a LIST of numbers or a MATRIX; a LIST of chains answers a LIST, one
  MAP per chain, even when it holds one. For several chains it is a LIST of
  those MAPs, one per chain, as `HPDinterval.mcmc.list` answers
  **[Y8]**.
- **Refusals:** n < 2 is E101 naming `chains`, where R stops
  (`HPDinterval.R:7`).

### S6. `mcmc.geweke` [Y8] [Y10]

`mcmc.geweke` (`chains opts -- diagnostic`):

- **Options:** `frac1` (default 0.1) and `frac2` (default 0.5). A value
  outside [0, 1] is E101 naming that key; a sum over 1 is E101 naming
  both, where R stops (`geweke.R:3-11`).
- **Per variable of one chain**: the windows draws 1 to
  ⌈1 + frac1·(n − 1)⌉ and ⌊n − frac2·(n − 1)⌋ to n, computed in
  floating point as R computes them **[author 5]**; z =
  (m₁ − m₂)/√(S₁(0)/n₁ + S₂(0)/n₂), each mean R's two-pass `mean`
  **[author 11]**, S(0) by `spectrum0`.
- **The answer** for one chain is a MAP: `z` (a LIST, one per variable)
  and `frac`, `[frac1 frac2]`. For several chains it is a LIST of those
  MAPs, one per chain **[Y8]**. As in §S5, the answer's shape follows
  the operand's form: a LIST of chains answers a LIST even when it holds
  one. No p-value **[Y10]**.
- **Refusals:** a window with fewer than 2 draws is E101 naming
  `chains`, where `spectrum0`'s `ar` stops (`mcmc/ess.rs:27-28`). `frac1`
  0 or `frac2` 0 always makes such a window, ⌈1⌉ or ⌊n⌋ to n
  (`geweke.R:16-17`), and so always refuses. `spectrum0`'s refusals, as
  in `mcmc.ess`, including D291's: where a window's S(0) is +∞, R
  answers z = 0 (`geweke.R:22-24`) and Bund2 refuses, as D291 ruled for
  `mcmc.ess` over answering 0. S₁(0)/n₁ + S₂(0)/n₂ = 0, where R's z is
  ±∞ or NaN, is E101 naming `chains`, as D290 1 refuses equal chains in
  `mcmc.rhat` (B12). The means are R's, both branches, and never
  overflow; m₁ − m₂, or z, that overflows to ±∞ from finite draws
  (`geweke.R:24`) is E114 naming the variable, where R answers ±∞ (B12).

### S7. Chains as operands

As RFC-0022 §S7: one chain a LIST of numbers or a MATRIX, several a LIST
of chains of one shape, E102 otherwise; a non-finite cell E101; a NONE
E103; any other kind E101 naming `chains`. `read_chains` answers the
same `vec![chain]` for one chain and for a LIST holding one
(`mcmc.rs:563-575`), so `mcmc.hpd` and `mcmc.geweke` read the form from
the operand by `read_chains`' own test (`mcmc.rs:564-567`) to shape the
answer (§S5, §S6). The three words have the
plain and `.` forms only, as `mcmc.ess` and `mcmc.rhat`.

### S8. The arithmetic

- **`mcmc.summary`'s and `mcmc.geweke`'s** mean, variance and quantiles
  are R's, ported **[author 11]**: R's two-pass mean with its overflow
  branch (`summary.c:479-516`), not `stat.mean`'s one pass
  (`describe.rs:29-32`); `cov.c`'s variance about that mean; and
  `quantile.R`'s (1 − h)·x[lo] + h·x[hi], not `stat.quantile`'s
  x[lo] + h·(x[hi] − x[lo]) (`describe.rs:16-17`). Each accumulation is
  in double, as `LDOUBLE` is on the owner's arm64 R. `stat.mean`,
  `stat.var` and `stat.quantile` are not changed, and neither is
  `mcmc.ess`, whose variance is Bund2's one pass (`mcmc/ess.rs:40`,
  `:224`), nor `spectrum0`'s constant test (`:166`): after this RFC the
  family computes R's `var` in `mcmc.summary` and Bund2's in `mcmc.ess`.
  RFC-0022 §S3 8 had `stats.so`'s variance read at its M4
  (`RFC-0022:585-593`); that it was not is **D297**, ruled B:
  aligning `mcmc.ess` with `cov_na_1` is left to a later RFC or work
  item, not this one, as it would change an existing word's answers in
  the last bits.
- **Fused multiply-adds (D286)** apply to the compiled code R runs:
  - `nlme`'s C, as `fit.lme` already fuses it (`fit/lme/nlme.rs`,
    `fit/lme/qr.rs`); the weighted path reuses those functions;
  - `cov.c`'s variance loop in `cov_na_1` (`:332-333`), the path `coda`
    takes, a candidate under D286's rule: M3 reads `stats.so`'s
    disassembly of `_corcov`, where the second review counted 24
    `fmadd`, identifies `cov_na_1`'s loop among them, and fuses as it
    finds, or leaves it unfused if it cannot be told apart, criterion
    6's tolerance the only claim **[author 12]**;
    **read at M3 (2026-12-06):** `otool -tV` of the owner's R 4.6.2
    `stats.so` shows `_corcov`, `cov_na_1` inlined, with 24 `fmadd`s,
    each accumulating a product, and no `fmul` feeding an `fadd`: every
    sum of products in it is fused, `cov_na_1`'s among them, so the port
    fuses it (`mcmc/summary.rs`, `r_var`); its `MEAN_` is plain adds and
    divisions;
  - `glm.fit` is R code over `Cdqrls` (`glm.R:247-248`); `fit.glm` fuses
    nothing (`model/glm.rs` has no `mul_add`), and `fit.glmm`'s start and
    updates do not either. `make.link`'s `logit` is `family.c`'s C, a
    division and an `exp`, with no product to contract.
  - MASS's and `coda`'s R code is the interpreter's, unfused.

### S9. Tiers, C7, the audits and the generated files

- **C7.** No word calls a lambda, so C7's ruling (D260 B with A) does
  not reach them.
- **The unvaried-operand audit.** `fit.glmm` consumes five operands,
  so `fit.glmm` and `fit.glmm.` join `UNVARIED`, each with its reason,
  as `fit.lme` did, and the array's length grows by two. The three
  `mcmc.` words consume two, their `.` forms one; none joins.
- **`tests/golden/PROMOTABLE.txt`** is regenerated by the owner, as it
  was for RFC-0022. The file's 931 predates `mcmc.rhat`: the binary
  has 933 fixed-effect natives at 06008c3, counted as the `promotable`
  test counts them (§Current behaviour), and 941 after this RFC, M4
  re-counting them the same way. The
  regeneration adds lines for the eight names and for `mcmc.rhat` and
  `mcmc.rhat.`; no reference native's line moves.
- **Goldens.** None. The words are Bund2's own (D21); conformance stays
  143/159.
- **`bund2 effects`** gains eight rows and changes none. **`docs/arity.md`**
  lists reference words only and does not change.

### S10. Licences

As D279. The ports of `glmmPQL.R` (MASS, GPL-2 | GPL-3), of `varFixed`
and `lme`'s variance-function path (`nlme`, GPL (>= 2)), of `coda`'s
`summary.mcmc`, `summary.mcmc.list`, `safespec0`, `HPDinterval.mcmc` and
`geweke.diag` (GPL (>= 2)), and of R's `logit` link, `mean`, `var` and
type-7 `quantile` (R, GPL (>= 2)) carry `SPDX-License-Identifier:
GPL-2.0-or-later`, each naming its source. `fit/lme.rs`'s header names
`varFunc.R` beside its present sources. The fixture script carrying
`coda`'s text says so too, as `mcmc_rhat.R` does. The crate's `license`
is unchanged.

### S11. Assumptions the implementation checks first

1. **`glmmPQL` under `control = lmeControl(opt = "optim", msTol =
   1e-12)`** converges within `niter` 10 on criterion 4's cases. The
   fixture prints R's ratio Σ(η − η_old)²/Ση² at every iteration. A
   case's PQL iteration count is checked only where its ratio at the
   stopping iteration is below 10⁻⁶·10⁻⁰·⁵ and its ratio at the
   iteration before is above 10⁻⁶·10⁰·⁵; elsewhere the count is not
   robust to the difference between the two ports, and the case checks
   the estimates only.
2. **The weighted path's cost.** Without `MEdecomp`, each objective call
   reads N rows. On `bacteria` and `epil`, a few hundred rows each, M1
   measures it and records the time a fit takes at Tier 0's native
   speed.
   **Measured at M1 (2026-12-05):** `bacteria`'s first PQL fit, 220
   rows in 50 groups, takes 2.2 ms and 69 counted calls in a release
   build on the owner's arm64 Mac (`fit/lme/tests.rs`,
   `weighted_first_pql_fit_of_bacteria`), so about 20 ms for `niter`
   10's fits. `epil`'s is measured with its fixture at M2.
   **Measured at M2 (2026-12-05):** `epil`'s whole PQL fit, 236 rows in
   59 groups, five linear mixed fits, takes 8.2 ms in a release build on
   the same machine (`fit/glmm/tests.rs`, `epil_poisson`).
3. **`fit.lme`'s port can take weights** without changing its unweighted
   answers: the weighted path is a new branch, and RFC-0022's criteria 2
   and 3 and the `mixed_mcmc` example pass unchanged.
4. **The PQL start is R's.** On criterion 4's cases, the start's z
   agrees with R's `fit0$linear.predictors + fit0$residuals − off`, and
   its W with R's `fit0$weights`, within 10⁻¹⁰ in the criteria's
   preamble form (s the largest |b| of z, or of W, in that case), under
   Y14 A, on every case but the probit one, which is held to criterion
   4's tolerance (§S3). A measured larger gap is a finding taken to the
   register before M2 continues; one IRLS iteration's difference in
   where the two ports stop (§S3 step 2) would show here as a gap far
   above 10⁻¹⁰.
5. **Criterion 4's tolerance.** 10⁻⁵ is a target, not a derived bound:
   M2 measures each case's worst agreement and records it in the
   criterion. A case that misses it is taken to the decision register,
   not loosened in place.
6. **Q66** stands as RFC-0022 §S11 9 left it. The example's chains are
   seeded by `rng.derive`; `mcmc.geweke` is per chain and does not rely
   on their independence, but `mcmc.summary` pools them and averages
   their S(0) (`mcmclist.R:146-162`), and so relies on Q66 as
   `mcmc.rhat` does.
7. **Stated, not checked:**
   - criterion 3 reaches the internal weighted path from a unit test,
     with W = 1/v for the fixture's `varFixed(~ v)`;
   - the weighted objective's value is `nlme::loglik` at the factor
     `dm_half` builds, as on `fit.lme`'s path, though R reaches it with
     `mixed_loglik`'s `asDelta` 1 (`R/reStruct.R:284-293`) where the
     unweighted `lmeStructInt` path sets `settings[2:3]` to (0, 1)
     (`R/lme.R:2789-2794`); criterion 3 checks the two agree;
   - `ts.se` and `z` take S(0) from `spectrum0`, whose constant test
     keeps Bund2's variance (`mcmc/ess.rs:166`, D297), so they are not
     R's arithmetic end to end; criteria 6's and 8's 10⁻⁹ rest on that
     difference staying below them;
   - MASS's `bacteria` and `epil` are committed as fixture data, as
     RFC-0022 committed `nlme`'s `Orthodont`; their terms are MASS's
     licence's.

## Preservation analysis

| Behaviour | Disposition |
|---|---|
| Every existing word's operands, effect, answer, refusals and cost | **Preserved exactly.** No existing function's observable behaviour changes |
| `fit.lme`'s answers, refusals and cost | **Preserved exactly** [Y12]. The fixed-weights path is a new branch its unweighted fits do not take; its in-place `MEdecomp` (`fit/lme.rs:679`) and its log-likelihood without a constant (`:738`) stay on the unweighted path; its `weights` and `offset` stay E101 (`fit/lme.rs:114`). Criterion 2 reruns RFC-0022's criteria 2 and 3 and the `mixed_mcmc` example's test |
| `fit/lme.rs`'s module doc and header | **Changed.** "`lme` has neither" (`:22-23`) is corrected to say `lme` takes weights and Bund2's `fit.lme` refuses them; the SPDX header names `varFunc.R` |
| `fit/lme.rs`'s call counter and refusal helpers | **Changed internally.** The counter, a local of `run` (`:649`), becomes a parameter, and the refusals take the word they name instead of the constant `"fit.lme"` (`:58`); `fit.lme` passes a fresh counter and its own name, so its texts and counts are unchanged, as criterion 2 pins |
| `fit.glm`'s answers, refusals and cost | **Preserved exactly.** Its IRLS keeps the last iteration's pre-update W in `Converged` (`model/glm.rs:439-446`), which `fit.glm` does not answer; its `working.weights` stays W at the estimate (`:958-972`). Under Y14 A, a flag on `Problem` selects `family.c`'s `logit` and R's separation test for `fit.glmm` only; `fit.glm` and `fit.logistic` never set it (K15 unchanged). Any function made visible to `fit.glmm` changes visibility only |
| `fit.glm`'s null-model refit, `model.anova`, `model.compare` | **Preserved exactly.** They share `converge`, `iterate` and `Converged` (`model/glm.rs:1107-1121`; `model/compare.rs:349`, `:407`), and the extra W is computed but not read; their tests rerun unchanged |
| `model.predict`, the fit reader, every model word's `link` option | **Preserved exactly.** The variant is not a `Link` arm, so `Link::parse` (`model/reading.rs:171`), `Link::inverse` and `Link::mu_eta` (`model/predict.rs:397-400`) do not change |
| `mcmc.ess` and `spectrum0`'s constant test | **Preserved exactly**, and left on Bund2's one-pass variance (`mcmc/ess.rs:40`, `:166`, `:224`), not R's `var` (§S8); D297, ruled B, has a later change align them with `cov_na_1` |
| `fit/lme/nlme.rs`'s `loglik`, `em`, `estimate`, `dm_half` | **Preserved exactly.** Called, not changed; the weighted path passes an undecomposed model, which `fit.lme` already passes where `decompose` returns early (`fit/lme/nlme.rs:457-459`) |
| `stat.mean`, `stat.var`, `stat.quantile` | **Preserved exactly.** `mcmc.summary` and `mcmc.geweke` port R's arithmetic beside them [author 11] |
| `mcmc/ess.rs`'s `spectrum0`, `mcmc.rs`'s `read_chains` | **Preserved exactly.** Called, not changed; the operand's form is read beside it (§S7) |
| `CALL_CAP`, `K_CAP`, `code.rs`'s `CAP` | **Preserved exactly.** Shared, not changed |
| `UNVARIED` and its comment block | **Grows** by `fit.glmm` and `fit.glmm.`, each with its reason; the array's length by two (§S9) |
| Registration tests and the families' `WORDS` lists | **Grow**: `fit::WORDS` by two (`fit.glmm`, `fit.glmm.`), `mcmc::WORDS` by three plain names, their `.` forms registered beside them |
| `bund2 effects` | **Gains eight rows**, changing none |
| `docs/arity.md` | **Unchanged**: it lists reference words only |
| `tests/golden/PROMOTABLE.txt` | **Regenerated by the owner**; its header counts and listed lines change by the eight names and by `mcmc.rhat`'s two, which the file has lacked since 2cc0881 (933 fixed-effect natives at 06008c3, 941 after); no reference native's line moves |
| `bund_examples/README.md` | **Gains** the `glmm_mcmc` example's row |
| Fixtures | **Added**: the weighted-`lme` and `glmmPQL` fixtures and their `.R` scripts, the `coda` summary fixtures with `coda`'s text, and the example's data |
| A program that defines one of the eight names, or asks `?word` of it | **Changed, as for every new word.** A program's own definition still shadows a native; `?word` now finds the native's help |
| The reference's names | **Preserved.** No name is shadowed (§What the reference does) |
| Conformance 143/159, ceiling 143/159 | **Preserved exactly** (criterion 1) |
| Coverage, IMPLEMENTED 597/602 and COVERAGE 577/602 | **Preserved exactly.** The eight names are not in the reference's registry |
| Licences | **As D279** (§S10) |

## Alternatives considered

- **The Laplace approximation (Y2 B).** `lme4`'s `glmer` with `nAGQ = 1`
  approximates the marginal likelihood itself, so it answers a
  log-likelihood, AIC and likelihood-ratio tests. `lme4` is not
  installed on the owner's R, and Bund2 ports none of its numerics; this
  draft has not read its source. It is the natural next RFC once crossed
  random effects are wanted too, since both come from `lme4`.
- **Adaptive Gauss–Hermite quadrature (Y2 C).** Bund2 ports no
  implementation of it, and this draft has read none.
- **A `family` option on `fit.lme` (Y1 B).** One word instead of two,
  but `fit.lme`'s answer would change meaning with an option, its
  `loglik` would sometimes be NONE, and its refusals would change.
- **`fit.glm`'s arithmetic for the start and updates (Y14 B).** No new
  logit variant, but `bacteria`, the case R's documentation fits, would
  start from `fit.logistic`'s IRLS and not R's.
- **Pooling chains for `mcmc.hpd` and `mcmc.geweke` (Y8 B).** An HPD
  interval of the pooled draws is what a user often reports, and
  `mcmc.summary` pools. But `coda` answers per chain, and Geweke's test
  is defined on one chain's time order, which pooling destroys. A user
  who wants the pooled interval can concatenate the chains into one.
- **Refusing a PQL fit that has not converged (Y6 B).** Safer, but R
  answers it silently, a user may want `niter` 1 for a one-step
  estimate, and `converged` makes the state visible.
- **`stat.mean` and `stat.quantile` for the chain summaries (against
  [author 11]).** No new arithmetic, but criterion 6's 10⁻¹² would rest
  on an unmeasured gap between a one-pass and a two-pass mean.
- **The rank-normalised split-R̂ and bulk ESS** (Vehtari et al.) as
  further chain summaries: not asked for, and `coda` does not have them.

## Acceptance criteria

In each tolerance below, a value a is within ε of R's b when
|a − b| ≤ ε·|b| + ε·s, s the largest |b| of that key in that case;
"absolute" means |a − b| ≤ ε; "exactly" means equal doubles.

1. **Conformance and coverage unchanged:** `cargo xtask conform` reads
   143/159 with CEILING 143/159, and `cargo xtask coverage` reads
   IMPLEMENTED 597/602 and COVERAGE 577/602, before and after every
   milestone.
2. **`fit.lme` unchanged:** RFC-0022's criterion 2 (each refusal with
   its text pinned, E110 at `maxit` 1, E111 on 105 parameters) and
   criterion 3 tests pass unchanged, the `mixed_mcmc` example's test
   (`crates/bund2-cli/tests/mixed_mcmc_demo.rs`) passes, and `fit.lme`'s
   refusal of `weights` and `offset` still holds.
3. **The weighted linear mixed fit.** The internal weighted path
   matches R 4.6.2's `nlme` 3.1-171 `lme(…, method = "ML", weights =
   varFixed(~ v), control = lmeControl(opt = "optim", msTol = 1e-12))`
   on at least three cases (one level, nested levels, random slopes),
   groups relevelled to RFC-0020's order and every fixed-effect factor
   to byte order, as RFC-0022's criterion 3 (D278 choice 1): `coef`,
   `se` (`summary.lme`'s, D289 1), `sigma`, `sd`, `effects` and `fitted`
   within 10⁻⁶; `loglik`, with the constant, within 10⁻⁸; `corr` within
   10⁻⁶ absolute; `df.loglik` exactly. One case has a negative v, which
   `varFixed` takes by its absolute value (D296). R's answers in a committed
   fixture with the script that wrote them.
4. **`fit.glmm` against `glmmPQL`.** On R 4.6.2 with MASS 7.3-66 and
   `nlme` 3.1-171, under `control = lmeControl(opt = "optim", msTol =
   1e-12)`, relevelled as criterion 3, at least: `bacteria`'s `y ~ trt +
   I(week > 2)`, `~ 1 | ID`, binomial logit, `y` as 0/1 and `I(week > 2)`
   as a 0/1 column the script writes; the same with the probit link;
   `epil`'s `y ~ lbase * trt + lage + V4`, `~ 1 | subject`, Poisson log;
   a binomial case with trials as `weights`; a Poisson case with an
   offset; a random slope; and a binomial `log` case whose updates reach
   μ > 1, so a negative W is answered as R answers it (D296).
   - `coef`, `se` (`summary.lme`'s), `sigma`, `sd`, `effects`, `vcov`,
     `fitted` and `residuals` at each level, and `mu`, within 10⁻⁵;
     `corr` within 10⁻⁵ absolute; `df.loglik`, `df`, `n`, `ngroups`,
     `levels`, `converged`, `family` and `link` exactly; `loglik`, `aic`,
     `bic` NONE. 10⁻⁵ is §S11 5's target, the measured worst recorded
     here at M2.
     **Measured at M2 (2026-12-05)**, the worst ε over each case's keys
     (`fixtures/glmm.R`, `glmm_r.txt`; `fit/glmm/tests.rs`): `g.bact`
     3.3·10⁻¹¹, `g.probit` 2.3·10⁻¹², `g.epil` 6.2·10⁻⁹, `g.trials`
     5.9·10⁻¹⁰, `g.offset` 2.2·10⁻¹², `g.slope` (`bacteria`, `~ week2 |
     ID`) 3.2·10⁻⁹, `g.neg` 1.5·10⁻¹¹. Every case made R's count of
     linear mixed fits; §S11 1 admits only `g.bact`'s (6), which the test
     checks exactly. The random slope is `bacteria`'s, as `epil`'s
     `~ visit | subject` fits a random-effects sd near 10⁻⁹ in R, a
     boundary fit that tests nothing.
   - `pql.iterations` exactly, on the cases §S11 1 admits, the fixture
     printing R's ratio at each iteration.
   - The start's z and W against R's `fit0`, as §S11 4.
   - R's answers and the data are committed text fixtures [Y11].
5. **`fit.glmm`'s refusals**, one test each with its text pinned: an
   unknown family or link, `method`, a NONE in a used column under `na`
   `"refuse"`, a start `fit.glm` refuses (separation), `niter`·`niter.em`
   above `CALL_CAP` before any work (`niter` 10⁴, `niter.em` 10⁴), and
   the running call cap, reached by a unit test with a lowered cap as
   RFC-0022 tested its samplers'; each naming `fit.glmm`; and `niter` 1
   answering `converged` false where R needs more.
6. **`mcmc.summary` against `coda`'s `summary`**, its functions' text
   copied into the fixture script (`coda` is not installed): `mean`,
   `sd`, `naive.se` and `quantiles` within 10⁻¹²; `ts.se` within 10⁻⁹;
   `draws` and `chains` exactly. Cases: one chain and four, one variable
   and several, default and given `quantiles`; four chains of one draw
   each, where R answers NA (`ts.se` NONE); a chain whose AIC selects
   order n − 1, where R answers Inf or NaN (`ts.se` NONE); and four
   chains with one such chain among them, where the variable's `ts.se`
   is NONE and every other cell answered [Y9]. Its refusals, pinned: n·m
   < 2, and draws near 10³⁰⁸ whose variance overflows (E114).
   **Measured at M3 (2026-12-06)** (`fixtures/mcmc_summary.R`,
   `mcmc_summary_r.txt`; `mcmc/summary/tests.rs`): every key of every case
   equals R's, ε 0, `ts.se` included. The cases: one chain of one
   variable by the default and given quantiles, one of three, four of
   three and four of one; four chains of one draw (R's NA); a chain of six
   draws whose AIC selects order 5 (R's Inf); and four chains of six draws
   with that chain among them, the variable's `ts.se` NONE and the other's
   answered. For one chain the script checks `summary.mcmc`'s answer
   identical to `summary.mcmc.list`'s.
7. **`mcmc.hpd` against `HPDinterval`**, exactly in the bounds and
   `prob`: one chain and several; `prob` 0.95, 0.5 and 1; an n with
   n·prob exactly half-way, so that ties to even decides gap; equal
   widths, so that the first minimum decides; a LIST holding one chain,
   answering a LIST of one MAP; and `prob` 0, refused.
   **Measured at M4 (2026-12-07)** (`fixtures/mcmc_hpd_geweke.R`,
   `mcmc_hpd_geweke_r.txt`; `mcmc/hpd/tests.rs`): every bound and `prob`
   of every case equals R's double. The cases: one chain of three
   variables at `prob` 0.95, 0.5 and 1 (gap n − 1); four chains of two
   at 0.8; n·prob half-way at 10·0.25, 10·0.75 and 6·0.25, gap 2, 8 and
   2; the least width at i = 2 and i = 5, the first taken, and a run of
   equal widths; and a LIST holding one chain. R answers `prob` 0 by gap
   1 and stops at one draw; both are refused, their texts pinned.
8. **`mcmc.geweke` against `geweke.diag`**: `z` within 10⁻⁹, `frac`
   exactly; default and given fractions, an n where the windows' bounds
   round, one chain and several, and a LIST holding one chain, answering
   a LIST of one MAP. Its refusals, each with its text
   pinned: `frac1` and `frac2` outside [0, 1]; their sum over 1; `frac1`
   0 (a one-draw window); two windows each of one repeated value (a
   zero denominator); a short window whose AIC picks order n − 1,
   where R answers z = 0 (D291); and windows near +10³⁰⁸ and −10³⁰⁸
   whose m₁ − m₂ overflows (E114), or, if `spectrum0` refuses such
   draws first, that refusal, pinned, with the criterion saying which.
   **Measured at M4 (2026-12-07)** (`fixtures/mcmc_hpd_geweke.R`,
   `mcmc_hpd_geweke_r.txt`; `mcmc/geweke/tests.rs`): `z` equals R's in
   every case, ε 0, and `frac` exactly. The cases: one chain of three
   variables by the default fractions at n = 500, whose bounds 50.9 and
   250.5 round to 51 and 250; one of three by 0.2 and 0.45 at n = 203;
   four chains of two; and a LIST holding one chain of one. **Which
   refusal:** `spectrum0` refuses windows near ±1.5·10³⁰⁸ first, its
   residual sd not finite (E101 naming `chains`), and R stops there too,
   in `spectrum0.ar`'s constant test. No chain reaches the E114 on
   m₁ − m₂ through `spectrum0`: a constant window of at least two draws
   whose sum is finite has a mean below half the largest double, so two
   such means cannot overflow their difference, and a larger one's sum
   overflows in the constant test first; a window that is not constant
   near 10³⁰⁸ has deviations whose squares overflow there. `zscore`'s E114 for m₁ − m₂ and for z is pinned by a
   unit test on its inputs.
9. **Forms and registration.** The eight names are registered with
   their effects; each `.` form takes its options from the workbench
   (D111); `UNVARIED` gains `fit.glmm` and `fit.glmm.`; `bund2 effects`
   lists the eight.
10. **The example.** `bund_examples/glmm_mcmc/` fits `bacteria` by
    `fit.glmm`, samples a small Bayesian logistic model's posterior by
    `mcmc.slice`, four seeded chains, and reports `mcmc.summary`,
    `mcmc.hpd` and `mcmc.geweke`; a test compares its output with
    `expected.txt`, and another holds its data to the data R wrote.
    `bund_examples/README.md` lists it.

    **Measured at M5 (2026-12-07)** (`bund_examples/glmm_mcmc/`;
    `crates/bund2-cli/tests/glmm_mcmc_demo.rs`): the demo prints
    `expected.txt` with nothing on stderr, and its 220 rows are
    `glmm_r.txt`'s `bact.y`, `bact.week2`, and `bact.trt` and `bact.ID`
    by their recorded levels. Its fit prints R's `g.bact` to the six
    places shown: coefficients 2.164659, 0.493028, 1.247355, −1.607257,
    σ 0.780051, random sd 1.410637, 50 groups, 6 PQL iterations. Its
    chains are checked against the exact posterior, a and a + b the
    logits of Beta(85, 9) and Beta(92, 34): pooled means 2.2928 and
    −1.2886 against 2.2961 and −1.2914, each within 0.3 of its
    time-series standard error; every Geweke |z| below 1.4.

Every R fixture is computed once on the owner's machine and committed
as text beside the `.R` script that wrote them, with R's and each
package's version; no test runs R.

## Implementation plan

| Milestone | Delivers | Criteria |
|---|---|---|
| M1 | `fit/lme.rs`'s fixed-weights path, internal, with its R fixture; `fit.glm`'s IRLS keeping the last pre-update W | 2, 3 |
| M2 | `fit.glmm`, with Y14's arithmetic | 4, 5, part of 9 |
| M3 | `mcmc.summary`, with R's mean, variance and quantile | 6, part of 9 |
| M4 | `mcmc.hpd` and `mcmc.geweke` | 7, 8, the rest of 9 |
| M5 | The example | 10 |

Each milestone ends with criterion 1, and CI is checked after its push.

## Open questions

**Owner questions, D292 (Y1–Y13) and D294 (Y14), RESOLVED 2026-12-05,
each as recommended.** The draft's passages marked **[Y*n*]** follow
these rulings.

| | Question | Options | Recommended |
|---|---|---|---|
| **Y1** | Names | **A** `fit.glmm`; `mcmc.summary`, `mcmc.hpd`, `mcmc.geweke`. **B** a `family` option on `fit.lme`, and the `mcmc.` names. **C** `coda`'s names: `mcmc.hpdinterval`, `mcmc.geweke.diag` | **A** |
| **Y2** | The method | **A** penalised quasi-likelihood, MASS 7.3-66's `glmmPQL`. **B** the Laplace approximation, `lme4`'s `glmer`. **C** adaptive Gauss–Hermite quadrature | **A**: installed with R, and built from the two fits already ported |
| **Y3** | Families and links | **A** binomial and Poisson, with every link `fit.glm` takes for them. **B** every family `fit.glm` takes. **C** the canonical links only | **A**: what was asked for; B can follow |
| **Y4** | σ | **A** estimated, as `glmmPQL`. **B** fixed at 1 | **A**: R's answer |
| **Y5** | Log-likelihood, AIC, BIC | **A** NONE, as R answers NA (W6). **B** absent from the answer. **C** the working model's | **A** |
| **Y6** | PQL not converged after `niter` | **A** answered, with `converged` false, as R answers silently. **B** E110, as W10 | **A** |
| **Y7** | Prior weights and offsets | **A** both, as `model.matrix`'s options. **B** neither | **A**: binomial trials need weights |
| **Y8** | `mcmc.hpd` and `mcmc.geweke` over several chains | **A** one answer per chain, as `coda`. **B** pooled | **A** |
| **Y9** | `mcmc.summary`'s time-series SE where `spectrum0` refuses | **A** that cell NONE, where R answers NA, Inf or NaN (W6). **B** E101 for the word, as D291 for `mcmc.ess` | **A**: the other cells are sound |
| **Y10** | `mcmc.geweke`'s p-value | **A** z only, as `coda`. **B** also 2(1 − Φ(\|z\|)) | **A** |
| **Y11** | Which words take R fixtures (D260 C4 D) | **A** MASS 7.3-66 and `nlme` 3.1-171 on R 4.6.2 for `fit.glmm` and the weighted fit; `coda`'s text in the script for the three `mcmc.` words. **B** install `coda`. **C** definitions only | **A**, as D287 X12 |
| **Y12** | A `weights` option on `fit.lme` | **A** no: the weighted path is internal. **B** yes, `varFixed` weights, changing an existing refusal | **A** |
| **Y13** | Scope against research 07 | **A** one RFC extending Phase H, recorded in ERRATA at acceptance. **B** two RFCs, the fit and the summaries | **A** |
| **Y14** | The `logit` arithmetic of `fit.glmm`'s start and updates (§S3) | **A** R's: `make.link`'s `logit` (`family.c`, ±30, ε) and `glm.fit`'s path always, inside `fit.glmm` only; `fit.glm` and K15 unchanged. **B** `fit.glm`'s as it stands (K15's ±36.04, no floor; `fit.logistic`'s path on 0/1 data) | **A**: `bacteria`, criterion 4's first case, is exactly where they differ |

**[author] choices, D293 (1 to 10) and D295 (11 to 14), RESOLVED
2026-12-05, every choice as written:**

1. **Lower-case family and link strings** (§S1), as `fit.glm`.
2. **PQL's stopping test in R's order of operations, unfused** (§S3
   step 4).
3. **`nlme`'s weighted path as R takes it** (§S3 step 3): the start and
   EM unweighted, no `MEdecomp`, the estimates weighted, the fitted
   values unweighted.
4. **`mcmc.hpd`'s `prob` in (0, 1], and `round` ties to even** (§S5);
   the range refuses `prob` values R answers.
5. **`mcmc.geweke`'s window bounds in floating point as R computes
   them** (§S6).
6. **`mcmc.summary` over one chain by `summary.mcmc.list`'s
   arithmetic** (§S4), which for m = 1 is `summary.mcmc`'s.
7. **`fit.glmm`'s `fitted` on the working scale as R's, and `mu` on the
   response scale** (§S3).
8. **`method` refused by `fit.glmm`** (§S2): PQL is ML.
9. **`fit.glm`'s refusals for the start** (§S3 step 2), including where
   R only warns, and K11's 100 iterations where R's `glm` stops at 25.
10. **One `CALL_CAP` for all of a PQL fit's EM iterations and objective
    calls** (§S3), `niter`·`niter.em` above it refused before any work.
11. **R's mean, variance and type-7 formula, ported, for `mcmc.summary`
    and `mcmc.geweke`** (§S4, §S6, §S8), not `stat.mean`'s and
    `stat.quantile`'s.
12. **D286's rule applied to `cov.c`'s variance loop**, `cov_na_1`'s
    (`cov.c:332-333`), read from `stats.so`'s disassembly at M3;
    unfused if it cannot be told apart (§S8).
13. **`fit.glmm`'s answer keys** (§S3): `pql.iterations` for the PQL
    count; `iterations` and `evaluations` the last linear mixed fit's,
    as `fit.lme`'s; `df.loglik` kept beside a NONE `loglik`.
14. **PQL's sums over the rows in the frame's order** (§S3 step 4), as
    `fitted.lme` answers them in the data's order, not `fit.lme`'s
    sorted order.

**D296, RESOLVED 2026-12-05:** a finite negative W is answered as R
answers it, by the weight √|W| (§S3), not refused.

**D297, ruled B (2026-12-05):** `mcmc.ess`'s variance, Bund2's where
RFC-0022 §S3 8 named R's `var`, is aligned with `cov_na_1` by a later
RFC or work item. This RFC does not change `mcmc.ess`.

Registers: D292 and D293 (raised with the draft), D294 and D295 (raised
with the first revision), D296 (with the second), D297 and a note to
D295 (with the third); Q66 (§S11 6). No
claim in this draft is marked [UNGROUNDED]; what was not read, R's
`family.R`, is named where it bears (§S3).
