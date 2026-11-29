# RFC-0021 criteria 2 to 4's definitional fixture: autocorrelation,
# partial autocorrelation, the bands, differencing and the portmanteau
# tests from their definitions, by mpmath 1.3.0 at 50 significant digits.
#
#     python3 -I ts.py > ts.txt
#
# The inputs lh, LakeHuron and x10 are read from ts_r.txt, which ts.R
# wrote, so this script needs no R. Each line is a label and a bracketed
# list at 17 significant digits, the labels ts_r.txt uses.
#
# - acf: c_k = sum_{i=1}^{n-k} y_{i+k} y_i / n, y the series less its
#   mean, or the series itself without demeaning; r_k = c_k / c_0.
# - pacf: phi_kk of the Yule-Walker equations of order k, solved exactly
#   for each k (not by the Durbin-Levinson recursion the port uses).
# - band: Phi^-1((1 + ci)/2) / sqrt(n); band.ma at lag k: band times
#   sqrt(1 + 2 sum_{j=1}^{k-1} r_j^2), Bartlett's.
# - diff: y_{i+lag} - y_i, `differences` times.
# - Box-Pierce n sum r_k^2, Ljung-Box n(n+2) sum r_k^2/(n-k), on
#   lag - fitdf df, p the upper tail of chi-squared.
import math
import os

import mpmath
from mpmath import mp, mpf

mp.dps = 50

HERE = os.path.dirname(os.path.abspath(__file__))


def show(x):
    return mpmath.nstr(mpf(x), 17, min_fixed=-1, max_fixed=-1)


def out(label, xs):
    print(label, "[" + " ".join(show(v) for v in xs) + "]")


def r_input(label):
    with open(os.path.join(HERE, "ts_r.txt")) as f:
        for line in f:
            if line.startswith(label + " "):
                body = line[line.index("[") + 1 : line.rindex("]")].split()
                return [mpf(v) for v in body]
    raise KeyError(label)


def acf(x, lag_max, correlation, demean):
    n = len(x)
    if demean:
        m = mpmath.fsum(x) / n
        y = [v - m for v in x]
    else:
        y = list(x)
    c = [mpmath.fsum(y[i + k] * y[i] for i in range(n - k)) / n for k in range(lag_max + 1)]
    if correlation:
        return [v / c[0] for v in c]
    return c


def pacf(r, lag_max):
    answer = []
    for k in range(1, lag_max + 1):
        a = mpmath.matrix(k, k)
        for i in range(k):
            for j in range(k):
                a[i, j] = r[abs(i - j)]
        b = mpmath.matrix([r[i + 1] for i in range(k)])
        answer.append(mpmath.lu_solve(a, b)[k - 1])
    return answer


def default_lag(n):
    return min(int(math.floor(10 * math.log10(n))), n - 1)


def chisq_upper(q, df):
    return mpmath.gammainc(mpf(df) / 2, q / 2, mpmath.inf, regularized=True)


print("# mpmath", mpmath.__version__, "at", mp.dps, "digits")

for s in ["lh", "x10", "lakehuron"]:
    x = r_input(s)
    n = len(x)
    for tag, lag in [("default", default_lag(n)), ("lag5", min(5, n - 1))]:
        for type_ in ["correlation", "covariance"]:
            for dm in [True, False]:
                out(
                    ".".join(["acf", s, tag, type_, "demean" if dm else "raw"]),
                    acf(x, lag, type_ == "correlation", dm),
                )
        r = acf(x, lag, True, True)
        for ci in ["0.95", "0.99"]:
            z = mpmath.sqrt(2) * mpmath.erfinv(mpf(ci))
            band = z / mpmath.sqrt(n)
            out(".".join(["band", s, tag, ci]), [band])
            ma = []
            acc = mpf(1)
            for k in range(1, lag + 1):
                ma.append(band * mpmath.sqrt(acc))
                acc += 2 * r[k] ** 2
            out(".".join(["band.ma", s, tag, ci]), ma)
    for tag, lag in [("default", default_lag(n)), ("lag3", 3)]:
        r = acf(x, lag, True, True)
        out(".".join(["pacf", s, tag]), pacf(r, lag))


def diff(x, lag, differences):
    for _ in range(differences):
        x = [x[i + lag] - x[i] for i in range(max(len(x) - lag, 0))]
    return x


sq = r_input("squares")
for lag, d in [(1, 1), (1, 2), (2, 1), (3, 2), (4, 2)]:
    out("diff.squares.%d.%d" % (lag, d), diff(sq, lag, d))
x10 = r_input("x10")
out("diff.x10.1.1", diff(x10, 1, 1))
out("diff.x10.2.2", diff(x10, 2, 2))


def box(x, lag, ljung, fitdf):
    n = len(x)
    r = acf(x, lag, True, True)
    if ljung:
        q = n * (n + 2) * mpmath.fsum(r[k] ** 2 / (n - k) for k in range(1, lag + 1))
    else:
        q = n * mpmath.fsum(r[k] ** 2 for k in range(1, lag + 1))
    df = lag - fitdf
    return [q, df, chisq_upper(q, df)]


lh = r_input("lh")
for type_, ljung in [("Box-Pierce", False), ("Ljung-Box", True)]:
    for lag in [1, 5, 10]:
        out("box.lh.%s.%d.0" % (type_, lag), box(lh, lag, ljung, 0))
    out("box.lh.%s.10.1" % type_, box(lh, 10, ljung, 1))
    out("box.small.%s.4.0" % type_, box([mpf(v) for v in [1, 3, 2, 5, 4]], 4, ljung, 0))
