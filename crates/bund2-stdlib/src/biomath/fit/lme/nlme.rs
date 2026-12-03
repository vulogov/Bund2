// SPDX-License-Identifier: GPL-2.0-or-later
// Ports nlme 3.1-171's condensed linear model: MEdims and getFixDF
// (R/lme.R:465-548, :775-822), the start of Initialize.reStruct
// (R/reStruct.R:259-265), MEEM (R/lme.R:653-683), MEestimate
// (R/lme.R:685-740), logChol_pd (src/pdMat.c:42-52), and from
// src/nlmefit.c generate_DmHalf (:168-204, case 4), backsolve (:248-266),
// invert_upper (:268-284), invert_block (:286-313), internal_decomp
// (:323-349), internal_loglik (:351-413, free σ), internal_estimate
// (:415-431), internal_R_invert (:433-444), internal_EM (:742-848, cases 0
// and 4) and inner_perc (:1090-1116); and from src/matrix.c d_axpy, mult_mat,
// copy_trans, QR, QRqty, QRlogAbsDet, QRstoreR and QR_and_rotate
// (:38-223). nlme is GPL (>= 2), its DESCRIPTION's License; nlmefit.c and
// matrix.c are "the GNU General Public License, version 2, or at your
// option, any later version".

//! RFC-0022 §S3: `nlme`'s likelihood for the random-effects structure alone.
//!
//! **Arrays.** As the C: `ZXy` is column-major with `zx_rows` rows, the
//! random-effects columns level by level (innermost first), then X, then y;
//! a group's block is addressed by its offset into that array. Every port
//! keeps the C's loops and their order.
//!
//! **Arithmetic** (D286). `otool -tV` of the owner's `nlme.so` (R 4.6.2,
//! nlme 3.1-171) shows scalar contractions in `_d_axpy`, `_d_dot_prod`,
//! `_d_sum_sqr`, `_mult_mat` (`d_axpy` inlined) and `_internal_loglik`
//! (4); which source line each is was read from the same files compiled
//! with R's `CC` and `CFLAGS` and `-g`: `matrix.c:41` (`d_axpy`, `y += a·x`),
//! `:48`, `:56`, and `nlmefit.c:393` (`fnmsub`), `:406` (`fmadd`), and
//! `:400`, `:403`, which are the fixed-σ branch this port does not take.
//! `internal_EM`'s five are in its compound-symmetry case (`:818`, `:821`,
//! `:830`), which `pdLogChol` does not reach. Each fused line is marked
//! `D286`. `log`, `exp` and `sqrt` are the platform's.

use super::qr::{dqrdc2, dqrsl_qty, dtrsl_upper};

/// √ε, `QR`'s tolerance (`matrix.c:117`).
fn sqrt_eps() -> f64 {
    f64::EPSILON.sqrt()
}

/// `d_axpy`: y ← a·x + y over `n` entries, fused (D286, `matrix.c:41`).
fn d_axpy(y: &mut [f64], yo: usize, a: f64, x: &[f64], xo: usize, n: usize) {
    for i in 0..n {
        y[yo + i] = a.mul_add(x[xo + i], y[yo + i]);
    }
}

/// `copy_mat`: y ← x, `nrow × ncol`, each at its own offset and leading
/// dimension; `x` and `y` may be one buffer when the sections do not
/// overlap, so the copy goes through `x`'s values first.
#[expect(
    clippy::too_many_arguments,
    reason = "copy_mat's argument list, kept as nlme's matrix.c declares it"
)]
fn copy_mat(
    y: &mut [f64],
    yo: usize,
    ldy: usize,
    x: &[f64],
    xo: usize,
    ldx: usize,
    nrow: usize,
    ncol: usize,
) {
    for j in 0..ncol {
        for i in 0..nrow {
            y[yo + i + j * ldy] = x[xo + i + j * ldx];
        }
    }
}

/// `copy_trans`: y ← t(x), x `nrow × ncol`.
#[expect(
    clippy::too_many_arguments,
    reason = "copy_trans's argument list, kept as nlme's matrix.c declares it"
)]
fn copy_trans(
    y: &mut [f64],
    yo: usize,
    ldy: usize,
    x: &[f64],
    xo: usize,
    ldx: usize,
    nrow: usize,
    ncol: usize,
) {
    for i in 0..nrow {
        for j in 0..ncol {
            y[yo + i * ldy + j] = x[xo + i + j * ldx];
        }
    }
}

