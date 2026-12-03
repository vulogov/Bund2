# RFC-0022 criterion 3's R fixture: nlme's lme on Orthodont, Rail,
# ergoStool and Oats and on one synthetic fit, with the inputs themselves,
# so that no test runs R (RFC-0022, "R is not a dependency").
#
#     Rscript lme.R > lme_r.txt
#
# Written on R 4.6.2 with nlme 3.1-171. Each line is a label and a
# bracketed list at 17 significant digits.
#
# Every factor is relevelled to byte order first, as RFC-0020's groups
# and frame.factor order labels (D278 choice 1): Orthodont's Sex is
# stored Male, then Female, and its Subject, Rail's Rail, ergoStool's
# Subject and Oats' Block are ordered factors in an order of their own.
# Each data set's lines are {data}.{column}; a factor is written as its
# codes, 1-based, in that byte order, and its levels in that order are
# given in a comment line "# {data}.{column} levels: ...".
#
# A fit's lines are {case}.{key}: coef, se, df, t, p (summary.lme's
# tTable), vcov (varFix by columns), sigma, loglik, aic, bic, dfloglik
# (attr(logLik, "df")), n, ngroups (per level, outermost first); for each
# level l, outermost first (1 is the outermost), {case}.re{l}.sd,
# .corr (by columns), .effects (by columns) and .labels (each group's
# label as codes: the level's own code, after the codes of the levels
# outside it, one column per level, by columns); fitted and residuals
# (by columns, level 0 to Q, in the data's row order). The fits are
# lmeControl(opt = "optim", msTol = 1e-12), RFC-0022 X3 as amended;
# {case}.nlminb.{key} are the same fit by R's default optimiser, for
# coef, loglik, sigma and sd.

suppressPackageStartupMessages(library(nlme))

out <- function(label, x) {
    cat(label, " [", paste(sprintf("%.17g", as.numeric(x)), collapse = " "), "]\n", sep = "")
}

cat("# R", paste(R.version$major, R.version$minor, sep = "."),
    "nlme", packageDescription("nlme")$Version, "\n")
cat("# Orthodont, Rail, ergoStool and Oats are the nlme package's,",
    "nlme 3.1-171, GPL (>= 2)\n")

bytes <- function(f) {
    s <- as.character(f)
    factor(s, levels = sort(unique(s), method = "radix"))
}

data(Orthodont, Rail, ergoStool, Oats, package = "nlme")
orth <- data.frame(distance = Orthodont$distance, age = Orthodont$age,
                   Subject = bytes(Orthodont$Subject), Sex = bytes(Orthodont$Sex))
cat("# Orthodont.Sex as stored:", levels(Orthodont$Sex), "\n")
rail <- data.frame(travel = Rail$travel, Rail = bytes(Rail$Rail))
ergo <- data.frame(effort = ergoStool$effort, Type = bytes(ergoStool$Type),
                   Subject = bytes(ergoStool$Subject))
oats <- data.frame(yield = Oats$yield, nitro = Oats$nitro,
                   Block = bytes(Oats$Block), Variety = bytes(Oats$Variety))
synth <- data.frame(y = c(3.1, 2.4, 5.0, 4.2, 3.3, 3.9, 6.1, 2.2, 4.8, 3.7),
                    g = bytes(c(1, 1, 2, 2, 3, 3, 4, 5, 6, 7)))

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
dataset("rail", rail)
dataset("ergo", ergo)
dataset("oats", oats)
dataset("synth", synth)

tight <- lmeControl(opt = "optim", msTol = 1e-12)

level_stats <- function(f) {
    # Ψ/σ² per level, innermost first as the reStruct holds them.
    re <- f$modelStruct$reStruct
    lapply(seq_along(re), function(i) as.matrix(re[[i]]) * f$sigma^2)
}

fit <- function(case, fixed, random, d, method = "REML") {
    f <- lme(fixed, random = random, data = d, method = method, control = tight)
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
    out(paste0(case, ".aic"), AIC(f))
    out(paste0(case, ".bic"), BIC(f))
    out(paste0(case, ".dfloglik"), attr(ll, "df"))
    out(paste0(case, ".n"), f$dims$N)
    Q <- f$dims$Q
    out(paste0(case, ".ngroups"), rev(f$dims$ngrps[1:Q]))
    psi <- rev(level_stats(f))          # outermost first
    re <- ranef(f)
    if (Q == 1) re <- list(re)
    grps <- f$groups                    # in the data's row order
    for (l in 1:Q) {
        p <- psi[[l]]
        out(paste0(case, ".re", l, ".sd"), sqrt(diag(p)))
        out(paste0(case, ".re", l, ".corr"), cov2cor(p))
        out(paste0(case, ".re", l, ".effects"), as.matrix(re[[l]]))
        # Each group's label, as the codes of this level and those outside it.
        lab <- rownames(re[[l]])
        codes <- sapply(1:l, function(k) {
            col <- names(grps)[k]
            orig <- d[[col]]
            # the k-th component of the pasted label
            comp <- sapply(strsplit(lab, "/", fixed = TRUE), `[`, k)
            match(comp, levels(orig))
        })
        out(paste0(case, ".re", l, ".labels"), codes)
    }
    out(paste0(case, ".fitted"), fitted(f, level = 0:Q))
    out(paste0(case, ".residuals"), residuals(f, level = 0:Q))
    # R's default optimiser, for the second check.
    g <- lme(fixed, random = random, data = d, method = method)
    out(paste0(case, ".nlminb.coef"), fixef(g))
    out(paste0(case, ".nlminb.loglik"), as.numeric(logLik(g)))
    out(paste0(case, ".nlminb.sigma"), g$sigma)
    out(paste0(case, ".nlminb.sd"),
        unlist(lapply(rev(level_stats(g)), function(p) sqrt(diag(p)))))
}

fit("orth.slope", distance ~ age, ~ age | Subject, orth)
fit("rail", travel ~ 1, ~ 1 | Rail, rail)
fit("ergo", effort ~ Type, ~ 1 | Subject, ergo)
fit("orth.sex.ml", distance ~ age + Sex, ~ 1 | Subject, orth, method = "ML")
fit("oats.nitro", yield ~ nitro, ~ 1 | Block/Variety, oats)
fit("orth.slope.ml", distance ~ age, ~ age | Subject, orth, method = "ML")
fit("oats.variety", yield ~ nitro + Variety, ~ 1 | Block/Variety, oats)
fit("synth", y ~ 1, ~ 1 | g, synth)
