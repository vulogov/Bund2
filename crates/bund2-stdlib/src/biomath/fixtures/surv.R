# RFC-0021 criterion 7's R fixture: survfit's Kaplan-Meier curves on aml
# and on small series, with the inputs themselves, so that no test runs R
# (RFC-0021, "R is not a dependency").
#
#     Rscript surv.R > surv_r.txt
#
# Written on R 4.6.2 with survival 3.8-12. Each line is a label and a
# bracketed list at 17 significant digits; NA, NaN and Inf are written as
# R prints them. A case's lines are {case}.{key} for each of survfit's
# time, n.risk, n.event, n.censor, surv, std.err, cumhaz, std.chaz, lower
# and upper (absent under "none"), and n; {case}.strata, the rows of each
# curve, where there are groups; and {case}.se, summary.survfit's std.err
# over every row (censored = TRUE).

suppressPackageStartupMessages(library(survival))

out <- function(label, x) {
    cat(label, " [", paste(sprintf("%.17g", x), collapse = " "), "]\n", sep = "")
}

cat("# R", paste(R.version$major, R.version$minor, sep = "."),
    "survival", packageDescription("survival")$Version, "\n")
cat("# aml is the survival package's, survival 3.8-12, LGPL-2-or-later\n")

out("aml.time", aml$time)
out("aml.status", aml$status)
# x as 0 (Maintained) and 1 (Nonmaintained): its levels' order.
out("aml.x", as.integer(aml$x) - 1L)

curve <- function(case, f) {
    for (k in c("time", "n.risk", "n.event", "n.censor", "surv", "std.err",
                "cumhaz", "std.chaz", "n")) {
        out(paste0(case, ".", k), f[[k]])
    }
    if (!is.null(f$lower)) {
        out(paste0(case, ".lower"), f$lower)
        out(paste0(case, ".upper"), f$upper)
    }
    if (!is.null(f$strata)) out(paste0(case, ".strata"), f$strata)
    out(paste0(case, ".se"), summary(f, censored = TRUE)$std.err)
}

types <- c("log", "log-log", "plain", "logit", "arcsin", "none")
for (ct in types) {
    for (ci in c(0.95, 0.9)) {
        tag <- paste0(ct, ".", ci)
        curve(paste0("aml.all.", tag),
              survfit(Surv(time, status) ~ 1, data = aml,
                      conf.type = ct, conf.int = ci))
        curve(paste0("aml.x.", tag),
              survfit(Surv(time, status) ~ x, data = aml,
                      conf.type = ct, conf.int = ci))
    }
}

# The times 1, 2, 3, status 0, 1, 1: a first row with se 0.
for (ct in types) {
    curve(paste0("first.", ct),
          survfit(Surv(c(1, 2, 3), c(0, 1, 1)) ~ 1, conf.type = ct))
}

# Negative times.
curve("negative", survfit(Surv(c(-1, 2, 3), c(1, 1, 0)) ~ 1))

# Near ties: 1, 1 + 1e-10, 2, 3, status 1, 1, 1, 0.
near <- c(1, 1 + 1e-10, 2, 3)
out("near.input", near)
curve("near.fix", survfit(Surv(near, c(1, 1, 1, 0)) ~ 1))
curve("near.nofix", survfit(Surv(near, c(1, 1, 1, 0)) ~ 1, timefix = FALSE))