/// `scale_mat`: y ← a·x.
#[expect(
    clippy::too_many_arguments,
    reason = "scale_mat's argument list, kept as nlme's matrix.c declares it"
)]
fn scale_mat(
    y: &mut [f64],
    yo: usize,
    ldy: usize,
    a: f64,
    x: &[f64],
    xo: usize,
    ldx: usize,
    nrow: usize,
    ncol: usize,
) {
    for j in 0..ncol {
        for i in 0..nrow {
            y[yo + i + j * ldy] = a * x[xo + i + j * ldx];
        }
    }
}

/// `mult_mat`'s product, x (`xrows × xcols`) times y (`xcols × ycols`),
/// into a fresh `xrows × ycols` array, as `mult_mat` builds `tmp`.
#[expect(
    clippy::too_many_arguments,
    reason = "mult_mat's argument list, kept as nlme's matrix.c declares it"
)]
fn product(
    x: &[f64],
    xo: usize,
    ldx: usize,
    xrows: usize,
    xcols: usize,
    y: &[f64],
    yo: usize,
    ldy: usize,
    ycols: usize,
) -> Vec<f64> {
    let mut tmp = vec![0.0f64; xrows * ycols];
    for i in 0..ycols {
        for j in 0..xcols {
            let a = y[yo + j + i * ldy];
            d_axpy(&mut tmp, i * xrows, a, x, xo + j * ldx, xrows);
        }
    }
    tmp
}

/// A QR object (`matrix.c`, `QR`): `dqrdc2` over a section, with its
/// `qraux`, `pivot` (0-based column numbers) and rank.
struct Qr {
    qraux: Vec<f64>,
    pivot: Vec<usize>,
    rank: usize,
}

/// `QR(mat, ldmat, nrow, ncol)`.
fn qr(buf: &mut [f64], off: usize, ld: usize, nrow: usize, ncol: usize) -> Qr {
    let mut qraux = vec![0.0f64; ncol];
    let mut pivot: Vec<usize> = (0..ncol).collect();
    let rank = dqrdc2(buf, off, ld, nrow, ncol, sqrt_eps(), &mut qraux, &mut pivot);
    Qr { qraux, pivot, rank }
}

/// `QRlogAbsDet`.
fn qr_log_abs_det(buf: &[f64], off: usize, ld: usize, q: &Qr) -> f64 {
    let mut accum = 0.0;
    for j in 0..q.rank {
        accum += buf[off + j * (ld + 1)].abs().ln();
    }
    accum
}

/// `QRstoreR`: the R part into `dest`, column `pivot[i]` from column i.
#[expect(
    clippy::too_many_arguments,
    reason = "QRstoreR's argument list, kept as nlme's matrix.c declares it"
)]
fn qr_store_r(
    buf: &[f64],
    off: usize,
    ld: usize,
    q: &Qr,
    ncol: usize,
    dest: &mut [f64],
    dest_off: usize,
    ld_dest: usize,
) {
    for i in 0..ncol {
        let len = (i + 1).min(q.rank);
        let d = dest_off + q.pivot[i] * ld_dest;
        let s = off + i * ld;
        dest[d..d + len].copy_from_slice(&buf[s..s + len]);
    }
}

/// `QRqty` over `ycol` columns of `buf` at `yo`, leading dimension `ldy`.
#[expect(
    clippy::too_many_arguments,
    reason = "QRqty's argument list, kept as nlme's matrix.c declares it"
)]
fn qr_qty(
    buf: &mut [f64],
    off: usize,
    ld: usize,
    nrow: usize,
    ncol: usize,
    q: &Qr,
    yo: usize,
    ldy: usize,
    ycol: usize,
) {
    let mut col = vec![0.0f64; nrow];
    for j in 0..ycol {
        let c = yo + j * ldy;
        col.copy_from_slice(&buf[c..c + nrow]);
        dqrsl_qty(buf, off, ld, nrow, ncol, &q.qraux, &mut col);
        buf[c..c + nrow].copy_from_slice(&col);
    }
}

/// Where `QR_and_rotate` stores its R part.
pub(super) struct Store<'a> {
    pub dc: &'a mut [f64],
    pub off: usize,
    pub ld: usize,
}

