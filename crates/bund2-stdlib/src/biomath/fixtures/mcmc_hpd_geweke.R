# SPDX-License-Identifier: GPL-2.0-or-later
#
# RFC-0023 criteria 7 and 8's R fixture: coda's HPDinterval and
# geweke.diag, with the chains themselves, so that no test runs R
# (CLAUDE.md, "R is not a dependency").
#
#     Rscript mcmc_hpd_geweke.R > mcmc_hpd_geweke_r.txt
#
# Written on R 4.6.2. coda is not installed (RFC-0023 Y11): every function
# between the markers below is coda 0.19-4.1's text, "GPL (>= 2)", copied
# verbatim, so this script is GPL-2.0-or-later (D289 5, D279):
# HPDinterval, HPDinterval.mcmc and HPDinterval.mcmc.list
# (R/HPDinterval.R:1-22); geweke.diag (R/geweke.R:1-28); spectrum0.ar
# (R/heidel.R:71-91); and window.mcmc and the mcmc and mcmc.list classes
# they read, as mcmc_rhat.R carries them (R/mcmc.R:1-25, :35-104,
# :118-191, :219-221; R/mcmclist.R:62-104, :207-210, :223-227;
# R/mcextractor.R:23-35, :53-86; R/util.R:3). They run over R's own sort,
# round, which.min, mean, lm and ar.
#
# Each HPD case's lines are hpd.{case}.dims [chains, draws, variables];
# hpd.{case}.prob [the prob asked]; hpd.{case}.chain{c} [the chain's
# cells, by columns, at 17 significant digits]; and per chain
# hpd.{case}.lower{c}, .upper{c} [per variable] and .p{c} [the
# Probability attribute]. Each Geweke case's lines are gw.{case}.dims,
# gw.{case}.frac [frac1 frac2], gw.{case}.chain{c}, and per chain
# gw.{case}.z{c} [per variable] and gw.{case}.frac{c} [the answer's frac].
# Every case runs on an mcmc.list, one chain included; for one chain the
# script checks the mcmc method's answer identical. Cases mcmc.hpd or
# mcmc.geweke refuses are recorded as R's outcome, {hpd,gw}.{case}.R.

out <- function(label, x) {
    s <- ifelse(is.na(x) & !is.nan(x), "NA", sprintf("%.17g", as.numeric(x)))
    cat(label, " [", paste(s, collapse = " "), "]\n", sep = "")
}

cat("# R", paste(R.version$major, R.version$minor, sep = "."),
    "with coda 0.19-4.1's HPDinterval, geweke.diag and spectrum0.ar, GPL (>= 2)\n")

## ---- coda 0.19-4.1, verbatim from here ----
is.R <- function() TRUE

"[.mcmc" <- function (x, i, j, drop = missing(i)) 
{
  ## In S-PLUS the code is altered so that the user can
  ## pick out particular parameters by calling mcmc.obj[,c("param1", "param2")]
  xstart <- start(x)
  xthin <- thin(x)
  if (is.R()) {
    y <- NextMethod("[")
  }
  else {
    y <- as.matrix(x)[i,j]
  }
  if (length(y) == 0 || is.null(y)) 
    return(y)
  if (missing(i)) 
    return(mcmc(y, start = xstart, thin = xthin))
  else
    return(y)
}

"as.mcmc" <- function (x, ...) 
  UseMethod("as.mcmc")

"as.mcmc.default" <- function (x, ...) 
  if (is.mcmc(x)) x else mcmc(x)

"start.mcmc" <- function (x, ...) 
{
  mcpar(as.mcmc(x))[1]
}

"end.mcmc" <- function (x, ...) 
{
  mcpar(as.mcmc(x))[2]
}

"frequency.mcmc" <- function (x, ...) 
{
  1/thin.mcmc(x)
}

"thin.mcmc" <- function (x, ...) 
{
  mcpar(as.mcmc(x))[3]
}

