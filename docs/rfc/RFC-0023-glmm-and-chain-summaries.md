# RFC-0023: Generalised linear mixed models and chain summaries — `fit.glmm` by penalised quasi-likelihood, and `mcmc.summary`, `mcmc.hpd` and `mcmc.geweke`

- Status: **Draft**
- Drafted 2026-12-04 in 0.61.0, on the owner's "go with option 2", given
  after RFC-0022 was implemented (M1 to M6, 450a0ad). Option 2 was:
  logistic and Poisson mixed models, and `coda`'s `summary`,
  `HPDinterval` and `geweke.diag` beside `mcmc.ess` and `mcmc.rhat`.
  Neither half is in research 07's plan: Phase H (`07-statistical-research.md:223`)
  is mixed models and MCMC, and RFC-0022 built it. This RFC extends that
  phase (§S11, Y13).
- Its owner questions Y1–Y13 are **D292**, **OPEN**. The draft is written
  against each recommended option and marks each passage that depends on
  one **[Y*n*]**. Its **[author]** choices are **D293**, **OPEN**, listed
  under §Open questions. Neither default has been adopted. When D292 was
  raised the register held 291 entries, none OPEN.
- Depends on: RFC-0022 (`fit.lme`'s port of `nlme`, §S2 and §S3; the
  chain reader, §S7; `spectrum0`, §S8; `mcmc.rhat`'s burn-in window,
  §S9), RFC-0018 (`model.matrix`'s coding and its `weights` and `offset`,
  §S2; `fit.glm`'s families, links and IRLS, §S4), RFC-0015 (the
  `biomath` family's operand readers, §S3's forms, §S11's refusals),
  RFC-0016 (§S1's options-MAP rules), RFC-0017 (the frame, NONE as the
  missing marker), RFC-0004 (effects)
- Decisions consumed: **D292** (Y1–Y13, OPEN), **D293** (the [author]
  choices, OPEN), D287 (X2, X3 as amended to C, X4, X5, X12 as
  precedent), D288 (choice 6), D289, D290 (items 1 and 3), D291, D260
  (C4, C5, C7, C8), D250 (B10, B12), D279 (the licence of ports), D286
  (fused multiply-adds), D282 (W6 and W10, as precedents), D251 (A8, no
  crate added), D21, D36, D37, D38, D39, D72, D111.
- Reference SHA: `reference/Bund` 21b40b0213a7,
  `reference/bund_language_parser` 80377728f45b, `reference/bundcore`
  3b0b8ba219a6, `reference/rust_dynamic` ceb27c96fa10,
  `reference/rust_multistack` 9a97675ee5d8, `reference/rust_multistackvm`
  4605832678d4. Bund2 at 15a46de.
- Sources read for §What R does, none a reference (D72): MASS 7.3-66's
  `R/glmmPQL.R` (`License: GPL-2 | GPL-3`); `nlme` 3.1-171's `R/lme.R`,
  `R/reStruct.R`, `R/varFunc.R` and `R/modelStruct.R`; `coda`
  0.19-4.1's `R/output.R`, `R/mcmclist.R`, `R/HPDinterval.R`,
  `R/geweke.R`, `R/heidel.R` and `R/mcmc.R` (`License: GPL (>= 2)`); R
  4.6.2's `src/nmath/fround.c`. MASS and `nlme` are installed with the
  owner's R 4.6.2 (MASS 7.3-66, `nlme` 3.1-171); `coda` is not (D287
  X12).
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
`weights` option stays E101 [Y12]. No data representation changes and no
crate is added. Four words are added, each plain and `.`, so eight names
(§S1) [Y1].

## Motivation

- **Counts and binary outcomes are grouped too.** RFC-0022's `fit.lme`
  takes a normal response (`crates/bund2-stdlib/src/biomath/fit/lme.rs:9-11`).
  RFC-0018's `fit.glm` takes a binomial or Poisson one, but assumes the
  observations independent given the covariates
  (`crates/bund2-stdlib/src/biomath/model/glm.rs:1-11`). Infection
  measured on the same child week after week, or seizures counted per
  patient per visit, are both: a binomial or Poisson response, with
  observations correlated within a subject. Research 07 names count
  data and repeated measures as the two most common shapes of data
  (`07-statistical-research.md:122,128`); `fit.glmm` is where they meet.