/// `QR_and_rotate`: append `dm` (`qi × qi`) below the `nrow × ncol` block of
/// `mat` at `off`, decompose its first `ndecomp` columns, rotate the rest,
/// and write the rows left back to `mat`. Answers the rank and the QR's
/// pivot, adding log|det R₁₁| to `logdet`.
#[expect(
    clippy::too_many_arguments,
    reason = "QR_and_rotate's argument list, kept as the C has it"
)]
fn qr_and_rotate(
    mat: &mut [f64],
    off: usize,
    ldmat: usize,
    nrow: usize,
    ncol: usize,
    dm: Option<(&[f64], usize)>,
    qi: usize,
    ndecomp: usize,
    logdet: Option<&mut f64>,
    store: Option<&mut Store<'_>>,
) -> (usize, Vec<usize>) {
    let arow = nrow + qi;
    let ndrow = arow.min(ndecomp);
    let mut aug = vec![0.0f64; arow * ncol];
    copy_mat(&mut aug, 0, arow, mat, off, ldmat, nrow, ncol);
    if let Some((d, doff)) = dm {
        copy_mat(&mut aug, nrow, arow, d, doff, qi, qi, qi);
    }
    let q = qr(&mut aug, 0, arow, arow, ndecomp);
    if let Some(l) = logdet {
        *l += qr_log_abs_det(&aug, 0, arow, &q);
    }
    qr_qty(
        &mut aug,
        0,
        arow,
        arow,
        ndecomp,
        &q,
        ndecomp * arow,
        arow,
        ncol - ndecomp,
    );
    if let Some(s) = store
        && s.ld > 0
    {
        qr_store_r(&aug, 0, arow, &q, ndecomp, s.dc, s.off, s.ld);
        copy_mat(
            s.dc,
            s.off + ndecomp * s.ld,
            s.ld,
            &aug,
            ndecomp * arow,
            arow,
            ndrow,
            ncol - ndecomp,
        );
    }
    if qi < ndecomp {
        for j in 0..ncol {
            for i in 0..nrow {
                mat[off + i + j * ldmat] = 0.0;
            }
        }
    }
    copy_mat(
        mat,
        off + ndecomp * ldmat,
        ldmat,
        &aug,
        ndecomp * (arow + 1),
        arow,
        arow - ndrow,
        ncol - ndecomp,
    );
    (q.rank, q.pivot)
}

/// `dims`: the condensed model's dimensions (`MEdims`), levels innermost
/// first, then X, then y.
#[derive(Clone, Debug)]
pub(super) struct Dims {
    pub n: usize,
    pub zx_rows: usize,
    pub zx_cols: usize,
    /// Q, the number of grouping levels.
    pub levels: usize,
    pub srows: usize,
    pub q: Vec<usize>,
    pub ngrp: Vec<usize>,
    pub dm_off: Vec<usize>,
    pub ncol: Vec<usize>,
    pub nrot: Vec<usize>,
    pub zx_off: Vec<Vec<usize>>,
    pub zx_len: Vec<Vec<usize>>,
    pub st_off: Vec<Vec<usize>>,
    pub dec_off: Vec<Vec<usize>>,
    pub dec_len: Vec<Vec<usize>>,
}

