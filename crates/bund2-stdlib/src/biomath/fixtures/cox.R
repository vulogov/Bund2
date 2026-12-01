# RFC-0021 criterion 9's R fixture: coxph's fits on lung, ovarian and aml
# and on small series, with the inputs themselves, so that no test runs R
# (RFC-0021, "R is not a dependency").
#
#     Rscript cox.R > cox_r.txt
#
# Written on R 4.6.2 with survival 3.8-12. Each line is a label and a
# bracketed list at 17 significant digits; NA, NaN and Inf are written as
# R prints them. A fit's lines are {case}.{key} for coef, se, z, p, hr,
# lower and upper (at the case's conf.level), means, loglik, lr, wald and
# score (each statistic, df, p), iter, n, nevent and var (by columns).
# A fit R answers and Bund2 refuses has its R answer written as comment
# lines, "# {case}: ...", for the record.

suppressPackageStartupMessages(library(survival))

out <- function(label, x) {
    cat(label, " [", paste(sprintf("%.17g", x), collapse = " "), "]\n", sep = "")
}

cat("# R", paste(R.version$major, R.version$minor, sep = "."),
    "survival", packageDescription("survival")$Version, "\n")
cat("# aml, lung and ovarian are the survival package's, survival 3.8-12,",
    "LGPL-2-or-later\n")

fit <- function(case, f, conf = 0.95, init = NULL) {
    beta <- coef(f)
    se <- sqrt(diag(f$var))
    z <- qnorm((1 + conf) / 2, 0, 1)
    df <- sum(!is.na(beta))
    lr <- -2 * (f$loglik[1] - f$loglik[2])
    out(paste0(case, ".coef"), beta)
    out(paste0(case, ".se"), se)
    out(paste0(case, ".z"), beta / se)
    out(paste0(case, ".p"), pchisq((beta / se)^2, 1, lower.tail = FALSE))
    out(paste0(case, ".hr"), exp(beta))
    out(paste0(case, ".lower"), exp(beta - z * se))
    out(paste0(case, ".upper"), exp(beta + z * se))
    out(paste0(case, ".means"), f$means)
    out(paste0(case, ".loglik"), f$loglik)
    out(paste0(case, ".lr"), c(lr, df, pchisq(lr, df, lower.tail = FALSE)))
    out(paste0(case, ".wald"),
        c(f$wald.test, df, pchisq(as.vector(f$wald.test), df, lower.tail = FALSE)))
    out(paste0(case, ".score"),
        c(f$score, df, pchisq(f$score, df, lower.tail = FALSE)))
    out(paste0(case, ".iter"), f$iter)
    out(paste0(case, ".n"), f$n)
    out(paste0(case, ".nevent"), f$nevent)
    out(paste0(case, ".var"), as.vector(f$var))
}

said <- function(case, expr) {
    w <- character(0)
    r <- withCallingHandlers(
        tryCatch(expr, error = function(e) paste("stop:", conditionMessage(e))),
        warning = function(m) {
            w <<- c(w, conditionMessage(m))
            invokeRestart("muffleWarning")
        })
    if (is.character(r)) cat("# ", case, ": ", r, "\n", sep = "")
    else cat("# ", case, ": coef ", paste(format(coef(r), digits = 10), collapse = " "),
             "; var diag ", paste(format(diag(r$var), digits = 10), collapse = " "),
             "; iter ", r$iter, "\n", sep = "")
    for (m in w) cat("# ", case, " warns: ", m, "\n", sep = "")
}

# lung, status recoded 0/1; i is the row, 1-based.
l <- lung
l$status <- l$status - 1L
n <- nrow(l)
l$w <- 1 + (seq_len(n) %% 3)
l$o <- seq_len(n) / 100
out("lung.time", l$time)
out("lung.status", l$status)
out("lung.age", l$age)
out("lung.sex", l$sex)