- **A chain needs more than ESS and R̂.** `mcmc.ess` and `mcmc.rhat`
  say whether chains have mixed (`crates/bund2-stdlib/src/biomath/mcmc.rs:57-63`).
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
  (`crates/bund2-stdlib/src/biomath/mcmc/ess.rs:171`).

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
  (`fit/lme.rs:114`), "`lme` has neither" (`fit/lme.rs:22-23`). Its fit
  is `nlme`'s, step for step: the rows sorted by the groups, the start
  as `Initialize.reStruct`'s 0.375² rule (`fit/lme.rs:645`), the EM
  iterations (`fit/lme.rs:662-664`), then `MEdecomp` and BFGS over the
  negated profiled log-likelihood (`fit/lme.rs:678-692`), BFGS's
  gradient by `optim`'s numerical arm with `ndeps` 10⁻³
  (`fit/lme.rs:65-66`).
- **`fit.glm`** (RFC-0018 §S4) is `glm.fit`'s IRLS
  (`model/glm.rs:1-11`) for the families and links of R's `make.link`
  (`model/glm.rs:54-64`), the binomial's response a proportion with its
  trials as `weights` and its start `(w·y + 0.5)/(w + 1)`
  (`model/glm.rs:312`). It answers the linear predictor, the working
  weights and the prior weights (`model/glm.rs:1039-1059`). Where R
  warns, it refuses: an unconverged fit (E110), separation, fitted
  Poisson rates numerically 0 (E101) (`model/glm.rs:19-22`).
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
- **`stat.quantile`** is Hyndman and Fan's type 7, R's default
  (`crates/bund2-stdlib/src/biomath/describe.rs:16`).
- **The families' word lists**: `fit::WORDS` (`fit.rs:392`) and
  `mcmc::WORDS` (`mcmc.rs:682`).
- **The unvaried-operand audit** varies at most two operands of a plain
  word and one of a `.` form (`crates/bund2-stdlib/src/lib.rs:1004-1006`);
  a fixed-effect native that consumes more is on `UNVARIED`
  (`lib.rs:885`), as `fit.lme` and `fit.lme.` are (`lib.rs:898-899`).

### What R does, as reasoning

None of this is a reference Bund2 must match (D72). It is where the
algorithms and defaults below come from.

**`glmmPQL`** (MASS 7.3-66, `R/glmmPQL.R:17-120`):

- **Arguments.** `fixed`, `random`, `family`, `data`, `correlation`,
  `weights`, `control`, `niter = 10`, `verbose = TRUE` (`:17-18`). A
  family is any `family` object (`:23-28`).
- **The start.** An ordinary `glm` of `fixed` with the prior weights
  (`:70`): η its linear predictor, z = η + (its working residual) −
  offset, its working weights W (`:71-74`).
- **The linear mixed model.** `lme` of z on the fixed part, with the
  given `random`, **`method = "ML"`** always (`:85`), and **`weights =
  varFixed(~invwt)`** with invwt = 1/W (`:88`, `:90`). `control` is
  passed through (`:77-79`).
- **The iteration** (`:93-106`), at most `niter` times: fit `lme`; η =
  its fitted values at the innermost level, plus the offset (`:98`);
  stop if Σ(η − η_old)² < 10⁻⁶·Ση² (`:99`); otherwise μ = g⁻¹(η), z = η
  + (y − μ)/μ′(η) − offset, W = w·μ′(η)²/V(μ) (`:100-104`), and again.
  **Reaching `niter` is silent**: no warning, no flag; the last fit is
  returned (`:93-107`).
- **The answer** is the last `lme` fit, its log-likelihood set to NA
  (`:110`), its class `glmmPQL` (`:118`). `logLik.glmmPQL` answers NA
  (`:159-169`) and `anova.glmmPQL` stops (`:171-172`), so there is no
  AIC, BIC or likelihood-ratio test of a PQL fit.
- **The offset** is dropped from the fixed formula given to `lme`
  (`:58-66`) and added back to the fitted values (`:111-117`).
- **σ** is `lme`'s residual scale, estimated, for a binomial or Poisson
  response too: nothing fixes it at 1.

