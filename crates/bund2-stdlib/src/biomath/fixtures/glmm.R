# RFC-0023 criterion 4's R fixture: MASS's glmmPQL, with its start and the
# ratio its loop tests at every iteration (§S11 1, §S11 4), and the inputs
# themselves, so that no test runs R (CLAUDE.md, "R is not a dependency").
#
#     Rscript glmm.R > glmm_r.txt
#
# Written on R 4.6.2 with MASS 7.3-66 and nlme 3.1-171. Each line is a
# label and a bracketed list at 17 significant digits.
#
# Every factor is relevelled to byte order first, as RFC-0020's groups and
# frame.factor order labels (D278 choice 1), and written as its 1-based
# codes in that order, with a comment line "# {data}.{column} levels: ...".
#
# Every fit is glmmPQL(…, control = lmeControl(opt = "optim", msTol =
# 1e-12), verbose = FALSE). The ratio Σ(η − η_old)²/Ση² of each iteration,
# the start's z and W (glmmPQL.R:71-74) and the least W of every update
# (:103) are recorded by `traced`, glmmPQL's own text with four lines
# inserted, and each traced fit is checked identical to MASS's.
#
# Cases:
#   g.bact    bacteria, y ~ trt + week2, ~ 1 | ID, binomial logit; y as 0/1
#             and week2 = I(week > 2) as 0/1;
#   g.probit  the same, binomial probit;
#   g.epil    epil, y ~ lbase * trt + lage + V4, ~ 1 | subject, poisson log;
#   g.trials  bacteria by ID and week2: the share of y over its count, the
#             count as weights, ~ trt + week2, ~ 1 | ID, binomial logit;
#   g.offset  epil, y ~ trt + lage + V4 + offset(lb4), lb4 = log(base/4),
#             ~ 1 | subject, poisson log;
#   g.slope   bacteria, y ~ trt + week2, ~ week2 | ID, binomial logit;
#   g.neg     synthetic, y ~ x, ~ 1 | id, binomial log, whose updates reach
#             μ > 1, so W < 0, answered by √|W| (D296).
# A case's lines are {case}.{key}: coef, se, df, t, p (summary's tTable),
# vcov (varFix by columns), sigma, dfloglik (logLik.glmmPQL's df), n,
# ngroups (outermost first); for each level l, {case}.re{l}.sd, .corr,
# .effects (by columns) and .labels; fitted (levels 0 to Q, by columns,
# the offset added) and residuals (levels 0 to Q, by columns); mu
# (the family's linkinv of the innermost fitted values); start.z and start.w;
# ratio (one per iteration); iter (the lme fits made); wmin (the least W of
# the updates, absent with no update).

suppressPackageStartupMessages({ library(nlme); library(MASS) })

out <- function(label, x) {
    cat(label, " [", paste(sprintf("%.17g", as.numeric(x)), collapse = " "), "]\n", sep = "")
}

cat("# R", paste(R.version$major, R.version$minor, sep = "."),
    "MASS", packageDescription("MASS")$Version,
    "nlme", packageDescription("nlme")$Version, "\n")
cat("# bacteria and epil are the MASS package's, GPL-2 | GPL-3;",
    "the script's traced glmmPQL is MASS's text\n")

bytes <- function(f) {
    s <- as.character(f)
    factor(s, levels = sort(unique(s), method = "radix"))
}

bact <- data.frame(y = as.numeric(bacteria$y == "y"),
                   week2 = as.numeric(bacteria$week > 2),
                   trt = bytes(bacteria$trt), ID = bytes(bacteria$ID))
agg <- aggregate(y ~ ID + week2 + trt, data = bact,
                 FUN = function(v) c(k = sum(v), n = length(v)))
bagg <- data.frame(p = agg$y[, "k"] / agg$y[, "n"], n = agg$y[, "n"],
                   week2 = agg$week2, trt = bytes(agg$trt), ID = bytes(agg$ID))
epil <- data.frame(y = MASS::epil$y, lbase = MASS::epil$lbase,
                   trt = bytes(MASS::epil$trt), lage = MASS::epil$lage,
                   V4 = MASS::epil$V4, subject = bytes(MASS::epil$subject),
                   lb4 = log(MASS::epil$base / 4))
set.seed(2)
neg <- data.frame(id = bytes(rep(sprintf("g%02d", 1:12), each = 8)),
                  x = rep(seq(0, 1, length = 8), 12))
neg$y <- rbinom(96, 1, pmin(exp(-0.9 + 0.5 * neg$x +
                                rep(rnorm(12, 0, 0.6), each = 8)), 0.97))

