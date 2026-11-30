# RFC-0021 criterion 5's R fixture: arima on lh, USAccDeaths, LakeHuron,
# the series z_s and 1:10, with the inputs themselves, so that no test
# runs R (RFC-0021, "R is not a dependency").
#
#     Rscript arima.R > arima_r.txt
#
# Written on R 4.6.2. Each line is a label and a bracketed list at 17
# significant digits. A case's lines are
#   {case}.coef, .se, .vcov (by rows), .sigma2, .loglik, .aic (absent
#   under "CSS"), .residuals, .nobs, .ncond, .code, and its model's
#   .model.{phi,theta,Delta,Z,a,P,T,V,h,Pn}, matrices by rows.
# A case that criterion 6 forecasts also has {case}.pred and {case}.se,
# predict's at the n.ahead its comment names, and {case}.invertible, 1
# when predict gives no "not invertible" warning and 0 when it warns.
# z_s is set.seed(s); round(cumsum(rnorm(40))[-1] - cumsum(rnorm(40))[-40], 3).

out <- function(label, x) {
    cat(label, " [", paste(sprintf("%.17g", x), collapse = " "), "]\n", sep = "")
}

cat("# R", paste(R.version$major, R.version$minor, sep = "."), "\n")
cat("# lh, USAccDeaths and LakeHuron are R's datasets package, part of R, GPL-2-or-later\n")

z <- function(s) {
    set.seed(s)
    round(cumsum(rnorm(40))[-1] - cumsum(rnorm(40))[-40], 3)
}

series <- list(
    lh = as.numeric(lh),
    usaccdeaths = as.numeric(USAccDeaths),
    lakehuron = as.numeric(LakeHuron),
    z20 = z(20),
    z4 = z(4),
    z80 = z(80),
    one10 = as.numeric(1:10)
)
for (s in names(series)) out(s, series[[s]])

rows <- function(m) as.numeric(t(as.matrix(m)))

ahead <- function(case, a, n) {
    w <- character()
    p <- withCallingHandlers(predict(a, n.ahead = n),
        warning = function(c) {
            w <<- c(w, conditionMessage(c))
            invokeRestart("muffleWarning")
        })
    out(paste0(case, ".pred"), p$pred)
    out(paste0(case, ".se"), p$se)
    out(paste0(case, ".invertible"), as.numeric(!any(grepl("not invertible", w))))
}

fit <- function(case, a) {
    out(paste0(case, ".coef"), a$coef)
    v <- a$var.coef
    out(paste0(case, ".se"), if (length(v)) sqrt(diag(v)) else numeric())
    out(paste0(case, ".vcov"), if (length(v)) rows(v) else numeric())
    out(paste0(case, ".sigma2"), a$sigma2)
    out(paste0(case, ".loglik"), a$loglik)
    if (!is.na(a$aic)) out(paste0(case, ".aic"), a$aic)
    out(paste0(case, ".residuals"), as.numeric(a$residuals))
    out(paste0(case, ".nobs"), a$nobs)
    out(paste0(case, ".ncond"), a$n.cond)
    out(paste0(case, ".code"), a$code)
    m <- a$model
    for (k in c("phi", "theta", "Delta", "Z", "a", "h")) {
        out(paste0(case, ".model.", k), m[[k]])
    }
    for (k in c("P", "T", "V", "Pn")) {
        out(paste0(case, ".model.", k), rows(m[[k]]))
    }
}

a <- arima(lh, order = c(1, 0, 0))
fit("a", a)
fit("b", arima(lh, order = c(3, 0, 0), method = "CSS"))
usa <- list(order = c(0, 1, 1), period = 12)
c <- arima(USAccDeaths, order = c(0, 1, 1), seasonal = usa)
fit("c", c)
fit("c.kappa", arima(USAccDeaths, order = c(0, 1, 1), seasonal = usa, kappa = 1e4))
fit("d.ma", arima(lh, order = c(0, 0, 1), method = "ML"))
fit("d.arma", arima(lh, order = c(1, 0, 1), transform.pars = FALSE))
fit("e", arima(series$z20, order = c(0, 0, 2)))
fit("f", arima(series$z4, order = c(0, 0, 1)))
fit("g", arima(LakeHuron, order = c(2, 0, 0)))
fit("h", arima(lh, order = c(1, 0, 0), include.mean = FALSE))
fit("i", arima(1:10, order = c(0, 1, 0)))
# The unit test of CSS-ML's first stage at its cap: ML from the default
# start, which is what CSS-ML answers when CSS does not converge.
fit("ml", arima(lh, order = c(1, 0, 0), method = "ML"))
# Criterion 10's 0 diagonal: R answers var.coef 0 here.
fit("zero", arima(rep(3, 20), order = c(1, 0, 0), include.mean = FALSE, method = "ML"))
# Criterion 6's forecasts: (a) at 5 and (c) at 12, and two fits that are
# not invertible at 3, z_80 under "css" (j) and z_4 with transform.pars
# false (k).
ahead("a.ahead", a, 5)
ahead("c.ahead", c, 12)
j <- arima(series$z80, order = c(0, 0, 1), method = "CSS")
fit("j", j)
ahead("j.ahead", j, 3)
k <- arima(series$z4, order = c(0, 0, 1), transform.pars = FALSE)
fit("k", k)
ahead("k.ahead", k, 3)