"is.mcmc" <- function (x) 
{
  if (inherits(x, "mcmc")) 
    if (length(dim(x)) == 3) 
      stop("Obsolete mcmc object\nUpdate with a command like\nx <- mcmcUpgrade(x)")
    else TRUE
  else FALSE
}

"mcmc" <- function (data = NA, start = 1, end = numeric(0), thin = 1) 
{
  if (is.matrix(data)) {
    niter <- nrow(data)
    nvar <- ncol(data)
  }
  else if (is.data.frame(data)) {
      if (!all(sapply(data, is.numeric))) {
         stop ("Data frame contains non-numeric values")
      }
      data <- as.matrix(data)
      niter <- nrow(data)
      nvar <- ncol(data)
  }
  else {
    niter <- length(data)
    nvar <- 1
  }
  thin <- round(thin)
  if (length(start) > 1) 
    stop("Invalid start")
  if (length(end) > 1) 
    stop("Invalid end")
  if (length(thin) != 1) 
    stop("Invalid thin")
  if (missing(end)) 
    end <- start + (niter - 1) * thin
  else if (missing(start)) 
    start <- end - (niter - 1) * thin
  nobs <- floor((end - start)/thin + 1.0) ### patch
  if (niter < nobs) 
    stop("Start, end and thin incompatible with data")
  else {
    end <- start + thin * (nobs - 1)
    if (nobs < niter) 
      data <- data[1:nobs, , drop = FALSE]
  }
  attr(data, "mcpar") <- c(start, end, thin)
  attr(data, "class") <- "mcmc"
  data
}

"as.matrix.mcmc" <- function (x, iters = FALSE, ...) 
{
  y <- matrix(nrow = niter(x), ncol = nvar(x) + iters)
  var.cols <- iters + 1:nvar(x)
  if (iters) 
    y[, 1] <- as.vector(time(x))
  y[, var.cols] <- x
  rownames <- character(ncol(y))
  if (iters) 
    rownames[1] <- "ITER"
  rownames[var.cols] <- varnames(x, allow.null = FALSE)
  dimnames(y) <- list(NULL, rownames)
  return(y)
}

"time.mcmc" <- function (x, ...) 
{
  x <- as.mcmc(x)
  ts(seq(from = start(x), to = end(x), by = thin(x)), start = start(x), 
     end = end(x), deltat = thin(x))
}

"window.mcmc" <- function (x, start, end, thin, ...) 
{
  ts.eps <- getOption("ts.eps")
  xmcpar <- mcpar(x)
  xstart <- xmcpar[1]
  xend <- xmcpar[2]
  xthin <- xmcpar[3]
  if (missing(thin)) 
    thin <- xthin
  else if (thin%%xthin != 0) {
    thin <- xthin
    warning("Thin value not changed")
  }
  xtime <- as.vector(time(x))
  if (missing(start)) 
    start <- xstart
  else if (length(start) != 1) 
    stop("bad value for start")
  else if (start < xstart) {
    start <- xstart
    warning("start value not changed")
  }
  if (missing(end)) 
    end <- xend
  else if (length(end) != 1) 
    stop("bad value for end")
  else if (end > xend) {
    end <- xend
    warning("end value not changed")
  }
  if (start > end) 
    stop("start cannot be after end")
  if (all(abs(xtime - start) > abs(start) * ts.eps)) {
    start <- xtime[(xtime > start) & ((start + xthin) > xtime)]
  }
  if (all(abs(end - xtime) > abs(end) * ts.eps)) {
    end <- xtime[(xtime < end) & ((end - xthin) < xtime)]
  }
  use <- 1:niter(x)
  use <- use[use >= trunc((start - xstart)/xthin + 1.5) &
             use <= trunc((end - xstart)/xthin + 1.5) &
             (use - trunc((start- xstart)/xthin + 1.5))%%(thin%/%xthin) == 0]
  y <- if (is.matrix(x)) 
    x[use, , drop = FALSE]
  else x[use]
  return(mcmc(y, start=start, end=end, thin=thin))
}

"mcpar" <- function (x) 
{
  attr(x, "mcpar")
}

"thin" <-
function (x, ...)
  UseMethod("thin")