**`varFixed`** (`nlme` 3.1-171, `R/varFunc.R:199-240`) has no
parameters (`:221-225`). `Initialize.varFixed` sets each row's weight
to 1/√|covariate| and the log-likelihood's constant to Σ log of those
weights (`:227-240`). `recalc.varFunc` multiplies every row of the
condensed model, Z, X and y, by its weight, and adds the constant
(`:166-172`). With invwt = 1/W the weight is √W: `lme` is then the
weighted least-squares problem IRLS solves, with random effects.

**`lme` with a variance function** (`R/lme.R`):

- **No single decomposition.** `MEdecomp` is used only when the model
  structure is the random effects alone (`:306-311`); with `varFixed`
  it is not, so every log-likelihood evaluation reads the full weighted
  model (`recalc.modelStruct`, `R/modelStruct.R:77-85`).
- **The start is unweighted.** `Initialize.lmeStruct` initialises each
  part from the raw condensed model (`:2774-2778`): the random effects'
  0.375² start and their EM iterations read the unweighted Z and y
  (`R/reStruct.R:258-274`), before `varFixed`'s weights exist.
- **One optimisation.** `varFixed` needs no update, so the loop
  (`:333-386`) runs BFGS once and stops (`:349-361`).
- **The estimates** (`MEestimate`, `:686-740`) are computed on the
  weighted model, and the log-likelihood includes Σ log √W (`:726-728`).
  The fitted values are computed from the unweighted model
  (`:398-401`), so they are on the scale of z.

**`summary.mcmc`** (`coda` 0.19-4.1, `R/output.R:487-523`) answers,
per variable, the mean, the sd, the naive standard error √(var/n), the
time-series standard error √(S(0)/n), and quantiles, by default 0.025,
0.25, 0.5, 0.75 and 0.975, by R's `quantile`, type 7. S(0) is
`safespec0` (`:477-485`): `spectrum0.ar`'s, or **NA where it stops**.
Over several chains (`summary.mcmc.list`, `R/mcmclist.R:134-170`) the
draws are pooled for the mean, sd and quantiles; the time-series
variance is the mean of each chain's S(0); both standard errors divide
by n·m, n draws a chain and m chains.

**`HPDinterval.mcmc`** (`R/HPDinterval.R:3-19`): per variable, the
draws sorted; gap = max(1, min(n − 1, round(n·prob))); the interval
[x₍ᵢ₎, x₍ᵢ₊gap₎] with i the first index minimising x₍ᵢ₊gap₎ − x₍ᵢ₎; and
the probability it holds, gap/n. It stops for n < 2 (`:7`). Over
several chains it answers one per chain (`:21-22`). R's `round` with
no digits is `nearbyint`, ties to even (`src/nmath/fround.c:49-50`).

**`geweke.diag`** (`R/geweke.R:1-28`): `frac1` 0.1 and `frac2` 0.5,
each in [0, 1] and their sum at most 1, else it stops (`:3-11`). With
draws numbered 1 to n, the first window is draws 1 to
⌈1 + frac1·(n − 1)⌉ and the second ⌊n − frac2·(n − 1)⌋ to n
(`:16-17`, by `window.mcmc`, `R/mcmc.R:140-185`). Per variable,
z = (m₁ − m₂)/√(S₁(0)/n₁ + S₂(0)/n₂), each mean, S(0) and length its
window's (`:19-24`), S(0) by `spectrum0.ar` (`R/heidel.R:71-91`). Over
several chains it answers one per chain (`:12-14`). It answers z and
the fractions, not a p-value.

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
  answers what R answers** and says so in the answer (Y6).
- **Lambdas.** None of the four calls one. Each is plain and `.`
  (D111: the `.` form takes its top operand, the options, from the
  workbench).
- **Options MAPs** follow RFC-0016 §S1: STRING keys; an unknown key, or
  a value of the wrong type or range, is E101 naming the key; NONE as a
  value is a value of the wrong type; `{}` for the defaults.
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
  0/1; for the Poisson, a count ≥ 0.
