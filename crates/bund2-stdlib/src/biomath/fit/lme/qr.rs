// SPDX-License-Identifier: GPL-2.0-or-later
// Ports R 4.6.2's LINPACK dqrdc2 (src/appl/dqrdc2.f), the qty task of dqrsl
// (src/appl/dqrsl.f) and job 01 of dtrsl (src/appl/dtrsl.f), with the
// level-1 BLAS they call: daxpy, dcopy, ddot and dscal from
// src/extra/blas/blas.f (:219, :364, :510, :3363) and dnrm2 from
// src/extra/blas/blas2.f90 (:88-199), the reference BLAS 3.9.1's
// safe-scaling version (Anderson 2017; Blue 1978). R distributes these
// files under the GNU GPL, version 2 or later; blas.f and blas2.f90 state
// no licence of their own, each naming the reference BLAS's providers
// (Univ. of Tennessee, Univ. of California Berkeley, Univ. of Colorado
// Denver and NAG Ltd.) and blas2.f90's dnrm2 its authors (Edward Anderson;
// Weslley Pereira).

//! RFC-0022 §S3 step 2: the QR decomposition `nlme` runs, as R compiles it.
//!
//! Every routine works on one buffer, column-major, at an offset and a
//! leading dimension, as the Fortran does on an array section; a 1-based
//! `x(i,j)` is `x[off + (i - 1) + (j - 1)·ld]`.
//!
//! **Arithmetic.** `dqrdc2`'s one contraction, `tt = 1 - (|x(l,j)|/qraux(j))²`
//! (`dqrdc2.f:167`), is fused as the owner's `libR.dylib` fuses it
//! (`otool -tV`: one `fmsub` in `_dqrdc2_`; `dqrsl` and `dtrsl` have none),
//! as D286 rules. The BLAS is the reference's arithmetic, unfused: the
//! owner's R links OpenBLAS 0.3.34, whose kernels sum in their own order,
//! so no port is bit-identical to it (RFC-0022 §S3 step 2).

/// `dnrm2`'s thresholds for an IEEE double: `tsml` 2⁻⁵¹¹, `tbig` 2⁴⁸⁶,
/// `ssml` 2⁵³⁷, `sbig` 2⁻⁵³⁸ (`blas2.f90:103-110`, radix 2, `minexponent`
/// −1021, `maxexponent` 1024, `digits` 53).
const TSML: f64 = 1.4916681462400413e-154;
const TBIG: f64 = 1.997_919_072_202_235e146;
const SSML: f64 = 4.4989137945431964e161;
const SBIG: f64 = 1.1113793747425387e-162;

/// `dnrm2` over `x` with unit stride.
pub(crate) fn dnrm2(x: &[f64]) -> f64 {
    if x.is_empty() {
        return 0.0;
    }
    let mut notbig = true;
    let (mut asml, mut amed, mut abig) = (0.0f64, 0.0f64, 0.0f64);
    for &v in x {
        let ax = v.abs();
        if ax > TBIG {
            let s = ax * SBIG;
            abig += s * s;
            notbig = false;
        } else if ax < TSML {
            if notbig {
                let s = ax * SSML;
                asml += s * s;
            }
        } else {
            amed += ax * ax;
        }
    }
    let (scl, sumsq);
    let some_med = amed > 0.0 || amed > f64::MAX || amed.is_nan();
    if abig > 0.0 {
        if some_med {
            abig += (amed * SBIG) * SBIG;
        }
        scl = 1.0 / SBIG;
        sumsq = abig;
    } else if asml > 0.0 {
        if some_med {
            let amed = amed.sqrt();
            let asml = asml.sqrt() / SSML;
            let (ymin, ymax) = if asml > amed {
                (amed, asml)
            } else {
                (asml, amed)
            };
            scl = 1.0;
            let r = ymin / ymax;
            sumsq = ymax * ymax * (1.0 + r * r);
        } else {
            scl = 1.0 / SSML;
            sumsq = asml;
        }
    } else {
        scl = 1.0;
        sumsq = amed;
    }
    scl * sumsq.sqrt()
}

/// `ddot` of `n` entries of `buf` from `xo` and from `yo`, unit strides:
/// the sum taken in index order, as the reference's unrolled loop adds.
pub(crate) fn ddot(buf: &[f64], n: usize, xo: usize, yo: usize) -> f64 {
    let mut t = 0.0;
    for i in 0..n {
        t += buf[xo + i] * buf[yo + i];
    }
    t
}

/// `daxpy`: y ← a·x + y over `n` entries of `buf`, nothing when a is 0.
pub(crate) fn daxpy(buf: &mut [f64], n: usize, a: f64, xo: usize, yo: usize) {
    if n == 0 || a == 0.0 {
        return;
    }
    for i in 0..n {
        buf[yo + i] += a * buf[xo + i];
    }
}

/// `dscal`: x ← a·x over `n` entries of `buf` from `xo`.
fn dscal(buf: &mut [f64], n: usize, a: f64, xo: usize) {
    for v in &mut buf[xo..xo + n] {
        *v *= a;
    }
}