"mcmc.list" <- function (...) 
{
  x <- list(...)
  if (length(x) == 1 && is.list(x[[1]])) 
    x <- x[[1]]
  if (!all(unlist(lapply(x, is.mcmc)))) 
    stop("Arguments must be mcmc objects")
  nargs <- length(x)
  if (nargs >= 2) {
    xmcpar <- lapply(x, mcpar)
    if (!all(unlist(lapply(xmcpar, "==", xmcpar[[1]])))) 
      stop("Different start, end or thin values in each chain")
    xnvar <- lapply(x, nvar)
    if (!all(unlist(lapply(xnvar, "==", xnvar[[1]])))) 
      stop("Different number of variables in each chain")
    xvarnames <- lapply(x, varnames, allow.null = FALSE)
    if (!all(unlist(lapply(xvarnames, "==", xvarnames[[1]])))) 
      stop("Different variable names in each chain")
  }
  if (is.R())
    class(x) <- "mcmc.list"
  else
    oldClass(x) <- "mcmc.list"
  return(x)
}

"start.mcmc.list" <- function (x, ...) 
{
  start(x[[1]])
}

"end.mcmc.list" <- function (x, ...) 
{
  end(x[[1]])
}

"thin.mcmc.list" <- function (x, ...) 
{
  thin(x[[1]])
}

"is.mcmc.list" <- function (x) 
  inherits(x, "mcmc.list")

"window.mcmc.list" <- function (x, ...) 
{
  structure(lapply(x, window.mcmc, ...), class = "mcmc.list")
}

"as.mcmc.list" <- function (x, ...) 
  UseMethod("as.mcmc.list")

"as.mcmc.list.default" <- function (x, ...) 
  if (is.mcmc.list(x)) x else mcmc.list(x)

"varnames" <-
function (x, allow.null = TRUE) 
{
  if (!is.mcmc(x) && !is.mcmc.list(x)) 
    return(NULL)
  y <- if (is.mcmc(x)) 
    dimnames(x)[[2]]
  else if (is.mcmc.list(x)) 
    dimnames(x[[1]])[[2]]
  if (is.null(y) && !allow.null) 
    y <- paste("var", 1:nvar(x), sep = "")
  return(y)
}

"nchain" <-
function (x) 
{
    if (is.mcmc(x)) 
        1
    else if (is.mcmc.list(x)) 
        length(x)
    else NULL
}

"nvar" <-
function (x) 
{
  
  if (is.mcmc(x)) {
    if (is.matrix(x)) ncol(x) else 1
  }
  else if (is.mcmc.list(x)) {
    if (is.matrix(x[[1]])) ncol(x[[1]]) else 1
  }
  else NULL
}

"niter" <-
function (x) 
{
  if (is.mcmc(x)) {
    if (is.matrix(x)) nrow(x) else length(x)
  }
  else if (is.mcmc.list(x)) {
    if (is.matrix(x[[1]])) nrow(x[[1]]) else length(x[[1]])
  }
  else NULL
}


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

HPDinterval <- function(obj, prob = 0.95, ...) UseMethod("HPDinterval")

HPDinterval.mcmc <- function(obj, prob = 0.95, ...)
{
    obj <- as.matrix(obj)
    vals <- apply(obj, 2, sort)
    if (!is.matrix(vals)) stop("obj must have nsamp > 1")
    nsamp <- nrow(vals)
    npar <- ncol(vals)
    gap <- max(1, min(nsamp - 1, round(nsamp * prob)))
    init <- 1:(nsamp - gap)
    inds <- apply(vals[init + gap, ,drop=FALSE] - vals[init, ,drop=FALSE],
                  2, which.min)
    ans <- cbind(vals[cbind(inds, 1:npar)],
                 vals[cbind(inds + gap, 1:npar)])
    dimnames(ans) <- list(colnames(obj), c("lower", "upper"))
    attr(ans, "Probability") <- gap/nsamp
    ans
}

HPDinterval.mcmc.list <- function(obj, prob = 0.95, ...)
    lapply(obj, HPDinterval, prob)