/// `MEdims(groups, ncols)`: `groups` per level, outermost first as R's
/// data frame holds them, each row's group index in the sorted rows;
/// `ncols` innermost first, then p, then 1.
pub(super) fn me_dims(groups: &[Vec<usize>], ncols: &[usize]) -> Dims {
    let levels = groups.len();
    let qp2 = levels + 2;
    let n = groups.first().map_or(0, Vec::len);
    // isLast, N × (Q + 2): column Q − i (0-based) for groups[i].
    let mut is_last = vec![vec![false; qp2]; n];
    for (i, g) in groups.iter().enumerate() {
        let c = levels - 1 - i;
        for r in 0..n {
            is_last[r][c] = r + 1 == n || g[r + 1] != g[r];
        }
    }
    if let Some(last) = is_last.last_mut() {
        for v in last.iter_mut() {
            *v = true;
        }
    }
    let last_row: Vec<Vec<usize>> = (0..qp2)
        .map(|c| (0..n).filter(|&r| is_last[r][c]).map(|r| r + 1).collect())
        .collect();
    // strSizes, by observation then level, as R's cumsum runs.
    let mut str_sizes = vec![vec![0usize; n]; qp2];
    let mut cum = 0usize;
    for r in 0..n {
        for c in 0..qp2 {
            if is_last[r][c] {
                cum += ncols[c];
                str_sizes[c][r] = cum;
            }
        }
    }
    let last_str: Vec<Vec<usize>> = str_sizes
        .iter()
        .map(|row| row.iter().copied().filter(|&v| v != 0).collect())
        .collect();
    let srows = last_str
        .last()
        .and_then(|v| v.iter().copied().max())
        .unwrap_or(0);
    let block_vals: Vec<Vec<usize>> = (0..levels)
        .map(|i| {
            let mut v: Vec<usize> = str_sizes[i].clone();
            if let Some(l) = v.last_mut() {
                *l = srows;
            }
            v
        })
        .collect();
    let max_str: Vec<usize> = (0..n)
        .map(|r| block_vals.iter().map(|v| v[r]).max().unwrap_or(0))
        .collect();
    let mut last_block: Vec<Vec<usize>> = block_vals
        .iter()
        .map(|v| (0..n).filter(|&r| v[r] != 0).map(|r| max_str[r]).collect())
        .collect();
    last_block.push(vec![srows]);
    last_block.push(vec![srows]);
    let lengths = |l: &[usize]| -> Vec<usize> {
        let mut prev = 0;
        l.iter()
            .map(|&x| {
                let d = x - prev;
                prev = x;
                d
            })
            .collect()
    };
    let starts = |l: &[usize]| -> Vec<usize> {
        let mut prev = 0;
        l.iter()
            .map(|&x| {
                let s = prev;
                prev = x;
                s
            })
            .collect()
    };
    let cstart = |rows: usize| -> Vec<usize> {
        let mut acc = 0;
        let mut v = Vec::with_capacity(qp2);
        for &c in ncols.iter().take(qp2) {
            v.push(acc);
            acc += rows * c;
        }
        v
    };
    let cn = cstart(n);
    let cs = cstart(srows);
    let zx_off = (0..qp2)
        .map(|c| starts(&last_row[c]).iter().map(|s| cn[c] + s).collect())
        .collect();
    let zx_len = (0..qp2).map(|c| lengths(&last_row[c])).collect();
    let st_off = (0..qp2)
        .map(|c| last_str[c].iter().map(|s| cs[c] + s - ncols[c]).collect())
        .collect();
    let dec_off = (0..qp2)
        .map(|c| starts(&last_block[c]).iter().map(|s| cs[c] + s).collect())
        .collect();
    let dec_len = (0..qp2).map(|c| lengths(&last_block[c])).collect();
    let mut dm_off = Vec::with_capacity(qp2);
    let mut acc = 0;
    for &c in ncols.iter().take(qp2) {
        dm_off.push(acc);
        acc += c * c;
    }
    let nrot = (0..qp2).map(|c| ncols[c + 1..].iter().sum()).collect();
    let q = (0..qp2)
        .map(|c| if c < levels { ncols[c] } else { 0 })
        .collect();
    Dims {
        n,
        zx_rows: n,
        zx_cols: ncols.iter().sum(),
        levels,
        srows,
        q,
        ngrp: last_row.iter().map(Vec::len).collect(),
        dm_off,
        ncol: ncols.to_vec(),
        nrot,
        zx_off,
        zx_len,
        st_off,
        dec_off,
        dec_len,
    }
}

/// `internal_decomp` (via `MEdecomp`): the decomposition, once, when it is
/// worth it; `zxy` and `dd` become the decomposed model's.
pub(super) fn decompose(dd: &mut Dims, zxy: &mut Vec<f64>) {
    if dd.srows >= dd.zx_rows {
        return;
    }
    let mut dc = vec![0.0f64; dd.srows * dd.zx_cols];
    for i in 0..dd.levels + 2 {
        for j in 0..dd.ngrp[i] {
            let mut st = Store {
                dc: &mut dc,
                off: dd.st_off[i][j],
                ld: dd.srows,
            };
            qr_and_rotate(
                zxy,
                dd.zx_off[i][j],
                dd.zx_rows,
                dd.zx_len[i][j],
                dd.ncol[i] + dd.nrot[i],
                None,
                0,
                dd.ncol[i],
                None,
                Some(&mut st),
            );
        }
    }
    *zxy = dc;
    dd.zx_off = dd.dec_off.clone();
    dd.zx_len = dd.dec_len.clone();
    dd.zx_rows = dd.srows;
}

