# RFC-0023 criterion 3's R fixture, and the start's working weights
# (§S3 step 2, §S11 4): nlme's lme under fixed variance weights,
# varFixed(~ v), by ML, and glm.fit's last pre-update weights, with the
# inputs themselves, so that no test runs R (CLAUDE.md, "R is not a
# dependency").
#
#     Rscript lme_weighted.R > lme_weighted_r.txt
#
# Written on R 4.6.2 with nlme 3.1-171 and MASS 7.3-66. Each line is a
# label and a bracketed list at 17 significant digits.
#
# Every factor is relevelled to byte order first, as RFC-0020's groups and
# frame.factor order labels (D278 choice 1), and written as its 1-based
# codes in that order, with a comment line "# {data}.{column} levels: ...".
#
# Cases, each lme(…, method = "ML", weights = varFixed(~ v), control =
# lmeControl(opt = "optim", msTol = 1e-12)):
#   w.orth   Orthodont, distance ~ age + Sex, ~ 1 | Subject, v = age:
#            one level;
#   w.oats   Oats, yield ~ nitro, ~ 1 | Block/Variety, v = nitro - 0.3:
#            nested levels, and a negative v, which varFixed takes by its
#            absolute value (D296);
#   w.slope  Orthodont, distance ~ age, ~ age | Subject, v = age / 10:
#            a random slope;
#   w.bact   MASS's bacteria, glmmPQL's first linear mixed fit: z ~ trt +
#            week2, ~ 1 | ID, v = invwt, z and invwt = 1/W from glm's fit
#            of y ~ trt + week2, binomial logit (glmmPQL.R:70-74, :88), y
#            as 0/1 and week2 = I(week > 2) as 0/1.
# A case's lines are {case}.{key}: coef, se, df, t, p (summary.lme's
# tTable), vcov (varFix by columns), sigma, loglik (with varFixed's
# constant), dfloglik, n, ngroups (outermost first); for each level l,
# outermost first, {case}.re{l}.sd, .corr (by columns), .effects (by
# columns) and .labels (as lme.R writes them); fitted and residuals (by
# columns, level 0 to Q, in the data's row order).
#
# glm.epil is glm(y ~ lbase * trt + lage + V4, poisson) on MASS's epil:
# glm.epil.weights is fit0$weights, the weight of glm.fit's last IRLS
# iteration formed before that iteration's solve (glm.R:245, :358-359),
# and glm.epil.iter its iterations.

suppressPackageStartupMessages({ library(nlme); library(MASS) })

out <- function(label, x) {
    cat(label, " [", paste(sprintf("%.17g", as.numeric(x)), collapse = " "), "]\n", sep = "")
}

cat("# R", paste(R.version$major, R.version$minor, sep = "."),
    "nlme", packageDescription("nlme")$Version,
    "MASS", packageDescription("MASS")$Version, "\n")
cat("# Orthodont and Oats are the nlme package's, GPL (>= 2);",
    "bacteria and epil are the MASS package's, GPL-2 | GPL-3\n")

bytes <- function(f) {
    s <- as.character(f)
    factor(s, levels = sort(unique(s), method = "radix"))
}

data(Orthodont, Oats, package = "nlme")
orth <- data.frame(distance = Orthodont$distance, age = Orthodont$age,
                   Subject = bytes(Orthodont$Subject), Sex = bytes(Orthodont$Sex))
orth$v <- orth$age
orth$v10 <- orth$age / 10
oats <- data.frame(yield = Oats$yield, nitro = Oats$nitro,
                   Block = bytes(Oats$Block), Variety = bytes(Oats$Variety))
oats$v <- oats$nitro - 0.3

bact <- data.frame(y = as.numeric(bacteria$y == "y"),
                   week2 = as.numeric(bacteria$week > 2),
                   trt = bytes(bacteria$trt), ID = bytes(bacteria$ID))
fit0 <- glm(y ~ trt + week2, family = binomial, data = bact)
bact$z <- fit0$linear.predictors + fit0$residuals
bact$invwt <- 1 / fit0$weights

epil <- data.frame(y = MASS::epil$y, lbase = MASS::epil$lbase,
                   trt = bytes(MASS::epil$trt), lage = MASS::epil$lage,
                   V4 = MASS::epil$V4)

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
dataset("orth", orth)
dataset("oats", oats)
dataset("bact", bact)
dataset("epil", epil)

tight <- lmeControl(opt = "optim", msTol = 1e-12)

level_stats <- function(f) {
    re <- f$modelStruct$reStruct
    lapply(seq_along(re), function(i) as.matrix(re[[i]]) * f$sigma^2)
}

fit <- function(case, fixed, random, d, vform) {
    f <- lme(fixed, random = random, data = d, method = "ML",
             weights = varFixed(vform), control = tight)
    s <- summary(f)
    tt <- s$tTable
    out(paste0(case, ".coef"), tt[, "Value"])
    out(paste0(case, ".se"), tt[, "Std.Error"])
    out(paste0(case, ".df"), tt[, "DF"])
    out(paste0(case, ".t"), tt[, "t-value"])
    out(paste0(case, ".p"), tt[, "p-value"])
    out(paste0(case, ".vcov"), f$varFix)
    out(paste0(case, ".sigma"), f$sigma)
    ll <- logLik(f)
    out(paste0(case, ".loglik"), as.numeric(ll))
    out(paste0(case, ".dfloglik"), attr(ll, "df"))
    out(paste0(case, ".n"), f$dims$N)
    Q <- f$dims$Q
    out(paste0(case, ".ngroups"), rev(f$dims$ngrps[1:Q]))
    psi <- rev(level_stats(f))
    re <- ranef(f)
    if (Q == 1) re <- list(re)
    grps <- f$groups
    for (l in 1:Q) {
        p <- psi[[l]]
        out(paste0(case, ".re", l, ".sd"), sqrt(diag(p)))
        out(paste0(case, ".re", l, ".corr"), cov2cor(p))
        out(paste0(case, ".re", l, ".effects"), as.matrix(re[[l]]))
        lab <- rownames(re[[l]])
        codes <- sapply(1:l, function(k) {
            col <- names(grps)[k]
            orig <- d[[col]]
            comp <- sapply(strsplit(lab, "/", fixed = TRUE), `[`, k)
            match(comp, levels(orig))
        })
        out(paste0(case, ".re", l, ".labels"), codes)
    }
    out(paste0(case, ".fitted"), fitted(f, level = 0:Q))
    out(paste0(case, ".residuals"), residuals(f, level = 0:Q))
}

fit("w.orth", distance ~ age + Sex, ~ 1 | Subject, orth, ~ v)
fit("w.oats", yield ~ nitro, ~ 1 | Block/Variety, oats, ~ v)
fit("w.slope", distance ~ age, ~ age | Subject, orth, ~ v10)
fit("w.bact", z ~ trt + week2, ~ 1 | ID, bact, ~ invwt)

g <- glm(y ~ lbase * trt + lage + V4, family = poisson, data = epil)
out("glm.epil.coef", coef(g))
out("glm.epil.weights", g$weights)
out("glm.epil.iter", g$iter)