"geweke.diag" <-  function (x, frac1 = 0.1, frac2 = 0.5) 
{
    if (frac1 < 0 || frac1 > 1) {
        stop("frac1 invalid")
    }
    if (frac2 < 0 || frac2 > 1) {
        stop("frac2 invalid")
    }
    if (frac1 + frac2 > 1) {
        stop("start and end sequences are overlapping")
    }
    if (is.mcmc.list(x)) {
        return(lapply(x, geweke.diag, frac1, frac2))
    }
    x <- as.mcmc(x)
    xstart <- c(start(x), floor(end(x) - frac2 * (end(x) - start(x))))
    xend <- c(ceiling(start(x) + frac1 * (end(x) - start(x))), end(x))
    y.variance <- y.mean <- vector("list", 2)
    for (i in 1:2) {
        y <- window(x, start = xstart[i], end = xend[i])
        y.mean[[i]] <- apply(as.matrix(y), 2, mean)
        y.variance[[i]] <- spectrum0.ar(y)$spec/niter(y)
    }
    z <- (y.mean[[1]] - y.mean[[2]])/sqrt(y.variance[[1]] + y.variance[[2]])
    out <- list(z = z, frac = c(frac1, frac2))
    class(out) <- "geweke.diag"
    return(out)
}

## ---- coda 0.19-4.1, verbatim to here ----

## A one-variable chain as coda holds it, a vector; else a matrix.
as_mcmc <- function(chains)
    lapply(chains, function(x) mcmc(if (is.matrix(x) && ncol(x) > 1) x else as.vector(x)))

hpd_case <- function(name, chains, prob = 0.95) {
    m <- lapply(chains, as.matrix)
    out(paste0("hpd.", name, ".dims"), c(length(m), nrow(m[[1]]), ncol(m[[1]])))
    out(paste0("hpd.", name, ".prob"), prob)
    for (c in seq_along(m)) out(paste0("hpd.", name, ".chain", c), m[[c]])
    obj <- as_mcmc(chains)
    h <- HPDinterval(do.call(mcmc.list, obj), prob)
    if (length(chains) == 1) stopifnot(identical(HPDinterval(obj[[1]], prob), h[[1]]))
    for (c in seq_along(h)) {
        out(paste0("hpd.", name, ".lower", c), h[[c]][, "lower"])
        out(paste0("hpd.", name, ".upper", c), h[[c]][, "upper"])
        out(paste0("hpd.", name, ".p", c), attr(h[[c]], "Probability"))
    }
}

gw_case <- function(name, chains, frac1 = 0.1, frac2 = 0.5) {
    m <- lapply(chains, as.matrix)
    out(paste0("gw.", name, ".dims"), c(length(m), nrow(m[[1]]), ncol(m[[1]])))
    out(paste0("gw.", name, ".frac"), c(frac1, frac2))
    for (c in seq_along(m)) out(paste0("gw.", name, ".chain", c), m[[c]])
    obj <- as_mcmc(chains)
    g <- geweke.diag(do.call(mcmc.list, obj), frac1, frac2)
    if (length(chains) == 1) stopifnot(identical(geweke.diag(obj[[1]], frac1, frac2), g[[1]]))
    for (c in seq_along(g)) {
        out(paste0("gw.", name, ".z", c), g[[c]]$z)
        out(paste0("gw.", name, ".frac", c), g[[c]]$frac)
    }
}

## What R answers where Bund2 refuses: the outcome, as text.
outcome <- function(label, expr) {
    r <- tryCatch(paste(sprintf("%.17g", as.numeric(unlist(expr))), collapse = " "),
                  error = function(e) paste("error:", conditionMessage(e)))
    cat(label, ".R ", r, "\n", sep = "")
}

ar1 <- function(n, phi, mu = 0) mu + as.numeric(arima.sim(list(ar = phi), n))
three <- function(n, mu) cbind(ar1(n, 0.6, mu), ar1(n, 0.3, mu / 2) + 0.5 * rnorm(n), rnorm(n))

## ---- HPDinterval (criterion 7) ----