dataset <- function(name, d) {
    for (col in names(d)) {
        x <- d[[col]]
        if (is.factor(x)) {
            cat("# ", name, ".", col, " levels: ", paste(levels(x), collapse = " | "),
                "\n", sep = "")
            out(paste0(name, ".", col), as.integer(x))
        } else {
            out(paste0(name, ".", col), x)
        }
    }
}
dataset("bact", bact)
dataset("bagg", bagg)
dataset("epil", epil)
dataset("neg", neg)

# glmmPQL's text, with the records inserted after the start (:74), after
# the update of eta (:98) and after the update of wz (:103).
src <- deparse(MASS::glmmPQL)
insert <- function(src, pattern, line) {
    i <- grep(pattern, src, fixed = TRUE)
    stopifnot(length(i) == 1L)
    append(src, line, after = i)
}
src <- insert(src, "wz <- fit0$weights", ".rec$z0 <- zz; .rec$w0 <- wz")
src <- insert(src, "eta <- fitted(fit) + off",
              ".rec$ratio <- c(.rec$ratio, sum((eta - etaold)^2)/sum(eta^2))")
src <- insert(src, "wz <- w * mu.eta.val^2/fam$variance(mu)",
              ".rec$wmin <- min(.rec$wmin, wz)")
home <- new.env(parent = environment(MASS::glmmPQL))
.rec <- new.env()
assign(".rec", .rec, envir = home)
traced <- eval(parse(text = src))
environment(traced) <- home

tight <- lmeControl(opt = "optim", msTol = 1e-12)

level_stats <- function(f) {
    re <- f$modelStruct$reStruct
    lapply(seq_along(re), function(i) as.matrix(re[[i]]) * f$sigma^2)
}

case <- function(name, fixed, random, family, d, weights = NULL) {
    rm(list = ls(.rec), envir = .rec)
    .rec$ratio <- numeric(0)
    .rec$wmin <- Inf
    args <- list(fixed = fixed, random = random, family = family, data = d,
                 control = tight, verbose = FALSE)
    if (!is.null(weights)) args$weights <- weights
    f <- do.call(traced, args)
    g <- do.call(MASS::glmmPQL, args)
    stopifnot(identical(fixef(f), fixef(g)), identical(fitted(f), fitted(g)))
    s <- summary(f)
    tt <- s$tTable
    out(paste0(name, ".coef"), tt[, "Value"])
    out(paste0(name, ".se"), tt[, "Std.Error"])
    out(paste0(name, ".df"), tt[, "DF"])
    out(paste0(name, ".t"), tt[, "t-value"])
    out(paste0(name, ".p"), tt[, "p-value"])
    out(paste0(name, ".vcov"), f$varFix)
    out(paste0(name, ".sigma"), f$sigma)
    out(paste0(name, ".dfloglik"), attr(logLik(f), "df"))
    out(paste0(name, ".n"), f$dims$N)
    Q <- f$dims$Q
    out(paste0(name, ".ngroups"), rev(f$dims$ngrps[1:Q]))
    psi <- rev(level_stats(f))
    re <- ranef(f)
    if (Q == 1) re <- list(re)
    grps <- f$groups
    for (l in 1:Q) {
        p <- psi[[l]]
        out(paste0(name, ".re", l, ".sd"), sqrt(diag(p)))
        out(paste0(name, ".re", l, ".corr"), cov2cor(p))
        out(paste0(name, ".re", l, ".effects"), as.matrix(re[[l]]))
        lab <- rownames(re[[l]])
        codes <- sapply(1:l, function(k) {
            col <- names(grps)[k]
            comp <- sapply(strsplit(lab, "/", fixed = TRUE), `[`, k)
            match(comp, levels(d[[col]]))
        })
        out(paste0(name, ".re", l, ".labels"), codes)
    }
    out(paste0(name, ".fitted"), f$fitted)
    out(paste0(name, ".residuals"), f$residuals)
    out(paste0(name, ".mu"), predict(f, type = "response"))
    out(paste0(name, ".start.z"), .rec$z0)
    out(paste0(name, ".start.w"), .rec$w0)
    out(paste0(name, ".ratio"), .rec$ratio)
    out(paste0(name, ".iter"), length(.rec$ratio))
    if (is.finite(.rec$wmin)) out(paste0(name, ".wmin"), .rec$wmin)
}

case("g.bact", y ~ trt + week2, ~ 1 | ID, binomial, bact)
case("g.probit", y ~ trt + week2, ~ 1 | ID, binomial(link = "probit"), bact)
case("g.epil", y ~ lbase * trt + lage + V4, ~ 1 | subject, poisson, epil)
case("g.trials", p ~ trt + week2, ~ 1 | ID, binomial, bagg, weights = bagg$n)
case("g.offset", y ~ trt + lage + V4 + offset(lb4), ~ 1 | subject, poisson, epil)
case("g.slope", y ~ trt + week2, ~ week2 | ID, binomial, bact)
case("g.neg", y ~ x, ~ 1 | id, binomial(link = "log"), neg)