/// What `internal_loglik` answers: its value, −`f64::MAX` when a block is
/// rank deficient (R's `-DBL_MAX`), log|r_yy| (`lRSS`), and the fixed
/// block's rank and pivot.
pub(super) struct Loglik {
    pub value: f64,
    pub lrss: f64,
    pub fixed_rank: usize,
    pub fixed_pivot: Vec<usize>,
}

/// `internal_loglik` with σ free. `zxy` is consumed, as the C rewrites it.
pub(super) fn loglik(
    dd: &Dims,
    zxy: &mut [f64],
    dmhalf: &[f64],
    rml: usize,
    mut dc: Option<&mut [f64]>,
) -> Loglik {
    let ql = dd.levels;
    let qp2 = ql + 2;
    let mut lglk = vec![0.0f64; qp2];
    let mut fixed_rank = 0;
    let mut fixed_pivot = Vec::new();
    for i in 0..qp2 {
        let qi = dd.q[i];
        for j in 0..dd.ngrp[i] {
            let mut store = dc.as_deref_mut().map(|d| Store {
                dc: d,
                off: dd.st_off[i][j],
                ld: dd.srows,
            });
            let mut li = lglk[i];
            let (rank, pivot) = qr_and_rotate(
                zxy,
                dd.zx_off[i][j],
                dd.zx_rows,
                dd.zx_len[i][j],
                dd.ncol[i] + dd.nrot[i],
                Some((dmhalf, dd.dm_off[i])),
                qi,
                dd.ncol[i],
                Some(&mut li),
                store.as_mut(),
            );
            lglk[i] = li;
            if i == ql {
                fixed_rank = rank;
                fixed_pivot = pivot;
            }
            if qi > rank {
                return Loglik {
                    value: -f64::MAX,
                    lrss: lglk[ql + 1],
                    fixed_rank,
                    fixed_pivot,
                };
            }
        }
    }
    let mut accum = 0.0f64;
    for (i, &lg) in lglk.iter().enumerate().take(ql) {
        let qi = dd.q[i];
        let mut dm = vec![0.0f64; qi * qi];
        copy_mat(&mut dm, 0, qi, dmhalf, dd.dm_off[i], qi, qi, qi);
        let q = qr(&mut dm, 0, qi, qi, qi);
        let det = qr_log_abs_det(&dm, 0, qi, &q);
        // D286: nlmefit.c:393, `fnmsub`.
        accum += (dd.ngrp[i] as f64).mul_add(det, -lg);
    }
    let rmlf = rml as f64;
    let rest = (dd.n - rml * dd.ncol[ql]) as f64;
    // D286: nlmefit.c:406, `fmadd` of the first product.
    accum -= rmlf.mul_add(lglk[ql], lglk[ql + 1] * rest);
    Loglik {
        value: accum,
        lrss: lglk[ql + 1],
        fixed_rank,
        fixed_pivot,
    }
}

/// `backsolve`: answers `dtrsl`'s `info`, 0 on success.
fn backsolve(
    mat: &mut [f64],
    off: usize,
    ldmat: usize,
    nupdate: usize,
    ncol: usize,
    nrot: usize,
    ny: usize,
) -> usize {
    let mut yo = off + (ncol + nrot - ny) * ldmat;
    let base = off - nupdate;
    let mut b = vec![0.0f64; ncol];
    for _ in 0..ny {
        b.copy_from_slice(&mat[yo..yo + ncol]);
        let info = dtrsl_upper(mat, off, ldmat, ncol, &mut b);
        mat[yo..yo + ncol].copy_from_slice(&b);
        if info != 0 {
            return info;
        }
        for j in 0..ncol {
            let a = -mat[yo + j];
            let (lo, hi) = (yo - nupdate, base + j * ldmat);
            for r in 0..nupdate {
                // D286: d_axpy, matrix.c:41.
                mat[lo + r] = a.mul_add(mat[hi + r], mat[lo + r]);
            }
        }
        yo += ldmat;
    }
    0
}

