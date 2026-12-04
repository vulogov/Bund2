# mixed_mcmc

RFC-0022's words over R's `Orthodont` data: the distance from the
pituitary to the pterygomaxillary fissure, in millimetres, of 27
children measured at ages 8, 10, 12 and 14. The growth curves are fitted
as a linear mixed-effects model, a line per child about the population's.
Then a small Bayesian model, the mean and spread of the distances at age
14, is sampled by both samplers, four seeded chains each, and the chains
are checked by the effective sample size and R̂.

    make            # run demo.bund
    make check      # run it and compare the output with expected.txt

or, without `make`, from this directory:

    bund2 demo.bund

The chains are seeded, so a run prints the same lines each time. The
fit's numbers are rounded to six decimals before they are printed, the
chains' to four.

## The output

`expected.txt` is what a run prints. A test in `crates/bund2-cli/tests`,
`mixed_mcmc_demo.rs`, runs the demo and compares the two. It is not a
golden: the reference has none of these words, so there is no oracle to
capture one from. A second test there holds the demo's data to the data
R 4.6.2 wrote into the committed fixture
`crates/bund2-stdlib/src/biomath/fixtures/lme_r.txt`, value for value.

| | What it shows | Words | It prints |
|---|---|---|---|
| 0 | `Orthodont` read from CSV text into a frame | `frame.csv.parse`, `frame.nrow`, `frame.names` | 108 measurements |
| 1 | Growth curves: distance on age, with each child's own intercept and slope, by REML | `fit.lme` | intercept 16.761111, slope 0.660185; σ 1.31004; random sds 2.327045 and 0.226428, correlation −0.609337; AIC 454.636686 |
| 2 | The distances at age 14, normal with flat priors on μ and log σ, as a log posterior | `frame.filter`, `frame.column`, `stat.mean`, `stat.var` | n 27, ȳ 26.092593, S 199.018519 |
| 3 | Four random-walk Metropolis chains, each seeded from `rng.derive` | `rng.seed`, `mcmc.metropolis`, `mcmc.ess`, `mcmc.rhat` | acceptance about 0.47; ESS 705 and 954; R̂ ≤ 1.006, multivariate 1.0055 |
| 4 | Four slice-sampler chains, from the same starts | `mcmc.slice`, `mcmc.ess`, `mcmc.rhat` | ESS 7450 and 7798; R̂ ≤ 1.0007 |

Section 1's numbers are R 4.6.2's with nlme 3.1-171, to the six places
printed: `lme(distance ~ age, Orthodont, random = ~ age | Subject,
control = lmeControl(opt = "optim", msTol = 1e-12))`, the fit RFC-0022's
criterion 3 holds `fit.lme` to within 10⁻⁶ (`orth.slope` in the fixture).

Sections 3 and 4 are Bund2's own: R has neither Bund2's generator nor
its samplers, so there is no R answer for a chain. They can be checked
against the exact posterior instead. With flat priors on μ and log σ,
μ's posterior mean is ȳ, 26.0926, with sd √(S/(n(n − 3))), 0.554, and
σ's is √(S/2)·Γ((n − 2)/2)/Γ((n − 1)/2), 2.8498. Metropolis's pooled
means are 26.0860 and 2.8533, the slice sampler's 26.0787 and 2.8486:
each within about two Monte Carlo standard errors, sd/√ESS.

`mcmc.ess` is `coda`'s `effectiveSize` and `mcmc.rhat` its `gelman.diag`,
each held to R within 10⁻⁹ by RFC-0022's criteria 7 and 8. Values near 1
mean the four chains, started far apart, now agree.

## Three idioms

- **A log density is a lambda.** It takes x, a LIST of the parameters,
  and leaves the log of the target density up to a constant. Data it
  needs are read once into variables, and the lambda reads them, here
  n, ȳ and S. `float.-Inf` would mark a point outside the support.
- **One chain per call.** Several chains are several calls, each after
  its own seed: `2026 rng.seed` once, eight `rng.derive` seeds taken
  from it, and `s rng.seed` before each chain. A LIST of the chains'
  `draws` MATRIXes is what `mcmc.ess` and `mcmc.rhat` read.
- **A column of a MATRIX** is the MATRIX times a unit vector by
  `linalg.mulv`: exact, since every other term is a draw times 0.
