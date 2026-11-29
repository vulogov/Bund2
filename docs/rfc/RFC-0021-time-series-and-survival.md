# RFC-0021: Time series and survival — autocorrelation, differencing, the portmanteau tests, ARIMA, Kaplan–Meier, the log-rank test and Cox regression

- Status: **Accepted** (2026-11-29) by the repository owner ("yes" to
  amending it after the fifth review and marking it Accepted), after
  five reviews and their amendments
  (`docs/rfc/reviews/RFC-0021-review-2026-11-28.md`, `-28-2`,
  `-2026-11-29.md`, `-29-2` and `-29-3`). Accepting means D282, D283,
  D284 and D285 as ruled, with D285's amending note; S1–S12 as
  specified, each **[author]** choice listed under §Open questions
  included; the milestones M1–M7 built in order, each gated by its
  criteria and by criteria 1, 10 and 12; `ts.`, `surv.` and the two
  `stat.test.` names as Bund2's own (D72); R as no dependency of the
  product (§Acceptance criteria); and research 07's departures recorded
  in `docs/research/ERRATA.md` (§S11).
- Drafted 2026-11-28 on the owner's "/rfc-draft 0021", in 0.59.0, after
  `docs/research/07-statistical-research.md` (§3.3's survival row, §3.8,
  §4, Phase G). D260's C8 rules one RFC per phase for F, G and H, so
  this RFC is Phase G alone. Phase G needs Phase C first (`:222`), which
  RFC-0018 built.
- Amended 2026-11-28 after the first review
  (`docs/rfc/reviews/RFC-0021-review-2026-11-28.md`, B1–B3, SF1–SF12,
  N1–N16 and its seven unstated assumptions), on the owner's "amend the
  RFC and add the uncovered departures to D283". B2 follows R's rule
  and needs no decision. B1, SF5 and SF9's departures are D283's
  choices 12 to 16. SF9's negative times follow R.
- Amended 2026-11-29 after the second review
  (`docs/rfc/reviews/RFC-0021-review-2026-11-28-2.md`, B1–B2, SF1–SF6,
  N1–N16 and its seven unstated assumptions), on the owner's "amend the
  RFC". SF2's four departures from R are **D284**, **RESOLVED
  2026-11-29** as recommended ("D284: recommendations"): choices 1, 3
  and 4 as written, and choice 2 changed, so that `surv.cox` answers at
  `iter.max` 1 as R does. SF3, SF4 and SF5 follow R and need no
  decision.
