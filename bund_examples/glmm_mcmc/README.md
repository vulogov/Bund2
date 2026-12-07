# glmm_mcmc

RFC-0023's words over the MASS package's `bacteria` data: tests for
H. influenzae in 50 children with otitis media in the Northern Territory
of Australia, at weeks 0, 2, 4, 6 and 11, 220 tests in all, under a
placebo, a drug, or the drug with extra encouragement to take it. The
chance of a positive test is fitted as a logistic mixed model, an
intercept per child about the population's. Then a small Bayesian
logistic model, the chance of a positive test before and after week 2,
is sampled by the slice sampler, four seeded chains, and the chains are
summarised by `coda`'s summary, highest posterior density intervals and
Geweke's diagnostic.

    make            # run demo.bund
    make check      # run it and compare the output with expected.txt

or, without `make`, from this directory:

    bund2 demo.bund

The chains are seeded, so a run prints the same lines each time. The
fit's numbers are rounded to six decimals before they are printed, the
chains' to four.

## The output

`expected.txt` is what a run prints. A test in `crates/bund2-cli/tests`,
`glmm_mcmc_demo.rs`, runs the demo and compares the two. It is not a
golden: the reference has none of these words, so there is no oracle to
capture one from. A second test there holds the demo's data to the data
R 4.6.2 wrote into the committed fixture
`crates/bund2-stdlib/src/biomath/fixtures/glmm_r.txt`, value for value.

| | What it shows | Words | It prints |
|---|---|---|---|
| 0 | `bacteria` read from CSV text into a frame, the treatment made a factor | `frame.csv.parse`, `frame.factor`, `frame.nrow`, `frame.names` | 220 tests |
| 1 | A positive test on the treatment and on week > 2, an intercept per child, by penalised quasi-likelihood | `fit.glmm` | coefficients 2.164659, 0.493028, 1.247355, −1.607257; σ 0.780051; random sd 1.410637; 50 children; 6 PQL iterations; no likelihood |
| 2 | Before and after week 2, logit p = a and logit q = a + b with flat priors, as a log posterior | `frame.filter`, `frame.column`, `vec.sum` | 85 positive of 94, 92 of 126 |
| 3 | Four slice-sampler chains, each seeded from `rng.derive`, started far apart | `rng.seed`, `rng.derive`, `mcmc.slice` | about 24 200 evaluations a chain |
| 4 | The chains pooled: means, sds, quantiles, and the naive and time-series standard errors | `mcmc.summary` | means 2.2928 and −1.2886, ts.se 0.0111 and 0.0123 |
| 5 | Each chain's shortest interval holding 95% of its draws | `mcmc.hpd` | a about [1.6, 3.0], b about [−2.1, −0.5] |
| 6 | Each chain's first 10% against its last 50% | `mcmc.geweke` | every \|z\| below 1.4 |

Section 1's numbers are R 4.6.2's with MASS 7.3-66 and nlme 3.1-171, to
the six places printed: `glmmPQL(y ~ trt + week2, random = ~ 1 | ID,
family = binomial, data = bact)`, the fit RFC-0023's criterion 4 holds
`fit.glmm` to (`g.bact` in the fixture). The treatments are coded
against the first level, "drug", so a placebo's log-odds are 1.25 higher.

Sections 3 to 6 are Bund2's own: R has neither Bund2's generator nor its
sampler, so there is no R answer for a chain. They can be checked
against the exact posterior instead. With flat priors on a and b, a and
c = a + b are independent, each the logit of a Beta: a's of Beta(85, 9),
c's of Beta(92, 34). So a's posterior mean is ψ(85) − ψ(9), 2.2961, with
sd √(ψ′(85) + ψ′(9)), 0.3596, and b's is ψ(92) − ψ(34) − ψ(85) + ψ(9),
−1.2914, with sd 0.4125. The pooled means are 2.2928 and −1.2886, each
within 0.3 of its time-series standard error, and the sds 0.3585 and
0.4120.

`mcmc.summary` is `coda`'s `summary.mcmc`, `mcmc.hpd` its `HPDinterval`
and `mcmc.geweke` its `geweke.diag`, held to R by RFC-0023's criteria 5
to 8. The time-series standard errors are about 2.7 times the naive
ones: neighbouring draws of a chain are alike. A Geweke z within about
±2 says the start of a chain and its second half agree.

## Three idioms

- **A factor is made, not read.** `frame.csv.parse` reads a label as a
  STRING; `"trt" frame.factor` makes the column a factor, its levels its
  distinct values sorted by bytes, as R's are here. A grouping column
  may stay STRINGs.
- **Operands go deepest first, the top the left operand.** `x y -` is
  y − x, so the log posterior pushes each subtracted term before the
  term it is subtracted from.
- **A log density must not overflow.** log(1 + eᵃ) by `math.exp` and
  `math.log1p` overflows past a = 709, and the slice sampler's stepping
  out goes that far; (a + |a|)/2 + log1p(e^−|a|) is the same number and
  never does.

`mcmc.hpd` and `mcmc.geweke` answer as their operand is: one chain's
`draws` a MAP, a LIST of chains a LIST of MAPs, one per chain.