- **Options:**
  - `family`: `"binomial"` (the default) or `"poisson"` **[Y3]**;
  - `link`: any link `fit.glm` takes for that family, its canonical
    link by default (`logit`, `log`) **[Y3]**;
  - `weights` and `offset`: `model.matrix`'s, column names, as
    `fit.glm` reads them **[Y7]**;
  - `niter`: the PQL iterations, an INTEGER ≥ 1, default 10, R's;
  - `maxit`, `reltol`, `niter.em`, `na`, `intercept`: `fit.lme`'s, the
    same defaults (50, 10⁻¹², 25, `"refuse"`, true). They apply to each
    linear mixed fit;
  - `method` is E101 naming it **[author 8]**: PQL fits by ML always
    (`glmmPQL.R:85`).
- A family other than these two is E101 naming `family` (Y3's option A;
  B would admit every family `fit.glm` takes).

### S3. `fit.glmm`'s fit [Y2] [Y4] [Y6]

Step for step as `glmmPQL` (§What R does):

1. **The rows** are `model.matrix`'s after `na`, over every column the
   fixed part, the random part, the groups, the weights and the offset
   name, as `fit.lme` does (RFC-0022 §S2).
2. **The start.** `fit.glm`'s IRLS on the fixed part with the family,
   link, weights and offset, internally, its refusals its own
   **[author 9]**: a start R only warns about, such as separation in
   the fixed part, is refused, as `fit.glm` refuses it. From it, η, the
   working response z = η + (y − μ)/μ′(η) − offset, and the working
   weights W.
3. **The linear mixed fit.** `fit.lme`'s fit, by ML, of z on the fixed
   part with the random part, under fixed variance weights √W — the new
   path in `fit/lme.rs`, as `nlme` takes it with `varFixed` **[author
   3]**:
   - the start and the EM iterations on the **unweighted** condensed
     model, as `Initialize.lmeStruct` reads it;
   - then every row of Z, X and z multiplied by √W, no `MEdecomp`, and
     BFGS over the negated log-likelihood of the weighted model, which
     carries the constant Σ log √W;
   - the estimates on the weighted model, the fitted values from the
     unweighted one.
4. **The update.** η = the innermost level's fitted values + offset.
   Stop if Σ(η − η_old)² < 10⁻⁶·Ση², in R's order of operations,
   unfused **[author 2]**. Otherwise μ = g⁻¹(η), z = η + (y − μ)/μ′(η)
   − offset, W = w·μ′(η)²/V(μ), each by `fit.glm`'s family and link
   functions, and step 3 again.
5. **At most `niter` fits.** Reaching `niter` without stopping answers
   the last fit, as R does, with `converged` false **[Y6]**.

**σ** is estimated, as `lme` estimates it under the weights; for a
binomial or Poisson response it is the dispersion's square root, near 1
when the variance function is right **[Y4]**.

**The answer** is `fit.lme`'s (RFC-0022 §S3), with these changes:

- `loglik`, `aic` and `bic` are NONE, as R answers NA (W6) **[Y5]**;
- `fitted` and `residuals` are `lme`'s, on the scale of the working
  response, the offset added to `fitted` as R adds it (`glmmPQL.R:113`);
  and `mu`, the innermost level's fitted values on the response scale,
  g⁻¹(η) **[author 7]**;
- `family`, `link`, `iterations` (the linear mixed fits made) and
  `converged` are added;
- `method` is `"ML"`.

**Refusals**: `fit.lme`'s for each linear mixed fit, `fit.glm`'s for
the start, E101 for an operand or option, and E114 for a μ, μ′(η), V(μ)
or W that is not finite, or W that is not positive, from finite
operands (B12).

**Work.** Each linear mixed fit is capped as `fit.lme`'s (RFC-0022
§S3, D290 3). The BFGS calls of all `niter` fits count together against
`CALL_CAP`, so that `niter` cannot multiply the cap **[author 10]**. An
evaluation reads the full weighted model, N·(q + p + 1) cells, where
`fit.lme` reads the decomposed one; §S11 2 measures it.

### S4. `mcmc.summary` [Y9]

`mcmc.summary` (`chains opts -- summary`) reads `chains` as `read_chains`
does (RFC-0022 §S7).

- **Options:** `quantiles`, a LIST of numbers in [0, 1], default
  `[0.025 0.25 0.5 0.75 0.975]`.