- Amended 2026-11-29 after the third review
  (`docs/rfc/reviews/RFC-0021-review-2026-11-29.md`, B1, SF1–SF2,
  N1–N10 and its four unstated assumptions), on the owner's "yes" to
  amending it with z₈₀ in criterion 6 and SF1 raised as a decision. SF1's
  departure is **D285**, **RESOLVED 2026-11-29** as recommended ("D285:
  as recommended"), its one choice as written. SF2 follows R and needs
  no decision.
- Amended 2026-11-29 after the fourth review
  (`docs/rfc/reviews/RFC-0021-review-2026-11-29-2.md`, B1–B2, SF1–SF2,
  N1–N7 and its three unstated assumptions), on the owner's "yes". No
  decision is raised. SF1 corrects how D285 describes R after a first
  step that converged, which D285 now carries as an amending note; its
  ruling stands. B1, B2 and SF2 are corrections of text and criteria.
- Amended 2026-11-29 after the fifth review
  (`docs/rfc/reviews/RFC-0021-review-2026-11-29-3.md`, "Ready": SF1–SF2,
  N1–N5 and its three unstated assumptions), on the owner's "yes". No
  decision is raised and no ruling moves. SF1 records near-constant
  series as a known difference (§S12 item 14); SF2 describes R's answer
  to a Cox fit with no events and R's order of checks (§S9). The
  assumptions are stated: the null model's keys, the order of §S5's
  E101s, and `real_mean`'s overflow branch.
- Its owner questions W1–W14 are D282, **RESOLVED 2026-11-28** as
  recommended ("D282 W1–W14: recomendations"). Its **[author]** choices
  are D283, **RESOLVED 2026-11-28** as recommended ("D283:
  recommendations"), choice 8 changed to answer `p` 1, as R does, and
  the rest as written. The draft was written against each recommended
  option and marks each dependent passage **[W*n*]**. No
  OPEN decision of the register blocks the draft: before D282 and D283
  were raised, the register held 281 entries and none OPEN, and with
  D284 ruled it held 284 and none OPEN, and with D285 ruled it holds
  285 and none OPEN.
- Depends on: RFC-0015 (the `biomath` family: operand readers, §S3's
  forms, §S11's refusals), RFC-0016 (§S1's options-MAP rules), RFC-0017
  (the frame, NONE as the missing marker, `frame.column`), RFC-0018 (the
  design MAP of `model.matrix`, its `design::check`), RFC-0019 (§S10's
  ports of `vmmin` and `optimhess`), RFC-0020 (§S1's grouped data and
  group order), RFC-0004 (effects)
- Decisions consumed: D260 (C3 A, C4 D, C5 C, C8 A), D250 (B10, B12),
  D252 (C2 C), D253 (P7), D261 (K1, as precedent), D266 (N6, as
  precedent), D275 (3A, `maxit` and `reltol` as `optim.bfgs` reads
  them), D276 (the per-host fixture, as precedent), D277 (V2 and V6, as
  precedents), D278 (choice 1, the group order), D279 (the licence of
  ports), D280 (fused multiply-adds, as precedent), D215 (the
  `forecast.*` family), D251 (A8, no crate added), D21, D36, D37, D38,
  D39, D72; **D282** (W1–W14, as recommended) and **D283** (the
  [author] choices, as recommended); **D284** (the second review's
  departures, as recommended, choice 2 changed); D216 (GPL crates
  allowed by `deny.toml`) and D152 (`deny.toml`'s allow-list), each
  behind the licence row of §Preservation analysis; **D285** (a
  singular Cox fit at `iter.max` 0 or 1, as recommended).
- Reference SHA: `reference/rust_multistackvm`
  4605832678d4792c2b8e0564b7757d5aee1539a4; `reference/Bund`
  21b40b0213a76f3f39bd6de0d2bdfdf0a53b0dca; `reference/rust_dynamic`
  ceb27c96fa10c4edb09106f3f904f22f94d63119. Bund2's own code is cited by
  file and symbol, at `development/0.59.0` 18414b8.
- R is cited as reasoning, never as a reference this RFC must match
  (D72):
  - **R 4.6.2's source**, read through the `wch/r-source` mirror at the
    tag `R-4-6-2`
    (`https://raw.githubusercontent.com/wch/r-source/tags/R-4-6-2/`).
    That is the owner's R. Paths under `src/` below are R's. The one
    port that already names another tag is RFC-0019's
    `optim/minimise.rs`, from R 4.4.2's `src/appl/optim.c` and
    `src/library/stats/src/optim.c`. Both files were compared with
    4.6.2's and differ only in includes, a `getListElement` guard and
    `bool` for `Rboolean`, so no behaviour moves (the first review,
    SF12).
  - **The `survival` package 3.8-12**, read through the `cran/survival`
    mirror at the tag `3.8-12`. It is the version the owner's R 4.6.2
    loads (`packageVersion("survival")`, run there). Paths under
    `survival/` below are that package's `R/` and `src/` files.
  - The behaviour quoted from R was run on the owner's machine.
- Supersedes: nothing. Grounds and refines research 07's Phase G (§3.3,
  §3.8, §4).

## Summary

RFC-0015 to RFC-0020 gave Bund2 univariate and multivariate statistics
over observations that are independent and fully observed. Research
07's Phase G is about the two common ways data fail that assumption:
observations ordered in time, each correlated with the last, and times
to an event that some subjects have not reached when the study ends.
This RFC adds, as words of Bund2's own:

- **Time series.** The sample autocorrelation and partial
  autocorrelation with their bands (`ts.acf`, `ts.pacf`, R's `acf` and
  `pacf`); lagged and repeated differencing (`ts.diff`, R's `diff`); the
  Box–Pierce and Ljung–Box tests (`stat.test.box`, R's `Box.test`);
  seasonal ARIMA fitted as a model with standard errors, by conditional
  sum of squares, exact likelihood or both (`ts.arima`, R's `arima`);
  and its forecasts with their standard errors (`ts.arima.predict`, R's
  `predict.Arima`).
- **Survival.** The Kaplan–Meier estimate with Greenwood's variance and
  its intervals, and the Nelson–Aalen cumulative hazard (`surv.km`,
  `survival`'s `survfit`); the log-rank test and Fleming–Harrington's
  G^ρ family, with strata (`stat.test.logrank`, `survdiff`); and Cox's
  proportional-hazards regression under Efron's or Breslow's handling of
  ties, with strata, weights and offsets (`surv.cox`, `coxph`).

**No existing word changes** in operands, effect, answer, refusals or
cost. No data representation changes, no crate is added, and no word
calls a lambda. Nine words are added, each plain and `.`, so eighteen
names (§S1), under the prefixes W1 rules.

## Motivation

- **No time-series statistic.** The time-series words Bund2 has are
  D215's `forecast.*` family. `forecast.mstl` fits an MSTL
  decomposition with a non-seasonal AutoETS trend and answers forecasts,
  an interval level and the bounds (`reference/Bund/src/stdlib/functions/forecast/mstl.rs:35-66`).
  Its period is fixed at 2 (`mstl.rs:35`, `let periods = vec![2]`), and
  it answers no coefficient, standard error or likelihood: nothing a
  researcher can test or compare. `periodic.detect` answers the series
  cut at the periods `augurs`' periodogram finds
  (`reference/Bund/src/stdlib/functions/forecast/periodic_detector.rs:19-48`),
  not a statistic. Bund2 ports both as the reference has them
  (`crates/bund2-stdlib/src/forecast.rs`, the module doc).
- **No autocorrelation and no test of it.** Research 07 §2's table lists
  ACF, PACF and Ljung–Box among what a researcher misses
  (`docs/research/07-statistical-research.md:51`). A residual check
  after any fit to ordered data needs them.
- **Differencing stops at one lag, once.** `vec.diff` answers xᵢ₊₁ − xᵢ
  (`crates/bund2-stdlib/src/biomath/vector.rs`, `diff`). A seasonal
  difference, or a second difference, is two words and an index
  calculation; research 07 §2 lists "differencing beyond `vec.diff`".
- **No ARIMA as a model.** Research 07 §3.8: "`forecast.*` forecasts
  (D215) but does not answer a fitted model a researcher can test"
  (`07-statistical-research.md:197-200`).
- **No survival analysis.** Research 07 §3.3 lists "Kaplan–Meier with
  Greenwood intervals, the log-rank test, Cox proportional hazards
  (Breslow or Efron ties)" for "clinical and ecological time-to-event
  data" (`07-statistical-research.md:129`). With censored times, every
  existing test is wrong: a censored subject's time is a lower bound,
  not an observation, and no word takes a status beside a time.

## Current behaviour

### What the reference does

- **The reference has none of these words.** Its registry, read from
  every literal `register_inline("…")` and `register_alias("…")` in
  `reference/rust_multistackvm/src` and `reference/Bund/src` (573
  names), has no name beginning `ts.`, `surv`, `acf`, `pacf`, `arima`,
  `box`, `ljung`, `kaplan`, `cox`, `logrank` or `diff`, and no `stat.`
  name but the `stat.count` and `stat.mean.*` families
  (`reference/Bund/src/stdlib/functions/statistics/count.rs:52-55`,
  `reference/Bund/src/stdlib/functions/statistics/statistics.rs:185-218`).
- **The names nearest this RFC's prefixes:**
  - `times` and `times.`, the loop words, and `time.now` and
    `time.timestamp`. No proposed name begins `time`; `ts.` does not.
  - `console.box`, which no proposed name begins with.
  - The `forecast.*` family: seven files and twenty-two names
    (`reference/Bund/src/stdlib/functions/forecast/mod.rs:4-20`; D215).
    `forecast.mstl` pulls a series by `get_data`, then an INTEGER
    horizon and a FLOAT interval level (`mstl.rs:17-34`), and fits
    `MSTLModel::new(vec![2], AutoETS::non_seasonal().into_trend_model())`
    (`mstl.rs:35-37`). The series reader drains the stack to a NODATA, and
    converts each value to FLOAT
    (`reference/Bund/src/stdlib/functions/statistics/get_data.rs:24-40`).
  W1 chooses prefixes with these in view.

### What Bund2's own family does

- **Series** are read by the family's operand readers: a LIST or a
  METRICS of finite numbers. A drained series is E115 where a LIST is
  required, a non-finite value is E101 (B12), and a non-number is E103
  (`crates/bund2-stdlib/src/biomath/operand.rs`; the codes are
  `crates/bund2-stdlib/src/biomath/refuse.rs`, `Refusal`).
- **`vec.diff`** is xᵢ₊₁ − xᵢ over one series, in four forms, an overflow
  E114 (`vector.rs`, `diff` and `four_forms!(r, "vec.diff", diff)`).
- **Grouped data** is a LIST of labels, all INTEGERs or all STRINGs (E101
  naming `groups` otherwise), whose order is INTEGERs ascending and
  STRINGs by bytes (`crates/bund2-stdlib/src/biomath/mva.rs`, `groups`;
  RFC-0020 §S1; D278 choice 1). The function names the operand `groups`
  in every E101 and reads "the labels of groups and the rows of X" in its
  E102: both texts are fixed in it.
- **Numbers are converted before they are read.** The family's readers
  convert each element first (`crate::convert::conv_value`, called by
  `operand.rs`'s `whole`), so the STRING `"3"` in a series is read as
  3.0.
- **The design MAP** that `model.matrix` answers holds `matrix`, `names`,
  `assign`, `y`, `weights`, `offset`, `dropped` and `spec`, and
  `design::check` enforces its invariants, each failure E101 naming the
  key (`crates/bund2-stdlib/src/biomath/model/design.rs`, the module doc
  and `Spec`). `spec.intercept` says whether column 1 is the
  intercept. `fit.lm` and `fit.glm` take `design opts`
  (`model/glm.rs`, `fit_glm`), and a fit answers `coef`, `se`, `t`, `p`
  and `vcov` as LISTs in the design's column order, with `names`
  (`model/lm.rs`).
- **The minimisers.** `optim/minimise.rs` holds RFC-0019's ports of
  R's `vmmin` (`bfgs`), `fmingr`'s numerical gradient (`gradient`) and
  `optimhess` (`hessian`), each over an `Objective`, a Rust closure
  `FnMut(&[f64]) -> Result<f64, Error>` (`minimise.rs`, `Objective`,
  `bfgs`, `gradient`, `hessian`). `Settings` holds `reltol`, `ndeps`
  and `maxit`; **none of them takes R's `parscale`**, which every word
  that uses them leaves at R's default of 1. `bfgs` at its cap answers
  E110, not its last parameters, and has no `maxit` 0 branch: it runs one
  pass and refuses. It does not check that its first value is finite,
  since its callers' lambdas cannot answer a non-finite one (E112). The
  call count lives in `Counted`, which wraps a lambda.
- **Complex eigenvalues.** `linalg.rs`'s `spectrum` answers every
  eigenvalue of a square MATRIX by `nalgebra`'s real Schur
  decomposition, sorted by descending modulus (`linalg.rs`, `spectrum`).
- **The χ² and normal tails.** `chisq_p` is a χ² statistic's upper tail
  (`crates/bund2-stdlib/src/biomath/infer.rs`, `chisq_p`), and
  `Family::Normal`'s `quantile` the normal quantile RFC-0016's intervals
  use (`effect.rs`, its use at the 0.975 quantile).
- **The missing marker** is NONE (D252, C2 ruled C), made and read by the
  `frame.` words, with a per-word `na` option. No `stat.` word takes a
  NONE in a series.
- **Refusals** are RFC-0015 §S11's E101 to E115 (`refuse.rs`,
  `Refusal`). E110 is an iterative method at its cap; E111 a cap on work
  the program's operands choose (`refuse.rs`, the module doc).
- **The unvaried-operand audit** lists the fixed natives that consume
  three or more operands (`crates/bund2-stdlib/src/lib.rs`, `UNVARIED`,
  `varied_of`).
- **Licences.** `bund2-stdlib`'s `license` is
  `Apache-2.0 AND GPL-3.0-or-later`, and each file holding a port of GPL
  R opens with `// SPDX-License-Identifier: GPL-2.0-or-later` and a line
  naming the source (D279; `optim/minimise.rs`, its first two lines).

### What R does, as reasoning

None of this is a reference Bund2 must match (D72). It is where the
algorithms and defaults below come from.

**Autocorrelation.**
- **`acf`** (`src/library/stats/R/acf.R:19-60`). `lag.max` defaults to
  ⌊10·log₁₀(n)⌋ for one series and is clamped to n − 1 (`:42-44`); below
  0 it stops (`:45-46`). The series is demeaned by default (`:47-48`).
  `C_acf` is `acf` (`src/library/stats/src/filter.c:144-157`), which
  calls the static `acf0` (`filter.c:110-142`). `acf0` sums the lagged
  products over pairs with no NA and divides by nu + lag, which is n when
  nothing is missing, not n − lag (`:118-124`). Correlations divide by
  the lag-0 values and are clamped to [−1, 1] (`:131-139`). A series of
  one value has correlation 1 (`:127-129`). An empty series stops, since
  `lag.max` is NA (`acf.R:43-46`).
- **`pacf`** (`acf.R:64-101`): `lag.max` defaults to ⌊10·log₁₀(n)⌋, is
  clamped to n − 1, and below 1 stops (`:72-75`). It takes the acf
  (`:88-89`) and runs Durbin–Levinson, `uni_pacf`
  (`src/library/stats/src/pacf.c:41-63`), answering lags 1 to `lag.max`.
- **The bands** are `plot.acf`'s, not `acf`'s. The white-noise band is
  ±z/√n with z = Φ⁻¹((1 + `ci`)/2), `ci` 0.95 (`acf.R:105`, `:133`). The
  `"ma"` band, for correlations only, is at lag k ≥ 1
  ±(z/√n)·√(1 + 2Σⱼ₌₁^(k−1) rⱼ²), Bartlett's (`:163`, `:183-193`).
- **`Box.test`** (`src/library/stats/R/ts-tests.R:19-49`) takes the acf
  to `lag` with `na.pass` (`:26`) and n the non-missing count (`:27`).
  Box–Pierce is n·Σrₖ² (`:33`), Ljung–Box n(n + 2)·Σrₖ²/(n − k) (`:39`),
  each on `lag − fitdf` df (`:28`). The p is `1 - pchisq(...)` (`:34`,
  `:40`), the lower tail subtracted from 1, so it loses about 10⁻¹⁶
  absolutely at every p. On R 4.6.2 with 5 df it differs from
  `pchisq(…, lower.tail = FALSE)` by 3.7·10⁻¹³ relative at a statistic of
  30, 2.1·10⁻⁸ at 50 and 5.4·10⁻⁵ at 70 (the first review, SF11).
  `method` is "Box-Pierce test" or "Box-Ljung test" (`:32`, `:38`).
  A `lag` above n − 1 is not refused: `acf` clamps its `lag.max` to
  n − 1 (`acf.R:42-44`), and `cor$acf[2:(lag+1)]` reads past the end
  (`ts-tests.R:29`), so the statistic and p are NA (on R 4.6.2,
  `Box.test(c(1, 3, 2, 5, 4), lag = 6)`).
- **`diff.default`** (`src/library/base/R/diff.R:21-39`): `lag` and
  `differences` must be integers ≥ 1 (`:24-26`), and each difference
  takes rᵢ₊ₗ − rᵢ (`:35-36`), so a series of n values answers
  n − lag·differences, or none.

**ARIMA.** `arima` is `src/library/stats/R/arima.R:19-370`, its
numerics in `src/library/stats/src/arima.c`:
- **The model.** `order` (p, d, q), `seasonal` (P, D, Q) with `period`
  defaulting to the series' frequency (`arima.R:133-134`), packed as
  `arma` = (p, q, P, Q, s, d, D) (`:135-136`). The differencing
  polynomial Δ is the product of (1 − B)ᵈ and (1 − Bˢ)ᴰ by `TSconv`'s
  convolution (`:141-145`; `arima.c:799-818`). With no differencing and
  `include.mean` true, an intercept column is a regressor (`:161-164`).
- **The methods.** `"CSS-ML"`, the default, `"ML"` and `"CSS"`
  (`:23`). CSS-ML switches to ML when the series has a missing value
  (`:165-169`). CSS conditions on ncond = d + D·s + p + P·s values
  (`:171-175`).
- **The parameters.** With `transform.pars` true (the default), the AR
  and seasonal AR parameters are optimised as atanh of partial
  autocorrelations and mapped back by `partrans`'s Durbin–Levinson
  (`arima.c:439-457`); `ARIMA_transPars` expands the seasonal
  polynomials multiplicatively (`:475-520`); `invpartrans` inverts it
  (`:525-542`); `ARIMA_Gradtrans` is its Jacobian by forward differences
  at 10⁻³ (`:558-592`). More than 100 parameters to transform stops
  (`:444`).
- **The regressors' start.** The intercept starts at the least-squares
  coefficient of the series on a column of 1s, and its `parscale` is 10
  times that coefficient's standard error (`arima.R:192-221`, the
  `parscale` at `:220`). The code differences the series first
  (`:199-208`), but the intercept exists only when d + D = 0
  (`:161-164`), so the series is not differenced. Every ARMA parameter
  starts at 0 with `parscale` 1 (`:190-191`). So every fit with
  d = D = 0 and `include.mean` true has a `parscale` other than 1. That
  `parscale` goes to `optim` before either stage (`:242-243`), so CSS
  and ML are both optimised with it.
- **No free parameter.** With nothing to estimate (`order` [ 0 1 0 ], or
  [ 0 0 0 ] with `include.mean` false), `no.optim` is true (`:181`):
  `transform.pars` is forced false (`:182`), each stage evaluates its
  objective once instead of calling `optim` (`:246-247`, `:266-267`,
  `:295-297`), and the variance is empty (`:263`, `:334`). On R 4.6.2,
  `arima(1:10, order = c(0, 1, 0))` answers σ² 1, log-likelihood
  −12.77045, AIC 27.54089, no coefficient and an empty `var.coef`.
- **A constant series with a mean** has a least-squares standard error
  that is not 0 in R but QR's rounding: `lm`'s Householder QR
  (`arima.R:209-219`) answers 2.5·10⁻¹⁶ for `rep(3, 20)` and 3.8·10⁻¹⁹
  for `rep(0.1, 20)`, with "essentially perfect fit", so `parscale`
  (`:220`) is tiny but positive, and R stops later. On R 4.6.2, under
  every `order` of [ 0 0 0 ], [ 0 0 1 ] and [ 1 0 0 ] and every method,
  `rep(3, 20)` and `rep(2.7, 37)` stop "system is exactly singular" or
  "computationally singular" from `solve`, or "non-stationary AR part
  from CSS", and `rep(0.1, 20)` stops "initial value in 'vmmin' is not
  finite" (the fourth review, B2). Which of them R reaches depends on
  the residue, but R stops on every constant series tried.
- **The objectives.** CSS minimises ½·log(σ̂²) of the conditional
  residuals (`armaCSS`, `:71-80`; `ARIMA_CSS`, `arima.c:752-797`, which
  differences first, `:766-770`). ML minimises
  ½(log(S/ν) + Σlog gᵢ/ν), from the Kalman filter's sum of squares S,
  log gains and count ν (`armafn`, `arima.R:56-69`; `ARIMA_Like`,
  `arima.c:595-748`). A step whose gain is at least 10⁴ does not count
  (`:714-718`); that is how the diffuse prior κ = 10⁶ on the
  differenced states (`arima.R:485`) is absorbed. Parameters for which
  the state-space set-up fails make `armafn` answer
  `.Machine$double.xmax`, not an error (`:61-63`).
- **The initial state covariance** is Gardner, Harvey and Phillips'
  (1980), `getQ0` (`arima.c:1000-1125`, with `inclu2`, `arima.c:822-855`),
  by default (`SSinit`, `arima.R:24`, `arima.R:30-31`); `r` above 350
  stops (`arima.c:1016`). `getQ0` allocates nrbar = np(np − 1)/2 doubles,
  np = r(r + 1)/2 (`arima.c:1009`, `:1020`), so its memory and work grow
  as r⁴.
- **CSS-ML's order of work** (`arima.R:265-339`): optimise CSS without
  a Hessian (`:266-270`); **if it converged**, its parameters start ML
  (`:271`). A CSS stage that did not converge is discarded with no
  warning, and ML starts from the default start. A non-stationary AR or
  seasonal AR part of the start then stops (`:273-278`). Under
  `transform.pars` only, the start is transformed and its MA parts
  inverted (`maInvert`, `:89-103`, `:281-292`). ML is optimised with a
  Hessian (`:295-301`). Under `transform.pars` only, the ML answer's MA
  parts are inverted, and if that changed them `optim` is run again with
  `maxit = 0` for the Hessian alone, at the inverted point
  (`:306-327`). With `transform.pars` false neither inversion runs.
- **The variance** is (H·n.used)⁻¹, transformed by the Jacobian when
  `transform.pars` (`:330-334`), or directly under CSS (`:263`).
  σ² is S/n.used under ML (`:339`) and the CSS mean square under CSS
  (`:262`). With D = 2·n.used·value + n.used + n.used·log 2π, which is
  −2ℓ, the log-likelihood is −D/2 and the AIC is D + 2(k + 1), NA under
  CSS (`:341-342`, `:365`). `value` is the last `optim`'s, so after the
  refit below it is the objective at the inverted point
  (`:320-326`).
- **Stationarity and invertibility** are decided by `polyroot`'s roots'
  moduli against 1 (`arCheck`, `:82-87`; `maInvert`, `:89-103`).
  `polyroot` is Jenkins and Traub's TOMS 419, ported in
  `src/main/complex.c:867-901` (the comment) and `R_cpolyroot`
  (`:940-1541`), called from `do_polyroot` (`:798-849`).
- **`optim`'s `parscale`.** `optim` works on p/parscale: the objective
  is evaluated at p·parscale (`src/library/stats/src/optim.c:81`), the
  numerical gradient steps the scaled p by `ndeps`, 10⁻³
  (`:131-148`; `src/library/stats/R/optim.R:35-37`), and stops on a
  non-finite difference, "non-finite finite-difference value"
  (`optim.c:148-150`). `optimhess` steps the outer coordinate by
  `ndeps`/parscale and the inner gradient by `ndeps` in the scaled
  space, and divides by the parscales (`optim.c:455-473`, its steps at
  `:459-463`; `fmingr`'s at `:136` and `:144`). `vmmin` with `maxit` ≤ 0
  evaluates f once and returns (`src/appl/optim.c:128-133`).
- **Forecasts.** `predict.Arima` adds the regressors' mean to
  `KalmanForecast` (`arima.R:403-447`; `KalmanFore`,
  `arima.c:366-436`), and the standard errors are √(Pₗ·σ²)
  (`arima.R:441`). It warns, and answers anyway, when an MA part is not
  invertible (`:427-436`). `KalmanFore` reads the model's `Z`, `a`, `P`,
  `T`, `V` and `h` (`arima.c:370-372`).

**Survival.**
- **Times that are nearly equal are made equal.** `survfit` and `coxph`
  apply `aeqSurv` by default (`timefix`, `survival/R/survfit.R:15`,
  `:71`; `survival/R/coxph.R:184`; `coxph.control`'s `timefix` TRUE,
  `survival/R/coxph.control.R:8`). `aeqSurv` sorts the distinct finite
  times and treats adjacent ones as tied when their difference is at
  most √ε, absolutely or relative to the mean |time|
  (`survival/R/aeqSurv.R:16-20`), mapping each time to the first of its
  run (`:24-27`). The mean is over the distinct finite times, not over
  subjects, and is R's two-pass `mean`. `survdiff` does the same
  (`survival/R/survdiff.R:35-37`). On R 4.6.2, the times 1, 1 + 10⁻¹⁰, 2,
  3 become 1, 1, 2, 3. But `survdiff` cannot be passed `timefix` at
  all, `TRUE` or `FALSE`: the model frame is built from the matched call
  with only `rho` removed (`survdiff.R:3-4`, `:20-21`), so a `timefix`
  given reaches `model.frame` as a variable of length 1, and R stops
  "variable lengths differ (found for '(timefix)')" (on R 4.6.2; the
  fourth review, B1, and the fifth, N3). Only the default reaches
  `:35-37`. `survfit` and `coxph` take it and answer.
- **`Surv`'s status** may be logical, or numeric 0/1, or 1/2 when its
  largest value is 2, recoded to 0/1 (`survival/R/Surv.R:58-66`). A
  negative time is accepted: on R 4.6.2 `survfit(Surv(c(-1, 2, 3),
  c(1, 1, 0)) ~ 1)$time` is −1, 2, 3.
- **Kaplan–Meier.** `survfitKM` (`survival/R/survfitKM.R:3-391`) calls
  `survfitkm` (`survival/src/survfitkm.c`) once per group
  (`survfitKM.R:182-237`) at each distinct time of the group, censoring
  times included (`:158`, `:201`). The counts at risk, of events and of
  censorings are taken backwards over the sorted times
  (`survfitkm.c:162-206`). Then, forwards, at a time with an event,
  S ← S·(n − d)/n and Greenwood's v ← v + d/(n(n − d))
  (`:246-252`), and the Nelson–Aalen H ← H + d/n with variance
  Σd/n² (`:228-234`). The object's `std.err` is √v, the standard error
  of log S (`logse`, `survfitKM.R:293`); `summary.survfit` prints S·√v
  (on `aml` at time 5, S = 0.913043, √v = 0.064349, printed 0.058753;
  run on R 4.6.2).
- **The intervals** (`survfit_confint`, `survival/R/survfit.R:338-383`)
  use z = Φ⁻¹(1 − (1 − `conf.int`)/2) (`:342`), `conf.int` 0.95 and
  `conf.type` `"log"` by default (`survfitKM.R:6-8`): log S ± z·se,
  the upper bound clipped at 1 (`survfit.R:352-360`). `"log-log"`,
  `"plain"`, `"logit"` and `"arcsin"` are `:347-381`. Where se = 0,
  `"log"`, `"log-log"` and `"logit"` answer S itself for both bounds by
  an explicit test (`:356-357`, `:364-365`, `:372-373`), and `"plain"`
  answers S by its arithmetic, S ± 0 (`:348-350`). `"arcsin"` has no such
  test: at S = 1, its half-width is 0·√(1/0), NaN, and both bounds are
  NaN (`:376-380`). So a curve's early rows, before any event, are
  bounded by 1 and 1 under four types and by NaN under `"arcsin"` (on
  R 4.6.2, `survfit(Surv(c(1, 2, 3), c(0, 1, 1)) ~ 1)` at time 1 under
  `"log-log"`, `"plain"` and `"arcsin"`). At S = 0, `"log"`,
  `"log-log"`, `"logit"` and `"arcsin"` answer NA and `"plain"` NaN, and
  where n = d at the last time Greenwood's sum is
  infinite: on `aml`'s Nonmaintained group at time 45, R answers S 0,
  `std.err` Inf in the object, NaN in the summary, and NA bounds (run on
  R 4.6.2).
- **The log-rank test.** `survdiff` (`survival/R/survdiff.R:1-108`)
  sorts by stratum, time and descending status
  (`survival/R/survdiff.fit.R:20`), and `survdiff2`
  (`survival/src/survdiff2.c:5-92`) accumulates, per stratum and death
  time, observed and expected deaths per group and the hypergeometric
  covariance, weighted by S(t−)^ρ under `rho` ≠ 0, S a left-continuous
  Kaplan–Meier of the pooled stratum (`:40-53`, `:58-88`). Under ρ ≠ 0
  the observed deaths are weighted too (`:67`). A risk set of one adds
  no variance (`:76`). Groups with no expected deaths are
  dropped; the statistic is (O − E)ᵀV⁻¹(O − E) over all groups but the
  first, on (groups with E > 0) − 1 df (`survdiff.R:88-95`), p by the
  upper tail (`:98`). On `aml`, χ² = 3.39639 on 1 df, p = 0.06534
  (run on R 4.6.2). Fewer than two groups with E > 0 is "No test,
  actually", χ² 0 (`:89`), with df still that count less 1 (`:95`): 0
  when one group has E > 0, so p is 1, and −1 when none has, so p is
  NaN. On R 4.6.2, `survdiff(Surv(c(1, 2, 5, 6), c(0, 0, 0, 0)) ~ c("b",
  "b", "a", "a"))` prints "Chisq= 0 on -1 degrees of freedom, p= NA"
  and warns "NaNs produced".
- **Cox regression.** `coxph`'s default ties are Efron's
  (`survival/R/coxph.R:6`, `:12`). `coxph.fit`
  (`survival/R/coxph.fit.R:1-162`) sorts by stratum and time (`:15-24`)
  and calls `coxfit6` (`:59-71`). `coxfit6`
  (`survival/src/coxfit6.c:1-459`) centres each covariate at its
  weighted mean and scales it by n_w/Σw|x − x̄| (`:155-180`), **except** a
  column whose every value is in `nocenter`, −1, 0 and 1 by default
  (`survival/R/coxph.R:9`; `coxph.fit.R:55-56`, `:71`), which keeps
  scale 1 and mean 0 (`coxfit6.c:160`). On R 4.6.2,
  `coxph(Surv(futime, fustat) ~ age + factor(rx), ovarian)$means` is
  56.16544231 and 0, and with `rx` numeric (1, 2) the second is 1.5.
  `coxph` always gives the terms an intercept, so a factor is coded by
  contrasts, and then drops that column (`coxph.R:367`, `:476-482`).
  Before `coxph.fit`, `coxph` stops "offsets must lead to a finite risk
  score" when an offset or its `exp` is not finite, and otherwise
  subtracts the offsets' mean (`coxph.R:486-495`). When `init` is given,
  it stops "wrong length for init argument" unless it has one entry
  per column (`coxph.R:557`), and "initial values lead to overflow or
  underflow of the exp function" if any exp(Xβ₀ − Σmⱼβ₀ⱼ + offset)
  overflows or every one is 0 (`coxph.R:554-562`). There mⱼ is
  `colMeans(X)`, the unweighted mean of each column of the design
  without its intercept, `nocenter` columns included, and the offset is
  the centred one (`:558`, after `:494`). `coxfit6`
  evaluates
  the partial log-likelihood, score and information
  (`coxfit6_iter`, `:339-459`; Breslow `:409-422`, Efron `:423-445`),
  and iterates Newton–Raphson from `init` (0 by default) with step
  halving when the log-likelihood falls or is not finite (`:271-286`),
  stopping when |1 − ℓ_old/ℓ_new| ≤ `eps` (`:253`). `coxph.control`'s
  defaults are `eps` 10⁻⁹, `toler.chol` ε^0.75 and `iter.max` 20
  (`coxph.control.R:4-7`). The Cholesky of the information
  (`survival/src/cholesky2.c:24-46`) zeroes a pivot below
  `toler`·max diagonal and answers the rank, negated when a pivot is
  below −8ε (`cholesky2.c:46`, `:58`). `coxfit6` answers that as
  `flag`, but sets `flag` −2 when it converges during step halving
  (`coxfit6.c:267`) and 1000 when it runs out of iterations (`:306`).
  So `flag` is not always a rank. R's singular rule is on the variance:
  when `flag` < k, a coefficient whose diagonal of `var` is 0 is
  singular, and is set NA when `iter.max` > 0 (`coxph.fit.R:103-104`,
  `:125`). A fit that converged after halving has `flag` −2 and no zero
  diagonal, and is answered normally. Running out of iterations warns
  (`:108-112`), and leaves `iter` at `iter.max` + 1 (21 at the default;
  run on R 4.6.2). A coefficient whose score is not finite, or whose
  next Newton step infs = |u·V| (`:106`) is large both absolutely and
  relative to it, warns that it "may be infinite" (`:113-121`): the test
  is `!is.finite(u)`, or `infs > eps` and `infs > toler.inf·|β|`,
  `toler.inf` √`eps` by default (`coxph.control.R:7`). Both warnings sit
  inside `if (maxiter > 1)` (`coxph.fit.R:107`): at `iter.max` 1, R
  neither warns nor stops. `coxfit6`'s loop then runs once, at
  init + the first Newton step (`coxfit6.c:229-232`, `:235`), with three
  outcomes:
  - **converged** on that step: `iter` 1, β the new point, its variance
    (`:253-268`). On R 4.6.2, `lung`'s age and sex started at R's own
    converged β answer `iter` 1;
  - **accepted**, the log-likelihood risen: β the new point, `iter` 2,
    `flag` 1000, the variance at β (`:278-286`, `:294-306`). On R 4.6.2,
    `lung`'s age and sex at `iter.max = 1` answer β 0.01642817,
    −0.4871106, `iter` 2, silently;
  - **rejected**, the log-likelihood fallen or not finite: β stays
    `init` and `loglik[1]` ℓ(init), and since nothing is recomputed at
    `maxiter` 1 (`:294-295`), the variance is the inverse information at
    the rejected point, not at β (`:271-277`, `:296`); `iter` 2,
    `flag` 1000. No data reaching it is known (the third review, SF2).
  At `iter.max` 0, or a log-likelihood at `init` that is not finite,
  `coxfit6` inverts the information and answers at `init`
  (`coxfit6.c:212-224`): on `lung`, β 0 and 0, `iter` 0, both
  log-likelihoods −749.9098 (run on R 4.6.2).
- **A singular design at `iter.max` 0 or 1** is marked by R in one
  outcome only. At `iter.max` 0 the NA is skipped (`coxph.fit.R:125`).
  At `iter.max` 1, a step accepted or rejected leaves `flag` 1000, and
  R's test needs `flag` < k (`:103`), so nothing is marked; a step that
  converged leaves `flag` the rank of the new point's information
  (`coxfit6.c:253-268`), below k for a singular design, so R's test
  fires and, `maxiter` 1 being above 0, sets the coefficient NA
  (`coxph.fit.R:103-104`, `:125`). Where R marks nothing it answers the
  dependent coefficient with a variance diagonal of 0, a standard error
  0, and z and p NaN in the summary. On R 4.6.2, `lung` with `age`,
  `sex` and a copy of `age` answers the copy NA at the default
  `iter.max`; 0 with variance 0 at `iter.max` 1 from 0 (`iter` 2, the
  step accepted); NA at `iter.max` 1 from the default fit's β, `init`
  0.01704533, −0.5132185 and 0 (`iter` 1, the step converged); and 0
  with variance 0 at `iter.max` 0. (The third amendment said R marks
  nothing at `iter.max` 1 at all; the fourth review, SF1, found the
  converged case.)
- **Separation has three outcomes in R**, by the times (n = 10, status
  equal to x, so the events are where x = 1, run on R 4.6.2): times 1 to
  10 with x alternating 1, 0 runs out of iterations (`iter` 21, β
  21.20289); times 1 to 10 with x five 1s then five 0s converges "before
  variable 1; coefficient may be infinite" (`iter` 20, β 22.22905);
  times 10 down to 1 with the same x leaves only x = 1 at every risk
  set, an information of 0, and the coefficient NA (`iter` 1). R also
  warns that "a variable appears on both the left and right sides of
  the formula", which is harmless here. With every status 1 the same
  data give other outcomes: the alternating case converges at `iter` 3
  (β 0.4038969), and the reversed case is "may be infinite" (the second
  review, B1).
- **What a Cox fit reports.** `summary.coxph`
  (`survival/R/summary.coxph.R:1-75`): β, exp β, se, z and the two-sided
  p by χ²₁ (`:18-23`); exp(β ± z·se) at `conf.int` 0.95 (`:32-40`); the
  likelihood-ratio test −2(ℓ(init) − ℓ̂) on k df (`:42-46`), the score
  test at β = `init` (`:47-49`; `coxfit6.c:195-204`) and the Wald test
  (β − init)ᵀV⁻¹(β − init), βᵀV⁻¹β when no `init` is given
  (`coxph.R:657-666`, the difference at `:661-663`), which the summary
  prints rounded to two places (`summary.coxph.R:53`). All three are
  relative to `init`. On
  `lung`, age and sex under Efron: β = 0.0170453, −0.513219; se =
  0.00922327, 0.167458; ℓ = −749.910, −742.848; 3 iterations; Wald
  13.4732 (run on R 4.6.2).

**Licences.**
- **R** is GPL-2-or-later (`src/library/stats/src/arima.c:1-18`, its
  header).
- **`survival`** is "LGPL (>= 2)" (its `DESCRIPTION`, and
  `packageDescription("survival")$License` on R 4.6.2). Its C files
  carry no notice of their own (`survival/src/survfitkm.c:1-28`,
  `coxfit6.c:1-50`).
- **The LGPL version 2** says, in its section 3: "You may opt to apply
  the terms of the ordinary GNU General Public License instead of this
  License to a given copy of the Library. To do this, you must alter all
  the notices that refer to this License, so that they refer to the
  ordinary GNU General Public License, version 2, instead of to this
  License. (If a newer version than version 2 of the ordinary GNU
  General Public License has appeared, then you can specify that version
  instead if you wish.) Do not make any other change in these notices.
  Once this change is made in a given copy, it is irreversible for that
  copy, so the ordinary GNU General Public License applies to all
  subsequent copies and derivative works made from that copy." (R's own
  copy, `share/licenses/LGPL-2:198-210` under `R.home()` on the owner's
  R; the same section 3 in `share/licenses/LGPL-2.1:211-222`).
- **The data sets** the fixtures take are `survival`'s (`aml`, `lung`,
  `ovarian`, LGPL ≥ 2) and R's `datasets` (`lh`, `USAccDeaths`,
  `LakeHuron`, part of R, GPL-2-or-later). W14 rules on code; a committed
  fixture holding their values carries a header naming its source and
  licence, beside the R version that RFC-0020's `lda_r.txt` already
  names on its first line.

## Design

### S1. Shape

- **Bund2's own (D72)**, in the default build, adding no crate (D251
  A8, as a default), under the prefixes W1 rules. **W1's recommended
  option A** is used throughout this draft:
  - `ts.` for the words whose operand is a series read as ordered in
    time, and for the ARIMA fit, a new kind of thing (D260 C5's test is
    the operand): `ts.acf`, `ts.pacf`, `ts.diff`, `ts.arima`,
    `ts.arima.predict`. No reference name begins `ts.`;
  - `surv.` for the survival estimates, whose operand is a time with a
    status: `surv.km`, `surv.cox`;
  - `stat.test.` for the two tests, as RFC-0016 to RFC-0020 extended it:
    `stat.test.box`, `stat.test.logrank`.
- **Additive, strictly.** No existing word changes; §Preservation
  analysis lists what could.
- **Refusals** are RFC-0015 §S11's codes; no new code and no new text.
  B12 holds: no word answers NaN or ±∞ from finite operands. Where R
  stops, Bund2 refuses with the matching code. **Where R only warns about
  a failure, Bund2 refuses too [W10]**, as RFC-0019 (N6) and RFC-0020
  (V6) did: an optimiser or Newton iteration at its cap is E110 (except
  `surv.cox` at `iter.max` 1, which R answers by design, §S9), and a
  Cox coefficient R says "may be infinite" is E101. A work cap reached
  is E111 before the work (D39). Every E101 is `Refusal::Domain`,
  `<operand> is outside <word>'s domain: <value>`.
- **No lambdas.** No word calls one, so every word is fixed or opaque only
  by its operands, and the re-entry audits are untouched (§S11). ARIMA
  minimises a Rust closure through `minimise.rs`'s functions, as
  `fit.mle` minimises a closure around its lambda, without one.
- **Forms** follow RFC-0015 §S3 (B10). Every word is a consumer, plain
  and `.`.
- **Options MAPs** follow RFC-0016 §S1. Keys are STRINGs. An unknown key,
  a key the word does not take, or a value of the wrong type or range is
  E101 naming the key. NONE as a value is a value of the wrong type.
  Every word takes an options MAP, `{}` for the defaults. A key a word
  takes is checked whenever it is given, even where its value is not
  read (`ts.arima`'s `include.mean` under differencing, `period` with no
  seasonal part).
- **Method and type strings are lower-case** **[author]**: `"css-ml"`,
  `"box-pierce"`, `"ljung-box"`, `"efron"`, where R writes `"CSS-ML"`
  and `"Box-Pierce"`; the `method` strings a word answers are R's.
- **Series** (`ts.acf`, `ts.pacf`, `ts.diff`, `stat.test.box`,
  `ts.arima`) are read as the family's one-series words read them, a
  LIST or a METRICS. A non-finite value is E101 and a NONE is E103
  **[W11]**: no word here takes a missing value. An element is converted
  as the family's readers convert it, so a numeric STRING is read as its
  number (`whole`). R's `acf` and
  `Box.test` take NAs pairwise (`filter.c:120`, `ts-tests.R:26-27`), and
  `arima` skips them in the Kalman filter (`arima.c:700`, `:725-729`).
- **Survival data [W2]** is two LISTs of equal length, `time` and
  `status`:
  - each time a finite number, read as the family's readers read a
    series: a non-finite value E101 and a NONE E103, both naming `time`.
    A negative time is accepted, as R accepts one (§What R does);
  - each status INTEGER 0 (censored) or 1 (an event), or a BOOLEAN,
    false censored and true an event, else E101 naming `status`
    **[author]**. R's `Surv` also takes 1 and 2 for censored and dead
    (`Surv.R:58-66`); Bund2 does not guess a coding;
  - a length other than `time`'s is E102;
  - a frame reaches them through `frame.column`, after `frame.complete`
    if any of the columns used has a missing cell.
- **Groups and strata** are LISTs of labels, one per subject, read by
  RFC-0020's `groups` (`mva.rs`): all INTEGERs or all STRINGs, ordered
  INTEGERs ascending and STRINGs by bytes (D278 choice 1). A length other
  than `time`'s is E102. `groups` gains two parameters, the operand's
  name and the phrase its E102 compares against, so that a bad `strata`
  is refused naming `strata` and against "the times"; RFC-0020's callers
  pass today's `"groups"` and "the rows of X", so their texts and tests
  are unchanged (§S11).
- **Near ties [W5].** Before any survival word reads its times, they are
  mapped as `aeqSurv` maps them (`aeqSurv.R:16-27`): adjacent distinct
  times whose difference is at most √ε, or at most √ε of the mean |time|,
  become the first of their run. The mean is over the distinct finite
  times, by R's `real_mean`: the sum divided by n, then the mean of the
  residuals added (`src/main/summary.c:479-506`, the branch for a finite
  sum), in `LDOUBLE`. When the sum is not finite, `real_mean` sums
  xᵢ/n instead and adds no correction (`:491-499`, `:500`); the helper
  ports that branch too, so times or a series whose sum overflows get
  R's mean. `aeqSurv`'s `mean` reaches it through
  `mean.default`'s `.Internal(mean(x))`
  (`src/library/base/R/mean.R:21-42`, the call at `:41`) and
  `do_summary`'s mean branch (`summary.c:547-552`). `LDOUBLE` is a plain
  double on the owner's R 4.6.2, where the fixtures are made:
  `.Machine$sizeof.longdouble` is 8 and `capabilities("long.double")`
  FALSE (run there). The `timefix` option, `true` by default, turns the
  mapping off.
- **What R answers NA [W6].** Where R answers NA, NaN or Inf in a
  survival curve's standard error or bound (S = 0, or n = d at a time,
  so that Greenwood's sum is infinite), the cell is NONE, RFC-0017's
  missing marker. A bound where se = 0 is what R answers: S itself under
  `"log"`, `"log-log"`, `"logit"` and `"plain"`, and NONE under
  `"arcsin"` at S = 1, where R answers NaN (§What R does). No word
  answers NaN or ±∞ (B12), and no row is dropped, so every LIST of a
  curve keeps one cell per time.
- **Coefficients are LISTs with `names`**, as RFC-0018's fits answer them
  (`model/lm.rs`), since a MAP's keys sort and the order of `ar1`, `ma1`,
  `intercept` matters.
- **Names.** §S2 to §S9 list every name. Each word has its `.` form.

### S2. Autocorrelation: `ts.acf`, `ts.pacf`

- **`ts.acf`** (`x opts -- MAP`) is R's `acf` for one series, `acf0`'s
  arithmetic (`filter.c:110-142`). An empty series is E101 naming `x`, as
  R stops (`acf.R:43-46`):
  - `lag.max`: an INTEGER ≥ 0, default ⌊10·log₁₀ n⌋, clamped to n − 1
    (`acf.R:42-44`);
  - `type`: `"correlation"` (default) or `"covariance"`;
  - `demean`: a BOOLEAN, default true;
  - `ci`: a number in (0, 1), default 0.95, for the bands.
  - It answers `acf`, the LIST of lags 0 to `lag.max`; `lag.max`; `n`;
    and for correlations `band`, z/√n, and `band.ma`, the LIST of
    Bartlett's half-widths at lags 1 to `lag.max` (`acf.R:163`,
    `:183-193`) **[author]**. R puts the bands in `plot.acf`, not in
    `acf`'s answer; a program that prints a correlogram needs them.
  - Each sum is over all n − k products divided by n (`filter.c:118-124`,
    no NA). A series of one value answers `acf` [1] (`:127-129`); that
    test comes first, as in `acf0` (`:127-129` before `:131-139`), so a
    single value, whose demeaned lag-0 covariance is 0, is not refused.
    A longer series whose lag-0 covariance is 0 under correlations is
    E101 naming `x` **[author]**, where R divides by 0 and answers NaN.
- **`ts.pacf`** (`x opts -- MAP`) is R's `pacf.default` for one series:
  `lag.max` an INTEGER ≥ 1 by the same default and clamp (E101 below 1,
  `acf.R:75`), the series demeaned (`:87`), then `uni_pacf`'s
  Durbin–Levinson over the correlations (`pacf.c:41-63`), ported line for
  line. It answers `pacf`, the LIST of lags 1 to `lag.max`; `lag.max`;
  `n`; and `band`. A constant series is E101 naming `x`, as under
  `ts.acf`, where R answers NaN at every lag. A denominator b of 0 in the
  recursion (a partial correlation of ±1 at an earlier lag) is E101
  naming `x` **[author]**, where R answers ±∞ or NaN. A series of fewer
  than two values is E101.

### S3. Differencing: `ts.diff`

`ts.diff` (`x opts -- LIST`) is `diff.default` (`diff.R:21-39`): `lag`
and `differences` INTEGERs ≥ 1, default 1, else E101 naming the key
(`:24-26`). Each pass answers rᵢ₊ₗ − rᵢ. A series no longer than
lag·differences answers the empty LIST, as R answers `numeric(0)`
(`:36`, `length<-` to max(n − lag, 0)). An element that overflows is
E114, as `vec.diff`'s. The answer is a LIST of FLOATs, as `vec.diff`'s
is (`[ 1 4 9 ] vec.diff` answers `[ 3.0 5.0 ]`). With `{}`, `ts.diff`
answers what `vec.diff` answers on a LIST or a METRICS; it has no
drained-stack or keeping form. `vec.diff` is unchanged.

### S4. The portmanteau tests: `stat.test.box`

`stat.test.box` (`x opts -- MAP`) is `Box.test` (`ts-tests.R:19-49`):
- `lag`: an INTEGER ≥ 1, default 1, at most n − 1: above it is E101
  naming `lag` **[author]** (D284 choice 3), where R answers NA for the
  statistic and p (§What R does);
- `type`: `"box-pierce"` (default, as R's) or `"ljung-box"`;
- `fitdf`: an INTEGER ≥ 0, default 0, the parameters a model fitted
  before the test; `lag` − `fitdf` < 1 is E101 naming `fitdf`
  **[author]**, where R computes a p on 0 or negative df.
- The correlations are §S2's at lags 1 to `lag` (`:26`, `:29`). Q is
  n·Σrₖ² or n(n + 2)·Σrₖ²/(n − k) (`:33`, `:39`). It answers
  `statistic`, `df` (`lag − fitdf`), `p` and `method` ("Box-Pierce test"
  or "Box-Ljung test", R's strings), as RFC-0015's tests answer.
- **`p` is the upper tail by `chisq_p`** **[author]**, where R computes
  `1 - pchisq(...)` (`:34`, `:40`). The two differ by about 10⁻¹⁶
  absolutely at every p, so relatively more as p falls (§What R does),
  and R answers 0 once the lower tail rounds to 1. Criterion 4 compares
  with R's p within the absolute tolerance for that reason.

### S5. ARIMA: `ts.arima` [W7] [W8] [W9]

`ts.arima` (`x opts -- MAP`) is R's `arima` for a series with no
regressor but the mean, ported from `arima.R` and `arima.c` line for line
where its answer depends on them:
- **Options [W7]:**
  - `order`: a LIST of three INTEGERs ≥ 0, (p, d, q), default
    [ 0 0 0 ];
  - `seasonal`: a LIST of three INTEGERs ≥ 0, (P, D, Q), default
    [ 0 0 0 ];
  - `period`: an INTEGER ≥ 1, required when `seasonal` is not all 0,
    E101 naming `period` when absent; with `seasonal` all 0 it is not
    read. Bund2 has no time-series object to carry R's frequency
    (`arima.R:133-134`);
  - `include.mean`: a BOOLEAN, default true; read only when d + D = 0
    (`:161-164`);
  - `method`: `"css-ml"` (default), `"ml"` or `"css"` (`:23`);
  - `transform.pars`: a BOOLEAN, default true (`:22`);
  - `kappa`: a positive number, default 10⁶, the diffuse prior's
    variance (`:26`, `:485`);
  - `maxit` and `reltol`: the optimiser's, `optim`'s defaults 100 and √ε
    (`optim.R:35-37`), each as RFC-0019's `optim.bfgs` reads it
    (D275 3A).
  - R's `xreg`, `fixed`, `init`, `n.cond`, `SSinit`, `optim.method` and
    the rest of `optim.control` are not keys [W7]: §Alternatives.
- **The work, in R's order** (`arima.R:135-370`): Δ by `TSconv`
  (`arima.c:799-818`); the intercept's start and `parscale` from the
  least squares of the series on a column of 1s, undifferenced since an
  intercept exists only when d + D = 0 (`arima.R:161-164`,
  `:192-221`); CSS, ML or CSS then ML, as §What R does lists;
  `partrans`, `ARIMA_transPars`, `invpartrans` and `ARIMA_Gradtrans`
  (`arima.c:439-592`); `ARIMA_CSS` (`arima.c:752-797`); `ARIMA_Like`
  (`arima.c:595-748`) with the gain rule at 10⁴ (`arima.c:714`);
  `inclu2` and `getQ0` (`arima.c:822-855`, `arima.c:1000-1125`);
  `makeARIMA` (`arima.R:450-488`); `maInvert` (`arima.R:89-103`) and the
  refit for the Hessian (`arima.R:318-327`).
- **No free parameter.** When the model has nothing to estimate
  (`order` [ 0 1 0 ], or [ 0 0 0 ] with `include.mean` false), the port
  takes R's `no.optim` path (`arima.R:181-182`): `transform.pars` is
  treated as false, no optimiser is called, each stage evaluates its
  objective once (`:246-247`, `:266-267`, `:295-297`), and `coef`,
  `names`, `se` and `vcov` are empty LISTs (`:263`, `:334`). `loglik`,
  `aic` and `sigma2` come from that one evaluation. `bfgs` and
  `hessian` are never called with no parameter. Criterion 5's (i)
  checks it.
- **The intercept's least squares.** With a column of 1s and no
  regressor, the least-squares coefficient is the mean of the series and
  its standard error s/√n, s the residuals' standard deviation on n − 1
  degrees of freedom. The port computes them in that closed form, the
  mean by §S1's two-pass helper (§S12 item 12), where R's `lm` reaches
  them by a Householder QR (`arima.R:209-219`). The two differ in the
  last places, so the start and `parscale` (`:218-220`) do too, which
  the tolerance of criterion 5 covers where the series' spread is large
  against its rounding, as in every criterion's fit; on a series within
  about 10⁻¹² of constant, neither R's answer nor the port's is more
  than rounding, and they are not compared (§S12 item 14).
- **A constant series with a mean**, every value equal while the model
  has an intercept, is E101 naming `x`, checked before the start is
  computed. R stops on every such series tried, in `solve`, in CSS's
  stationarity check or at `vmmin`'s first value, which of them
  depending on QR's residue (§What R does), so this refuses where R
  stops, and the port's own arithmetic does not decide it.
- **A `parscale` that is not positive or not finite** is E101 naming
  `x`, checked before any division by it. A series of one value is
  constant and refused by the check above first. Past it, s is 0 or not
  finite only when the residuals' squares underflow or overflow: for
  c(1, −1, 2, −2, 3, −3, 1, −1)·10¹⁵⁴, s/√n is ∞, as R's QR's is, and R
  stops "initial value in 'vmmin' is not finite" (on R 4.6.2; the fifth
  review, N1), so this refuses where R stops. Criterion 10 uses that
  series.
- **The order of §S5's E101s naming `x`**, which decides the value
  shown: after §S1's operands and options, n.used ≤ 0, more parameters
  than n.used, a constant series with a mean, a `parscale` that is not
  positive or not finite, then a non-finite objective at a stage's
  start **[author]**. R computes `parscale` (`arima.R:220`) before its
  n.used test (`:222`), but each is a stop in R and a refusal here, so
  the order changes only which value the text shows. A series of one
  value at [ 0 0 1 ] is refused as more parameters than n.used.
- **CSS-ML's first stage at its cap** is discarded, as R discards it
  (`arima.R:269-271`): ML starts from the default start, and nothing is
  refused or flagged for it. The ML stage at its cap is E110 (W10). So
  that the port can tell one from the other, `minimise.rs` gains a
  `bfgs` variant that answers the outcome as a value, converged with its
  parameters or at the cap; `bfgs` itself calls it and refuses at the cap
  as today, so `optim.bfgs` and `fit.mle` are unchanged (§S11).
- **The optimiser [W8]** is RFC-0019's `bfgs`, `gradient` and `hessian`
  (`minimise.rs`), as R's `arima` calls `optim(..., method = "BFGS")`
  (`arima.R:249`, `:269`, `:299`). `parscale` is added as R applies it
  (`optim.c:81`, `:131-148`, `:455-473`): the minimisers see p/parscale
  through the closure, for both stages (`arima.R:242-243`). The
  Hessian is not reachable that way: `optimhess` steps the outer
  coordinate by `ndeps`/parscale and the inner gradient by `ndeps`
  (`optim.c:459-463`), so `hessian` gains a `parscale` parameter and
  takes R's two steps. With every parscale 1 the arithmetic is the
  existing functions' exactly, so `optim.bfgs`, `optim.hessian` and
  `fit.mle` are unchanged (§Preservation analysis).
- **The refit** is R's `optim(…, maxit = 0, hessian = TRUE)` at the
  inverted point (`arima.R:318-327`), which `vmmin` answers by one
  evaluation (`src/appl/optim.c:128-133`). The port calls `hessian`
  directly at that point and evaluates the objective once; `bfgs` gains
  no `maxit` 0 branch, and D275 3A's `maxit` ≥ 1 is untouched. It runs
  only when `transform.pars` is true and inverting the ML answer's MA
  parts changed them. The objective's value there replaces the ML
  stage's, and `loglik` and `aic` are computed from it, as R computes
  them from the refit's `res$value` (`arima.R:320-326`, `:341-342`).
- **One `maxit` for both stages.** R passes one `optim.control` to the
  CSS and the ML stage (`arima.R:269-270`, `:299-300`), so a program's
  `maxit` caps both, and so does the port's.
- **The variance under `transform.pars`** is the inverse Hessian of the
  objective in the transformed space, mapped back by `ARIMA_Gradtrans`'s
  forward differences at 10⁻³ (`arima.c:558-592`; `arima.R:330-332`).
  Both are ported; criterion 5's tolerance on `se` rests on both.
- **A non-finite objective.** The closure answers what R's would: −∞
  from the log of a σ² of 0, NaN from 0/0 where ν = 0 in `armafn`
  (`arima.R:67`). A non-finite value at the start is E101 naming `x`,
  as `vmmin` stops, "initial value in 'vmmin' is not finite"
  (`src/appl/optim.c:147`). The check lives in `ts.arima`, which
  evaluates the objective at the start of each stage before calling the
  optimiser, so `bfgs` is not changed for it and needs no operand's
  name. A difference quotient that is not finite is E114, `gradient`'s
  existing refusal, where R stops "non-finite finite-difference value"
  (`optim.c:148-150`).
- **Calls are counted** against RFC-0019's `CALL_CAP` of 10⁷ by a
  counter in the closure of its own; `Counted`, which wraps a lambda, is
  not used or changed.
- **Bad parameters.** Where R's `armafn` answers
  `.Machine$double.xmax` for parameters whose set-up fails
  (`arima.R:61-63`), the closure answers f64::MAX, so the line search
  backs off as R's does. It is not a refusal. Where such a value enters
  a difference quotient, the quotient overflows, and that is
  `gradient`'s E114, as R stops on it (`optim.c:148-150`). The branch is
  kept for fidelity, but no case is known to reach it in the port:
  under the Gardner start the set-up fails only where `getQ0` errors,
  and `getQ0`'s one error is r above 350 (`arima.c:1016`), which §S10's
  cap of 50 excludes. It has a unit test of the closure, not a
  criterion.
- **Roots [W9].** `arCheck` and `maInvert` take a polynomial's roots
  from `linalg.rs`'s `spectrum` over the companion matrix, not from a
  port of R's `polyroot` (TOMS 419, `complex.c:940-1541`). Trailing zero
  coefficients are trimmed first, as R trims them (`arima.R:84`,
  `:93`), so the leading coefficient is never 0. The companion matrix of
  1 − φ₁z − … − φ_p z^p has as eigenvalues the reciprocals of its roots,
  so R's test |root| > 1 is |λ| < 1, and `maInvert`'s |root| < 1 is
  |λ| > 1. `arCheck` reads only the moduli. For one MA coefficient,
  q₀ = 1, `maInvert` answers 1/θ₁ directly (`arima.R:98`), and the port
  keeps that branch, so it is exact. For q₀ ≥ 2 it rebuilds the
  polynomial from the inverted roots (`:99-102`), so the coefficients
  can differ from R's in the last places. Criterion 5's (f) goes through
  the exact branch. `spectrum`'s own
  refusals reach `ts.arima`: its Schur decomposition at its cap is E110
  and a non-finite eigenvalue E114 (`linalg.rs`, `spectrum`).
  Criterion 5's cases (e) and (f) check a start and an answer that
  `maInvert` changes.
- **The answer** (`arima.R:364-369`):
  - `coef`, `names` (`ar1`…, `ma1`…, `sar1`…, `sma1`…, then `intercept`,
    R's names, `:343-349`), `se` (√diag of the variance) and `vcov`
    (the variance, a LIST of LISTs as RFC-0018's `vcov`);
  - `sigma2`, `loglik`, and `aic` except under `"css"`, where R answers
    NA and the key is absent **[author]**;
  - `residuals` (`ARIMA_Like`'s standardised innovations,
    `arima.c:719`, or CSS's under `"css"`), a LIST of n;
  - `nobs` (n.used), `n.cond`, `method`, `order`, `seasonal`,
    `period`;
  - `model`: a MAP of `phi`, `theta`, `delta`, `Z`, `a`, `P`, `T`, `V`,
    `h` and `Pn`, the filter's state after the series (`makeARIMA`'s list,
    updated by `arimaSS`, `arima.R:49-53`; built and filtered at
    `:336-338` under ML and CSS-ML, and at `:257-259` under `"css"`),
    which `ts.arima.predict` reads; and the `"mean"`, the intercept or 0.
- **Refusals:**
  - an `order` or `seasonal` that is not three INTEGERs ≥ 0 is E101
    naming the key (`arima.R:117-131`);
  - n.used ≤ 0 is E101 naming `x` (`:222`), and more parameters than
    n.used is E101 too **[author]**;
  - a non-stationary AR or seasonal AR part from CSS is E101 naming
    `x`, where R stops (`:273-278`);
  - R's own limits, more than 100 AR or seasonal AR parameters to
    transform (`arima.c:444`) and r above 350 (`:1016`), cannot be
    reached: §S10's r ≤ 50 bounds p + s·P by 50 first, so they are not
    refusals of their own and no criterion tests them;
  - `optim` at `maxit` is E110 [W10], where R warns "possible
    convergence problem" (`arima.R:251-253`, `:302-304`);
  - a Hessian that `solve` cannot invert is E106 (`:263`, `:332-334`),
    where R stops. R's `solve.default` stops when LAPACK's LU finds an
    exact zero pivot, "system is exactly singular", or when the 1-norm
    reciprocal condition number is below its `tol`, ε by default,
    "system is computationally singular" (`src/library/base/R/solve.R:36-37`;
    `La_solve`, `src/modules/lapack/Lapack.c:1192`, `:1256`,
    `:1262-1272`). The port refuses on the same two tests, the
    reciprocal condition number computed from the matrix and its
    inverse, where LAPACK's `dgecon` estimates it; near the threshold the
    two can decide differently (§S12);
  - a variance with a diagonal entry that is not positive is E106,
    `Refusal::NotPositiveDefinite` as `fit.mle` refuses one, where R
    answers it and its square root, the standard error, is NaN
    **[author]**. The variant's text is "the Hessian of -loglik at par is
    not positive definite: pivot {pivot} is {value}" (`refuse.rs`,
    `text`). Its claim holds for a negative entry, since a variance
    (Hn)⁻¹ or Aᵀ(Hn)⁻¹A has a negative diagonal only if H is not
    positive definite, and the objective is −ℓ/n.used plus a constant.
    It does not hold for every 0: under `transform.pars`, A's entry is
    (tanh(x + 10⁻³) − tanh(x))/10⁻³ (`arima.c:569-577`), exactly 0
    whenever the two tanh round to the same double, which happens for
    some raw x from about 15.6 and for every x from about 19.06, so the
    diagonal is 0 with H positive definite (the fourth review, N6; the
    fifth, N2). R reaches it: `arima(rep(3, 20), order = c(1, 0, 0),
    include.mean = FALSE, method = "ML")` answers ar1
    0.999999999999997, `code` 0 and `var.coef` exactly 0 (on R 4.6.2).
    That 0 is refused E106 with the same text all the same
    **[author]**, as D283 choice 15 rules for every entry that is not
    positive, and the text is then inexact: the fit is at the edge of
    stationarity, where no standard error exists. Here `pivot` is the
    variance's diagonal index, numbered as `fit.mle` numbers its pivot,
    and `value` the entry: not a Cholesky pivot. No text is added
    (§S1);
  - `spectrum`'s E110 and E114, and the E114 of a non-finite difference
    quotient, as above;
  - a σ² that is not positive, or a log-likelihood that is not finite,
    is E101 naming `x` **[author]**;
  - a non-finite objective at a stage's start, a constant series with a
    mean, and a `parscale` that is not positive or not finite, are E101
    naming `x`, as above.

### S6. ARIMA forecasts: `ts.arima.predict`

`ts.arima.predict` (`fit opts -- MAP`) is `predict.Arima`
(`arima.R:403-447`) over `ts.arima`'s answer:
- `n.ahead`: an INTEGER ≥ 1, default 1 (`:404`), at most 10⁶ (E111,
  §S10);
- it runs `KalmanFore` (`arima.c:366-436`) from the answer's `model` and
  answers `pred`, the forecasts plus the mean (`arima.R:438`), and `se`,
  √(Pₗ·σ²) (`:441`);
- an MA or seasonal MA part that is not invertible is answered, with
  `invertible` false, where R warns and answers (`:427-436`)
  **[author]**. A `"css"` fit can be one, and so can any fit with
  `transform.pars` false, since both of R's inversions run only under
  `transform.pars` (`arima.R:281-292`, `:306-327`). A fit that is
  answered is not a failure, so W10 does not refuse it;
- the fit is checked before use: a MAP without the keys `ts.arima`
  answers, or whose `model` matrices and `Z` disagree in shape, is E101
  naming `fit`, as `design::check` checks a design.

### S7. Kaplan–Meier: `surv.km` [W2] [W5] [W6]

`surv.km` (`time status opts -- MAP`) is `survfitKM` for right-censored,
unweighted data, `survfitkm.c`'s counting and estimate loops ported line
for line (`:162-206`, `:215-257`):
- **Options:**
  - `groups`: a LIST of labels (§S1), one curve per group in the groups'
    order;
  - `conf.int`: a number in (0, 1), default 0.95;
  - `conf.type`: `"log"` (default), `"log-log"`, `"plain"`, `"logit"`,
    `"arcsin"` or `"none"` (`survfitKM.R:7-8`; `survfit.R:347-381`);
  - `timefix`: a BOOLEAN, default true (§S1).
  - R's `conf.lower` other than `"usual"`, weights, `start.time`,
    counting-process data and the robust variance are not keys
    **[author]** [W12].
- **The answer**: `levels`, the groups' labels in order (the empty LIST
  without `groups`), and `curves`, a LIST of MAPs, one per group
  **[author]**, each holding LISTs over the group's distinct times,
  censoring times included (`survfitKM.R:158`, `:201`):
  - `time`, `n.risk`, `n.event`, `n.censor`;
  - `surv`, S;
  - `se.log`, √v, the object's `std.err` (`survfitKM.R:293`), and `se`,
    S·√v, the standard error `summary.survfit` prints **[author]**;
  - `lower` and `upper`, by `survfit_confint` (`survfit.R:338-383`),
    absent under `"none"`;
  - `cumhaz` and `se.cumhaz`, Nelson–Aalen (`survfitkm.c:228-234`);
  - `n`, the group's subjects.
- **Where R answers NA, NaN or Inf [W6]**, the cell is NONE: `se.log`
  and `se` where n = d at a time (Greenwood's sum infinite), and both
  bounds where S = 0, under every `conf.type` (NA under `"log"`,
  `"log-log"`, `"logit"` and `"arcsin"`, NaN under `"plain"`). A row
  with se = 0, before any event, answers S itself for both bounds under
  `"log"`, `"log-log"` and `"logit"`, by R's explicit test
  (`survfit.R:356-357`, `:364-365`, `:372-373`), and under `"plain"`, by
  its arithmetic (`:348-350`). Under `"arcsin"` both bounds of such a
  row are NONE, where R answers NaN (`:376-380`).
- **The scale of the lower bound.** `survfitKM` passes `std.low`, which
  under `"usual"` is `std.err` itself (`survfitKM.R:310-317`), so
  `survfit_confint`'s `scale` is 1 (`survfit.R:343-344`), except where
  both are infinite, at n = d, where it is NaN; that row is NONE under
  W6 already. The port takes `scale` as 1.
- **Refusals:** no subjects is E101 naming `time`; §S1's operand
  refusals.

### S8. The log-rank test: `stat.test.logrank` [W2] [W5]

`stat.test.logrank` (`time status groups opts -- MAP`) is `survdiff`'s
k-sample test (`survdiff.R:63-100`), `survdiff.fit`'s sort
(`survdiff.fit.R:20-21`) and `survdiff2` ported line for line
(`survdiff2.c:5-92`):
- **Options:** `rho`, a finite number, default 0, Fleming and
  Harrington's G^ρ weight S(t−)^ρ (`survdiff2.c:40-53`, `:60`), which
  weights the observed deaths as well as the expected (`:67`, `:74`);
  `strata`, a LIST of labels (§S1); `timefix` (§S1). `timefix` false
  does what R's `survdiff` declares and cannot do (§What R does): the
  times are compared exactly, as W5 ruled for every survival word.
  R's stop there is a fault of its argument handling, not a refusal of
  the data, so §S1's "where R stops, Bund2 refuses" does not apply.
  Since the test depends on the times only through their order, its R
  reference is the same data with the near tie moved apart, as
  criterion 8 states.
- **The statistic** drops groups with no expected deaths and solves for
  all groups but the first (`survdiff.R:88-95`), on (groups with E > 0)
  − 1 df. Exactly one such group answers `statistic` 0, as R answers
  "No test, actually" (`:89`), with `df` 0 and `p` 1, as R answers it
  (`pchisq(0, 0, lower.tail = FALSE)`, `:98`) **[author]** (D283 choice
  8, as ruled). No such group, which is no event in the data, answers
  the same, `statistic` 0, `df` 0 and `p` 1 **[author]** (D284 choice
  1), where R answers `df` −1 and p NaN (`:95`, §What R does).
  A singular V is E106, where R's `solve` stops.
- **The answer:** `statistic`, `df`, `p` (upper tail, `:98`), `method`
  ("Log-rank test" at ρ = 0, else "Fleming-Harrington G^rho test"
  **[author]**); `levels`; `n`, `observed` and `expected` per group,
  each weighted under ρ ≠ 0 and summed over strata (`survdiff.R:80-87`);
  `var`, the covariance MATRIX.
- **Refusals:** one group is E101 naming `groups` (`survdiff.fit.R:11`).

### S9. Cox regression: `surv.cox` [W3] [W4] [W5] [W10]

`surv.cox` (`design status opts -- fit`) is `coxph` for right-censored
data, `coxph.fit`'s sort and `coxfit6` ported line for line
(`coxph.fit.R:1-162`; `coxfit6.c:1-459`, with `cholesky2`, `chsolve2`
and `chinv2`):
- **The design [W3]** is `model.matrix`'s MAP, checked by
  `design::check`. Its `y` is the time; its intercept column is
  dropped, as `coxph` drops it (`coxph.R:476-482`); its `weights` and
  `offset` are `coxfit6`'s (`coxph.fit.R:63-71`). Below, k is the
  number of coefficients, the design's columns less the intercept. A
  design whose only column is the intercept is the null model, answered
  with `loglik` and no coefficient (`coxph.fit.R:34-43`, `:73-98`)
  **[author]**. R fits it with a dummy column of 1s at `maxiter` 0,
  whose variance is 0, and answers only `loglik[1]` (`:88-97`). The
  port evaluates ℓ(0) at the offset without that dummy fit, so no
  variance exists and the singular test below does not apply to it.
  Its answer is `loglik`, a LIST of the one entry ℓ(0), as R's scalar
  `loglik`, with `n`, `nevent` and `ties`, the keys R's null object
  shares (`names(coxph(Surv(time, status) ~ 1, aml))` on R 4.6.2:
  `loglik`, `n`, `nevent` among them), and none of `coef`, `se`, `z`,
  `p`, `hr`, `lower`, `upper`, `vcov`, `lr`, `wald`, `score`, `iter` or
  `means` **[author]** (D283 choice 9).
  `design::check`'s n > columns counts the intercept, one
  stricter than the k coefficients `surv.cox` fits; that is accepted,
  and its text is `design::check`'s.
- **The offset**, before the fit, is `coxph`'s
  (`coxph.R:486-495`): an offset whose `exp` is not finite is E101
  naming `design`, where R stops "offsets must lead to a finite risk
  score"; an offset all 0 is used as it is; any other is centred by
  subtracting its mean, by R's `mean` (§S1's `real_mean`). The
  centring leaves the partial likelihood unchanged, but not its
  arithmetic, which criterion 9 compares to 10⁻⁸ with `iter` exactly.
- **A design must have an intercept** (`spec.intercept` true), else
  E101 naming `design` **[author]**. R always gives Cox terms an
  intercept, so that a factor is coded by contrasts, and drops it after
  (`coxph.R:367`, `:476-482`). A design without one codes a factor in
  full, its dummies summing to 1 in every risk set, a singular fit R
  never meets.
- **A design that dropped rows is refused** **[author]**: a `dropped`
  above 0 is E101 naming `design`. `model.matrix`'s `na` `"omit"`
  records how many rows it dropped, not which (`model/code.rs`, the
  answer's `dropped`; `model/design.rs`, `Design::dropped`), so `status`,
  a separate LIST, cannot be aligned with it. A program removes missing
  cells first with `frame.complete` over every column used, `status`'s
  included, and then makes both the design and `status` from that frame.
  R's `Surv(time, status)` response is dropped with the covariates in
  one model frame, which Bund2's separate `status` operand cannot do.
- **Centring** is `coxfit6`'s with R's default `nocenter`: a column
  whose every value is −1, 0 or 1 keeps scale 1 and mean 0, and every
  other column is centred and scaled (`coxph.fit.R:55-56`, `:71`;
  `coxfit6.c:155-180`). `nocenter` is not a key.
- **Options:**
  - `ties`: `"efron"` (default) or `"breslow"` [W4] (`coxph.R:6`);
  - `strata`: a LIST of labels (§S1), each stratum its own risk sets
    (`coxph.fit.R:20-24`; `coxfit6.c:405`);
  - `init`: a LIST of k finite numbers, one per coefficient, default all
    0 (`coxph.fit.R:47-50`); another length is E101 naming `init`, where
    R stops "wrong length for init argument" (`coxph.R:557`). When it is
    given, `coxph`'s check runs first, with R's quantities: any
    exp(Xβ₀ − Σmⱼβ₀ⱼ + offset), mⱼ the unweighted mean of column j of
    the design without its intercept (`nocenter` columns included) and
    the offset centred, that overflows, or every one 0, is E101 naming
    `init`, where R stops "initial values lead to overflow or underflow
    of the exp function" (`coxph.R:554-562`, `:558`). Each mⱼ is a sum
    over the count in one pass, as `colMeans` computes it
    (`src/main/array.c:1956`, `:2007`, `do_colsum`), not §S1's two-pass
    mean; the two differ only in the last places, which matter only at
    the overflow boundary;
  - `eps`, `toler.chol`, `iter.max`: `coxph.control`'s, defaults 10⁻⁹,
    ε^0.75 and 20 (`coxph.control.R:4-7`);
  - `conf.level`: a number in (0, 1), default 0.95, for the hazard
    ratios' interval;
  - `timefix` (§S1).
- **The answer:**
  - `coef`, `names`, `se`, `z`, `p` (two-sided, by χ²₁,
    `summary.coxph.R:19-20`), `hr` (exp β), `lower` and `upper`
    (exp(β ± z·se), `:34-35`), `vcov`;
  - `loglik`, the LIST [ℓ(init), ℓ(β̂)]; `lr`, `wald` and `score`, each
    a MAP of `statistic`, `df` and `p` (`summary.coxph.R:42-57`;
    `coxph.R:657-666`), all three relative to `init`: the LR test
    against ℓ(init), the score test at β = init (`coxfit6.c:195-204`)
    and the Wald test (β − init)ᵀV⁻¹(β − init) (`coxph.R:661-663`). The
    Wald statistic is not rounded **[author]**, where the summary rounds
    it to two places (`summary.coxph.R:53`);
  - `iter`, `n`, `nevent`, `means` (the centring, 0 for a `nocenter`
    column, `coxfit6.c:160`, `:166`), `ties`;
  - at `iter.max` 0, the fit at `init`, as R answers it
    (`coxfit6.c:212-224`): `coef` the `init`, `iter` 0, both entries of
    `loglik` ℓ(init), the variance the inverse information there, and no
    convergence refusal;
  - at `iter.max` 1, what `coxfit6`'s one pass answers, as R answers it
    with neither warning (`coxph.fit.R:107`), by the three outcomes of
    §What R does: converged, `iter` 1; the step accepted, β the new
    point and `iter` 2; the step rejected, β `init`, `loglik` ℓ(init)
    twice, the variance R answers there, at the rejected point, and
    `iter` 2. A step is rejected also when the score, the information
    or ℓ at the new point is not finite (`coxfit6.c:244-251`, `:271`),
    and the variance is then `chinv2` of that point's information
    (`:296`), which can itself hold a value that is not finite. Such a
    variance is E114, as B12 (D250) rules for a result that is not
    finite, where R answers it and its z and p are NaN. Neither the
    out-of-iterations refusal nor the "may be infinite" test runs. One step at a time is what `coxfit6` means to
    allow: "Never, never complain about convergence on the first step.
    That way, if someone HAS to they can force one iter at a time"
    (`coxfit6.c:207-208`) (D284 choice 2, as ruled);
  - R's concordance, residuals, robust variance and `cox.zph` are not
    built **[author]** [W12].
- **Refusals:**
  - `coxfit6`'s flag 1000, out of iterations, is E110 [W10], where R warns
    (`coxph.fit.R:108-112`); the refusal names `iter.max` as its cap,
    where R's `iter` reads `iter.max` + 1. It applies only when
    `iter.max` is above 1, as R's warning does (`coxph.fit.R:107`): at
    `iter.max` 1 the fit is answered, as the answer lists (D284 choice
    2, as ruled);
  - a coefficient R warns "may be infinite" (`coxph.fit.R:113-121`: its
    score not finite, or its next Newton step infs = |u·V| (`:106`) with
    `infs > eps & infs > toler.inf·|β|`, `toler.inf` √`eps`; run only
    when `iter.max` > 1, `:107`) is E101 naming the column [W10];
    `toler.inf` is not a key;
  - a singular information is E106 naming the first dependent column,
    as RFC-0018's singular design is, where R sets the coefficient NA
    and answers **[author]** (D283 choice 14). The test is on the
    variance, as R's is (`coxph.fit.R:103-104`): a coefficient whose
    diagonal of the variance is 0 is singular, and the first of them is
    named. `flag` is not read as a rank: −2 is convergence during step
    halving (`coxfit6.c:267`), not a refusal, and a fit with `flag` −2
    and no zero diagonal is answered. At `iter.max` ≥ 2 the test fires
    where R's does, since R tests whenever `flag` < k and `flag` 1000 is
    E110 first. At `iter.max` 0 and 1 the port tests every answered fit
    with a coefficient, whatever `flag` is (D285 choice 1, as ruled).
    Where R marks nothing, at `iter.max` 0 and after a first step
    accepted or rejected (`flag` 1000), and answers the coefficient with
    a standard error of 0 (§What R does), E106 is **[author]** (D285), so
    that no `z` or `p` is NaN (B12). After a first step that converged,
    R's test fires and sets the coefficient NA (`coxph.fit.R:103-104`,
    `:125`), so E106 there is D283 choice 14's departure, as at
    `iter.max` 2 or more (D285's amending note). The null model has no
    coefficient and is not tested;
  - a log-likelihood at `init` that is not finite is E114 **[author]**
    (D284 choice 4), where `coxfit6` inverts the information there and R
    answers (`coxfit6.c:212-224`). It is reached only past the `init`
    check above, which covers the overflows R itself stops on;
  - a weight that is not positive is E101, as `coxph.fit` stops
    (`coxph.fit.R:28`); `design::check` already refuses one;
  - no events is E101 naming `status` **[author]** (D283 choice 9),
    where R answers before reading `init`: every coefficient NA, `var`
    a matrix of 0s, `loglik` 0 and 0, `iter` 0 (`coxph.R:503-523`; on
    R 4.6.2, `lung` with every status 0 is answered, even from `init`
    [ 1000 0 ] or an `init` of the wrong length), an answer whose NA
    coefficients and standard errors of 0 B12 forbids.
- **The order of the refusals**, where more than one applies, is
  **[author]**: §S1's operands and options first, as every word of the
  family reads them, `init`'s length and the weights (`design::check`)
  included; then the offset's and `init`'s overflow checks
  (`coxph.R:486-495`, `:554-562`); no events; a log-likelihood at
  `init` that is not finite; then, after the fit, out of iterations
  (E110, at `iter.max` above 1), the singular test (E106), and "may be
  infinite" (E101), as `coxph.fit` reads `flag` before `infs`
  (`coxph.fit.R:103-121`). A fit out of iterations is refused E110 even
  if it is also singular, as R's `flag` 1000 hides the singularity from
  R's own test. R's own order is the offset (`coxph.R:490-491`), weights
  that are not finite (`:497-499`), no events, which returns its answer
  at once (`:503-523`), `init`'s length (`:557`) and its overflow
  (`:561-562`), and weights that are not positive only in `coxph.fit`
  (`coxph.fit.R:28`). So the port's order differs from R's in two
  places, each between two refusals or a refusal and an answer R gives:
  an offset of 1000 in one row with an `init` of the wrong length is
  E101 naming `init`, where R stops "offsets must lead to a finite risk
  score"; and no events with an `init` that overflows or has the wrong
  length is E101 naming `init`, where R answers (the fifth review, SF2).

### S10. Work caps

Each cap is reached before the work, E111 (D39) **[author]**:
- `ts.acf`, `ts.pacf`, `stat.test.box`: n·(`lag.max` + 1) at most 10⁹.
- `ts.arima`: n at most 10⁶; (r + d)² · n at most 10⁹, one evaluation's
  cost; r at most 50, which also bounds every limit of R's own below
  it (§S5), so that `getQ0`'s r⁴/8 doubles, about 7.8·10⁵ at
  r = 50, stay small, where R's own limit of 350 would allow about
  1.9·10⁹ (§What R does). Each evaluation counts toward RFC-0019's
  `CALL_CAP` of 10⁷ by the closure's own counter (§S5).
  - r is `makeARIMA`'s max(p + s·P, q + s·Q + 1) (`arima.R:457`), so
    the cap of 50 refuses a seasonal AR of order 1 at a `period` above
    50 and a seasonal MA of order 1 at a `period` above 49. Weekly data
    with a yearly season, `period` 52, is refused, which R fits (on
    R 4.6.2, `arima(rnorm(150), seasonal = list(order = c(1, 0, 0),
    period = 52))` converges). D283 choice 10 ruled the caps as listed.
  - The caps bound one evaluation and the number of evaluations, not
    their product, which can reach 10⁹ · 10⁷ = 10¹⁶ operations. That is
    how RFC-0019's `optim.bfgs` is capped too: `CALL_CAP` counts calls
    and not their cost.
- `ts.arima.predict`: `n.ahead` · (r + d)³ at most 10⁹ and `n.ahead` at
  most 10⁶.
- `surv.km`: n at most 10⁷.
- `stat.test.logrank`: n at most 10⁷; deaths·g² at most 10⁹, a bound
  of the covariance's updates, which run once per distinct death time
  (`survdiff2.c:79-86`); g·strata at most 10⁷, the
  `observed` and `expected` cells (`survdiff.fit.R:31-32`).
- `surv.cox`: k, the coefficients (§S9), at most 1000; `iter.max` an
  INTEGER from 0 to 1000; and (`iter.max` + 1)·n·k² at most 10¹⁰, the
  fit's whole cost.

### S11. The tiers, the audits and the generated files

As RFC-0020 §S12:
- **Effects as declared,** the palette audit deciding what
  `PROMOTABLE.txt` lists.
- **Regenerated in each milestone:** `PROMOTABLE.txt`, `bund2 effects`
  and `docs/arity.md`.
- **No golden is added** (D21).
- **Licence [W14].** The ports from R (`acf`'s C, `uni_pacf`,
  `Box.test`, `diff`, `arima.R`, `arima.c`, `Kalman.R`, `optim.c`'s
  `parscale` handling) are GPL-2-or-later. Each file holding one opens
  with `// SPDX-License-Identifier: GPL-2.0-or-later` and a line naming
  the source, as D279 rules. The ports from `survival` (`aeqSurv.R`,
  `survfitKM.R`, `survfitkm.c`, `survfit_confint`, `survdiff.R`,
  `survdiff.fit.R`, `survdiff2.c`, `coxph.fit.R`, `coxfit6.c`,
  `cholesky2.c`, `chsolve2.c`, `chinv2.c`, `summary.coxph.R`) are
  LGPL-2-or-later. **W14's recommended option A** takes LGPL-2's
  section 3: each such file opens with
  `// SPDX-License-Identifier: GPL-2.0-or-later` and a line naming the
  `survival` 3.8-12 source and that section 3 of the LGPL was applied.
  `bund2-stdlib`'s `license` stays `Apache-2.0 AND GPL-3.0-or-later`.
- **`UNVARIED`** gains each fixed native that consumes three or more
  operands on the stack, or whose `.` form consumes two or more
  (`lib.rs`, `varied_of`): `surv.km`, `stat.test.logrank` and
  `surv.cox`, with their `.` forms. Each milestone states its additions
  against the audit's own selection.
- **The registration tests:** `ts.` and `surv.` are modules of their
  own, each with a counting test; the two `stat.test.` names join a
  module's `WORDS`, with the exclusion in `infer`'s counting test, as
  RFC-0019's and RFC-0020's did.
- **The re-entry audits** (`lib.rs`,
  `every_native_that_changes_the_current_stack_is_named` and
  `every_reentering_function_is_named`) see no new name.
- **Shared helpers.** Each is extracted or extended without changing the
  word it came from (§Preservation analysis):
  - `minimise.rs`: `gradient` and `bfgs` are reached through a
    scaling closure and do not change signature; `hessian` gains a
    `parscale` parameter and R's two steps; `bfgs` gains the outcome
    variant of §S5. The check of a finite first value is `ts.arima`'s
    (§S5), not `bfgs`'s. Every
    existing caller passes parscale 1 and keeps its refusals. The file's
    header gains R 4.6.2's two `optim.c` files beside 4.4.2's;
  - `linalg.rs`'s `spectrum` is called on a companion matrix, its
    refusals unchanged;
  - `mva.rs`'s `groups` gains the operand's name and its E102 phrase as
    parameters, RFC-0020's callers passing today's strings;
  - `design::check` reads `surv.cox`'s design, unchanged.
- **ERRATA.** At acceptance, `docs/research/ERRATA.md` records where this
  RFC narrows or goes beyond research 07 §3.3 and §3.8
  (`07-statistical-research.md:129`, `:195-200`):
  - Kaplan–Meier gains the Nelson–Aalen hazard and five interval types;
  - the log-rank test gains G^ρ weights and strata;
  - Cox regression gains strata, weights and offsets, and lacks
    residuals, concordance and the proportional-hazards test;
  - ARIMA has no regressor but the mean, and no `fixed` or `init`;
  - §3.8 asks for neither the Box–Pierce test nor forecasts, and both
    are added; its bands are answered as data;
  - Phase G is said to need Phase C only (`07-statistical-research.md:222`);
    this RFC also needs RFC-0019's minimisers and RFC-0020's `groups`.

### S12. Assumptions the implementation checks first

1. **Rounding.** The owner's R compiles its C with `clang -std=gnu23`
   at `-g -O2`, whose default contracts a·b + c within an expression
   (Q69, answered by `R CMD config CC` and `CFLAGS`), and D280 found
   four such fusions in `pretty.c`. Rust never fuses. So `arima.c`,
   `filter.c`, `pacf.c` and `survival`'s C may each answer a few units
   in the last place from an unfused port. **[UNGROUNDED:** which
   expressions are fused was not read, by disassembly of `stats.so` or
   `survival.so`, and that `survival` 3.8-12 was built with R's own
   `CFLAGS` was not checked; Q70.] The tolerances absorb a last-place
   difference in a value. Discrete decisions sit on such rounding: the
   gain test at 10⁴ (`arima.c:714`), and step halving on a falling
   log-likelihood (`coxfit6.c:271`). `aeqSurv` is R code, not compiled
   C, so its √ε test is not among them. If a fixture disagrees, that is
   the cause to look for first, and the case is taken to a decision, not
   loosened silently.
2. **The optimiser's path.** ARIMA's answer is where BFGS stops, from a
   numerical gradient at 10⁻³ steps. Agreement with R past `reltol`'s
   √ε relative change rests on the port following R's path step for
   step, which RFC-0019's M-criteria confirmed for `optim.bfgs` without
   `parscale`. Criterion 5's tolerance is set from that, not from the
   arithmetic.
3. **`polyroot`.** §S5 replaces TOMS 419 with the companion matrix's
   eigenvalues [W9]. They are the same roots to rounding;
   only `maInvert`'s rebuilt coefficients see the difference.
4. **The sort.** R's `order(strata, time)` and `order(strat, y[,1],
   -y[,2])` are stable (`coxph.fit.R:21`, `survdiff.fit.R:20`), and the
   C sums accumulate in that order. The port sorts stably by the same
   keys, so its sums are in R's order; a different tie order could
   differ in the last place, and the step halving at `coxfit6.c:271` and
   the convergence test at `:253` can turn on that.
5. **`LDOUBLE` is a double** on the owner's R 4.6.2, so R's
   `real_mean` in `aeqSurv` (§S1) rounds as an f64 port does. Checked:
   `.Machine$sizeof.longdouble` is 8 and `capabilities("long.double")`
   FALSE there (the second review, N3).
6. **The fixtures' types.** Where a fixture or the example is read by
   `frame.csv.parse`, which types each cell, a column the `.R` scripts
   write as `2.0` is a FLOAT and as `2` an INTEGER. `status`, `sex`, `ph.ecog` and `rx` are written without a
   decimal point, so that they read as INTEGERs, which `status` and the
   label readers require.
7. **Hosts.** Fixtures come from the owner's arm64 macOS; CI runs Linux.
   `tanh`, `atanh`, `log` and `exp` are the platform's; the tolerances of
   criteria 5 to 9 are far above their few ulp. If CI disagrees with
   the macOS answer, D276's per-host fixture is the precedent, raised as
   a decision.
8. **Row order.** `surv.cox` aligns `status` and `strata` with the
   design's rows on the assumption that `model.matrix` keeps the frame's
   row order when it drops nothing, which §S9's refusal of `dropped`
   above 0 relies on. The implementation checks it against `model.matrix`
   first.
9. **Group order against R's.** `survdiff`'s groups are a factor
   (`survdiff.R:77`, `survdiff.fit.R:12`), whose levels for character
   labels collate by locale (Q64), where `groups` orders STRINGs by
   bytes. `levels`, `observed` and `expected` can then come in a
   different order from R's, though the statistic does not depend on
   the order. The fixtures' labels avoid it: `aml`'s `x` is
   "Maintained" and "Nonmaintained", in the same order either way, and
   `sex`, `rx` and `ph.ecog` are INTEGERs.
10. **`aeqSurv` over the whole sample.** R maps the times of every
    subject at once, before groups or strata (`survfit.R:71`,
    `survdiff.R:37`, `coxph.R:184`), so a near-tie across two groups is
    merged. The port does the same: §S1's mapping runs once over
    `time`, before groups or strata are read.
11. **`polyroot` can fail where `spectrum` does not.** R stops "root
    finding code failed" (`complex.c:850`) in `arCheck`, `maInvert` and
    `predict.Arima`. W9 accepts that difference: where R stops, the port
    may answer, and where `spectrum` refuses (§S5), R may answer.
12. **R's two-pass mean is a new helper.** §S1's near-tie mapping and
    §S9's offset centring need `real_mean`'s two passes, and so does
    §S5's intercept start. Bund2's `describe::mean` is one pass, a sum
    over a count, and is reached by `stat.mean.arithmetic`,
    `frame.aggregate`, `describe::variance` and every word that reaches
    those (`crates/bund2-stdlib/src/biomath/describe.rs`, `mean`). The
    port adds a helper of its own for R's mean and leaves
    `describe::mean` unchanged, so no existing word's answer moves.
    §S9's `init` check uses `colMeans`'s one pass instead, which is
    `describe::mean`'s arithmetic.
13. **`solve`'s threshold.** §S5's E106 for a Hessian `solve` cannot
    invert uses R's two tests, but computes the reciprocal condition
    number where LAPACK's `dgecon` estimates it. A Hessian whose
    condition sits near 1/ε can be refused by one and inverted by the
    other. The difference has a direction: `dgecon` estimates ‖A⁻¹‖₁
    from below, so R's reciprocal condition number is at least the
    exact one, and in exact arithmetic the port refuses wherever R does
    and may also refuse where R inverts. R also skips the condition test
    when the LU factors hold a value that is not finite
    (`Lapack.c:1258-1262`); the port's Hessian is finite past
    `hessian`'s E114 on its own difference quotients and `gradient`'s on
    the gradients it calls (`minimise.rs`, `hessian` and `gradient`), so
    that arm is not reached. The first test, an exact zero pivot,
    depends on the elimination's arithmetic. The port factors by
    `nalgebra`'s LU with partial pivoting, as `linalg.inv` does
    (`linalg.rs`, `linalg_inv`), while LAPACK's `dgesv` factors by
    `dgetrf`, whose order of operations is its own. So the port can find
    an exact 0 where LAPACK finds a tiny pivot, or the reverse; either
    way the second test then decides, since a tiny pivot gives a tiny reciprocal condition number. No
    criterion's fit is near either; if a fixture disagrees, this is the
    cause to look for.
14. **The intercept's least squares.** §S5 computes the intercept's
    start and standard error in closed form, the mean and s/√n, where
    R's `lm` uses a Householder QR (`arima.R:209-219`). They differ in
    the last places, and so do the start and `parscale`. On every
    criterion's fit the optimiser's answer moves by at most 2·10⁻⁹
    relative (R 4.6.2, R's start and `parscale` replaced by the closed
    form's; the fifth review, SF1), well inside criterion 5's 10⁻⁶. The
    constant series is refused before either is computed (§S5). A series
    within about 10⁻¹² of constant is not: there `fmingr`'s step on the
    scaled intercept is about one ulp of the data (`optim.c:136`,
    `:144`), so R's gradient, Hessian and standard error are rounding.
    On R 4.6.2, nineteen 3s then 3 + 10⁻¹² answer an intercept se of
    0.000237367 with R's `parscale` and 0.000212269 with the closed
    form's, both `code` 0. Such a series is answered by the port, as by
    R, and its answer is not R's to any tolerance and is not compared.
    Refusing it would need a threshold of Bund2's own, which no ruling
    gives; this is recorded as the known difference it is.

## Preservation analysis

| Behaviour | Disposition |
|---|---|
| Every existing `stat.`, `vec.`, `optim.`, `fit.`, `model.`, `frame.`, `linalg.` word: operands, effects, forms, answers, refusals, cost | **Preserved exactly.** Every name here is new |
| `vec.diff` | **Preserved exactly.** `ts.diff` with `{}` answers the same LIST, but is a separate word |
| The `forecast.*` family, `periodic.detect`, `outlier.detect*`, `clusters.detect` and the `sample.analysis` aliases (D215) | **Preserved exactly:** no proposed name begins `forecast`, `periodic`, `outlier` or `clusters` |
| `times`, `times.`, `time.now`, `time.timestamp`, `console.box` | **Preserved exactly:** no proposed name begins `time` or `console` |
| `optim.bfgs`, `optim.hessian`, `fit.mle`, whose functions §S5 extends | **Preserved exactly.** `gradient` and `bfgs` keep their signatures, reached through a scaling closure; `hessian`'s signature gains `parscale`, every existing caller passing 1s, under which R's two steps are today's one; `bfgs`'s outcome variant leaves `bfgs`'s refusal at its cap as it is; the check of a finite first value is `ts.arima`'s, not `bfgs`'s. Their tests pass unchanged |
| `minimise.rs`'s header | **Amended:** it names R 4.6.2's `optim.c` files beside 4.4.2's, which differ in no behaviour |
| `describe::mean`, and every word that reaches it (`stat.mean.arithmetic`, `frame.aggregate`, `describe::variance`'s callers among them) | **Preserved exactly:** R's two-pass mean is a new helper (§S12); `describe::mean` is unchanged |
| `Counted` and `CALL_CAP` | **Preserved exactly:** the ARIMA closure counts its own calls against the same cap |
| `mva.rs`'s `groups` | **Preserved exactly for its callers:** it gains the operand's name and its E102 phrase as parameters, and RFC-0020's callers pass `"groups"` and "the rows of X", so their texts and tests are unchanged |
| `linalg.rs`'s `spectrum`, `design::check`, now shared | **Preserved exactly:** operands, refusal order and texts, answers unchanged; `spectrum`'s E110 and E114 can now also reach `ts.arima`, as §S5 lists. RFC-0020's and RFC-0018's tests pass unchanged |
| `model.matrix`'s `dropped` | **Preserved exactly:** `surv.cox` reads it and refuses above 0; `model.matrix` records nothing new |
| The VM's generator and every seeded stream | **Preserved exactly:** no word here draws |
| A program that defines one of the new names itself | **Preserved:** a program's word is found before a native |
| A program that asks whether one of the new names exists (`?stdlib`, `?word`) | **Changed by design:** the answer becomes true. No such program is known |
| Registration counting tests (`infer`'s and the new modules') | **Amended deliberately**, each milestone stating its additions (§S11) |
| RFC-0015 §S11's refusals, codes and texts | **Preserved exactly:** no variant or text is added |
| The re-entry audits | **Preserved exactly:** no new word calls a lambda |
| `UNVARIED` | **Extended** by §S11's names, each with its reason |
| `PROMOTABLE.txt`, `bund2 effects`, `docs/arity.md` | **Regenerated**, existing name lines not moving |
| `bund2-stdlib`'s licence expression and `deny.toml` | **Preserved exactly** (W14 ruled A): the crate's expression does not move, so `deny.toml` is unchanged |
| `conform` 143/159, CEILING 143/159; IMPLEMENTED 597/602, COVERAGE 577/602 | **Preserved exactly** (D72): no reference word is touched |

## Alternatives considered

- **Everything under `stat.`** (W1's option B): `stat.acf`,
  `stat.arima`, `stat.km`, `stat.cox`. Rejected in the recommendation:
  an ARIMA fit and a survival curve are new kinds of operand, and D260
  C5 gives a new kind of operand its prefix, as `mva.` and `cluster.`
  were given theirs.
- **`fit.cox` and `fit.arima`.** D260's rulings put "`stat.` or `fit.`
  for another test or fit" (`docs/registers/decisions.md`, D260, "What
  the rulings fix"), and `surv.cox`'s operand is RFC-0018's design,
  `ts.arima`'s a series. By that reading both are fits. W1 is ruled for
  `ts.` and `surv.`, on the reading that a survival time with a status,
  and an ARIMA fit that `ts.arima.predict` consumes, are new kinds of
  operand; the first review (N1) records that the other reading was not
  weighed, so this RFC's rationale is not precedent for it.
- **A frame and column names as the survival operand** (W2's option B):
  `frame "time" "status" opts`. It reads well for a frame and badly for
  two LISTs a program has made, and RFC-0020 chose LISTs for the same
  reason (V2).
- **Aligning `status` with a design that dropped rows** (B1 of the first
  review). `model.matrix` could record the kept rows' indices, so that
  `surv.cox` drops the same rows of `status`; or the design could carry
  `status` as a second response column. Each changes RFC-0018's design
  MAP, a decision of its own, where refusing `dropped` above 0 (D283
  choice 12) changes nothing and leaves `frame.complete` as the way in.
- **A covariate MATRIX for Cox** (W3's option B): `time status x opts`,
  as R's `coxph.fit(x, y, …)`. It is simpler, but loses factors,
  interactions, column names, weights and offsets, which RFC-0018's
  design gives for free, and would make `surv.cox` the one model word
  that takes no design.
- **Exact partial likelihood for ties** (W4's option B), `coxph`'s
  `"exact"`. Its cost is combinatorial in the tie size (R's `coxexact`),
  and Efron's approximation is the default because it is close; it can
  be added later as a third value.
- **No near-tie fixing** (W5's option B). Times that differ by 10⁻¹⁰
  after a unit conversion would be distinct risk sets in Bund2 and tied
  in R, so a fixture made in R would disagree for a reason no reader
  would look for.
- **Dropping the undefined rows of a curve, or refusing** (W6's B and
  C). Dropping makes the LISTs of one curve different lengths; refusing
  refuses most real data, since the largest time is often an event.
- **Regressors, `fixed` and `init` for ARIMA** (W7's B and C). `xreg`
  is regression with ARMA errors, a model of its own whose design would
  come from RFC-0018; it doubles §S5's surface and its fixtures. It can
  be added as a later key, with `fixed` and `init` beside it.
- **A tighter optimiser for ARIMA** (W8's option B): Bund2's own, to
  10⁻¹² in the parameters. Its answers would differ from R's in about
  the fifth digit, as `optim`'s `reltol` leaves R's, and no reader
  could check one against the other.
- **A port of `polyroot`** (W9's option B): TOMS 419, about 600 lines
  of `complex.c`, for a decision that reads only moduli against 1 and a
  rebuild whose difference is in the last places.
- **Answering where R warns** (W10's option B), with `converged` or
  `infinite` flags. RFC-0019 (N6) and RFC-0020 (V6) refused; a program
  that does not read the flag would use an answer R itself doubts.
- **Missing values in a series** (W11's option B): NONE as missing,
  `acf` pairwise and `arima` by the Kalman filter's skip. It is R's
  behaviour, but it reaches every word of the family's readers, which
  refuse a NONE today, and it can be added per word with an `na` option.
- **Counting-process data, residuals and `cox.zph`** (W12's B and C).
  Each is a feature of its own, with fixtures of its own; none is asked
  for by research 07.
- **R for every fixture, or definitions only** (W13's B and C), as
  RFC-0020's V14 weighed them.
- **The survival ports under the LGPL, or clean-room** (W14's B and C).
  B keeps the LGPL notice, adds `LGPL-2.0-or-later` to the crate's
  licence expression, and needs `deny.toml` to allow it. C writes each
  algorithm from its paper (Kaplan and Meier 1958, Greenwood 1926,
  Mantel 1966, Harrington and Fleming 1982, Cox 1972, Efron 1977), and
  would agree with R except in `coxfit6`'s centring, scaling and step
  halving, which criterion 9's `iter` compares.

## Acceptance criteria

Reference values follow D260 C4's option D, as W13 rules which words need
R. By default they come from definitions, computed with mpmath at 50
digits by fixture scripts under `crates/bund2-stdlib/src/biomath/fixtures/`:
for `ts.acf`, `ts.pacf`, `ts.diff` and `stat.test.box` the definitional
fixture is the check and R is a second one on the same input. Where an
answer depends on an algorithm's choices (`ts.arima`,
`ts.arima.predict`, `surv.km`, `stat.test.logrank`, `surv.cox`), they
come from R 4.6.2 with `survival` 3.8-12 on the owner's machine, by
committed `.R` scripts.

**R is not a dependency** of the finished product, on the owner's rule
of 2026-11-25, as RFC-0020's §Acceptance criteria states it:
- no build, test, CI step or runtime path runs or links R;
- every R answer is computed once, by hand, and committed as a text
  fixture beside its script;
- the tests read only the committed text;
- every input a test takes from R is written by its `.R` script into the
  committed fixture, with the R and `survival` versions that wrote it:
  `lh`, `USAccDeaths`, `LakeHuron`, `aml`, `lung` (its `time`, `status`
  recoded 0/1, `age` and `sex`) and `ovarian`;
- the ported algorithms are Bund2's own Rust, and no R code or library
  is called.

Tolerances are |a − b| ≤ 10⁻⁹|b| + 10⁻¹² unless a criterion says
otherwise **[author]**, and a p below 10⁻⁶ is compared absolutely at
10⁻¹². NONE cells are compared by position, exactly.

1. **The build and the health numbers.** `cargo fmt --all -- --check`,
   `cargo clippy --workspace --all-targets -- -D warnings` and
   `cargo test --workspace` pass; `cargo xtask conform` reads 143/159
   with CEILING 143/159, and `cargo xtask coverage` IMPLEMENTED 597/602
   and COVERAGE 577/602, before and after every milestone. Checked by
   the commands, their output quoted in each milestone's report.
2. **`ts.acf` and `ts.pacf`.** On `lh` (n = 48), on x₁₀ = 1.2, 2.5,
   2.5, 3.1, 4.8, 5.0, 7.3, 8.8, 9.1, 10.4, and on `LakeHuron`
   (n = 98): `acf` at the default `lag.max` and at 5, under both
   `type`s and with `demean` false; `pacf` at the default and at 3;
   `band` and `band.ma` at `ci` 0.95 and 0.99. Each against mpmath's
   sums, and against R's `acf(…, plot = FALSE)` and `pacf` as a second
   check (on R 4.6.2, `lh`'s acf at lags 1 to 4 is 0.575524, 0.181818,
   −0.144755, −0.174825, and the default `lag.max` gives 17 values).
   The constant series 3, 3, 3 is E101 and the single value 7 answers
   [1]. Checked by `ts/tests.rs`.
3. **`ts.diff`.** Exactly equal to R's `diff` on the INTEGER-valued
   series 1, 4, 9, 16, 25, 36, 49 under (`lag`, `differences`) = (1, 1),
   (1, 2), (2, 1), (3, 2) and (4, 2), the last answering the empty
   LIST, comparing values (Bund2 answers FLOATs, §S3); on x₁₀ to the
   tolerance; and equal to `vec.diff` under `{}` on a LIST and on a
   METRICS. Checked by `ts/tests.rs`.
4. **`stat.test.box`.** On `lh`, both types at `lag` 1, 5 and 10, and
   with `fitdf` 1 at `lag` 10: statistic and p against mpmath, R as a
   second check (on R 4.6.2: Ljung–Box at lag 10, X² = 25.35093, p =
   0.004718557; Box–Pierce at lag 5, X² = 21.033572, p = 0.0007983137),
   R's p within the absolute tolerance (§S4). `fitdf` equal to `lag` is
   E101; on 1, 3, 2, 5, 4, `lag` 4 answers and `lag` 5 is E101 naming
   `lag`, where R answers NA at `lag` 5 (D284 choice 3); and `method` is
   R's string under each type. Checked by
   `ts/tests.rs`.
5. **`ts.arima`.** The series zₛ is R's `set.seed(s); round(cumsum(rnorm(40))[-1]
   - cumsum(rnorm(40))[-40], 3)`, 39 values, written into the fixture by
   its `.R` script. Against R's `arima` on:
   - (a) `lh`, `order` [ 1 0 0 ], CSS-ML;
   - (b) `lh`, [ 3 0 0 ], `"css"`;
   - (c) `USAccDeaths`, [ 0 1 1 ], `seasonal` [ 0 1 1 ], `period` 12,
     and again with `kappa` 10⁴;
   - (d) `lh`, [ 0 0 1 ], `"ml"`, and [ 1 0 1 ] with `transform.pars`
     false;
   - (e) z₂₀, [ 0 0 2 ], CSS-ML: the CSS start's MA part is not
     invertible, so `maInvert` changes the start (found on R 4.6.2 by
     tracing `arima.R:286`);
   - (f) z₄, [ 0 0 1 ], CSS-ML: the ML answer's MA part is inverted and
     the Hessian refitted (`arima.R:318-327`, traced on R 4.6.2; R
     answers ma1 0.834166, intercept 9.244292);
   - (g) `LakeHuron`, [ 2 0 0 ], CSS-ML;
   - (h) `lh`, [ 1 0 0 ], `include.mean` false;
   - (i) the series 1 to 10, [ 0 1 0 ], with no free parameter: R
     answers σ² 1, log-likelihood −12.77045, AIC 27.54089, and `coef`,
     `se` and `vcov` empty (on R 4.6.2).
   `coef`, `se`, `sigma2`, `loglik` and `aic` to 10⁻⁶ relative
   **[author]** (§S12's second assumption), and `residuals`, `vcov` and
   `model`'s matrices on (a) and (c) to the same; `nobs`, `n.cond`,
   `names` and the absence of `aic` under `"css"` exactly. Every fit
   named here converges in R at the default `maxit` (`code` 0), so none
   reaches §S5's E110. The series 3 repeated 20 times and 0.1 repeated
   20 times, each at [ 0 0 1 ] with a mean, are E101 naming `x`, a
   constant series with a mean, where R stops (in `solve` and at
   `vmmin`'s first value, on R 4.6.2).
   CSS-ML's first stage at its cap is checked by a unit test of the
   stage function, since R's one `maxit` caps both stages and no `arima`
   call caps the first alone (§S5): given a CSS outcome at its cap on
   (a)'s series, ML starts from the default start, and the fit answered
   is R's `arima(lh, order = c(1, 0, 0), method = "ML")`, ar1
   0.573936980, intercept 2.413264323, se 0.1161398285 and 0.1466153879,
   σ² 0.1974894631, log-likelihood −29.3791624033 (on R 4.6.2), to the
   same tolerance. On R 4.6.2, (a) is ar1
   0.5739296, intercept 2.4132880, se 0.1161393 and 0.1466135, σ²
   0.1974895, log-likelihood −29.379162, AIC 64.758325; (c) is ma1
   −0.4302704, sma1 −0.5527920, σ² 99346.86. Checked by
   `ts/arima/tests.rs`.
6. **`ts.arima.predict`.** On (a) at `n.ahead` 5 and on (c) at
   `n.ahead` 12, `pred` and `se` to 10⁻⁶ relative against R's
   `predict` (on R 4.6.2, (c)'s first three forecasts are 8336.061,
   7531.829, 8314.644 with se 315.448, 363.005, 405.016). Two fits that
   are not invertible, at `n.ahead` 3, each answering `invertible` false
   with R's `pred` and `se`, where R's `predict` warns "MA part of model
   is not invertible":
   - z₈₀, [ 0 0 1 ], `"css"`, which converges at the default `maxit`
     (`code` 0) with ma1 1.1406272865 and intercept 0.3442514572, and
     whose variance has a positive diagonal, se 0.03544862656 and
     0.1901408169, so that §S5 answers it; R's `pred` is −3.275019534,
     0.3442514572, 0.3442514572 and `se` 1.623978304, 2.159714361,
     2.159714361 (on R 4.6.2). (z₄₂, used before, converges but its
     variance diagonal is negative, which §S5 refuses: the third review,
     B1.)
   - z₄, [ 0 0 1 ], CSS-ML with `transform.pars` false, which converges
     with ma1 1.198802 and intercept 9.244292, not inverted, since both
     inversions run only under `transform.pars`; R's `pred` is
     11.592099, 9.244292, 9.244292 and `se` 2.919222, 3.801531, 3.801531
     (on R 4.6.2).
   Both fits were checked on R 4.6.2 for `code` 0 and a positive
   variance diagonal. Checked by
   `ts/arima/tests.rs`.
7. **`surv.km`.** On `aml` with no groups and by `x`, under each
   `conf.type` and at `conf.int` 0.9: every LIST of every curve against
   R's `survfit` object (`time`, `n.risk`, `n.event`, `n.censor`,
   `surv`, `std.err` as `se.log`, `lower`, `upper`, `cumhaz`,
   `std.chaz`) and `se` against `summary.survfit`'s `std.err`; the
   Nonmaintained group's last row with NONE in `se.log`, `se`, `lower`
   and `upper` under each type; the times 1, 2, 3 with status 0, 1, 1
   under `"log-log"` and `"plain"`, whose first row R bounds by 1 and 1,
   and under `"arcsin"`, whose first row R bounds by NaN and the port by
   NONE; `aml` with
   `status` as BOOLEANs answering what its 0/1 form answers; the
   negative times −1, 2, 3 (status 1, 1, 0) against R; and the
   near-tied times 1, 1 + 10⁻¹⁰, 2, 3 (status 1, 1, 1, 0) giving three
   distinct times under `timefix` true and four under false. Checked by
   `surv/tests.rs`.
8. **`stat.test.logrank`.** On `aml` by `x` at ρ = 0 and ρ = 1; on
   `lung` by `sex` with `strata` `ph.ecog` (its NA row removed by the
   script); on `ovarian` by `rx`: `statistic`, `df`, `p`, `observed`,
   `expected` and `var` against R's `survdiff`. On R 4.6.2, `aml` at
   ρ = 0 is χ² 3.39639 on 1 df, p 0.06534, observed 7 and 11, expected
   10.68934 and 7.31066. At ρ = 1 the weighted `observed` is compared.
   The times 1, 2, 5, 6 with status 0, 0, 1, 1 and groups b, b, a, a,
   whose group b has no expected deaths, answer `statistic` 0, `df` 0
   and `p` 1, as R prints "Chisq= 0 on 0 degrees of freedom, p= 1" (run
   on R 4.6.2); the same times with status 0, 0, 0, 0, no event, answer
   `statistic` 0, `df` 0 and `p` 1, where R prints "Chisq= 0 on -1
   degrees of freedom, p= NA" (D284 choice 1); the
   near-tied times of criterion 7 (status 1, 1, 1, 0) by groups a, a, b,
   b under `timefix` true, against R's `survdiff`, χ² 3 with expected 1
   and 2, and under `timefix` false, against R's `survdiff` on the times
   1, 1.5, 2, 3, the same order with no near tie, χ² 2.882352941,
   observed 2 and 1, expected 0.8333333333 and 2.166666667 (on R 4.6.2),
   since R's `survdiff` stops on `timefix = FALSE` (§What R does) and
   the test depends on the times only through their order. One group is
   E101. Checked by `surv/tests.rs`.
9. **`surv.cox`.** Against R's `coxph` on:
   - `lung` (its `status` recoded 0/1) with `age` and `sex`, under Efron
     and Breslow, and under Efron at `conf.level` 0.9;
   - `ovarian` with `age` and `rx` as a factor, whose `means` are
     56.16544231 and 0 on R 4.6.2 (the `nocenter` rule), and with `rx`
     numeric, whose second mean is 1.5;
   - `lung` with `strata` `sex` and `age` alone;
   - `lung` with `age` and `sex` and weights 1 + (i mod 3) for row i,
     1-based, the weights a design column;
   - `lung` with `age` and `sex` from `init` [ 0.01 −0.4 ], whose Wald,
     score and LR tests are relative to it;
   - `lung` with `age` and `sex` and offset i/100 for row i, 1-based, the
     design's `offset`, centred as `coxph` centres it: on R 4.6.2, β
     0.02169491, −0.6260319, log-likelihoods −774.2608, −762.8314,
     3 iterations;
   - `lung` with `age` and `sex` at `iter.max` 0, answering β 0 and 0,
     `iter` 0 and both log-likelihoods −749.9098 (on R 4.6.2);
   - `lung` with `age` and `sex` at `iter.max` 1, answering β
     0.01642817, −0.4871106 and `iter` 2, as R answers with no warning
     (on R 4.6.2; D284 choice 2), and started at R's converged β (written
     to the fixture in full) answering `iter` 1, the step converged;
   - `aml`'s intercept-only design, the null model, answering `loglik`
     [ −42.72484 ] (one entry), `n` 23 and `nevent` 18 and no
     coefficient (on R 4.6.2), at the default `iter.max` and at 0 and 1,
     never refused by the singular test (§S9);
   - the near-tied times of criterion 7 with a covariate 0, 1, 0, 1,
     under `timefix` true and false.
   `coef`, `se`, `z`, `p`, `hr`, `lower`, `upper`, `means`, `loglik`,
   `lr`, `wald` and `score` to 10⁻⁸ relative, `iter` exactly. On R
   4.6.2, Efron's `lung` fit is β 0.01704533, −0.51321852, se
   0.009223273, 0.167457962, log-likelihoods −749.90980 and −742.84825,
   3 iterations; Breslow's β is 0.01701289, −0.51256479. Refused:
   - a design with a duplicated column, E106 naming it;
   - separation, n = 10, status equal to x, as §What R does lists it:
     times 1 to 10 with x alternating 1, 0 is E110; times 1 to 10 with x
     five 1s then five 0s is E101 naming x; times 10 down to 1 with the
     same x is E106;
   - `lung` with `age` and `sex` from `init` [ 1000 0 ], E101 naming
     `init`, where R stops on overflow;
   - an offset of 1000 in one row, E101 naming `design`, where R stops
     "offsets must lead to a finite risk score";
   - a design whose `dropped` is above 0, and a design without an
     intercept, each E101 naming `design`;
   - `lung` with `age`, `sex` and a copy of `age`, at `iter.max` 1 and
     at `iter.max` 0, E106 naming the copy, where R answers it with a
     variance of 0 (D285 choice 1); and at `iter.max` 1 from `init`
     0.01704533, −0.5132185, 0 (R's default fit's β, written to the
     fixture in full), the step converged, E106 naming the copy, where R
     answers `iter` 1 and the copy NA (D283 choice 14, on R 4.6.2);
   - `init` of the wrong length, E101 naming `init`.
   R's singular rule is checked by a unit test of the step that reads
   `coxfit6`'s outcome: `flag` −2 with no zero diagonal is answered, and
   a zero diagonal is E106 naming that column. The rejected first step
   at `iter.max` 1, which no known data reaches, the same step at a
   point whose information is not finite (E114, B12), and the non-finite
   log-likelihood at `init` of D284 choice 4 each have a unit test of
   the fit's loop. Checked by `surv/cox/tests.rs`.
10. **Refusals.** Each refusal §S1 to §S10 names has a test giving its
    code and the operand or key it names: the series' E101 and E103, the
    survival operands' E101 and E102, each word's options (an unread
    key of the wrong type included, §S1), the empty series, §S5's E101,
    E106 (a non-invertible Hessian, and a variance with a diagonal entry
    that is not positive, the latter by a unit test of the variance
    step on a constructed Hessian and by R's own case of a 0 diagonal,
    `rep(3, 20)` at [ 1 0 0 ] with `include.mean` false under `"ml"`),
    the `parscale` E101 on c(1, −1, 2, −2, 3, −3, 1, −1)·10¹⁵⁴, a series
    of one value at [ 0 0 1 ] refused as more parameters than n.used,
    E110, E111 and E114, §S9's E101 (no events among them, alone and
    with an `init` that overflows, which names `init`),
    E106 and E110, `groups`' texts naming `strata` under `strata`, and
    each cap of §S10 at its first refused size. Checked by each
    module's tests.
11. **The example.** `bund_examples/` gains a directory whose demo fits
    [ 2 0 0 ] to `LakeHuron` and tests its residuals by Ljung–Box at
    `lag` 10 with `fitdf` 2, estimates `aml`'s survival curves by `x`
    and compares them by the log-rank test, and fits `lung`'s Cox model
    on `age` and `sex`, each from a committed fixture; a test compares
    its output with `expected.txt`, and another holds its data to the fixture R wrote,
    as `multivariate_demo.rs` does. Checked by that test.
12. **The audits and generated files.** `PROMOTABLE.txt`,
    `bund2 effects` and `docs/arity.md` regenerated with no existing
    name line moved; `UNVARIED` extended by exactly §S11's names; the
    re-entry audits unchanged; each ported file's SPDX header as W14
    rules. Checked by the audit tests and `git diff`.

## Implementation plan

| Milestone | Scope | Criteria |
|---|---|---|
| M1 | §S2, §S3, §S4: `ts.acf`, `ts.pacf`, `ts.diff`, `stat.test.box` | 2, 3, 4 |
| M2 | §S5: `ts.arima`, with `parscale` in `minimise.rs` | 5 |
| M3 | §S6: `ts.arima.predict` | 6 |
| M4 | §S7: `surv.km`, with `aeqSurv` | 7 |
| M5 | §S8: `stat.test.logrank` | 8 |
| M6 | §S9: `surv.cox` | 9 |
| M7 | the example | 11 |

Each milestone ends with criteria 1, 10 and 12, and with CI checked after
its push. M2 needs M1's autocorrelation only for criterion 11; M4 comes
before M5 and M6, whose near-tie mapping and group reading it builds.

## Open questions

**Ruled 2026-11-28 (D282):** the owner accepted every recommendation,
"D282 W1–W14: recomendations". The "Recommended" column below is what
was ruled. The **[author]** choices that follow were not part of that
ruling.

| | Question | Options | Recommended |
|---|---|---|---|
| **W1** | Names | **A** `ts.acf`, `ts.pacf`, `ts.diff`, `ts.arima`, `ts.arima.predict`; `surv.km`, `surv.cox`; `stat.test.box`, `stat.test.logrank`. **B** everything under `stat.` (`stat.acf`, `stat.arima`, `stat.km`, `stat.cox`, …). **C** as A with `tsa.` for `ts.` | **A**: a prefix per new kind of operand (D260 C5); `ts.` and `surv.` are clear of every reference name |
| **W2** | Survival data | **A** two LISTs, `time` and `status` (0/1 or BOOLEAN), groups and strata as LISTs of labels. **B** a frame and column names. **C** a MAP of `time` and `status` | **A**: as RFC-0020's V2; a frame reaches it by `frame.column` |
| **W3** | Cox covariates | **A** RFC-0018's design MAP, `y` the time, the intercept dropped, its weights and offset used. **B** a covariate MATRIX with a `names` option | **A**: factors, interactions, names, weights and offsets come with it, and every model word takes a design |
| **W4** | Cox ties | **A** Efron (default) and Breslow. **B** also `"exact"` | **A** |
| **W5** | Near-tied times | **A** `aeqSurv`'s mapping by default, `timefix` false to turn it off, as R. **B** exact comparison only | **A**: otherwise R's fixtures disagree on times a unit conversion made unequal |
| **W6** | Where R answers NA, NaN or Inf in a curve | **A** NONE in that cell. **B** drop the row. **C** refuse | **A**: every LIST keeps a cell per time, and B12 holds |
| **W7** | ARIMA's scope | **A** `order`, `seasonal`, `period`, `include.mean`, `method`, `transform.pars`, `kappa`, `maxit`, `reltol`. **B** also `xreg`. **C** also `fixed` and `init` | **A**: B and C are self-contained later additions |
| **W8** | ARIMA's optimiser | **A** R's: RFC-0019's `vmmin` and `optimhess`, with R's `parscale` added. **B** Bund2's own, tighter | **A**: B differs from R in about the fifth digit |
| **W9** | Polynomial roots for stationarity and invertibility | **A** the companion matrix's eigenvalues by `spectrum`. **B** a port of R's `polyroot` (TOMS 419) | **A**: only moduli and a rebuild in the last places depend on it |
| **W10** | Where R warns of a failure (`optim`'s and `coxph`'s non-convergence, an infinite Cox coefficient) | **A** refuse: E110, E101 (as N6 and V6). **B** answer with a flag | **A** |
| **W11** | Missing values in a series | **A** refuse (E103 on a NONE), as the family's readers. **B** NONE as missing, pairwise in `acf`, skipped by the Kalman filter in `arima` | **A**: B can come later per word with an `na` option |
| **W12** | Survival's scope | **A** right-censored data; Kaplan–Meier unweighted; log-rank with ρ and strata; Cox with Efron or Breslow, strata, weights and offsets. **B** also counting-process (start, stop] data. **C** also residuals, concordance and `cox.zph` | **A**: research 07's list, and what the ported C handles already |
| **W13** | Which words take R fixtures (D260 C4 D) | **A** R 4.6.2 with `survival` 3.8-12 for `ts.arima`, `ts.arima.predict`, `surv.km`, `stat.test.logrank` and `surv.cox`; definitions for `ts.acf`, `ts.pacf`, `ts.diff` and `stat.test.box`, R as a second check. **B** R for every word. **C** definitions only | **A**: C4 D names Cox regression among the answers that depend on an algorithm |
| **W14** | The licence of the `survival` ports (LGPL ≥ 2) | **A** LGPL-2 §3: the ported files carry `GPL-2.0-or-later`, naming the source and the section applied; the crate's licence unchanged. **B** `LGPL-2.0-or-later` headers, the crate's licence `Apache-2.0 AND GPL-3.0-or-later AND LGPL-2.0-or-later`, `deny.toml` amended. **C** clean-room from the published papers | **A**: the licence's own section permits it, and the crate's expression already covers GPL |

**[author]** choices, D283, **RESOLVED 2026-11-28** as recommended
("D283: recommendations"): every choice as written below, choice 8 as
changed by the recommendation.
1. **Survival status codes (§S1).** INTEGER 0/1 or BOOLEAN; R's 1/2
   coding is E101.
2. **`ts.acf`'s bands (§S2).** `band` and `band.ma` are answered, though
   R draws them in `plot.acf` only.
3. **Zero variance and PACF ±1 (§S2).** E101 where R answers NaN or ±∞.
4. **`stat.test.box`'s df and p (§S4).** `lag − fitdf` < 1 is E101; p is
   the upper tail, not `1 − pchisq`.
5. **`ts.arima`'s answer (§S5).** No `aic` key under `"css"`; more
   parameters than n.used is E101; a non-positive σ² or non-finite
   log-likelihood is E101.
6. **`ts.arima.predict` on a non-invertible fit (§S6).** Answered, with
   `invertible` false.
7. **`surv.km`'s answer (§S7).** `levels` and `curves` always, one curve
   without `groups`; censoring times included; `se.log` and `se` both;
   `conf.lower` `"usual"` only.
8. **The log-rank test with fewer than two groups having expected
   deaths (§S8).** `statistic` 0, `df` 0 and `p` 1, as R answers for
   exactly one such group (ruled: changed from "no `p`"; none is D284
   choice 1); the method strings.
9. **`surv.cox`'s answer (§S9).** The null model answered; the Wald
   statistic not rounded; no concordance, residuals, robust variance
   or `cox.zph`; no events is E101. (R answers no events with every
   coefficient NA before reading `init`, `coxph.R:503-523`: the fifth
   review, SF2, which describes R and moves no ruling.)
10. **The work caps of §S10.**
11. **Tolerances.** 10⁻⁶ relative for ARIMA's fit and forecasts, 10⁻⁸
    for Cox, the general 10⁻⁹|b| + 10⁻¹² elsewhere (§Acceptance
    criteria).

Added 2026-11-28 after the first review, departures from R that no
W-ruling covers (B1, SF5, SF9):

12. **A Cox design that dropped rows (§S9).** A design whose `dropped`
    is above 0 is E101 naming `design`, since `status` cannot be aligned
    with it; R drops `Surv(time, status)` with the covariates.
13. **A Cox design without an intercept (§S9).** E101 naming `design`;
    R always gives the terms one and drops it.
14. **A singular Cox information (§S9).** E106 naming the first
    dependent column; R sets that coefficient NA and answers. That is
    R at `iter.max` 2 or more, and at 1 after a first step that
    converged; at 0, and at 1 after a step accepted or rejected, R
    answers it with a variance of 0, which is D285 (as amended after the
    fourth review, SF1).
15. **ARIMA's non-positive variance (§S5).** A variance with a diagonal
    entry that is not positive is E106, `NotPositiveDefinite`; R
    answers it, and its standard error is NaN.
16. **Lower-case method and type strings (§S1).** `"css-ml"`,
    `"box-pierce"` and the rest, where R writes `"CSS-ML"` and
    `"Box-Pierce"`; the answered `method` strings are R's.

Not a departure, and so not listed: CSS-ML's first stage at its cap is
discarded as R discards it (§S5, B2), and a negative time is accepted as
R accepts it (§S1).

**[author]** choices, D284, raised 2026-11-29 after the second review
(SF2), departures from R that neither D282 nor D283 covers, and
**RESOLVED 2026-11-29** as recommended ("D284: recommendations"):
choices 1, 3 and 4 as written, choice 2 changed.

1. **The log-rank test with no event (§S8).** `statistic` 0, `df` 0 and
   `p` 1, as choice 8 answers one group with expected deaths; R answers
   `df` −1 and p NaN (`survdiff.R:95`).
2. **`surv.cox` out of iterations at `iter.max` 1 (§S9).** Ruled
   changed: answered after one Newton step, as R answers it, where the
   draft refused E110. R's warning is gated by `maxiter > 1`
   (`coxph.fit.R:107`) on purpose (`coxfit6.c:207-208`), so one step is
   a request and not a failure, and W10 does not apply; `iter.max` 0 is
   answered too. No longer a departure.
3. **`stat.test.box` with `lag` above n − 1 (§S4).** E101 naming `lag`;
   R answers NA for the statistic and p.
4. **A log-likelihood at `init` that is not finite (§S9).** E114; R's
   `coxfit6` inverts the information there and answers
   (`coxfit6.c:212-224`). The overflows R stops on itself, in `coxph`
   (`coxph.R:486-495`, `:554-562`), are refused as R stops and are not
   part of this choice.

Not departures, and so not listed: R's singular rule on the variance's
diagonal (§S9, SF3), the offset's centring and finite-risk check (§S9,
SF4), the no-parameter ARIMA and the constant series (§S5, SF5), the
`"arcsin"` bounds at S = 1 (§S7, SF1, NONE under W6), and `iter.max` 0
(§S9) for a design that is not singular, each as R does it.

**[author]** choices, D285, raised 2026-11-29 after the third review
(SF1), a departure from R that D283 choice 14 does not describe, and
**RESOLVED 2026-11-29** as recommended ("D285: as recommended"): its
one choice as written.

1. **A singular Cox design at `iter.max` 0 or 1 (§S9).** E106 naming
   the first column whose variance diagonal is 0, whatever `coxfit6`'s
   `flag`, as at every other `iter.max`; R marks nothing there and
   answers the coefficient (`init`, or after one step) with a variance
   of 0, so its standard error is 0 and its z and p NaN
   (`coxph.fit.R:103-104`, `:125`; `lung` with a copy of `age`, R 4.6.2).
   *Amended after the fourth review (SF1):* "R marks nothing" holds at
   `iter.max` 0 and after a first step accepted or rejected; after one
   that converged, R sets the coefficient NA, and E106 there is choice
   14's departure. The ruling is unchanged, and the null model, which
   has no coefficient, is not tested (SF2).

Not a departure, and so not listed: the three outcomes of `iter.max` 1,
including the rejected step's variance at the rejected point (§S9, the
third review's SF2), answered as R answers them.

**[UNGROUNDED]**, Q70: which multiply-adds the owner's R fuses in
`stats`' `arima.c`, `filter.c` and `pacf.c` and in `survival`'s C, and
whether `survival` 3.8-12 was compiled with R's own `CFLAGS`. Q69
grounds the compiler and its default; §S12's first assumption rests on
the fusions themselves, which no disassembly read. `aeqSurv` is R code
and is not part of the question.