/// `invert_upper`: the `ncol × ncol` upper triangle at `off`, inverted in
/// place by `dtrsl`. Answers `info`.
pub(super) fn invert_upper(mat: &mut [f64], off: usize, ldmat: usize, ncol: usize) -> usize {
    let mut b = vec![0.0f64; ncol];
    let mut i = ncol;
    while i > 1 {
        for v in b.iter_mut().take(i - 1) {
            *v = 0.0;
        }
        b[i - 1] = 1.0;
        let info = dtrsl_upper(mat, off, ldmat, i, &mut b);
        if info != 0 {
            return info;
        }
        let c = off + (i - 1) * ldmat;
        mat[c..c + i].copy_from_slice(&b[..i]);
        i -= 1;
    }
    if ncol == 0 {
        return 0;
    }
    if mat[off] == 0.0 {
        return 1;
    }
    mat[off] = 1.0 / mat[off];
    0
}

/// `invert_block`.
fn invert_block(
    mat: &mut [f64],
    off: usize,
    ldmat: usize,
    nabove: usize,
    ncol: usize,
    nright: usize,
) -> usize {
    let tp = off - nabove;
    let info = invert_upper(mat, off, ldmat, ncol);
    if info != 0 {
        return info;
    }
    if nright > 0 {
        let mut ntri = vec![0.0f64; ncol * ncol];
        scale_mat(&mut ntri, 0, ncol, -1.0, mat, off, ldmat, ncol, ncol);
        let rt = off + ncol * ldmat;
        let tmp = product(&ntri, 0, ncol, ncol, ncol, mat, rt, ldmat, nright);
        copy_mat(mat, rt, ldmat, &tmp, 0, ncol, ncol, nright);
        if nabove > 0 {
            let tmp = product(mat, tp, ldmat, nabove, ncol, mat, rt, ldmat, nright);
            for j in 0..nright {
                for i in 0..nabove {
                    mat[rt - nabove + i + j * ldmat] += tmp[i + j * nabove];
                }
            }
        }
    }
    if nabove > 0 {
        let tmp = product(mat, tp, ldmat, nabove, ncol, mat, off, ldmat, ncol);
        copy_mat(mat, tp, ldmat, &tmp, 0, nabove, nabove, ncol);
    }
    0
}

/// Where `internal_estimate`'s backsolve stopped: the level, 0-based in
/// `dims`' order.
#[derive(Debug)]
pub(super) struct Singular {
    pub level: usize,
}

/// `internal_estimate`: β and the random effects, by backsolving `dc`.
pub(super) fn estimate(dd: &Dims, dc: &mut [f64]) -> Result<(), Singular> {
    let ql = dd.levels;
    for i in (0..=ql).rev() {
        for j in 0..dd.ngrp[i] {
            let info = backsolve(
                dc,
                dd.st_off[i][j],
                dd.srows,
                dd.st_off[i][j] - dd.dec_off[i][j],
                dd.ncol[i],
                dd.nrot[i],
                dd.ncol[ql + 1],
            );
            if info != 0 {
                return Err(Singular { level: i });
            }
        }
    }
    Ok(())
}

/// `internal_R_invert`.
fn r_invert(dd: &Dims, dc: &mut [f64]) {
    for i in (0..=dd.levels).rev() {
        for j in 0..dd.ngrp[i] {
            invert_block(
                dc,
                dd.st_off[i][j],
                dd.srows,
                dd.st_off[i][j] - dd.dec_off[i][j],
                dd.ncol[i],
                dd.nrot[i] - 1,
            );
        }
    }
}

/// Why `internal_EM` stopped.
#[derive(Debug)]
pub(super) enum EmStop {
    /// `error(_("Overfitted model!"))`: σ is 0.
    Overfitted,
    /// `internal_estimate`'s backsolve.
    Singular(Singular, Vec<usize>, usize),
}