- **Per variable**, over m chains of n draws each, as
  `summary.mcmc.list` computes it (`summary.mcmc` when m is 1, the same
  arithmetic) **[author 6]**:
  - `mean` and `sd` over the pooled m·n draws;
  - `naive.se`, √(var/(n·m));
  - `ts.se`, √(S̄(0)/(n·m)), S̄(0) the mean of each chain's S(0) by
    `spectrum0`;
  - `quantiles`, type 7 over the pooled draws, as `stat.quantile`.
- **Where `spectrum0` refuses** for one chain and variable, that
  variable's `ts.se` is NONE, as `safespec0` answers NA (W6) **[Y9]**.
  Every other cell is answered.
- **The answer** is a MAP: `mean`, `sd`, `naive.se`, `ts.se` (LISTs, one
  per variable), `quantiles` (a LIST of LISTs, one per variable, in the
  order of `probs`), `probs`, `draws` (n) and `chains` (m).
- **Refusals:** n·m < 2 is E101 naming `chains`, where R's `var` is NA
  (B12).

### S5. `mcmc.hpd` [Y8]

`mcmc.hpd` (`chains opts -- intervals`):

- **Options:** `prob`, a number in (0, 1], default 0.95 **[author 4]**.
- **Per variable of one chain**, `HPDinterval.mcmc`'s: the draws
  sorted; gap = max(1, min(n − 1, round(n·prob))), `round` ties to
  even, as `nearbyint` **[author 4]**; i the first index with the least
  x₍ᵢ₊gap₎ − x₍ᵢ₎; the interval [x₍ᵢ₎, x₍ᵢ₊gap₎].
- **The answer** for one chain is a MAP: `lower` and `upper` (LISTs, one
  per variable) and `prob`, gap/n. For several chains it is a LIST of
  those MAPs, one per chain, as `HPDinterval.mcmc.list` answers
  **[Y8]**.
- **Refusals:** n < 2 is E101 naming `chains`, where R stops
  (`HPDinterval.R:7`).

### S6. `mcmc.geweke` [Y8] [Y10]

`mcmc.geweke` (`chains opts -- diagnostic`):

- **Options:** `frac1` (default 0.1) and `frac2` (default 0.5), each in
  [0, 1], their sum at most 1; otherwise E101 naming the key, where R
  stops (`geweke.R:3-11`).
- **Per variable of one chain**: the windows draws 1 to
  ⌈1 + frac1·(n − 1)⌉ and ⌊n − frac2·(n − 1)⌋ to n, computed in
  floating point as R computes them **[author 5]**; z =
  (m₁ − m₂)/√(S₁(0)/n₁ + S₂(0)/n₂), S(0) by `spectrum0`.
- **The answer** for one chain is a MAP: `z` (a LIST, one per variable)
  and `frac`, `[frac1 frac2]`. For several chains it is a LIST of those
  MAPs, one per chain **[Y8]**. No p-value **[Y10]**.
- **Refusals:** a window with fewer than 2 draws is E101 naming
  `chains`, where `ar` stops; `spectrum0`'s refusals, as in `mcmc.ess`;
  S₁(0)/n₁ + S₂(0)/n₂ = 0, where R's z is ±∞ or NaN, is E101 naming
  `chains`, as D290 1 refuses equal chains in `mcmc.rhat` (B12).

### S7. Chains as operands

As RFC-0022 §S7: one chain a LIST of numbers or a MATRIX, several a LIST
of chains of one shape, E102 otherwise; a non-finite cell E101; a NONE
E103; any other kind E101 naming `chains`. The three words have the
plain and `.` forms only, as `mcmc.ess` and `mcmc.rhat`.

### S8. The arithmetic

- **`mcmc.summary`'s** mean and variance are R's `mean` and `var`,
  computed in R's C, which this draft has not read. Bund2's `stat.mean`
  is a sum over a count (`describe.rs:29-31`). Whether that, and the
  variance about it, agree with R's to criterion 6's tolerance is
  §S11 4's check, made before porting further; if they do not, M3 ports
  R's arithmetic and says so.
- **Fused multiply-adds (D286)** apply only to compiled code R runs:
  `glm.fit`'s and `lme`'s C, as `fit.glm` and `fit.lme` already fuse
  them. MASS's and `coda`'s R code is the interpreter's, unfused.

### S9. Tiers, C7, the audits and the generated files

