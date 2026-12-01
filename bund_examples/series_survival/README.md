# series_survival

RFC-0021's words over three of R's data sets. Lake Huron's level, 1875 to
1972, is fitted as an AR(2), its residuals tested, and five years
forecast. Then two survival studies: the time to relapse in acute
myelogenous leukaemia (`aml`), with and without maintenance
chemotherapy, as Kaplan–Meier curves compared by the log-rank test; and
the survival of advanced lung cancer patients (`lung`), regressed on age
and sex by Cox's model.

    make            # run demo.bund
    make check      # run it and compare the output with expected.txt

or, without `make`, from this directory:

    bund2 demo.bund

Nothing is random, so a run prints the same lines each time. The numbers
are rounded to six decimals before they are printed.

## The output

`expected.txt` is what a run prints. A test in `crates/bund2-cli/tests`,
`series_survival_demo.rs`, runs the demo and compares the two. It is not a
golden: the reference has none of these words, so there is no oracle to
capture one from. A second test there holds the demo's data to the data
R 4.6.2 wrote into the committed fixtures in
`crates/bund2-stdlib/src/biomath/fixtures/`: Lake Huron's levels to
`arima_r.txt`, `aml` to `logrank_r.txt`, and `lung` to `cox_r.txt`, value
for value.

| | What it shows | Words | It prints |
|---|---|---|---|
| 0 | The levels as a LIST; `aml` and `lung` read from CSV text into frames | `frame.csv.parse`, `frame.nrow`, `frame.names` | 98 years; 23 and 228 patients |
| 1 | Lake Huron as an AR(2) with a mean, by exact maximum likelihood after a CSS start | `ts.arima` | ar1 1.043614, ar2 −0.249498, intercept 579.047322; σ² 0.478821, AIC 215.266445 |
| 2 | Whether the residuals are noise | `stat.test.box` | Box-Ljung Q 5.945712 on 8 df, p 0.653313 |
| 3 | 1973 to 1977 forecast | `ts.arima.predict` | 579.789559 … 579.228652, se 0.691969 … 1.268609 |
| 4 | A Kaplan–Meier curve per group, with 95% log-scale bounds | `frame.column`, `surv.km`, `frame.new`, `frame.text` | the maintained curve ends at 0.184091; the other reaches 0, its bounds NA |
| 5 | Whether the two curves differ | `stat.test.logrank` | 7 relapses against 10.689336 expected; χ² 3.396389 on 1 df, p 0.065339 |
| 6 | Hazard on age and sex | `model.matrix`, `surv.cox` | β 0.017045 and −0.513219, hazard ratios 1.017191 and 0.598566; likelihood ratio 14.123111 on 2 df |

Every printed number is R 4.6.2's, with the survival package 3.8-12, to
the six places printed: `arima(LakeHuron, order = c(2, 0, 0))`,
`Box.test(residuals(fit), lag = 10, type = "Ljung-Box", fitdf = 2)`,
`predict(fit, n.ahead = 5)`, `survfit(Surv(time, status) ~ x, aml)`,
`survdiff(Surv(time, status) ~ x, aml)` and
`coxph(Surv(time, status) ~ age + sex, lung)`, `lung`'s status recoded
to 0/1.

## Three idioms

- **Survival data is two LISTs.** A time and a status per subject, status
  1 for an event and 0 for censoring, each taken from a frame by
  `frame.column`; groups, for `surv.km`'s `groups` option and
  `stat.test.logrank`'s third operand, are a LIST of labels in the same
  order.
- **A Cox model takes a design.** `model.matrix` codes the frame, the
  time its response; `surv.cox` drops the intercept, as R's `coxph` does,
  and reads the status separately.
- **Where R answers NA, a cell is NONE.** A curve that reaches 0 has no
  log-scale bounds there; `frame.text` prints NONE as `NA`, and the
  rounding helper passes a NONE through unchanged.
