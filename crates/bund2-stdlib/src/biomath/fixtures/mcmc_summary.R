# SPDX-License-Identifier: GPL-2.0-or-later
#
# RFC-0023 criterion 6's R fixture: coda's summary of chains, with the
# chains themselves, so that no test runs R (CLAUDE.md, "R is not a
# dependency").
#
#     Rscript mcmc_summary.R > mcmc_summary_r.txt 2> /dev/null
#
# Written on R 4.6.2. coda is not installed (RFC-0023 Y11): every function
# between the markers below is coda 0.19-4.1's text, "GPL (>= 2)", copied
# verbatim, so this script is GPL-2.0-or-later (D289 5, D279):
# summary.mcmc.list (R/mcmclist.R:134-170) and as.matrix.mcmc.list
# (:172-195); summary.mcmc and safespec0 (R/output.R:477-523);
# spectrum0.ar (R/heidel.R:71-91); and the mcmc and mcmc.list classes
# they read, as mcmc_rhat.R carries them. They run over R's own mean, var,
# quantile, lm and ar. safespec0's try() writes spectrum0.ar's errors to
# stderr, which the command above discards.
#
# Each case's lines are sum.{case}.dims [chains, draws, variables];
# sum.{case}.probs [the quantiles asked]; sum.{case}.chain{c} [the chain's
# cells, by columns, at 17 significant digits]; sum.{case}.mean, .sd,
# .naivese and .tsse [per variable; R's NA, NaN or Inf as written]; and
# sum.{case}.quantiles [by variables, each in the order of probs]. Every
# case is summary.mcmc.list's, one chain included (RFC-0023 [author 6]);
# for one chain the script checks summary.mcmc identical. Two cases
# mcmc.summary refuses are recorded as R's outcome, sum.{case}.R.

out <- function(label, x) {
    s <- ifelse(is.na(x) & !is.nan(x), "NA", sprintf("%.17g", as.numeric(x)))
    cat(label, " [", paste(s, collapse = " "), "]\n", sep = "")
}

cat("# R", paste(R.version$major, R.version$minor, sep = "."),
    "with coda 0.19-4.1's summary.mcmc.list, summary.mcmc and spectrum0.ar, GPL (>= 2)\n")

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

### RGA This is a wrapper for spectrum0 which returns NA if
### spectrum0 crashes.  This has happened to me several times when
### there was bug in my MCMC algorithm.
"safespec0" <-
  function (x) {
  result <- try(spectrum0.ar(x)$spec)
  ## R
  if (class(result) == "try-error") result <- NA
  ## S-Plus
  if (class(result) == "try") result <- NA
  result
}

"summary.mcmc" <-
  function (object, quantiles = c(0.025, 0.25, 0.5, 0.75, 0.975), ...)
{
  x <- as.mcmc(object)
  statnames <- c("Mean", "SD", "Naive SE", "Time-series SE")
  varstats <- matrix(nrow = nvar(x), ncol = length(statnames),
                     dimnames = list(varnames(x), statnames))
  ## RGA replaced with safespec0
  #sp0 <- function(x) spectrum0(x)$spec
  if (is.matrix(x)) {
    xmean <- apply(x, 2, mean)
    xvar <- apply(x, 2, var)
    xtsvar <- apply(x, 2, safespec0)
    varquant <- t(apply(x, 2, quantile, quantiles))
  }
  else {
    xmean <- mean(x, na.rm = TRUE)
    xvar <- var(x, na.rm = TRUE)
    xtsvar <- safespec0(x)
    varquant <- quantile(x, quantiles)
  }
  varstats[, 1] <- xmean
  varstats[, 2] <- sqrt(xvar)
  varstats[, 3] <- sqrt(xvar/niter(x))
  varstats[, 4] <- sqrt(xtsvar/niter(x))
  varstats <- drop(varstats)
  varquant <- drop(varquant)
  out <- list(statistics = varstats, quantiles = varquant,
              start = start(x), end = end(x), thin = thin(x), nchain = 1)
  if (is.R()) {
    class(out) <- "summary.mcmc"
  }
  else {
    oldClass(out) <- "summary.mcmc"
  }
  return(out)
}

"summary.mcmc.list" <-
  function (object, quantiles = c(0.025, 0.25, 0.5, 0.75, 0.975), ...) 
{
  x <- mcmc.list(object)
  statnames <- c("Mean", "SD", "Naive SE", "Time-series SE")
  varstats <- matrix(nrow = nvar(x), ncol = length(statnames), 
                     dimnames = list(varnames(x), statnames))
  xtsvar <- matrix(nrow = nchain(x), ncol = nvar(x))
  if (is.matrix(x[[1]])) {
    for (i in 1:nchain(x))
      for(j in 1:nvar(x))
        xtsvar[i, j] <- safespec0(x[[i]][,j])
    xlong <- do.call("rbind", x)
  }
  else {
    for (i in 1:nchain(x))
      xtsvar[i, ] <- safespec0(x[[i]])
    xlong <- as.matrix(x)
  }

  xmean <- apply(xlong, 2, mean)
  xvar <- apply(xlong, 2, var)
  xtsvar <- apply(xtsvar, 2, mean)
  varquant <- t(apply(xlong, 2, quantile, quantiles))
  varstats[, 1] <- xmean
  varstats[, 2] <- sqrt(xvar)
  ##RGA fixed so now give correct std error for pooled (across chains). 
  varstats[, 3] <- sqrt(xvar/(niter(x)*nchain(x)))
  varstats[, 4] <- sqrt(xtsvar/(niter(x)*nchain(x)))
  varquant <- drop(varquant)
  varstats <- drop(varstats)
  out <- list(statistics = varstats, quantiles = varquant, 
              start = start(x), end = end(x), thin = thin(x),
              nchain = nchain(x))
  class(out) <- "summary.mcmc"
  return(out)
}

