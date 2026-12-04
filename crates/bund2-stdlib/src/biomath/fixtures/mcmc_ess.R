# SPDX-License-Identifier: GPL-2.0-or-later
#
# RFC-0022 criterion 7's R fixture: coda's effective sample size, with the
# chains themselves, so that no test runs R (RFC-0022, "R is not a
# dependency").
#
#     Rscript mcmc_ess.R > mcmc_ess_r.txt
#
# Written on R 4.6.2. coda is not installed (RFC-0022 X12): spectrum0.ar
# and effectiveSize below are coda 0.19-4.1's text (R/heidel.R:71-91 and
# :93-109), "GPL (>= 2)", copied verbatim, so this script is
# GPL-2.0-or-later (D289 5). They run over R's own ar and lm. The three
# shims before them stand in for the coda functions they call and do
# nothing else.
#
# Each case's lines are ess.{case}.dims [chains, rows, columns];
# ess.{case}.chain{c} [the chain's cells, by columns, at 17 significant
# digits]; ess.{case}.order [ar's selected order per chain and variable];
# and ess.{case}.answer [effectiveSize per variable].

out <- function(label, x) {
    cat(label, " [", paste(sprintf("%.17g", as.numeric(x)), collapse = " "), "]\n", sep = "")
}

cat("# R", paste(R.version$major, R.version$minor, sep = "."),
    "with coda 0.19-4.1's spectrum0.ar and effectiveSize, GPL (>= 2)\n")

## Shims for coda's classes: a LIST of chains is an mcmc.list.
is.mcmc.list <- function(x) inherits(x, "mcmc.list")
as.mcmc <- function(x) x
mcmc.list <- function(...) structure(list(...), class = "mcmc.list")

## coda 0.19-4.1, R/heidel.R:71-91.
"spectrum0.ar" <- function(x)
{
  x <- as.matrix(x)
  v0 <- order <- numeric(ncol(x))
  names(v0) <- names(order) <- colnames(x)
  z <- 1:nrow(x)
  for (i in 1:ncol(x))
  {
      lm.out <- lm(x[,i] ~ z)
      if (identical(all.equal(sd(residuals(lm.out)), 0), TRUE)) {
          v0[i] <- 0
          order[i] <- 0
      }
      else {
          ar.out <- ar(x[,i], aic=TRUE)
          v0[i] <- ar.out$var.pred/(1 - sum(ar.out$ar))^2
          order[i] <- ar.out$order
      }
  }
  return(list(spec=v0, order=order))
}

## coda 0.19-4.1, R/heidel.R:93-109.
effectiveSize <- function(x)
{
  if (is.mcmc.list(x))
    {
      ##RGA changed to sum across all chains
      ess <- do.call("rbind",lapply(x,effectiveSize))
      ans <- apply(ess,2,sum)
    }
  else
    {
      x <- as.mcmc(x)
      x <- as.matrix(x)
      spec <- spectrum0.ar(x)$spec
      ans <- ifelse(spec==0, 0, nrow(x) * apply(x, 2, var)/spec)
    }
  return(ans)
}

case <- function(name, chains) {
    m <- lapply(chains, as.matrix)
    out(paste0("ess.", name, ".dims"), c(length(m), nrow(m[[1]]), ncol(m[[1]])))
    for (c in seq_along(m)) out(paste0("ess.", name, ".chain", c), m[[c]])
    out(paste0("ess.", name, ".order"),
        unlist(lapply(m, function(x) spectrum0.ar(x)$order)))
    ans <- if (length(m) == 1) effectiveSize(m[[1]]) else
        effectiveSize(do.call(mcmc.list, m))
    out(paste0("ess.", name, ".answer"), ans)
}

ar1 <- function(n, phi) as.numeric(arima.sim(list(ar = phi), n))

set.seed(2201)
## One chain of white noise: order 0.
case("ar0", list(rnorm(500)))
## One chain of AR order above 3.
set.seed(2202)
case("ar4", list(as.numeric(arima.sim(list(ar = c(0.5, -0.3, 0.2, 0.25)), 2000))))
## An AR(1) chain, and three chains of it, summed.
set.seed(2203)
case("ar1", list(ar1(800, 0.7)))
case("three", list(ar1(300, 0.7), ar1(300, 0.7), ar1(300, 0.7)))
## A MATRIX of two variables, and two chains of such MATRIXes.
set.seed(2204)
case("matrix", list(cbind(ar1(400, 0.5), rnorm(400))))
case("matrices", list(cbind(ar1(200, 0.9), rnorm(200)), cbind(ar1(200, 0.9), rnorm(200))))
## A short chain, n = 12, whose order.max is 10.
set.seed(2205)
case("short", list(rnorm(12)))

## The constant test: a constant chain; and a trend whose residuals have
## sd 0.5·√ε and 2·√ε, as all.equal(sd, 0) tests them.
case("constant", list(rep(2.5, 50)))
trend <- function(k) {
    z <- 1:60
    e <- residuals(lm(rnorm(60) ~ z))
    3 + 0.01 * z + e / sd(e) * k * sqrt(.Machine$double.eps)
}
set.seed(2206)
case("half", list(trend(0.5)))
set.seed(2207)
case("twice", list(trend(2)))