/// `internal_EM` for `pdLogChol` (cases 0 and 4): `nn` iterations over the
/// undecomposed `zxy`, `dmhalf` updated in place. `tick` is called once per
/// iteration, to count it.
pub(super) fn em<E>(
    dd: &Dims,
    zxy: &[f64],
    dmhalf: &mut [f64],
    nn: u64,
    rml: usize,
    mut tick: impl FnMut() -> Result<(), E>,
) -> Result<Result<(), EmStop>, E> {
    let ql = dd.levels;
    let mut dc = vec![0.0f64; dd.srows * dd.zx_cols];
    let mut ra = vec![0.0f64; dmhalf.len()];
    let sqrt_df = ((dd.n - rml * dd.ncol[ql]) as f64).sqrt();
    for _ in 0..nn {
        tick()?;
        let mut zx = zxy.to_vec();
        let ll = loglik(dd, &mut zx, dmhalf, rml, Some(&mut dc));
        if let Err(s) = estimate(dd, &mut dc) {
            return Ok(Err(EmStop::Singular(s, ll.fixed_pivot, ll.fixed_rank)));
        }
        r_invert(dd, &mut dc);
        let mut sigmainv = dc[dd.srows * dd.zx_cols - 1] / sqrt_df;
        if sigmainv == 0.0 {
            return Ok(Err(EmStop::Overfitted));
        }
        sigmainv = 1.0 / sigmainv.abs();
        let mut offset = (dd.zx_cols - 1) * dd.srows;
        for i in 0..ql {
            let ncol = dd.q[i];
            let nright = dd.nrot[i] - dd.nrot[ql - if rml == 1 { 0 } else { 1 }];
            let nrow = (ncol + nright + 1) * dd.ngrp[i];
            let mut res = vec![0.0f64; ncol * nrow];
            let mut pt = 0;
            for j in 0..dd.ngrp[i] {
                copy_trans(
                    &mut res,
                    pt,
                    nrow,
                    &dc,
                    dd.st_off[i][j],
                    dd.srows,
                    ncol,
                    ncol + nright,
                );
                pt += ncol + nright;
                scale_mat(
                    &mut res,
                    pt,
                    nrow,
                    sigmainv,
                    &dc,
                    offset + dd.st_off[i][j],
                    1,
                    1,
                    ncol,
                );
                pt += 1;
            }
            offset -= dd.srows * ncol;
            let q = qr(&mut res, 0, nrow, nrow, ncol);
            qr_store_r(&res, 0, nrow, &q, ncol, &mut ra, dd.dm_off[i], ncol);
            let s = (1.0 / dd.ngrp[i] as f64).sqrt();
            scale_mat(&mut res, 0, nrow, s, &ra, dd.dm_off[i], ncol, ncol, ncol);
            invert_upper(&mut res, 0, nrow, ncol);
            copy_trans(dmhalf, dd.dm_off[i], ncol, &res, 0, nrow, ncol, ncol);
        }
    }
    Ok(Ok(()))
}

/// `logChol_pd`: the upper-triangular factor of one level from its
/// parameters, the q logs of the diagonal, then the entries above it by
/// column.
pub(super) fn log_chol(l: &[f64], q: usize, out: &mut [f64], off: usize) {
    out[off] = l[0].exp();
    let mut ll = q;
    for i in 1..q {
        out[off + i * (q + 1)] = l[i].exp();
        for k in 0..i {
            out[off + i * q + k] = l[ll + k];
        }
        ll += i;
    }
}

/// `generate_DmHalf`, every level `pdLogChol` (case 4).
pub(super) fn dm_half(dd: &Dims, pars: &[f64]) -> Vec<f64> {
    let mut d = vec![0.0f64; dd.dm_off[dd.levels]];
    let mut at = 0;
    for i in 0..dd.levels {
        let q = dd.q[i];
        log_chol(&pars[at..], q, &mut d, dd.dm_off[i]);
        at += q * (q + 1) / 2;
    }
    d
}

/// A `pdLogChol` level's parameters from a positive-definite matrix, as
/// `pdConstruct.pdLogChol` reads one: `chol((m + t(m))/2)`, then the logs
/// of its diagonal and its entries above the diagonal by column. `None`
/// when a pivot is not positive, where R's `chol` stops.
pub(super) fn chol_pars(m: &[f64], q: usize) -> Option<Vec<f64>> {
    let mut a = vec![0.0f64; q * q];
    for j in 0..q {
        for i in 0..q {
            a[i + j * q] = (m[i + j * q] + m[j + i * q]) / 2.0;
        }
    }
    // The upper factor U, UᵀU = a, column by column.
    let mut u = vec![0.0f64; q * q];
    for j in 0..q {
        let mut s = a[j + j * q];
        for k in 0..j {
            s -= u[k + j * q] * u[k + j * q];
        }
        if s.is_nan() || s <= 0.0 {
            return None;
        }
        let d = s.sqrt();
        u[j + j * q] = d;
        for i in j + 1..q {
            let mut t = a[j + i * q];
            for k in 0..j {
                t -= u[k + j * q] * u[k + i * q];
            }
            u[j + i * q] = t / d;
        }
    }
    let mut out: Vec<f64> = (0..q).map(|j| u[j + j * q].ln()).collect();
    for j in 1..q {
        for i in 0..j {
            out.push(u[i + j * q]);
        }
    }
    Some(out)
}