## One chain of three variables at 0.95, 0.5 and 1 (gap n - 1).
set.seed(2321)
h3 <- three(400, 1)
hpd_case("one", list(h3))
hpd_case("half", list(h3), prob = 0.5)
hpd_case("all", list(h3), prob = 1)
## Four chains of two variables.
set.seed(2322)
hpd_case("four", lapply(1:4, function(i) three(250, i / 10)[, 1:2]), prob = 0.8)
## n·prob exactly half-way: 10·0.25 = 2.5 rounds to 2, 10·0.75 = 7.5 to 8,
## 6·0.25 = 1.5 to 2, ties to even.
set.seed(2323)
ten <- round(rnorm(10), 3)
hpd_case("tie.down", list(ten), prob = 0.25)
hpd_case("tie.up", list(ten), prob = 0.75)
hpd_case("tie.six", list(ten[1:6]), prob = 0.25)
## Equal widths: gap 2 over 0 10 11 12 20 21 22 40 has its least width, 2,
## at i = 2 and i = 5, and the first decides; and a run of equal widths.
hpd_case("first", list(c(21, 0, 40, 12, 10, 22, 11, 20)), prob = 0.25)
hpd_case("flat", list(c(3, 7, 0, 9, 5, 1, 8, 2, 6, 4)), prob = 0.5)
## A LIST holding one chain: R's answer is the one chain's.
hpd_case("held", list(ten), prob = 0.5)

## Where mcmc.hpd refuses: prob 0, which R clamps to gap 1, and one draw.
outcome("hpd.prob0", HPDinterval(mcmc(ten), 0))
outcome("hpd.single", HPDinterval(mcmc(2.5)))

## ---- geweke.diag (criterion 8) ----

## One chain of three variables by the default fractions: n = 500 puts the
## windows' bounds at ceiling(50.9) = 51 and floor(250.5) = 250, so both
## round.
set.seed(2331)
g3 <- three(500, 0.5)
gw_case("one", list(g3))
## Given fractions over n = 203: ceiling(1 + 0.2·202) = 42 and
## floor(203 - 0.45·202) = 112.
set.seed(2332)
gw_case("given", list(three(203, -1)), frac1 = 0.2, frac2 = 0.45)
## Four chains of two variables.
set.seed(2333)
gw_case("four", lapply(1:4, function(i) three(300, i / 4)[, 1:2]))
## A LIST holding one chain.
set.seed(2334)
gw_case("held", list(ar1(240, 0.8, 3)), frac1 = 0.3, frac2 = 0.3)

## Where mcmc.geweke refuses.
set.seed(2335)
base <- ar1(60, 0.5)
outcome("gw.frac1.low", geweke.diag(mcmc(base), frac1 = -0.1))
outcome("gw.frac2.high", geweke.diag(mcmc(base), frac2 = 1.5))
outcome("gw.sum", geweke.diag(mcmc(base), frac1 = 0.6, frac2 = 0.5))
outcome("gw.frac1.zero", geweke.diag(mcmc(base), frac1 = 0))
## Windows 1 to 3 and 10 to 20 of n = 20, each one repeated value.
flat <- c(1, 1, 1, round(rnorm(6), 3), rep(2, 11))
out("gw.flat.chain1", flat)
outcome("gw.flat", geweke.diag(mcmc(flat)))
## n = 51: the first window is draws 1 to 6, the chain whose AIC selects
## order n - 1 = 5, so its S(0) is Inf and R's z is 0 (D291).
aic <- c(0, -0.0708, 0.0812, -0.1113, 0.0407, -0.0301)
short <- c(aic, round(ar1(45, 0.5), 4))
out("gw.aic.chain1", short)
outcome("gw.aic", geweke.diag(mcmc(short)))
## The same windows near +1.5e308 and -1.5e308: m1 - m2 overflows.
big <- c(rep(1.5e308, 3), rep(0, 6), rep(-1.5e308, 11))
out("gw.overflow.chain1", big)
outcome("gw.overflow", geweke.diag(mcmc(big)))