- **C7.** No word calls a lambda, so C7's ruling (D260 B with A) does
  not reach them.
- **PROMOTABLE and the unvaried-operand audit.** `fit.glmm` consumes
  five operands, so `fit.glmm` and `fit.glmm.` join `UNVARIED`, each
  with its reason, as `fit.lme` did. The three `mcmc.` words consume two,
  their `.` forms one; none joins. `tests/golden/PROMOTABLE.txt` is
  regenerated by the owner, as it was for RFC-0022.
- **Goldens.** None. The words are Bund2's own (D21); conformance stays
  143/159.
- **`bund2 effects` and `docs/arity.md`** are regenerated, gaining eight
  rows and changing none.

### S10. Licences

As D279. The ports of `glmmPQL.R` (MASS, GPL-2 | GPL-3), of `varFixed`
and `lme`'s variance-function path (`nlme`, GPL (>= 2)), and of `coda`'s
`summary.mcmc`, `summary.mcmc.list`, `safespec0`, `HPDinterval.mcmc` and
`geweke.diag` (GPL (>= 2)) carry `SPDX-License-Identifier:
GPL-2.0-or-later`, each naming its source. The fixture script carrying
`coda`'s text says so too, as `mcmc_rhat.R` does. The crate's `license`
is unchanged.

### S11. Assumptions the implementation checks first

1. **`glmmPQL` under `control = lmeControl(opt = "optim", msTol =
   1e-12)`** converges within `niter` 10 on criterion 3's data, and
   stops at the same iteration in Bund2 as in R. A fit whose last
   Σ(η − η_old)²/Ση² is within 10⁻³ of 10⁻⁶ in R's fixture is not a
   criterion case: its iteration count is not robust to the 10⁻⁶ the two
   ports may differ by.
2. **The weighted path's cost.** Without `MEdecomp`, each evaluation
   reads N rows. On `bacteria` (220 rows) and `epil` (236 rows) this is
   below a second a fit at Tier 0's native speed; M1 measures it.
3. **`fit.lme`'s port can take weights** without changing its unweighted
   answers: the weighted path is a new branch, and RFC-0022's criterion
   3 cases pass unchanged.
4. **R's `mean` and `var`** agree with Bund2's `stat.mean` and the
   two-pass variance to 10⁻¹² relative on the fixture's chains.
5. **`fit.glm`'s working residuals and weights** at convergence agree
   with R's `glm` to 10⁻⁹ on criterion 3's data, so the PQL start is
   R's.
6. **Q66** stands as RFC-0022 §S11 9 left it: the example's chains are
   seeded by `rng.derive`, and `mcmc.geweke` is per chain, so it does
   not rely on their independence.

## Preservation analysis

| Behaviour | Disposition |
|---|---|
| Every existing word's operands, effect, answer, refusals and cost | **Preserved exactly.** No existing function's behaviour changes |
| `fit.lme` | **Preserved exactly** [Y12]. The fixed-weights path is a new branch its unweighted fits do not take; its `weights` and `offset` stay E101 (`fit/lme.rs:114`). Criterion 2 reruns RFC-0022's criterion 3 |
| `fit.glm` | **Preserved exactly.** Its IRLS is called for the start; its family and link functions are called, not changed. Any function made visible to `fit.glmm` changes visibility only |
| `mcmc/ess.rs`'s `spectrum0`, `mcmc.rs`'s `read_chains` | **Preserved exactly.** Called, not changed |
| `CALL_CAP`, `K_CAP`, `code.rs`'s `CAP` | **Preserved exactly.** Shared, not changed |
| `UNVARIED` | **Grows** by `fit.glmm` and `fit.glmm.`, each with its reason (§S9) |
| Registration tests and the families' `WORDS` lists | **Grow** by the eight names (`fit::WORDS`, `mcmc::WORDS`) |
| `bund2 effects` and `docs/arity.md` | **Regenerated**, gaining eight rows and changing none |
| `tests/golden/PROMOTABLE.txt` | **Regenerated by the owner**; the eight names are Bund2's own, so its counts of the reference's natives do not move |
| A program that defines one of the eight names, or asks `?word` of it | **Changed, as for every new word.** A program's own definition still shadows a native; `?word` now finds the native's help |
| The reference's names | **Preserved.** No name is shadowed (§What the reference does) |
| Conformance 143/159, ceiling 143/159 | **Preserved exactly** (criterion 1) |
| Coverage, IMPLEMENTED 597/602 and COVERAGE 577/602 | **Preserved exactly.** The eight names are not in the reference's registry |
| Licences | **As D279** (§S10) |

