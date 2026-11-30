# RFC-0021 criteria 2 to 4's R fixture, the second check beside ts.py's
# definitions: acf, pacf, plot.acf's bands, diff and Box.test on lh,
# LakeHuron, x10 and the small cases, with the inputs themselves, so that
# no test runs R (RFC-0021, "R is not a dependency").
#
#     Rscript ts.R > ts_r.txt
#
# Written on R 4.6.2. Each line is a label and a bracketed list at 17
# significant digits. The bands are plot.acf's arithmetic
# (src/library/stats/R/acf.R:133, :163, :183-193), which R draws and does
# not answer.

out <- function(label, x) {
    cat(label, " [", paste(sprintf("%.17g", x), collapse = " "), "]\n", sep = "")
}

cat("# R", paste(R.version$major, R.version$minor, sep = "."), "\n")
cat("# lh and LakeHuron are R's datasets package, part of R, GPL-2-or-later\n")

series <- list(
    lh = as.numeric(lh),
    x10 = c(1.2, 2.5, 2.5, 3.1, 4.8, 5.0, 7.3, 8.8, 9.1, 10.4),
    lakehuron = as.numeric(LakeHuron)
)
for (s in names(series)) out(s, series[[s]])

for (s in names(series)) {
    x <- series[[s]]
    for (lag in list(NULL, 5)) {
        tag <- if (is.null(lag)) "default" else paste0("lag", lag)
        for (type in c("correlation", "covariance")) {
            for (dm in c(TRUE, FALSE)) {
                a <- drop(acf(x, lag.max = lag, type = type, demean = dm, plot = FALSE)$acf)
                out(paste("acf", s, tag, type, if (dm) "demean" else "raw", sep = "."), a)
            }
        }
        r <- drop(acf(x, lag.max = lag, plot = FALSE)$acf)
        for (ci in c(0.95, 0.99)) {
            clim0 <- qnorm((1 + ci) / 2) / sqrt(length(x))
            out(paste("band", s, tag, ci, sep = "."), clim0)
            clim <- clim0 * sqrt(cumsum(c(1, 2 * r[-1]^2)))
            out(paste("band.ma", s, tag, ci, sep = "."), clim[-length(clim)])
        }
    }
    for (lag in list(NULL, 3)) {
        tag <- if (is.null(lag)) "default" else paste0("lag", lag)
        out(paste("pacf", s, tag, sep = "."), drop(pacf(x, lag.max = lag, plot = FALSE)$acf))
    }
}

sq <- c(1, 4, 9, 16, 25, 36, 49)
out("squares", sq)
for (case in list(c(1, 1), c(1, 2), c(2, 1), c(3, 2), c(4, 2))) {
    out(paste("diff.squares", case[1], case[2], sep = "."),
        diff(sq, lag = case[1], differences = case[2]))
}
out("diff.x10.1.1", diff(series$x10))
out("diff.x10.2.2", diff(series$x10, lag = 2, differences = 2))

for (type in c("Box-Pierce", "Ljung-Box")) {
    for (lag in c(1, 5, 10)) {
        b <- Box.test(series$lh, lag = lag, type = type)
        out(paste("box.lh", type, lag, 0, sep = "."), c(b$statistic, b$parameter, b$p.value))
    }
    b <- Box.test(series$lh, lag = 10, type = type, fitdf = 1)
    out(paste("box.lh", type, 10, 1, sep = "."), c(b$statistic, b$parameter, b$p.value))
    b <- Box.test(c(1, 3, 2, 5, 4), lag = 4, type = type)
    out(paste("box.small", type, 4, 0, sep = "."), c(b$statistic, b$parameter, b$p.value))
}