a <- coxph(Surv(time, status) ~ age + sex, l)
fit("lung.efron", a)
fit("lung.efron.90", a, conf = 0.9)
fit("lung.breslow", coxph(Surv(time, status) ~ age + sex, l, ties = "breslow"))
fit("lung.strata", coxph(Surv(time, status) ~ age + strata(sex), l))
fit("lung.weights", coxph(Surv(time, status) ~ age + sex, l, weights = w))
fit("lung.init", coxph(Surv(time, status) ~ age + sex, l, init = c(0.01, -0.4)))
fit("lung.offset", coxph(Surv(time, status) ~ age + sex + offset(o), l))
fit("lung.iter0", coxph(Surv(time, status) ~ age + sex, l, iter.max = 0))
fit("lung.iter1", coxph(Surv(time, status) ~ age + sex, l, iter.max = 1))
out("lung.converged", coef(a))
fit("lung.iter1.converged",
    coxph(Surv(time, status) ~ age + sex, l, iter.max = 1, init = coef(a)))

# ovarian: rx as a factor and as a number.
out("ovarian.time", ovarian$futime)
out("ovarian.status", ovarian$fustat)
out("ovarian.age", ovarian$age)
out("ovarian.rx", ovarian$rx)
fit("ovarian.factor", coxph(Surv(futime, fustat) ~ age + factor(rx), ovarian))
fit("ovarian.numeric", coxph(Surv(futime, fustat) ~ age + rx, ovarian))

# aml's null model, at the default iter.max and at 0 and 1.
out("aml.time", aml$time)
out("aml.status", aml$status)
for (it in c(20, 0, 1)) {
    f <- coxph(Surv(time, status) ~ 1, aml, iter.max = it)
    out(paste0("aml.null", it, ".loglik"), f$loglik)
    out(paste0("aml.null", it, ".n"), f$n)
    out(paste0("aml.null", it, ".nevent"), f$nevent)
}

# Criterion 7's near tie with a covariate 0, 1, 0, 1, under timefix true
# and false.
near <- data.frame(t = c(1, 1 + 1e-10, 2, 3), s = c(1, 1, 1, 0), x = c(0, 1, 0, 1))
fit("near.fix", coxph(Surv(t, s) ~ x, near))
fit("near.nofix", coxph(Surv(t, s) ~ x, near, timefix = FALSE))

# A first step rejected at iter.max 1: the log-likelihood falls, so beta
# stays init, loglik is l(init) twice and iter 2 (found by a search over
# small random sets, set.seed(2)).
rej <- data.frame(t = c(15, 6, 19, 8, 1, 13), s = c(1, 1, 1, 1, 0, 1),
                  x = c(-0.7, 6, -0.4, 1.3, 2.9, -1.2))
out("reject.time", rej$t)
out("reject.status", rej$s)
out("reject.x", rej$x)
fit("reject", coxph(Surv(t, s) ~ x, rej, iter.max = 1, init = -3.1))

# What Bund2 refuses, and what R does there.
sep <- function(t, x) data.frame(t = t, s = x, x = x)
said("sep.alternating", coxph(Surv(t, s) ~ x, sep(1:10, rep(c(1, 0), 5))))
said("sep.blocks", coxph(Surv(t, s) ~ x, sep(1:10, rep(c(1, 0), each = 5))))
said("sep.reversed", coxph(Surv(t, s) ~ x, sep(10:1, rep(c(1, 0), each = 5))))
said("init.overflow", coxph(Surv(time, status) ~ age + sex, l, init = c(1000, 0)))
said("init.length", coxph(Surv(time, status) ~ age + sex, l, init = c(0.01)))
l$o1000 <- c(1000, rep(0, n - 1))
said("offset.1000", coxph(Surv(time, status) ~ age + sex + offset(o1000), l))
l$age2 <- l$age
said("copy.default", coxph(Surv(time, status) ~ age + sex + age2, l))
said("copy.iter1", coxph(Surv(time, status) ~ age + sex + age2, l, iter.max = 1))
said("copy.iter0", coxph(Surv(time, status) ~ age + sex + age2, l, iter.max = 0))
said("copy.iter1.converged",
     coxph(Surv(time, status) ~ age + sex + age2, l, iter.max = 1,
           init = c(coef(a), 0)))
l0 <- l
l0$status <- 0L
said("no.events", coxph(Surv(time, status) ~ age + sex, l0))