## Alternatives considered

- **The Laplace approximation (Y2 B).** `lme4`'s `glmer` with `nAGQ = 1`
  approximates the marginal likelihood itself, so it answers a
  log-likelihood, AIC and likelihood-ratio tests, and it is less biased
  than PQL for binary responses with few observations per group. It is
  not installed on the owner's R, it needs penalised IRLS over a sparse
  Cholesky and the BOBYQA optimiser, and Bund2 has a port of neither.
  It is the natural next RFC once crossed random effects are wanted too,
  since both come from `lme4`.
- **Adaptive Gauss–Hermite quadrature (Y2 C).** More accurate still,
  but only for one grouping factor, and no package installed with R
  implements it for `lme`-style fits.
- **A `family` option on `fit.lme` (Y1 B).** One word instead of two,
  but `fit.lme`'s answer would change meaning with an option, its
  `loglik` would sometimes be NONE, and its refusals would change.
- **Pooling chains for `mcmc.hpd` and `mcmc.geweke` (Y8 B).** An HPD
  interval of the pooled draws is what a user often reports, and
  `mcmc.summary` pools. But `coda` answers per chain, and Geweke's test
  is defined on one chain's time order, which pooling destroys. A user
  who wants the pooled interval can concatenate the chains into one.
- **Refusing a PQL fit that has not converged (Y6 B).** Safer, but R
  answers it silently, a user may want `niter` 1 for a one-step
  estimate, and `converged` makes the state visible.
- **The rank-normalised split-R̂ and bulk ESS** (Vehtari et al.) as
  further chain summaries: not asked for, and `coda` does not have them.

## Acceptance criteria

1. **Conformance and coverage unchanged:** `cargo xtask conform` reads
   143/159 with CEILING 143/159, and `cargo xtask coverage` reads
   IMPLEMENTED 597/602 and COVERAGE 577/602, before and after every
   milestone.
2. **`fit.lme` unchanged:** RFC-0022's criterion 3 tests pass
   unchanged, and its refusal of `weights` and `offset` still holds.
