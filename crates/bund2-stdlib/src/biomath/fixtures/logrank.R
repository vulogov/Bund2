# RFC-0021 criterion 8's R fixture: survdiff's log-rank and G^rho tests on
# aml, lung and ovarian and on small series, with the inputs themselves, so
# that no test runs R (RFC-0021, "R is not a dependency").
#
#     Rscript logrank.R > logrank_r.txt
#
# Written on R 4.6.2 with survival 3.8-12. Each line is a label and a
# bracketed list at 17 significant digits; NA, NaN and Inf are written as
# R prints them. A case's lines are {case}.{key} for chisq, df (survdiff's
# own, before Bund2's rulings), p (pchisq's upper tail at that df), n (the
# groups' table), obs and exp (summed over strata, as survdiff's print
# sums them) and var (by columns).

suppressPackageStartupMessages(library(survival))

out <- function(label, x) {
    cat(label, " [", paste(sprintf("%.17g", x), collapse = " "), "]\n", sep = "")
}

cat("# R", paste(R.version$major, R.version$minor, sep = "."),
    "survival", packageDescription("survival")$Version, "\n")
cat("# aml, lung and ovarian are the survival package's, survival 3.8-12,",
    "LGPL-2-or-later\n")

test <- function(case, f) {
    obs <- if (is.matrix(f$obs)) apply(f$obs, 1, sum) else f$obs
    exp <- if (is.matrix(f$exp)) apply(f$exp, 1, sum) else f$exp
    df <- sum(exp > 0) - 1
    out(paste0(case, ".chisq"), f$chisq)
    out(paste0(case, ".df"), df)
    out(paste0(case, ".p"), suppressWarnings(pchisq(f$chisq, df, lower.tail = FALSE)))
    out(paste0(case, ".n"), as.vector(f$n))
    out(paste0(case, ".obs"), obs)
    out(paste0(case, ".exp"), exp)
    out(paste0(case, ".var"), as.vector(f$var))
}

# aml: x as 0 (Maintained) and 1 (Nonmaintained), its levels' order.
out("aml.time", aml$time)
out("aml.status", aml$status)
out("aml.x", as.integer(aml$x) - 1L)
test("aml.rho0", survdiff(Surv(time, status) ~ x, data = aml))
test("aml.rho1", survdiff(Surv(time, status) ~ x, data = aml, rho = 1))
test("aml.rho05", survdiff(Surv(time, status) ~ x, data = aml, rho = 0.5))

# lung: status recoded 0/1, the row whose ph.ecog is NA removed.
l <- lung[!is.na(lung$ph.ecog), ]
out("lung.time", l$time)
out("lung.status", l$status - 1L)
out("lung.sex", l$sex)
out("lung.ecog", l$ph.ecog)
test("lung.sex", survdiff(Surv(time, status) ~ sex, data = l))
test("lung.strata", survdiff(Surv(time, status) ~ sex + strata(ph.ecog), data = l))
test("lung.strata.rho1",
     survdiff(Surv(time, status) ~ sex + strata(ph.ecog), data = l, rho = 1))
test("lung.ecog", survdiff(Surv(time, status) ~ ph.ecog, data = l))

# ovarian by rx.
out("ovarian.time", ovarian$futime)
out("ovarian.status", ovarian$fustat)
out("ovarian.rx", ovarian$rx)
test("ovarian", survdiff(Surv(futime, fustat) ~ rx, data = ovarian))

# One group with expected deaths, then none.
g <- c("b", "b", "a", "a")
test("one", survdiff(Surv(c(1, 2, 5, 6), c(0, 0, 1, 1)) ~ g))
test("none", suppressWarnings(survdiff(Surv(c(1, 2, 5, 6), c(0, 0, 0, 0)) ~ g)))

# Criterion 7's near tie, by groups a, a, b, b; then the same order with
# no near tie, R's reference for timefix false.
g <- c("a", "a", "b", "b")
test("near.fix", survdiff(Surv(c(1, 1 + 1e-10, 2, 3), c(1, 1, 1, 0)) ~ g))
test("near.nofix", survdiff(Surv(c(1, 1.5, 2, 3), c(1, 1, 1, 0)) ~ g))

# Two groups with expected deaths and a variance of 0, each subject its own
# stratum: R's solve stops, and Bund2 refuses E106.
msg <- tryCatch(survdiff(Surv(c(1, 2), c(1, 1)) ~ c("a", "b") +
                         strata(c("x", "y")))$chisq,
                error = function(e) conditionMessage(e))
cat("# singular:", msg, "\n")