/// `dqrdc2(x, ldx, n, p, tol, rank, qraux, pivot, work)` over the `n × p`
/// section of `buf` at `off`. `pivot` holds what the caller put there and
/// is permuted with the columns, as `jpvt` is. Answers the rank, `k`.
#[expect(
    clippy::too_many_arguments,
    reason = "dqrdc2's argument list, kept as R calls it"
)]
pub(crate) fn dqrdc2(
    buf: &mut [f64],
    off: usize,
    ldx: usize,
    n: usize,
    p: usize,
    tol: f64,
    qraux: &mut [f64],
    pivot: &mut [usize],
) -> usize {
    let at = |i: usize, j: usize| off + (i - 1) + (j - 1) * ldx;
    // work(j,1) and work(j,2).
    let mut w1 = vec![0.0f64; p + 1];
    let mut w2 = vec![0.0f64; p + 1];
    // qraux and pivot, 1-based as the Fortran indexes them.
    let mut qa = vec![0.0f64; p + 1];
    let mut jp = vec![0usize; p + 1];
    jp[1..=p].copy_from_slice(&pivot[..p]);
    if n > 0 {
        for j in 1..=p {
            let s = at(1, j);
            qa[j] = dnrm2(&buf[s..s + n]);
            w1[j] = qa[j];
            w2[j] = qa[j];
            if w2[j] == 0.0 {
                w2[j] = 1.0;
            }
        }
    }
    let lup = n.min(p);
    let mut k = p + 1;
    for l in 1..=lup {
        // Cycle the negligible columns to the end (dqrdc2.f:124-148).
        while !(l >= k || qa[l] >= w2[l] * tol) {
            for i in 1..=n {
                let t = buf[at(i, l)];
                for j in l + 1..=p {
                    buf[at(i, j - 1)] = buf[at(i, j)];
                }
                buf[at(i, p)] = t;
            }
            let i = jp[l];
            let t = qa[l];
            let tt = w1[l];
            let ttt = w2[l];
            for j in l + 1..=p {
                jp[j - 1] = jp[j];
                qa[j - 1] = qa[j];
                w1[j - 1] = w1[j];
                w2[j - 1] = w2[j];
            }
            jp[p] = i;
            qa[p] = t;
            w1[p] = tt;
            w2[p] = ttt;
            k -= 1;
        }
        if l == n {
            continue;
        }
        // The Householder transformation for column l (dqrdc2.f:153-188).
        let ll = at(l, l);
        let m = n - l + 1;
        let mut nrmxl = dnrm2(&buf[ll..ll + m]);
        if nrmxl == 0.0 {
            continue;
        }
        if buf[ll] != 0.0 {
            nrmxl = nrmxl.abs().copysign(buf[ll]);
        }
        dscal(buf, m, 1.0 / nrmxl, ll);
        buf[ll] += 1.0;
        for j in l + 1..=p {
            let lj = at(l, j);
            let t = -ddot(buf, m, ll, lj) / buf[ll];
            daxpy(buf, m, t, ll, lj);
            if qa[j] != 0.0 {
                let r = buf[lj].abs() / qa[j];
                // D286: dqrdc2.f:167, fused as libR.dylib's `fmsub`.
                let tt = (-r).mul_add(r, 1.0).max(0.0);
                let t = tt;
                if t.abs() >= 1e-6 {
                    qa[j] *= t.sqrt();
                } else {
                    let s = at(l + 1, j);
                    qa[j] = dnrm2(&buf[s..s + (n - l)]);
                    w1[j] = qa[j];
                }
            }
        }
        qa[l] = buf[ll];
        buf[ll] = -nrmxl;
    }
    qraux[..p].copy_from_slice(&qa[1..=p]);
    pivot[..p].copy_from_slice(&jp[1..=p]);
    (k - 1).min(n)
}

/// `dqrsl` with job 1000, `qty` alone, over column `y` of `ylen` = n
/// entries: the `n × k` section at `off` holds `dqrdc2`'s output, and `y`
/// is overwritten by Qᵀy. `x(j,j)` is swapped with `qraux(j)` and back, as
/// the Fortran does (`dqrsl.f:206-214`).
pub(crate) fn dqrsl_qty(
    buf: &mut [f64],
    off: usize,
    ldx: usize,
    n: usize,
    k: usize,
    qraux: &[f64],
    y: &mut [f64],
) {
    let ju = k.min(n.saturating_sub(1));
    if ju == 0 {
        return;
    }
    for j in 1..=ju {
        let q = qraux[j - 1];
        if q == 0.0 {
            continue;
        }
        let jj = off + (j - 1) + (j - 1) * ldx;
        let temp = buf[jj];
        buf[jj] = q;
        let m = n - j + 1;
        let mut d = 0.0;
        for i in 0..m {
            d += buf[jj + i] * y[j - 1 + i];
        }
        let t = -d / buf[jj];
        if t != 0.0 {
            for i in 0..m {
                y[j - 1 + i] += t * buf[jj + i];
            }
        }
        buf[jj] = temp;
    }
}

/// `dtrsl` with job 01: solve T·x = b, T the upper triangle of the
/// `n × n` section of `t` at `off`; `b` is overwritten by x. Answers
/// `info`, the 1-based index of the first zero diagonal, or 0.
pub(crate) fn dtrsl_upper(t: &[f64], off: usize, ldt: usize, n: usize, b: &mut [f64]) -> usize {
    let at = |i: usize, j: usize| off + (i - 1) + (j - 1) * ldt;
    for info in 1..=n {
        if t[at(info, info)] == 0.0 {
            return info;
        }
    }
    if n == 0 {
        return 0;
    }
    b[n - 1] /= t[at(n, n)];
    for jj in 2..=n {
        let j = n - jj + 1;
        let temp = -b[j];
        if temp != 0.0 {
            let c = at(1, j + 1);
            for i in 0..j {
                b[i] += temp * t[c + i];
            }
        }
        b[j - 1] /= t[at(j, j)];
    }
    0
}