3. **The weighted linear mixed fit.** The internal weighted path
   matches R 4.6.2's `nlme` 3.1-171 `lme(…, method = "ML", weights =
   varFixed(~ v), control = lmeControl(opt = "optim", msTol = 1e-12))`
   on at least three cases (one level, nested levels, random slopes),
   within 10⁻⁶ in β, the sds and σ, and 10⁻⁸ in the log-likelihood,
   R's answers in a committed fixture with the script that wrote them.
4. **`fit.glmm` against `glmmPQL`.** On R 4.6.2 with MASS 7.3-66 and
   `nlme` 3.1-171, under `control = lmeControl(opt = "optim", msTol =
   1e-12)`, at least: `bacteria`'s `y ~ trt + I(week > 2)`, `~ 1 | ID`,
   binomial logit; the same with the probit link; `epil`'s `y ~ lbase *
   trt + lage + V4`, `~ 1 | subject`, Poisson log; a binomial case with
   trials as `weights`; a Poisson case with an offset; and a random
   slope. Each matches R in the PQL iterations, and within 10⁻⁵ in β,
   their standard errors, the sds, correlations and σ, and the fitted
   values at each level. R's answers and the data are committed text
   fixtures [Y11].
5. **`fit.glmm`'s refusals**, one test each: an unknown family or link,
   `method`, a NONE in a used column under `na` `"refuse"`, a start
   `fit.glm` refuses, and the call cap; and `niter` 1 answering
   `converged` false where R needs more.
6. **`mcmc.summary` against `coda`'s `summary`**, its functions'
   text copied into the fixture script (`coda` is not installed),
   within 10⁻¹² relative in the mean, sd and naive SE, 10⁻⁹ in the
   time-series SE, and 10⁻¹² in the quantiles: one chain and four, one
   variable and several, default and given `quantiles`, and a chain
   whose S(0) R answers NA [Y9].
7. **`mcmc.hpd` against `HPDinterval`**, exactly in the bounds and
   `prob`: one chain and several; `prob` 0.95, 0.5 and 1; an n with
   n·prob exactly half-way, so that ties to even decides gap; and
   equal widths, so that the first minimum decides.
8. **`mcmc.geweke` against `geweke.diag`** within 10⁻⁹: default and
   given fractions, an n where the windows' bounds round, one chain and
   several; and its refusals.
9. **Forms and registration.** The eight names are registered with
   their effects; each `.` form takes its options from the workbench
   (D111); `UNVARIED` gains `fit.glmm` and `fit.glmm.`; `bund2 effects`
   and `docs/arity.md` are regenerated.
10. **The example.** `bund_examples/glmm_mcmc/` fits `bacteria` by
    `fit.glmm`, samples a small Bayesian logistic model's posterior by
    `mcmc.slice`, four seeded chains, and reports `mcmc.summary`,
    `mcmc.hpd` and `mcmc.geweke`; a test compares its output with
    `expected.txt`, and another holds its data to the data R wrote.

Every R fixture is computed once on the owner's machine and committed
as text beside the `.R` script that wrote them, with R's and each
package's version; no test runs R.

## Implementation plan

| Milestone | Delivers | Criteria |
|---|---|---|
| M1 | `fit/lme.rs`'s fixed-weights path, internal, with its R fixture | 2, 3 |
| M2 | `fit.glmm` | 4, 5, part of 9 |
| M3 | `mcmc.summary` | 6, part of 9 |
| M4 | `mcmc.hpd` and `mcmc.geweke` | 7, 8, the rest of 9 |
| M5 | The example | 10 |

Each milestone ends with criterion 1, and CI is checked after its push.

## Open questions

**Owner questions, D292, OPEN.** The draft takes each recommended
option and marks its passages **[Y*n*]**; none is adopted until ruled.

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
| **Y9** | `mcmc.summary`'s time-series SE where `spectrum0` refuses | **A** that cell NONE, as `safespec0`'s NA (W6). **B** E101 for the word, as D291 for `mcmc.ess` | **A**: the other cells are sound |
| **Y10** | `mcmc.geweke`'s p-value | **A** z only, as `coda`. **B** also 2(1 − Φ(\|z\|)) | **A** |
| **Y11** | Which words take R fixtures (D260 C4 D) | **A** MASS 7.3-66 and `nlme` 3.1-171 on R 4.6.2 for `fit.glmm` and the weighted fit; `coda`'s text in the script for the three `mcmc.` words. **B** install `coda`. **C** definitions only | **A**, as D287 X12 |
| **Y12** | A `weights` option on `fit.lme` | **A** no: the weighted path is internal. **B** yes, `varFixed` weights, changing an existing refusal | **A** |
| **Y13** | Scope against research 07 | **A** one RFC extending Phase H, recorded in ERRATA at acceptance. **B** two RFCs, the fit and the summaries | **A** |

**[author] choices, D293, OPEN:**

1. **Lower-case family and link strings** (§S1), as `fit.glm`.
2. **PQL's stopping test in R's order of operations, unfused** (§S3
   step 4).
3. **`nlme`'s weighted path as R takes it** (§S3 step 3): the start and
   EM unweighted, no `MEdecomp`, the estimates weighted, the fitted
   values unweighted.
4. **`mcmc.hpd`'s `prob` in (0, 1], and `round` ties to even** (§S5).
5. **`mcmc.geweke`'s window bounds in floating point as R computes
   them** (§S6).
6. **`mcmc.summary` over one chain by `summary.mcmc.list`'s
   arithmetic** (§S4), which for m = 1 is `summary.mcmc`'s.
7. **`fit.glmm`'s `fitted` on the working scale as R's, and `mu` on the
   response scale** (§S3).
8. **`method` refused by `fit.glmm`** (§S2): PQL is ML.
9. **`fit.glm`'s refusals for the start** (§S3 step 2), including where
   R only warns.
10. **One `CALL_CAP` for all of a PQL fit's BFGS calls** (§S3).

Registers: D292 and D293 (raised with this draft); Q66 (§S11 6). No
claim in this draft is marked [UNGROUNDED].