/// `crossprod(d)`, `d` `q × q`.
pub(super) fn crossprod(d: &[f64], off: usize, q: usize) -> Vec<f64> {
    let mut m = vec![0.0f64; q * q];
    for a in 0..q {
        for b in 0..q {
            let mut s = 0.0;
            for k in 0..q {
                s += d[off + k + a * q] * d[off + k + b * q];
            }
            m[a + b * q] = s;
        }
    }
    m
}

/// `getFixDF`'s `fixDF$X`: per column of the sorted `x` (`n × p`,
/// column-major), its containment degrees of freedom. `groups` per level,
/// outermost first, each row's group in the sorted rows; `ngrps` per
/// level, outermost first.
pub(super) fn fix_df(
    x: &[f64],
    n: usize,
    p: usize,
    groups: &[Vec<usize>],
    ngrps: &[usize],
) -> Vec<f64> {
    let tol = f64::EPSILON.sqrt();
    let col = |j: usize| &x[j * n..(j + 1) * n];
    // `const`: every entry within √ε of the first, relatively, or
    // absolutely when the first is 0 (`lme.R:477-482`).
    let constant = |c: &[f64]| -> bool {
        match c.first() {
            None => false,
            Some(&0.0) => c.iter().all(|v| v.abs() < tol),
            Some(&f) => c.iter().all(|v| (v / f - 1.0).abs() < tol),
        }
    };
    let ql = groups.len();
    // dfX: (G₁, G₂ − G₁, …, N − G_Q), outermost first, then Residual.
    let mut strata: Vec<f64> = Vec::with_capacity(ql + 1);
    let mut prev = 0usize;
    for &g in ngrps {
        strata.push(g as f64 - prev as f64);
        prev = g;
    }
    strata.push(n as f64 - prev as f64);
    let not_int: Vec<bool> = (0..p).map(|j| !constant(col(j))).collect();
    let mut val = vec![0.0f64; p];
    if not_int.iter().any(|&b| b) {
        // The stratum each column is estimated in: one past the innermost
        // level within whose groups it varies (`inner_perc_table`).
        let strat: Vec<usize> = (0..p)
            .map(|j| {
                let mut s = 0;
                for (k, g) in groups.iter().enumerate() {
                    if inner_perc(col(j), g) > 0.0 {
                        s = k + 1;
                    }
                }
                s
            })
            .collect();
        for j in 0..p {
            if not_int[j] {
                strata[strat[j]] -= 1.0;
            }
        }
        if not_int.iter().all(|&b| b) {
            for s in strata.iter_mut().skip(1) {
                *s += 1.0;
            }
        } else {
            strata[0] -= 1.0;
        }
        for j in 0..p {
            if not_int[j] {
                val[j] = strata[strat[j]];
            }
        }
    }
    if !not_int.iter().all(|&b| b) {
        let top = strata.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        for j in 0..p {
            if !not_int[j] {
                val[j] = top;
            }
        }
    }
    val
}

/// `inner_perc`: the share of groups within which `x` is not constant,
/// rows ordered by group.
fn inner_perc(x: &[f64], grp: &[usize]) -> f64 {
    let n = x.len();
    let (mut n_inner, mut n_grp) = (0.0f64, 0.0f64);
    let mut nn = 0;
    while nn < n {
        let curr = grp[nn];
        let val = x[nn];
        n_grp += 1.0;
        let mut inner = false;
        loop {
            if !inner && x[nn] != val {
                n_inner += 1.0;
                inner = true;
            }
            nn += 1;
            if nn >= n || grp[nn] != curr {
                break;
            }
        }
    }
    n_inner / n_grp
}