"as.matrix.mcmc.list" <-
  function (x, iters = FALSE, chains = FALSE, ...) 
{
  x <- mcmc.list(x)
  y <- matrix(nrow = niter(x) * nchain(x), ncol = nvar(x) + 
              chains + iters)
  var.cols <- chains + iters + 1:nvar(x)
  for (i in 1:nchain(x)) {
    use.rows <- niter(x) * (i - 1) + 1:niter(x)
    if (chains) 
      y[use.rows, 1] <- i
    if (iters) 
      y[use.rows, chains + 1] <- as.vector(time(x))
    y[use.rows, var.cols] <- x[[i]]
  }
  rownames <- character(ncol(y))
  if (chains) 
    rownames[1] <- "CHAIN"
  if (iters) 
    rownames[1 + chains] <- "ITER"
  rownames[var.cols] <- varnames(x, allow.null = FALSE)
  dimnames(y) <- list(NULL, rownames)
  return(y)
}

## ---- coda 0.19-4.1, verbatim to here ----

case <- function(name, chains, probs = c(0.025, 0.25, 0.5, 0.75, 0.975)) {
    m <- lapply(chains, as.matrix)
    out(paste0("sum.", name, ".dims"), c(length(m), nrow(m[[1]]), ncol(m[[1]])))
    out(paste0("sum.", name, ".probs"), probs)
    for (c in seq_along(m)) out(paste0("sum.", name, ".chain", c), m[[c]])
    # A one-variable chain as coda holds it, a vector; else a matrix.
    obj <- lapply(chains, function(x) mcmc(if (is.matrix(x) && ncol(x) > 1) x else as.vector(x)))
    s <- summary.mcmc.list(do.call(mcmc.list, obj), quantiles = probs)
    st <- matrix(s$statistics, ncol = 4)
    if (length(chains) == 1) {
        t <- summary.mcmc(obj[[1]], quantiles = probs)
        stopifnot(identical(as.vector(t$statistics), as.vector(s$statistics)),
                  identical(as.vector(t$quantiles), as.vector(s$quantiles)))
    }
    out(paste0("sum.", name, ".mean"), st[, 1])
    out(paste0("sum.", name, ".sd"), st[, 2])
    out(paste0("sum.", name, ".naivese"), st[, 3])
    out(paste0("sum.", name, ".tsse"), st[, 4])
    q <- matrix(s$quantiles, ncol = length(probs))
    out(paste0("sum.", name, ".quantiles"), t(q))
}

## What R answers where mcmc.summary refuses: the outcome, as text.
outcome <- function(name, chains) {
    obj <- lapply(chains, function(x) mcmc(x))
    r <- tryCatch({
        s <- summary.mcmc.list(do.call(mcmc.list, obj))
        paste(c(s$statistics, s$quantiles), collapse = " ")
    }, error = function(e) paste("error:", conditionMessage(e)))
    cat("sum.", name, ".R ", r, "\n", sep = "")
}

ar1 <- function(n, phi, mu = 0) mu + as.numeric(arima.sim(list(ar = phi), n))
three <- function(n, mu) cbind(ar1(n, 0.6, mu), ar1(n, 0.3, mu / 2) + 0.5 * rnorm(n), rnorm(n))

## One chain of one variable, by the default quantiles and given ones;
## n = 500 puts p = 0.5 between draws 250 and 251, and 0 and 1 at the ends.
set.seed(2311)
one <- ar1(500, 0.7, 2)
case("one", list(one))
case("one.q", list(one), probs = c(0, 0.1, 0.5, 0.9, 1))
## One chain of three variables.
set.seed(2312)
case("matrix", list(three(300, 1)))
## Four chains of three variables, and four of one.
set.seed(2313)
case("four", list(three(200, 0), three(200, 0.1), three(200, -0.1), three(200, 0.3)))
set.seed(2314)
case("four.one", list(ar1(100, 0.5), ar1(100, 0.5, 0.2), ar1(100, 0.5), ar1(100, 0.5, -0.2)),
     probs = c(0.05, 0.5, 0.95))
## Four chains of one draw each: spectrum0.ar stops (ar's order.max < 1),
## so safespec0 answers NA.
case("draw1", list(1.5, -0.25, 3, 0.75))
## A chain whose AIC selects order n - 1 = 5: var.pred·n/(n - (5 + 1)) is
## Inf, and so is the time-series SE.
aic <- c(0, -0.0708, 0.0812, -0.1113, 0.0407, -0.0301)
case("aic", list(aic))
## Four chains of six draws and two variables, the third chain's first
## variable that one: the variable's time-series SE is Inf, the rest finite.
set.seed(2315)
mixed <- lapply(1:4, function(i) cbind(round(rnorm(6), 4), round(rnorm(6, 1), 4)))
mixed[[3]][, 1] <- aic
case("mixed", mixed)

## Where mcmc.summary refuses: one draw in all, where var is NA; and draws
## near 1e308 whose variance overflows.
outcome("single", list(2.5))
outcome("overflow", list(c(1e308, -1e308, 1e308, -1e308)))
