# Open questions

Claims that could not be grounded in `reference/`, and questions raised during
drafting that are not yet decisions.

An entry here is a `[UNGROUNDED]` marker in some RFC. Either ground it, or
promote it to a decision, or delete the claim.

## Open

| # | Question | Raised in |
|---|----------|-----------|
| Q76 | **What resolution does the Linux wall clock read?** RFC-0026 §"Current behaviour", "The clock", states that macOS's `SystemTime` reads whole microseconds (eight readings ending in `000`, measured 2026-12-17). Linux was not measured; `time.ns` exposes the low digits. Answer by the same reading on the CI runner. | RFC-0026 draft, 2026-12-17 |
| Q75 | ~~**Does the Linux CI runner have `/usr/share/zoneinfo` with `America/New_York`, and does a Linux host without `tzdata` leave only UTC and POSIX rules?**~~ **Answered 2026-12-21 by CI: yes, the runner has it.** The `ci` workflow's suite runs on `ubuntu-26.04` (`.github/workflows/ci.yml:25`). On the push of RFC-0026 M4 (commit `00b4db3`, run 50855491696) it passed `time::tests::zones`, which reads `America/New_York` across daylight saving (`crates/bund2-stdlib/src/time.rs:2475-2481`), with the rest of `time::tests` and `bund2-cli`'s `time_zones`. That run's one failure was the stale `PROMOTABLE.txt`, regenerated in `5d49858`. With the second half answered on 2026-12-19 (below), Q75 is answered. The original entry follows. RFC-0026 §S6 relies on the system database (D313 Q5 A), and its criterion 10 runs zone tests in CI. `jiff` bundles no database off Windows and wasm (its `Cargo.toml`, read 2026-12-17). Measured on macOS only. *(2026-12-19, RFC-0026 revision 7, from its fifth review's N1: the second half is answered from `jiff` 0.2.46's source. With none of `/usr/share/zoneinfo`, `/usr/share/lib/zoneinfo` and `/etc/zoneinfo` (`jiff-0.2.46/src/tz/db/zoneinfo/enabled.rs:25-26`) and no concatenated file, `jiff` uses its empty database (`jiff-0.2.46/src/tz/db/mod.rs:296-339`), which refuses every name, `UTC` included (`:510-516`). So such a host has POSIX rules and no IANA names, and has `"UTC"` only because RFC-0026 §S2 resolves it in Bund2. The first half, CI's runner, stays open.)* | RFC-0026 draft, 2026-12-17 |
| Q74 | **On Linux, does reading a directory the program removed end with no names, or fail?** RFC-0025 §S6 states that `fs.glob` in a removed `Inherited` current directory answers what reading `.` gives: `"*"` answers `[ ]` on macOS (measured by its ninth and tenth reviews). On Linux `getdents` on a removed directory is not known here to end cleanly or to fail, and which the C library's `readdir` passes to `read_dir` was not read; a failure would make `"*"` a refusal. Criterion 14's test answers it on CI *(2026-12-12, RFC-0025 revision 13: Rust's half is read, `std/src/sys/fs/unix.rs:866-878` ends at a null `readdir64` with `errno` 0 and fails otherwise; what is open is glibc, CI's C library on `ubuntu-26.04`. Criterion 14 now asserts `[ ]`, so Q74 closes when it passes or fails on CI.)* *(2026-12-13, RFC-0025 revision 14, from its thirteenth review's N6 and N14: Q74 also asks whether `metadata(".")` in a removed directory answers a directory on Linux, on which `"."` and `".."` rest. §S6 now decides "missing" by `metadata` before opening and refuses any error from reading an opened directory, so a pass does answer it. An unread lead from that review: glibc's Linux `readdir` may treat `ENOENT` from `getdents` on a removed directory as the end.)* | RFC-0025 §S6, `[UNGROUNDED]`, raised by its eleventh review as N4 |
| Q73 | **Does Linux run a `#!` script with the path given to `execve` as the script's `$0`, as macOS does?** RFC-0025 §S3 states that a script run by `proc.run` sees the resolved path as `$0`, because the kernel hands the interpreter the path given to `execve` in place of `argv[0]`. The third review measured this on macOS on 2026-12-11. Linux's `binfmt_script` was not read. Criterion 6's test answers it on CI | RFC-0025 §S3, `[UNGROUNDED]`, raised by its fourth review as N7 |
| Q72 | ~~**Can an interactive program (`vi`, `less`, `top`) run under `system.shell` when bund2 is on a terminal?**~~ **Answered 2026-12-14 from the source, by RFC-0025's acceptance (§"Running a command", criterion 17): it gets a terminal stdin and a pipe stdout.** `system.shell`'s `read()` goes through duct's `reader()`, which starts the expression with `stdout_capture()` (`duct-0.13.7/src/lib.rs:351-363`); standard input and standard error are inherited. So the command's standard output is a pipe whatever bund2's own is, and the expected `notty` holds at a terminal too. The original entry follows. `system.shell` answers the command's standard output through `duct`'s `read()` (`crates/bund2-stdlib/src/host.rs:606-622`; `reference/Bund/src/stdlib/functions/system/shell.rs:42`), and with bund2's own output on a pipe `"test -t 1 && echo tty || echo notty" sh` answers `notty` (measured 2026-12-10, 0.61.0). The terminal case was not measured: the session that wrote research 08 had no terminal to run it on. Expected `notty` there too, since `read()` captures standard output. Ground it by running the probe at a terminal, on the oracle and on Bund2. **Citation corrected 2026-12-11 (Q30):** `crates/bund2-stdlib/src/host.rs` above is `system_shell`; read it by that symbol. | Research 08, §3.4; RFC-0025 criterion 17 |
| Q71 | **What is the `smysl-bund` bridge, and does it scrape `display_stack`?** The owner's outside draft RFC-BUND-0001 (§4.6, and its Phase 1 criterion "smysl-bund bridge operates without display_stack scraping") names a bridge that no file in this repository or beside it (`~/Src`) names. RFC-0024 takes nothing from the claim; it is recorded so the claim is grounded or withdrawn. | RFC-0024, "Current behaviour" (2026-12-07) |
| Q70 | **Which multiply-adds does the owner's R fuse in `arima.c`, `filter.c`, `pacf.c` and `survival`'s C?** RFC-0021 §S12 compares `ts.arima`, `ts.arima.predict`, `surv.km`, `stat.test.logrank` and `surv.cox` with R 4.6.2 and `survival` 3.8-12 at 10⁻⁶ to 10⁻⁹ relative, and two of its comparisons rest on discrete decisions taken in rounded arithmetic: `ARIMA_Like`'s gain test at 10⁴ (`src/library/stats/src/arima.c:714`) and `coxfit6`'s step halving on a falling log-likelihood (`survival/src/coxfit6.c:271`). *Amended 2026-11-28 after RFC-0021's first review (N5):* `aeqSurv`'s √ε, listed here as raised, is R code, not compiled C, and is not part of the question. Q69 grounds the compiler: `clang -std=gnu23` at `-g -O2`, contracting within an expression. Which expressions in these files are fused was not read, and that `survival` was built with R's own `CFLAGS` was not checked. Answered by a disassembly of `stats.so` and `survival.so`, or by RFC-0021 M1 to M6's fixtures agreeing at their tolerances with no discrete decision differing. *Partly answered 2026-11-29 by RFC-0021 M2, for `stats.so` (D286):* `otool -tV` of R 4.6.2's `stats.so` shows scalar `fmadd`/`fmsub` only, by instruction (loops unrolled count more than once), 13 in `ARIMA_Like`, 3 in `ARIMA_CSS`, 7 in `getQ0` with `inclu2` inlined, 2 in `ARIMA_transPars`, 3 in `partrans`, 2 in `invpartrans`, 1 in `TSconv`, 5 in `KalmanFore`, 1 in `optimhess`, 1 in `acf` and 3 in `pacf1` with `uni_pacf` inlined, and 11 in libR's `vmmin`; D286 rules that the ports fuse them. *For `survival.so`, 2026-11-30, by RFC-0021 M4:* `otool -tV` of `survival` 3.8-12's `survival.so` on R 4.6.2 shows 18 scalar `fmadd`/`fmsub` in `survfitkm`, and the loops §S7 ports (`survfitkm.c:162-206`, `:215-257`, type 1) hold no `a·b + c` to contract: their arithmetic is sums of counts, quotients and `km *= …`. The contractions are in the robust-variance and Fleming–Harrington paths, which §S7 does not take, so `surv.km` is unfused and D286 is not needed for it; `survfit_confint` and `aeqSurv` are R code. `survdiff2` and `coxfit6` are still to be read, at M5 and M6. *For `survdiff2`, 2026-11-30, by RFC-0021 M5:* `otool -tV` of the same `survival.so` shows one scalar `fmadd` in `_survdiff2`, the observed deaths' `obs[k + koff] += status[j]*wt` (`survdiff2.c:67`); the expected deaths and the covariance (`:74`, `:80-84`) multiply, divide and then add, which clang does not contract. `stat.test.logrank` fuses that one line, as D286 rules. `coxfit6` is still to be read, at M6. *For `coxfit6` and its helpers, 2026-12-01, by RFC-0021 M6:* the same `survival.so` shows scalar `fmadd`/`fmsub` only: 4 in `_coxfit6`, 13 in `_coxfit6_iter`, 2 each in `_cholesky2`, `_chsolve2` and `_chinv2`, and 1 in `_coxph_wtest`. Which source line each is was read from the same files (`coxfit6.c`, `cholesky2.c`, `chsolve2.c`, `chinv2.c`, `coxph_wtest.c`, from the `cran/survival` mirror at `3.8-12`) compiled with R's `CC` and `CFLAGS` and `-g`, whose scalar contractions are the same expressions, line for line (the local build also vectorises two loops of `chinv2` and `:275`, with `fmla`, which fuses the same products): `coxfit6.c:164`, `:171`, `:203`, `:275`, `:380`, `:386`, `:388`, `:395`, `:398`, `:399`, `:401`, and the subtractions at `:411`, `:416`, `:419`, `:434`, `:438`, `:441`; `cholesky2.c:53`, `:54`; `chsolve2.c:28`, `:39`; `chinv2.c:31`, `:51`; `coxph_wtest.c:28`. `surv.cox` fuses each, as D286 rules. With this, Q70 is answered for every file RFC-0021 ports. | RFC-0021 §S12, 2026-11-28 |
| Q69 | ~~**Does the owner's R fuse multiply-adds?**~~ **Answered 2026-11-25 by RFC-0020 M2: yes, in its Fortran.** `R CMD config FC` and `FFLAGS` give Homebrew's `gfortran` at `-g -O2`, whose default on arm64 is `-ffp-contract=fast`; `CC` and `CFLAGS` give `clang -std=gnu23` at `-g -O2`, whose default contracts within an expression. M2's fixture shows it: on the first twelve rows of `USArrests`, `hclust(…, "ward.D")`'s eighth height is 85.519798012342392, which a plain double port of `HCLUST` (`hclust.f:133-136`) reproduces only with the update's two products fused (Python's `math.fma`), and Bund2's unfused port answers one unit in the last place from it. No merge order differed: every `merge` and `order` of the eight methods on the tied, untied and inverted inputs, and with `members`, equals R's exactly, so §S13's case for a decision (a tie decided differently) did not arise, and the heights are within criterion 4's tolerance. M2's test of `cluster.cut.h` at the merges cuts at the tree's own heights (`crates/bund2-stdlib/src/biomath/cluster/tests.rs`, `cut_and_cut_h_equal_cutree`). M3's `kmns.f` and M6's `pretty.c` are compiled the same way, and a disagreement there on a tie is still taken to a decision. *As raised:* RFC-0020 §S13 assumes R's compiled Fortran and C (`hclust.f`, `kmns.f`, `kmeans.c`, `pretty.c`) round as an unfused port does, so that criteria 4, 5 and 8 can compare merge orders, assignments and breaks exactly. GCC's default `-ffp-contract=fast` can fuse a·b + c on arm64, and Rust never does. The build flags of the owner's R 4.6.2 (Homebrew, arm64) were not read. Answered by `R CMD config FFLAGS` and `CFLAGS` with the compiler's defaults, or by M2's and M3's fixtures agreeing exactly. | RFC-0020 §S13, 2026-11-25 |
| Q68 | **Do R's `fft` and `max.col` do what RFC-0020 assumes?** RFC-0020 §S9 ports R's `density` with an FFT of Bund2's own (iterative radix-2, f64) and claims it agrees with R's `fft` to rounding, so that criterion 9 can compare at 10⁻¹² absolute; R's `src/appl/fft.c` (Singleton's mixed-radix transform) was not read. §What R does says `predict.lda`'s class is `max.col`'s, which breaks an exact tie at random by its documented default; `max.col`'s source was not read. Either is answered by reading the source at the tag R-4-4-2, or by M7's and M5's fixtures. **The FFT half answered 2026-11-27 by RFC-0020 M7:** at R 4.6.2 the transform is `src/library/stats/src/fft.c` (not `src/appl/`), Singleton's mixed-radix code (`fft.c:33`), and `density.default` calls it on a grid of 2·n points, a power of two (`density.R:99-101`, `:176`). M7's radix-2 port agrees with it within criterion 9's 10⁻¹² absolute on every kernel, both samples, default and given `n`, `from` and `to` (`fixtures/density_r.txt`); not bit for bit, as §S9 says. **The `max.col` half answered 2026-11-28 (D281):** at R 4.6.2 `max.col`'s default `"random"` ties within 10⁻⁵ of the row's largest |entry| (`src/appl/maxcol.c:40`, `:51-76`), not only exactly; `"first"` moves only on a strict `a < b` (`:79-85`). `mva.lda.predict`'s strict maximum is exactly `max.col(…, "first")`, and differs from R's default on exact ties and in that 10⁻⁵ band; the owner ruled D281 A, keeping it. Q68 is answered. | RFC-0020 §S8, §S9, 2026-11-25 |
| Q66 | **Do successive `rng.derive` outputs, each given to `seed_from_u64`, seed streams that do not overlap in practice?** RFC-0019 §S7 rests `rng.derive` on `StdRng` being a cryptographic generator (`rand` 0.8's ChaCha12) whose successive `u64` outputs are independent, and on `seed_from_u64` expanding a seed into a full ChaCha key. Neither `rand`'s source nor its documentation was read for this. | RFC-0019 §S7, 2026-11-21 |
| Q67 | ~~**What do R's help pages print for `power.t.test`, `power.prop.test` and `power.anova.test`'s examples?**~~ **Answered 2026-11-22 by RFC-0019 M3**, from the examples at the tag R-4-4-2 (`src/library/stats/man/power.t.test.Rd`, `power.prop.test.Rd`, `power.anova.test.Rd`, each's `\examples`) run on R 4.6.2: `crates/bund2-stdlib/src/biomath/fixtures/power_r.R` and its output `power_r.txt`, eleven values to R's seven digits (`print.power.htest`, `src/library/stats/R/power.R:150-159`). Two examples have no Bund line: p2 = 1.0 is outside `power.prop`'s domain, and R's search for p2 above 1 is the extension §S4 does not make (E110). Five of the eleven are solved values whose printed digits R's tolerance ε^¼ moves (`power.R:23`, `:86`; `uniroot`'s default for `power.anova.test`): the exact roots differ from R's print in the last one to three digits, so criterion 4's first bullet cannot hold for them under N7. D270 rules how the criterion reads (option A, 2026-11-22). *As raised:* RFC-0019's criterion 4 checks those printed values; they are R's documentation (`src/library/stats/man/power.t.test.Rd` and its siblings), not yet read. | RFC-0019 criterion 4, 2026-11-21 |
| Q65 | ~~**Is a leading UTF-8 byte-order mark stripped?**~~ **Answered 2026-11-17 by RFC-0017's third review (S8): yes, by `csv-core`.** `Reader::strip_utf8_bom` removes it before the first field (`csv-core-0.1.13/src/reader.rs:607-619`, called at `:540` and `:597`); a file of a BOM, `x,y`, `1,2` read with `:column "x"` prints `[ 1 :: ]` (probed by the review). RFC-0017 revision 3 states the rule for its reader. RFC-0017 §S6's frame reader takes CSV text as `file` reads it. Whether the `csv` crate (or `csv-core`, which the reader may use) strips a leading BOM, so that the first header name does not begin with U+FEFF, was not checked in either crate's source. | RFC-0017 §S6 |
| Q64 | ~~**Do R's defaults say what RFC-0017 says?**~~ **Answered 2026-11-17 from R's source at the tag R-4-4-2, read through the `wch/r-source` mirror of R's repository (`https://raw.githubusercontent.com/wch/r-source/tags/R-4-4-2/`): yes, with two differences.** P6: `read.table`'s default is `na.strings = "NA"` (`src/library/utils/R/readtable.R:68`), and `read.csv` calls `read.table` (`:297-302`); but "Blank fields are also considered to be missing values in logical, integer, numeric and complex fields" (`src/library/utils/man/read.table.Rd:124-127`), so a blank in a character column stays `""` in R, where P6's `[ "" "NA" ]` makes it missing in every column. P7: `factor` without `levels` takes `unique(x)` ordered by `order(y)` (`src/library/base/R/factor.R:24-28`), and "The levels of a factor are by default sorted, but the sort order may well depend on the locale" (`src/library/base/man/factor.Rd:181-183`): `order`'s default method is radix only for numeric, factor and logical keys (`src/library/base/R/sort.R:211-216`), so a character vector is collated by the locale (`src/library/base/man/sort.Rd:61-63`), where P7 sorts by bytes. P11: `order(..., na.last = TRUE, ...)` (`src/library/base/R/sort.R:192`), "If TRUE, missing values in the data are put last" (`src/library/base/man/order.Rd:39-41`), as P11 says. Neither difference changes a ruling: RFC-0017 cites R as reasoning only, and will list both as differences from R. The question as raised: RFC-0017 recommends `[ "" "NA" ]` as the CSV missing strings because R's `read.csv` treats `NA` as missing (`na.strings = "NA"`), a factor's levels sorted because R's `factor` sorts them, and NONE sorted last because R's `order` has `na.last = TRUE`. R is not installed where RFC-0017 was drafted, so none is read from R's sources (as Q62 for RFC-0016). | RFC-0017 (D253 P6, P7, P11) |
| Q63 | ~~**Are Bund's LIST indices 0-based?**~~ **Answered 2026-11-17 by RFC-0017's second review (B3): no, 1-based.** `Value::at` reads `raw_list[(n-1)]` (`reference/rust_dynamic/src/carcdr.rs:57-60`), and `1 [ 10 20 30 ] at` prints `10` on `target/debug/bund2` (probed). D257 B3 makes `frame.take` 1-based. RFC-0017 makes `frame.take`'s row indices 0-based "as Bund's own LIST words count from 0". The draft did not read a reference LIST word that takes an index to confirm it. | RFC-0017 §S4 |
| Q62 | **Do R's algorithms do what RFC-0016 says they do?** RFC-0016 reproduces `fisher.test`'s conditional MLE of the odds ratio and its exact interval, `wilcox.test`'s asymptotic Hodges–Lehmann interval (`exact = FALSE`, `correct = TRUE`), `cor.test`'s exact Kendall p for n < 50 without ties (`ckendall`) and its Spearman t approximation, `p.adjust`'s Hochberg, Hommel and BY methods, and `round`/`signif`'s tie rule since R 4.0.0. *Extended 2026-11-16 by RFC-0016 revision 2, after its review (S1):* also which tests `htest` gives an estimate or interval, and that `wilcox.test` gives one only with `conf.int = TRUE`; the one-sided p of `binom.test` and `fisher.test`; `ks.test`'s one-sided statistics D⁺ and D⁻, their tail exp(−2·nm/(n + m)·D²), and its sense of "greater" (the cdf of x above that of y); `cor.test`'s Fisher-z interval for n ≥ 4 and Kendall's tie-corrected variance; the one-sided Mann–Whitney correction, +½ for "greater" and −½ for "less"; whether R ≥ 4.0.0's `round` equals correct rounding of the binary value; AS 89 as `cor.test`'s Spearman default for n < 1290; and R's printing `-Inf`. (`wilcox.test`'s asymptotic estimate and interval no longer matter: D251 A9 defines Bund2's own.) Each is stated from R's documentation and from memory; R's source is not in `reference/` and R is not installed here, so each is **[UNGROUNDED]**. Each RFC-0016 milestone's fixture, from the definitions with R's printed help-page output beside it (D251 A7), is the check *(A7's wording amended 2026-11-16: R's printed output where a source is committed; where none is, the fixture alone is the check.)* *Extended again 2026-11-16 by RFC-0016 revision 3, after its second review (S8, S3, S4, and D251 A9's re-ruling):* C's and R's `sprintf` writing an exponent as `1.23e+04`; R's `t.test` reporting both means for its two-sample forms; R's Hodges–Lehmann interval inverting a step function in the shift; the p of 1 at W = n·m/2 being R's as well as the fixture's; R's `wilcox.test` taking an exact interval from the null distribution of U (`qwilcox`) when there are no ties and both samples are under 50; `p.adjust`'s Hommel algorithm being the closed-testing procedure over Simes' tests that RFC-0016 §S4 states; `cor.test`'s Kendall exact two-sided p doubling the tail on the observed side, and its normal approximation using no continuity correction by default. Each is **[UNGROUNDED]** for the reasons above; RFC-0016's definitions stand without them. | RFC-0016, §S2–§S6, 2026-11-16 |
| Q61 | ~~**Are any of `argmin` 0.10.0's solvers buildable from the `argmin-math` the lock compiles?**~~ **Answered 2026-11-21 by RFC-0019 (§What is linked): no.** `argmin-math` 0.4.0 is compiled with `primitives` and `num-complex_0_4` only (`cargo tree -e features -i argmin-math`), and implements the arithmetic Nelder–Mead and BFGS need for `Vec<f64>` only under `vec` (`argmin-math-0.4.0/src/lib.rs:213-214`) and for `nalgebra` only under its `nalgebra_*` features; RFC-0019's N3 asks whether to write Bund2's own or enable `vec`. Originally: RFC-0015 found its Gauss–Newton is not (`docs/rfc/RFC-0015-biomathematics.md:238-241`: it needs `ArgminInv`, implemented only for backends the lock does not compile). Research 07 §2 assumes the same of Nelder–Mead, BFGS and L-BFGS, which a general `optim` word would want, and marks it **[UNGROUNDED]**: no solver's trait bounds were read. Answering it decides whether research 07's Phase D writes its own minimisers, as RFC-0015 wrote Levenberg–Marquardt (D250 B8) | research 07, §2, 2026-11-15 |
| Q60 | ~~**Does a hosted provider's model list show every model it accepts?**~~ **Answered 2026-11-10 by RFC-0014 M15's run, against the live APIs: no.** DeepSeek's `GET /models` listed `deepseek-flash` and `deepseek-v4-pro`, and `POST /chat/completions` answered 200 for `deepseek-chat`, `deepseek-reasoner` and `deepseek-v4-flash` too, each served as `deepseek-flash`, while refusing a name it did not know with 400. Gemini's `GET /v1beta/models` is paginated: the first page held 50 of 62 models with a `nextPageToken`, and `parse_models` reads that page alone; the second page held no model offering `generateContent` that day, and every unlisted name tried was refused with 404. As the entry said, the check is narrowed to `ollama` (and the scripted provider): a hosted provider's model is not judged, and its mapper's own probe answers `reachable` either way (`smysl-provider/src/map/deepseek.rs:232-242`; `smysl-provider/src/map/gemini.rs:469-481`, commit 4f5ecb9). The question as first raised: **Does a hosted provider's model list show every model it accepts?** RFC-0014 revision 25 has Bund2 refuse a word (SM13) when the probe's `models` for an `openai`, `gemini` or `deepseek` provider does not hold the model asked for, as each mapper's probe judges it (`smysl-provider/src/map/openai.rs:234-248`; `smysl-provider/src/map/gemini.rs:469-481`; `smysl-provider/src/map/deepseek.rs:232-242`, commit 4f5ecb9). Each `parse_models` reads one response and follows no next page. Whether a provider's list is paginated, or omits aliases it accepts, is a property of its API, not of SMYSL's source, so it is `[UNGROUNDED]`. If either holds, Bund2 refuses a working configuration where SMYSL's commands proceed. To be answered by M15's run against a hosted provider, or by reading each provider's API reference; if it holds, the check is narrowed to `ollama`. | RFC-0014 §P6 |
| Q59 | ~~**Which record kinds does a SMYSL model step stage, and which does a dossier hold?**~~ **Answered 2026-11-06 by RFC-0014 revision 23**, from the source: `Staged::records` gives `SchemaDecl`, `Unit`, `LabelBinding`, `Relation`, its proposals (empty from `prepare_under`) and `Attestation` (`smysl-ingest/src/stage.rs:89-111,268`); a dossier's records are its question `Unit`, its saved queries' units and `Relation`s, a `Thread` and a `View` (`smysl-query/src/dossier/mod.rs:929-930,991,1147-1148`), with `ask` adding the `x.query/v1` declaration (`smysl:src/main.rs:6668-6674`). M11's spike confirms it. *As raised:* RFC-0014's Phase 2 (revision 22) has `smysl.commit` admit only the kinds a step makes, and an answer's staged records begin with the dossier's, which SMYSL's `ask` appends before answering (`smysl:src/main.rs:6668-6681`, commit 4f5ecb9). Neither list is established. To be answered by M11's spike, from `Staged::records` (`smysl-ingest/src/stage.rs:89`) and a fixture dossier, before M12. | RFC-0014 §P4 |
| Q58 | ~~**Does a SMYSL library that binds labels draw closure diagnostics from `smysl.check`?**~~ **Answered 2026-11-02 by RFC-0014 revision 6**: no. `SMY-E020` resolves a label only through the map the caller gives (`smysl-check/src/passes/closure.rs:46-80`, commit 4f5ecb9), and `CheckOptions::default()` gives none, so a library's label references go unchecked. Checking them would be an amendment to D244 R19. *As raised:* `CheckOptions::default()` passes no labels, and SMYSL says "Labels have no wire record, so only a caller that parsed the surface text has them" (`smysl-check/src/lib.rs:176-178`, commit 4f5ecb9), yet a store holds `Record::LabelBinding` (`smysl-graph/src/store/mod.rs:932`). If a body naming a unit by label is reported, "clean" depends on passing the library's bindings through `with_labels`, an amendment to D244 R19. Bund2's own exports put no label in a body. | RFC-0014 §S4 |
| Q57 | **Can a writer append to a SMYSL library between its open and its locks?** *Note 2026-11-03, revision 9:* six commands, not five. `measure` has no `--save` and appends unless given `--dry-run` (`smysl:src/main.rs:1163-1167,7536-7539`), and `ingest --text` also appends without locks (`smysl-ingest/src/text/run.rs:546,635`). D245 R22's list is amended. *Note 2026-11-02, revision 8:* **re-opened.** Revision 6's premise, that every SMYSL writer takes the library lock first, is false: `q --save`, `ask --save`, `measure --save`, `assess` and `same-as` call `append_records` without `acquire_all` (`smysl:src/main.rs:6324,6702,7579,8094,14019,14162`, commit 4f5ecb9). They can append at any moment, and a writer that opens while one is part way through a record reads it as a torn tail (`smysl-text/src/shards.rs:236-251`) and cuts it off at its next append (`:376-379`). Against writers that lock, RFC-0014's re-open and restart answer this question; against those five, nothing Bund2 does answers it. Asked upstream as U9; whether Phase 1 waits is D245 R22. *Note 2026-11-02, revision 6:* narrowed. Bund2 re-opens the library under the locks and restarts if a shard appeared (RFC-0014 §S9). Every SMYSL writer takes the library lock first (`smysl-text/src/lock.rs:30`), so what remains is a writer that does not. *As raised:* SMYSL's own commands open the library, read its shard names, then take the locks (`smysl:src/main.rs:8618-8628`, commit 4f5ecb9), and RFC-0014 §S9 follows them. A shard that appears in that window may be written without its lock. This is SMYSL's to answer (U2, U3). | RFC-0014 §S9 |
| Q56 | **What does a SMYSL dossier lose without stemming, and which template sets does a build carry?** Rule 26 finds the other forms of a topic's words by stem (`smysl-query/src/dossier/mod.rs:318-319`), and RFC-0014's Phase 1 does not enable `stem`. A template set the build does not carry is `SMY-E477` (`:118-119`). | RFC-0014 §S5 |
| Q55 | ~~**Can every SMYSL value RFC-0014's words need be built from outside SMYSL's crates at 4f5ecb9?**~~ **Answered 2026-11-02 by reading: yes.** Each has a public constructor: `Env::new` (`smysl-query/src/plan.rs:70`), `LibraryScope::new` (`smysl-text/src/scope.rs:122`), `AskOptions::new` (`smysl-query/src/dossier/mod.rs:133`), `Recipe::new` (`smysl-measure/src/recipe.rs:193`), `measure::Input::new` (`smysl-measure/src/lib.rs:146`), and those revision 5 named. Whether they compose is M1's first step, a spike; U2 keeps the answer true across revisions. *As raised:* *Note 2026-11-02, revision 5:* the attestation and the text spec are settled: `Attestation::new` and `Hlc::new` are public (`smysl-core/src/types/provenance.rs:33,269`), and so are `AddSpec`'s fields (`smysl-text/src/library.rs:86-116`). *As raised:* That means an `Env` over a library's scope, `AskOptions` and its templates, a measure's base `Recipe`, a `measure::Input` with its corpus, and an `Attestation` with an `Hlc`. Several of these types are `#[non_exhaustive]`, so the answer turns on public constructors. It is answered by a spike before M1, or by U2 bringing them under SMYSL's contract. | RFC-0014 §A, §S11 |
| Q54 | **How long does a SMYSL library take to open at the sizes a Bund program holds?** *Note 2026-11-03, revisions 12 and 13:* a write opens the library twice (RFC-0014 §S9); over a library with a torn tail, D245 R25's snapshot also reads every log a third time, to find which is torn. The measurement should include a torn library. *Note 2026-11-02, revisions 2 and 3:* Phase 1 has no cache (D244 R4 A). This measurement decides whether an amendment adds one, not how a cache is built. *As raised:* RFC-0014 §S3 reopens per call with a stamp-checked cache; SMYSL reports 1.5 ms for opening a view at 155k units (`smysl:README.md:57`, commit 4f5ecb9), which is the view and not necessarily `Library::open`. Measure before the cache is built. | RFC-0014 §S3 |
| Q53 | ~~**What does SMYSL's `dossier::ask` write to the store?**~~ **Answered 2026-11-02 by RFC-0014 revision 2**: nothing. It returns the `records` that would save the dossier (`smysl-query/src/dossier/mod.rs:325-326`), and `measure::run` writes nothing either (`smysl-measure/src/lib.rs:239-248`); whether Bund2 saves them is D244 R17. *As raised:* Its result names a question uid and its slots are saved as a `dossier` thread and a view (`smysl-query/src/lib.rs:10-12`, commit 4f5ecb9), so `smysl.dossier` is a write; which records it appends was not read for RFC-0014. | RFC-0014 §S5 |
| Q52 | ~~**[UNGROUNDED] Does `blake3` with `pure` and no default features invoke a C compiler at build time?**~~ **Answered 2026-11-02: no.** `blake3` 1.8.5's build script compiles no C under `pure` on any target, and on x86 it treats a failing compiler probe as "no compiler" (its `build.rs:161-194,346-371`). The eight Phase 1 crates at SMYSL 4f5ecb9 built on aarch64 macOS (Rust 1.95.0) with `CC=false CXX=false`, and the tree held no `tokio`, `ureq`, `ring`, `lingua` or `redb`. x86_64 is left to RFC-0014 criterion 3's CI step. *As raised:* *Note 2026-11-02, revision 3:* the rule this question turns on is now D244 R18, the RFC's own, and not D51, which governs the default build only. The row's mention of D51 below is withdrawn. *As raised:* `cc` appears beneath it in SMYSL's lock file at 4f5ecb9. D51's rule of no C at build time turns on it. RFC-0014's criterion 3 builds with `CC` set to a failing program. | RFC-0014 §S1 |
| Q51 | **[UNGROUNDED] Is a SMYSL append that fails or panics part way through left out of the log whole?** *Note 2026-11-03, revision 10:* "torn" means a truncated tail only; any other undecodable tail fails the open (`smysl-core/src/cbor/envelope.rs:2015-2028`). D245 R25's snapshot now compares each torn log's tail byte for byte, and the `LIBRARY` marker, which a failed layout-1 write may have rewritten. *Note 2026-11-03, revision 9:* the failing shard may also hold whole records of its batch: a short write, or a write whose `sync_data` failed, leaves them in the file while the in-memory length and the stamp are unchanged (`smysl-text/src/shards.rs:380-384`). D245 R25 is amended to compare the logs' lengths on disk, so such a write keeps the locks, and the operator still finds the library locked. *Note 2026-11-02, revision 8:* narrowed. Shards written before the failure keep their records; the failing shard may hold a torn tail, which reading tolerates (`smysl-text/src/shards.rs:236-251`) and the next append cuts (`:376-379`), so after `bund2 smysl-unlock` the next write silently discards that partial record. What stays open is whether a batch written to some shards and not others leaves a library SMYSL's own checks object to. *Note 2026-11-02, revision 5:* a panic no longer drops the locks. Bund2 leaves SMYSL's lock in place (D244 R20), so a half-written library refuses writes until an operator breaks the lock, and this question asks what that operator finds. *Note 2026-11-02, revision 4:* `append_records` appends to each shard's log in turn, with an `expect` inside the loop, before it updates the in-memory store (`smysl-text/src/library.rs:1364-1379`). A failure part-way leaves some shards written and others not, which is the case this question asks about. *Note 2026-11-02, revision 3:* the remedy this row names below, R5 B as a batch word, no longer exists; R5 B is now single-record words. If the remaining case can leave a library half-written, the remedy is a repair step, as an amendment. *Narrowed 2026-11-02 by RFC-0014 revision 2:* a truncated tail is tolerated by `from_cbor_seq` (`smysl-graph/src/lock.rs:20-22`), and a panic unwinds through `catch_panic`, dropping the locks. What remains is a write interrupted between its records, such as a text's objects without its manifest. *As raised:* D49 turns a panic into `Error::internal`, but cannot say what is on disk after it. If a library can be left half-written, RFC-0014's R5 B, a batch word, or a repair step is needed. | RFC-0014 §S8 |
| Q50 | ~~**[UNGROUNDED] May two writers append to one SMYSL log store at once, in one process or two?**~~ *Note 2026-11-02, revision 8:* the answer's mechanism is corrected. A lock is a staged file hard-linked into place, not a `create_new` file (`smysl-graph/src/lock.rs:150-158`, commit 4f5ecb9), so a filesystem without hard links fails every write with an I/O error; and five SMYSL commands append without the lock at all (Q57; six, by revision 9's note there). **Answered 2026-11-02 by RFC-0014 revision 2**: a library *is* locked by SMYSL (`smysl-text/src/lock.rs:24-43`, a `create_new` file failing with `SMY-E445`), which the first draft missed; Phase 1 writes only libraries, under those locks, and serialises writers in one process (D244 R13). A bare store takes no lock, asked upstream as U3. *As raised:* No lock on the log store's files was found at commit 4f5ecb9; the redb store, which RFC-0014 does not use, has one. RFC-0014 §S9 serialises appends within a process; between processes nothing is promised. Asked upstream as U3. | RFC-0014 §S9 |
| Q49 | ~~**Should a bridge body inherit its lambda's source positions?**~~ **Answered 2026-11-01 by D241**, below. RFC-0013 §S5 substitutes a goal's bindings into λ and runs the result, which has no positions, so an error inside it (E24) names the goal rather than a line. Inheriting them means carrying positions through the substitution. *Note, 2026-11-01:* **answered.** The owner ruled option (b): the substituted body, and each lambda inside it, takes λ's places through `Vm::scoped_call_from`, since substitution replaces item for item | RFC-0013 §S5, §S14 |
| Q48 | ~~**Should the debugger name the goal being solved, and should the profiler report time per predicate?**~~ **Answered 2026-11-01 by D240**, below. RFC-0013 §S14: a stop inside a bridge shows the bridge's frame only, and the profiler sees the solving words, the `query` runner and bridge bodies, but not predicates. *Note, 2026-11-01:* **answered.** The owner ruled (b) and (d): a bridge's frame reads `run by a bridge solving <goal>`, and a profile counts calls and clause retries per predicate rather than timing it | RFC-0013 §S14 |
| Q47 | ~~**Should `kb.word` put the arity in the word's name?**~~ **Answered 2026-11-01 by D239**, below. RFC-0013 §S10 registers one word per functor name, so `p/1` and `p/2` both register `p` and the second replaces the first. *Note, 2026-11-01:* **answered.** The owner ruled (c): the name stays `p`, and `kb.word` warns when it replaces a `kb.word` of another arity | RFC-0013 §S10 |
| Q46 | ~~**A compiled-form cache keyed on the KB's payload.**~~ **Answered 2026-11-01 by D242.** RFC-0013 §S2: since a KB is a value, such a cache could never go stale (D5, D35); none is proposed until a measurement asks for one. *Note, 2026-11-01:* the owner ruled "measure first"; **measured** (`docs/measurements/kb-compile-2026-11-01.md`). An activation costs 0.79 µs whatever the KB holds, but each predicate it calls is compiled anew, about 100 ns a clause: a one-inference query of a predicate of 1,000 clauses takes 95.6 µs, against 1.2 µs for one clause, and 1.0 ms at 10,000. A cache would pay where a program asks many small queries of a large predicate; how templates would be shared between activations, which now each hold their own, is the open design question. *Note, 2026-11-01:* **answered.** The owner ruled "(d), starting with (c)": no cache yet; a clause is compiled when a call first tries it, and the index's keys are read off the stored clauses. The query of 10,000 clauses fell from 1.0 ms to 168 µs keyed and 78 µs unkeyed; a cache stays a later step for a measurement to ask for | RFC-0013 §S2 |
| Q45 | ~~**Answers lose the aliasing between unbound variables.**~~ **Answered 2026-11-01 by D238**, below. RFC-0013 §S1: two unbound variables bound to each other read back as two NODATAs, so an answer cannot say they are the same. *Note, 2026-11-01:* **answered.** The owner ruled (c): such an answer gains `_aliases`, a LIST of `[ = X Y ]` goals that re-posted restore the aliasing | RFC-0013 §S1 |
| Q44 | ~~**[UNGROUNDED] RFC-0013's quotations and worked examples.**~~ **Answered 2026-11-01**, below. The two Triska quotations in its Motivation were read through a fetch tool that summarises pages, so their wording is unchecked; and no worked example has been run, since none of the `kb.` words exists yet. *2026-10-28, revision 6:* the operand orders the examples rely on (`var`, `set`, `get`, `format`, `graph!`, `graph.reachable`, `input`) were re-read against Bund2 and hold; what is open is the run itself. Grounding means reading both pages directly, and running the examples once Phase 1 is built (criterion 25). *Note, 2026-10-31:* **the examples half is answered.** RFC-0013 M13 (`f1d205a`) runs all seven worked examples unattended in `bund_examples/logic_demo/demo.bund`, as written, and `crates/bund2-cli/tests/logic_demo.rs` compares the run with `expected.txt`, whose every line is the answer its example's comment gives. What stays open is the two quotations. *Note, 2026-11-01:* **answered.** Both pages were read directly as raw HTML (fetched with `curl`, not a summarising tool). "Adding a constraint can at most *reduce* the set of solutions" is exact (metalevel.at/prolog/purity). The expert-systems page reads "Separating the knowledge base from the way it is interpreted **has** allowed us to add features while leaving the inference rules unchanged"; the RFC lacked "has", and is corrected with a dated note. Neither claim the quotations support changes | RFC-0013, Motivation and Worked examples |
| Q43 | **Three claims in RFC-0005 about things outside Bund2's own crates carry no citation.** Each is marked `[UNGROUNDED]` where it stands, by a note of 2026-10-11. (1) *Current behaviour*: "the reference has no second tier and no compiled code of any kind" — a negative over six repositories; grounding it means a search of each `reference/` tree for a code generator or a second execution path, recorded with what was searched. (2) §S10: "Cranelift is pure Rust and needs no `cc`" — grounding it means reading the build scripts of the crates the `jit` feature pulls in, at the pinned versions, for one that invokes a C compiler; D10's second half rests on it. (3) Criterion 24: "today only opaque words make such calls", of natives that `bund2-stdlib` calls directly from `oop.rs` and `conditional.rs` past `Interp::call_native` — grounding it is a scan like criterion 25's. Five other bare claims the same review listed were grounded in place the same day and are not part of this question. *Note, 2026-10-16:* **all three grounded in place**, each by a dated note under its marker in RFC-0005. (1) by a recorded search of the six trees — one hit, `compile_to_binary` in `reference/bund_language_parser/src/compile.rs:23-30`, which serialises a parse and generates nothing; no code generator in any of the six `[dependencies]` tables. (2) by `cargo tree` diffed with and without the feature — twenty-eight crates added, five with a `build.rs`, each read, none invoking a C compiler, and `-i cc` empty over the whole tree. (3) by a scan of `bund2-stdlib`'s shipped source for natives called as Rust functions and conditional runners run directly: three calls in `#`/`#.` and `display`, all three words `opaque`. The claims stand as grounded, the markers stay as the record of when they were not | RFC-0005's twenty-fourth review, 2026-10-11 |
| Q42 | **What is the `aot` cargo feature, and the word "AOT", after D83?** D83 withdrew `--emit=native`, so there is no cranelift-object build. The feature survives and now only compiles RFC-0006 criterion 7's relocation test (`crates/bund2-jit/src/lower.rs`, `cfg(all(test, feature = "aot"))`). Measured 2026-10-08: a bundle built from `bund2 --features aot` inspects as `features: aot` and contains no Cranelift string, so a holder is told the artefact carries something it does not. CLAUDE.md's terminology still reads "AOT = the cranelift-object build" and its health metric speaks of "the JIT and AOT milestones"; RFC-0006's title is "Ahead-of-time output". **Options:** (1) rename the feature to what it does and leave the terminology as history; (2) keep the name and have `features_built_in` not record it; (3) leave all of it and say so in CLAUDE.md. Nothing is blocked. Raised by RFC-0006's sixth review and measured by its seventh. *Note, 2026-10-09 (the eleventh review, S1):* "only compiles … the relocation test" holds with `jit` on as well. The tests are gated on `aot` inside a module gated on `jit`, so `--features aot` alone compiles no tests at all; they run under `--features jit,aot`. *Note, 2026-10-10:* **answered by D134**: option 1, the feature is `relocation-test` and a bundle does not record it. CLAUDE.md is unchanged and D134 proposes its wording *(2026-10-27: CLAUDE.md's last two mentions edited on the owner's "B", D134's note of that date.)* | RFC-0006, D83 |
| Q41 | **Second half closed, 2026-10-07:** a breakpoint on a native now stops before it runs, and one on an alias where the alias is called (RFC-0008, "A breakpoint on a native, and on an alias"). What follows is the answer as first recorded. **Answered by building, 2026-10-07 — recorded in D113's dated note.** A line may be typed at all four sites once the stopped native's tail request is set aside for the line (`evaluate_typed`); without that a failing word in the line dropped the body the native had filed. And a breakpoint on a native never fires: `break input` is armed and not reached. *As raised:* **Is evaluating a typed line sound at every safepoint site, and does a breakpoint on a native stop before it runs?** `safepoint_for` is reached from the top-level stream, `run_to`'s loop head, the frame push (breakpoint) and the two value pushes (watch) in `crates/bund2-interp/src/lib.rs`. The first three read as safe for a nested `Interp::apply`; the watch sites are inside a native that has pulled its operands and not yet pushed its result, and no call-by-call reading has been done. Separately, §D3 breaks "when a frame for that symbol is pushed" and a native pushes no frame, so `"input" debug.break` may never fire. Both are marked `[UNGROUNDED]` in the amendment; criteria W3 and W5 are the checks | RFC-0008 amendment 2026-10-07, §W2 and §W4; D113 |
| Q26 | ~~Is `with_tag`'s `identity()` call a materialisation point?~~ **Answered, and the answer was already in RFC-0001.** Its section "One policy for the `Rc` and the identity slot (D13)" requires that *a CoW split materialises the identity before it copies*, and names `set_tag` on push as exactly the case that fires it — without it the two halves mint independently and `A == A.clone()` silently becomes false. So the call at `crates/bund2-value/src/lib.rs` is policy, not oversight. What is over-applied is that it is **unconditional**: a uniquely-owned value has no second half to diverge from and needs no mint. Folded into RFC-0001's Q25 amendment, option 1 | RFC-0001, amendment |
| Q27 | Which target profile is Bund2 optimising for — REPL or long-running batch? `00-jit-feasibility.md` §3.2a's code-memory constraint "bites hard" on the former and "barely at all" on the latter, and RFC-0005 §S7's caps are chosen for the former. Raised as the study's own open question 7 and still unanswered. *Note, 2026-10-27:* **answered by D221** — option A: the caps are set by measurement (D74's threshold; a function cap nothing has reached), and `--stats` now reports the tier's code bytes and the cap's being reached | RFC-0005 §S7 |
| Q39 | **RESOLVED as D68, 2026-09-14 — option (a), `produces == 0`.** Two corrections to the filing below, both of which narrow it. The model stated here is too strong: promoted values need not be a *suffix* of the abstract stack, only in *order* relative to what the real stack holds — so `1 2 3 f` may push `3` alone while `1` and `2` stay in registers. What breaks is the **final sync**, because pushing only appends, so promoted values must be the top of the abstract stack when synced and a producing callee leaves its result above them permanently. And the cost is smaller than "most of `PROMOTABLE.txt`'s arithmetic": **56 of its 222 natives survive**, and they are the mid-run effectful words — `println`, `drop`, `return`, `to_stack`, `register`, `alias`, the `.`-suffixed workbench family. The arithmetic the rule excludes is what *inlining* takes, where there is no call to cross. D68 records the rejected options and why criterion 10's measurement (chaining bought nothing) argues for the cheapest one. Original filing follows. **Promotion across a call is unsound for a callee that produces output, and §S5 does not say so.** §S5 keeps "the values below the callee's arity" in registers across a call. With the model promotion actually has — the abstract stack is *the real stack* followed by *the promoted values*, which are the topmost — that holds only when the callee's `produces` is **0**. Take `1 2 3 f` with `f` at `eff(1, 1)`: `3` is pushed, `f` consumes it and leaves `r`, so the real stack is `[…deep…, r]`, and syncing `1` and `2` afterwards gives `[…deep…, r, 1, 2]` where the order must be `[…deep…, 1, 2, r]`. Wrong silently, and no guard catches it — the same shape as the excess-sync case one level up. **Every worked example in the RFC sits on the safe side by accident**: D46's is `1 2 3 f` with `f` inferring as `(1, 0)`, and §S5's `1 2 "s" to_stack +` uses `to_stack` at `eff(1, 0)`. Under today's int-only register file the options are (a) promote across a call only when `produces == 0`, which excludes most of `PROMOTABLE.txt`'s arithmetic since those are `(2, 1)`; (b) pull the callee's outputs back into registers after the call, impossible while a register holds an `i64` and a produced value may be any type; or (c) widen the register file to hold a `BundValue`, which is a different feature. **Not blocking the resume index**: chaining across *inlined sites* needs no rule here, because a failing guard leaves the fast path for the residual rather than merging a divergent model. Raised while building D66's successor, 2026-09-14 | RFC-0005 §S5 |
| Q28 | Does `s390x` matter? RFC-0005 §S8 degrades tail calls there because `CallConv::Tail` historically lacked s390x support. **Lower stakes than first recorded**: §S8 now claims tail calls only for the last word of a body, not for threaded code, so losing them on one target costs a frame per call and nothing structural. Still worth answering, because an untested degradation path is one nobody has run | RFC-0005 §S8 |
| Q29 | **Resolved as D41 and implemented.** The tag moved into the value's existing padding as an interned `StackSym`: `value/push_pull/balanced` went **126.9 -> 96.7 -> 52.0 -> 10.1 ns** across options 1, 2 and A, `BundValue` still measures **16 bytes**, and conformance held at 73/86 throughout. RFC-0005 SS1's 20 ns gate is met for the first time, and the value layer is now ~10 ns of a ~25 ns word, so dispatch is the dominant term. **Corrected 2026-09-10:** that closing clause is withdrawn. These benchmarks cannot separate dispatch from the work a word does once dispatched, so whether dispatch dominates is RFC-0005 criterion 10's experiment, not a result (RFC-0005 §S1, and D41's own correction). 10.1 ns is D41's run; RFC-0005 quotes 9.8 ns from another | D41 |
| Q30 | ~~Should a citation into `crates/` be a hard failure?~~ **Answered, and the question was the wrong one.** Not "harden the proximity check" but **stop citing line numbers into live code**: `reference/` is pinned by SHA and cannot move, `crates/` and `xtask/` decay on every edit *above* the cited line, and the observed window is hours — two `with_tag` citations went stale the same afternoon they were repaired, because 21 lines were added to the file's header. `cite` now **refuses** a `path:line` into `crates/` or `xtask/` outside a fenced block, and instead checks that a backticked symbol on the line appears in the file — a check with no false-positive mode, so it is hard where proximity could only be advisory. **84 citations converted across 28 files**; the advisory list is now `reference/`-only. A fenced exact-match block may still carry a line, because that check fails loudly when the line moves | F79 |
| Q31 | ~~The pinned Cranelift cannot build under the pinned toolchain~~ **Answered: raise the toolchain.** `rust-toolchain.toml` now pins **1.95.0**; workspace builds, 276 tests pass, clippy clean, conformance unchanged at 73/86, and `--features jit`/`aot` build in all four crates. Raising was the only option of the three that keeps Tier 1 the same build as Tier 0. See F80. **Corrected 2026-09-10 (RFC-0005's fifth review, S9):** the features are declared in **five** crates, not four — `bund2-jit`, `bund2-runtime`, the umbrella `bund2`, `bund2-cli` and `bund2-bench` (which gained `aot` after this row was written). Conformance is now **79/86, ceiling 79/86**, and reads the same with `cargo xtask conform --features jit`, which since the fourth review builds the binary it measures and says so | F80 |
| Q32 | **Answered 2026-09-10 by the owner: A — the cache holds a `Weak`; D35 amended.** *As raised:* **D35's rationale for a strong reference does not hold as written.** It cites address reuse — "a stale entry becomes a false hit" — but RFC-0005 §S7 establishes that a `Weak` prevents reuse too, since an `Rc`'s allocation is freed only when strong *and* weak counts reach zero. So the strong reference is not buying address safety. It may be buying something real — a demoted entry needs the body to fall back to — but that depends on whether a body can be live for the cache and dead for everything else, which is RFC-0003's territory. **The conclusion is not challenged**; D35 stays RESOLVED and the cache holds a strong reference. The reason should be re-derived, because the pinning cost it implies (≤1024 bodies) is charged against it | RFC-0005 §S7 |
| Q33 | **Answered: option A, and the prototype inverted its emphasis.** The apparent trap was two misreadings, recorded in D9's amendment: the forbidden direction is `stdlib → jit` (`jit → stdlib` is permitted), and D9's subject is the *stable ABI*, not where Bund2's own lowerings live. Binding constraint: **no Cranelift type in `bund2-stdlib` or `bund2-api`** — which BundIR satisfies. **Two fragments were then prototyped and measured** (`crates/bund2-bench/benches/fragment.rs`): per operation, `Int + Int` 59.5 → 15.5 → 6.1 ns and `dup drop` 86.0 → 15.9 → 5.9 ns for tier0 → inlined → promoted. So **inlining alone is 3.8–5.4× and applies everywhere**, while **promotion adds only 2.6–2.7× and only inside a region free of opaque sites** — of which the corpus has 61. Every risky part of the design (Q34, criteria 9 and 12, §S5's stop rule) belongs to promotion, the smaller multiplier. The work is therefore **staged: inlining first, promotion second and only if criterion 10 earns it**. Worth building: yes, on the inlining half. **Corrected 2026-09-10 (RFC-0005's fifth review, B2):** the figures above measured a shape no fragment can express — the literal was folded into the arm as a constant, and the guard was skipped. Re-measured with the literal pushed and pulled and the guard asked (`crates/bund2-bench/benches/fragment.rs`, the `lowered` column), per operation: `Int + Int` 59.2 → 29.2 → 6.7 ns and `dup drop` 88.8 → 29.7 → 6.9 ns for tier0 → lowered → promoted. **Inlining alone is at most 2.0–3.0×; promotion adds 4.3–4.4× on top.** The emphasis this row records is reversed: promotion is the prize and inlining its prerequisite, and on arithmetic inlining alone sits at RFC-0005 criterion 10's 2× threshold before any compiled-code overhead. "Every risky part belongs to promotion" is also withdrawn: inlining carries the redefinition risk, closed by §S6's meaning guard. Figures live in RFC-0005 §S6 | RFC-0005 §S6, D9 |
| Q34 | **Answered 2026-09-11 by the owner: derive the set by audit (option 2) — recorded as D55.** *As raised:* **What identifies a word that reads the stack beyond its arity?** `debug.display_stack` declares `eff(0, 0)` and calls `vm.snapshot()`, reading everything; it runs in the golden capture epilogue. More broadly most natives guard on `vm.depth()`, which promotion makes short, so a correctly-declared `Fixed(2, 1)` word can still answer `Stack is too shallow` where Tier 0 answers normally. `StackEffect` records what a word *consumes*, not what it *observes*, and nothing else records it either. Neither `Opaque` nor RFC-0005 criterion 13 covers it. **Extended 2026-09-10 (RFC-0005's sixth review, B2):** words that reach *another* stack by name have the same shape when the name is the current stack's — `swap_in`, `rotate_stack_left` and `rotate_stack_right` (`eff(1, 0)`, `crates/bund2-stdlib/src/stack.rs`) read or reorder values promotion may be holding. Words that *switch* the current stack are a different case, handled by RFC-0005 §S5's current-stack epoch rather than by this set. **Also 2026-09-10:** while the reporter wants stacks, every native that calls `Vm::report` reads the whole stack through `Interp::report`'s snapshot — the same shape again. RFC-0005 §S5 handles that case structurally, by keeping nothing promoted across a call in that mode. **Narrowed the same day by D45:** the reporter now says per severity whether it wants a snapshot, and the CLI's `TextReporter` wants one only for a fatal report, which is made after evaluation returns. So in the default configuration a mid-body warning or notice reads no stack, and the case arises only under a reporter that wants mid-body snapshots | RFC-0005 §S5, §S6, criterion 14 |
| Q35 | **Answered 2026-09-10 by the owner: A — `q` is kept but not averaged.** D32 is amended to match; Bund2's `math.rs` already agreed, so no arithmetic changes. *As raised:* **D32 (RESOLVED) says arithmetic averages `q`; the reference's words do not, and nothing above `rust_dynamic` can.** D32 states "Arithmetic averages it: `q(a ⊕ b) = (q(a) + q(b)) / 2`, matching `calc_q`", grounded on `calc_q` "reached from `impl Add` at `reference/rust_dynamic/src/math.rs:416-420`". Followed one level further, neither half holds for the language: (1) `calc_q` (`reference/rust_dynamic/src/q.rs:4-7`) has **no caller anywhere in `rust_dynamic`**; (2) `impl Add for Value` (`reference/rust_dynamic/src/math.rs:413-424`) averages through `set_q`, not `calc_q`, and is a Rust operator overload that no word uses — `+` is `stdlib_add_inline` → `stdlib_math_op_inline` (`reference/rust_multistackvm/src/stdlib/math/add.rs:6-8`), and `math_op` calls `Value::numeric_op` **directly** and pushes its result (`reference/rust_multistackvm/src/stdlib/math/math_op.rs:7-19`); (3) **no file in `reference/rust_multistackvm/src` or `reference/Bund/src` calls `set_q` or `calc_q` at all**, so no Bund word can set `q`, and none can average it. The only reachable non-100.0 `q` is `Value::none`'s 0.0, and NONE is not numeric: `"null" json json.to_value 42 +` fails in the oracle rather than producing 50.0. Bund2's `crates/bund2-stdlib/src/math.rs` header already says `q` is not averaged, so **shipped code contradicts a RESOLVED decision** and no register said so until this row. Also repeating D32's premise: `tests/probes/q-observable.bund`'s header comment ("every arithmetic operation averages it"). **Options:** (A) amend D32 — the reference propagates nothing; Bund2 preserves the *field* and the fixpoint and averages nothing, which is what ships today and what every golden shows; the fuzzy-math feature D32 reserves `q` for would be new behaviour, designed when it is built. (B) keep D32's propagation as an **approved deviation** — Bund2 averages where the reference does not. Today unobservable, since no numeric value with `q` ≠ 100.0 can be constructed, but it would become observable the moment one can, and it would make every arithmetic fragment carry the average. (C) leave D32 as written and record the contradiction only. **Recommendation: A**, because it is the one where Bund2, the reference and the goldens already agree. Found by RFC-0005's fifth review (`docs/rfc/reviews/RFC-0005-review-2026-09-10.md` S1); verified against the pinned source and the oracle 2026-09-10. | D32, RFC-0005 §S6 and criterion 16, `crates/bund2-stdlib/src/math.rs`, `crates/bund2-stdlib/src/fragments.rs` |
| Q36 | **Answered 2026-09-10 by the owner: A — recorded as D42.** *As raised:* **How does a body's `Rc` reach the point where it starts running?** RFC-0005's cache (§S3, D35) and counter (§S7) key on the body's `Rc`, and Bund2 discards it before any body runs: `Vm::eval_body` takes `&[BundValue]` and `Vm::tail_call` takes `Vec<BundValue>` (`crates/bund2-api/src/lib.rs`), `Interp::eval_body` copies the slice into a `Frame` whose `body` is a `Vec<BundValue>`, and `times_base` copies the body out of the lambda once per call (`crates/bund2-stdlib/src/seq.rs`). Eighteen stdlib call sites use the two methods; only `dispatch`'s named-lambda arm ever holds the `Rc`, one line before `.to_vec()`. The reference's `times` passes `lambda_val.clone()` to `lambda_eval` on each iteration (`reference/rust_multistackvm/src/stdlib/logic/times_fun.rs:20`). **Options:** (A) replace `eval_body(&[BundValue])` and `tail_call(Vec<BundValue>)` with methods taking the LAMBDA value itself — say `eval_lambda(&BundValue)` and `tail_lambda(BundValue)` — and make RFC-0003's `Frame` hold that value (an `Rc` clone) and an index, not a copied `Vec`; amends RFC-0002 (the `Vm` trait) and RFC-0003 (the frame), and removes a body copy per call as a side effect. (B) keep both signatures and add keyed variants beside them, migrating callers over time — two ways to run a body, and the unkeyed one silently never reaches the tier. (C) key the cache on content instead — D35's deferred "strict upgrade"; reopens a RESOLVED decision and still needs the body at entry. **Recommendation: A.** Found by RFC-0005's sixth review (B1); verified against the code 2026-09-10 | RFC-0002, RFC-0003, RFC-0005 §S3 §S5 §S7 criterion 20, D35 |
| Q37 | **Answered 2026-09-10 by the owner: A and A — recorded as D43, implemented when RFC-0005 reaches Proposed.** *As raised:* **Two additions to `bund2-api` that RFC-0005 §S6's guards need.** (1) A **registration id** on `Native`, assigned by `Registry::register_native`, so the JIT can confirm a slot holds `bund2-stdlib`'s own registration before inlining its fragment: a name cannot show that, and Rust makes no promise about function addresses (`std::ptr::fn_addr_eq`). Ids are per `Registry`, and F32's replay gives a re-registration a fresh one, so the fragment table is built at registration time. (2) **Stable per-name generation cells**: `Registry` keeps slots in a `Vec<Slot>` that `slot_mut` grows with `resize_with`, so no pointer to a generation survives a later `register`; the meaning guard needs a cell at a stable address, mirrored by `touch()`, allocated in chunks that never move, and handed out by a `Registry` accessor. Both are additions and neither changes behaviour, but both are `bund2-api`'s public surface — RFC-0002, Accepted. **Recommendation:** accept both as one RFC-0002 amendment when RFC-0005 reaches Proposed; no code before then. Found by RFC-0005's sixth review (S2, §7.6) | RFC-0002, RFC-0005 §S6 |
| Q40 | **RESOLVED by measurement, 2026-09-30 — it runs but never validates, so the payload moved inside the image (RFC-0006 §B1).** Measured on macOS arm64 against `bund2`'s own ad-hoc linker signature: 34 bytes and 5 MB appended both run; `codesign -v` reports "main executable failed strict validation"; `codesign -f -s -` does **not** repair it, while the same re-sign on an unmodified copy validates — so trailing data outside the Mach-O image is the cause, not modification. Quarantine kills an ad-hoc-signed binary either way (control `rc=137`), so notarisation is orthogonal — but it needs a valid signature, which appending precludes. Untested: a Developer-ID notarised binary (no identity here), and ELF/PE. **Corrected the same day by building it:** the in-place form is *worse* than appending unsigned — the signature covers the bytes written, so the artefact is **killed with SIGKILL**, exit 137 with no output, until `codesign -f -s -` is run, after which it both runs and validates. So `bund2 build` re-signs on macOS, and whether that spends D10 is a new open question. | **Does appending bytes to a code-signed executable leave it runnable?** RFC-0006 §B1 builds a bundle by copying a prebuilt runtime for the target and appending the payload plus a trailer, which invokes no compiler and is what keeps D10's toolchain-free half. The construction assumes the result still runs on every target `bund2 build` ships a runtime for. **`[UNGROUNDED]`** — nothing in this repository establishes it either way, for any target, and it cannot be grounded from `reference/`, which has no build output at all (D11). It matters most where signing is enforced rather than advisory. **Options:** (1) append and accept that a signed runtime must be re-signed afterwards, which puts a platform tool back in the path and so bears on D10; (2) carry the payload in a section or resource the platform's format already allows to vary; (3) a side-car file, which gives up the single-artefact property. Raised 2026-09-29 by RFC-0006's second review, **filed in error as Q39 and renumbered Q40 the same day** — Q39 was already taken by the promotion question D68 resolved, and this register is append-only, so the number moved rather than the existing row | RFC-0006 §B1, D10 |
| Q38 | **resolved by D76 — fetch at run time** | **What does `use` do in a built artefact?** In the interpreter it fetches a `file://` or `http://` URL and evaluates the text (D54, `reference/Bund/src/stdlib/functions/bund/bund_use.rs:31-33`). A built program is harder in two ways. The path can be a string built at run time (D16), so `bund2 build` cannot always know which files a program loads. And `--emit=bundle` must stay a self-contained, toolchain-free artefact (D10). **Options:** (1) **fetch at run time**, as the interpreter does: faithful and simple, but the artefact is not self-contained, and `file://` paths resolve on the machine it runs on. (2) **Embed at build time the files named by a `use` with a literal operand, and fall back to fetching** for anything else. The artefact is self-contained for the common case, and computed paths still work. An embedded file keeps its build-time contents, which RFC-0006 would have to state as the one change in meaning. (3) **Refuse `use` in a built artefact** unless a flag allows run-time fetching: strict and predictable, but a program that runs in the interpreter would fail when built. **Proposed, not adopted: (2).** Raised 2026-09-11 while implementing `use`. **Answered 2026-09-29 by D76: (1), fetch at run time.** (2) was rejected on evidence — no corpus program calls `use`, and the one probe that does builds its operand at run time, so embedding would fall back to fetching in the only place it is exercised. Embedding stays available behind a future flag, in the source-text form D76 records | RFC-0006, D10, D16, D54 |
| Q15 | `cargo xtask unblock` is specified as "for each unimplemented word, count hermetic examples it alone gates". That ranking can only see the 140 in-scope words the goldens touch, so as written it reports an empty work queue with 446 words unimplemented. What replaces it, ranking against the coverage denominator? Residue of Q5. *Note, 2026-10-21:* taken to the owner as **D201** (OPEN): with IMPLEMENTED at 516/521 and `coverage` naming the remainder, retire the command, build the ranking, or leave it. *Later the same day:* **resolved by D201, A — retired**; triaged below | Q5 |

## Triaged

Disposed of per the rule above: grounded, promoted to a decision, or folded
into one. Kept for the reasoning trail; the answer now lives where the second
column says.

| # | Disposition | Answer lives in |
|---|---|---|
| Q14 | answered by measurement — **no**, and for a sharper reason than expected | "Phase 0 baseline, re-run against Bund2" below. The corpus cannot resolve interpretation because the noise floor exceeds the signal, so RFC-0001 and RFC-0005 criteria go to `benches/` (Criterion), not to `cargo xtask bench` |
| Q25 | answered and implemented | **D41.** The stack tag moved into the value's existing padding as an interned `StackSym`; `value/push_pull/balanced` went 126.9 → 9.8 ns across options 1, 2 and A, `BundValue` is still 16 bytes, conformance held at 73/86. RFC-0005 §S1's prerequisite 1 is met. Residue was Q29, also closed |
| Q1 | grounded, then promoted | D1 and D2, plus "The `id` / `stamp` layout scan" below — the corpus could not settle it, an exhaustive field scan could |
| Q2 | promoted | D16 — the world is permanently open |
| Q3 | folded into D14 | The axis question is settled: D14 resolves per word, recorded on D14's Method line. Which words are core is not a separate question — it *is* D14's remaining work |
| Q4 | grounded | The effect audit and reachability pass in `cargo xtask corpus`; approach A+D, and the section below |
| Q5 | promoted | CLAUDE.md's health metric, now two numbers, and `cargo xtask coverage`. Residue carried as Q15 |
| Q6 | promoted | D15 — console presentation deferred |
| Q7 | promoted | D15's scope boundary — `display` is in scope |
| Q8 | promoted | D20 — serialisation materialises lazy identity |
| Q9 | promoted | D21 — authored probes, oracle-captured. Residue carried as Q16 |
| Q10 | promoted | D22 — the `,` axis is not extended |
| Q11 | promoted | D24 — `.` gap-filling for operand-sourcing words only |
| Q12 | promoted | D23 — `<class> !` builds from the value, either provenance |
| Q13 | promoted | D25 — an anonymous class must name itself |
| Q17 | read; NOT normative | The guide below, and `cargo xtask guide`. It documents 99 words of 617 — a partial standard-library reference, not a language specification. It cannot be the standard for "100% preserved"; it is corroborating evidence, and the corpus plus the registry remain the oracle |
| Q20 | resolved — exact comparison | D30's amendment. "Make the contract bidirectional" has one consistent implementation: an integer and a float are equal iff they denote the same mathematical value. Truncating in both directions is non-transitive (`42 == 42.5`, `42 == 42.9`, `42.5 != 42.9`) and widening is non-transitive above 2^53 — with the float on top the receiver widens and the oracle answers true, with the int on top it truncates and answers false. Both orientations are pinned in `tests/probes/eq-asymmetry.bund`; the first version of that probe wrote only the truncating one and labelled it as the widening one. Hashing follows: an integral in-range float hashes as its `i64`, `-0.0` normalises to `0.0`, `NaN` never matches |
| Q18 | closed — `q` is a field | Reopened after being closed on a scan that never opened `q.rs`, and now closed on a **probe** instead. `"null" json json.to_value` yields `dt: 0` with **`q: 0.0`** on the oracle, through two registered in-scope words — `tests/probes/q-observable.bund`. So a program can observe `q` away from the 100.0 fixpoint, and RFC-0001 carries it as a field rather than rendering it. The lesson is recorded in F39's disposition: a reachability claim wants a probe, not a grep |
| Q19 | divided, not open | The value layer and the word layer are different questions and an earlier row conflated them. **Value layer, RFC-0001**: `Payload::ValueMap` is a `BTreeMap<BundValue, BundValue>`, so a key lookup is expressible by construction — there is nothing to decide. **Word layer, RFC-0002**: whether `?key` exposes it. D30 mirrored `set` into `get` and named only `get`, and `?key` has no `set` counterpart to mirror, so extending it is a decision the owner has not taken. Carried to RFC-0002's word set |
| Q22 | resolved — three answered, one unprobeable, one defect (2026-09-11 note: not the Q22 the RFCs cite; that is the compiled-cache question further down, "Q22 (cache)". Numbers are not reassigned.) | Of the five words that could not be probed: `stacks_left`, `<-` and `←` are **F71** — unreachable in the reference, so there is no oracle answer to capture. `drop_stack` removes the current stack and the reference names the next one with a fresh nanoid, so a capture is unreproducible by construction. `endcontext` is **F72**: its guard `stacks_stack.len() < 1` (`reference/rust_multistackvm/src/stdlib/ctx.rs:6`) can never fire, because the deque is seeded with `"main"` (`multistackvm.rs:38`) and `pop_stacks` refuses to empty it (`multistackvm_stacks_stack.rs:11-15`) — so closing a context that was never opened does not error, it **drops the current stack** and puts its top on the workbench. Bund2 keeps the guard the author wrote |
| Q21 | resolved — three Bund2 defects and one reference defect | Bund2's `move`, `move_from` and `to_current` were each a different word from the reference's. `move` moved one value where the reference **drains** the current stack (`ts_move.rs:17-31`); `move_from` took one name and moved to the current stack where the reference takes **two names** and drains between them (`stack_move.rs:65-71`); `to_current` was byte-identical to `to_stack`, which is what made the pair indistinguishable. All three now agree with the oracle, pinned by `tests/probes/named-stacks.bund`. **The reference defect is F70**: draining into a stack that does not exist yet never terminates, because creating a stack makes it current (`ts_current.rs:7` reads `stacks.back()`) and the loop then feeds itself — `1 2 3 :box move` hangs the oracle. Two method notes worth keeping: the `to_current` fix was itself wrong first, because `ts_move.rs::move_to_current` has a matching name and **no word registers it** — CLAUDE.md's "follow the call one level further", committed while investigating a divergence caused by the same habit. And `cargo xtask effects` had flagged `move_from`'s arity correctly, and `tests/golden/EFFECTS.txt` had explained it away as a probe artefact; the probe was right |
| Q16 | implemented | `golden::capture_jobs` collects `tests/probes/*.bund` alongside the corpus (`xtask/src/golden/mod.rs`); the probe goldens carry captured output, and conform's 64 is 57 suite + 7 probes. The question was recorded before the capture landed and was stale, not open |
| Q22 (cache) | answered — closed on RFC-0005's acceptance (D154, 2026-10-13) | RFC-0005 §S7: threshold 1024 (D74), the 1024-body cap |
| Q26 | answered — policy, folded into Q25's amendment | RFC-0001 "One policy for the Rc and the identity slot (D13)"; D41 |
| Q29 | resolved and implemented | **D41**, as Q25 |
| Q30 | answered — no line citations into live code | F79; `cargo xtask cite` (`xtask/src/cite/mod.rs`) |
| Q31 | answered — toolchain raised to 1.95.0 | F80; `rust-toolchain.toml` |
| Q32 | answered — A, the cache holds a `Weak` | D35 as amended |
| Q33 | answered — A; promotion is the prize, inlining its prerequisite | D9's amendment; RFC-0005 §S6 |
| Q34 | promoted | D55 — the observing set derived by audit; D45 narrows the reporter case |
| Q35 | answered — A | D32 as amended |
| Q36 | promoted and implemented | D42 — `eval_lambda`/`tail_lambda` |
| Q37 | promoted and implemented | D43, built 2026-09-12 (8fb31f4) |
| Q38 | promoted | D76 — `use` in a built artefact fetches at run time |
| Q39 | promoted | D68 — crossing only when the callee produces nothing (withdrawn from use by D75) |
| Q40 | resolved by measurement; its follow-up by D81 | RFC-0006 §B1; D81 (`codesign` permitted). Developer-ID and ELF/PE unmeasured |
| Q41 | answered by building | D113's dated notes; RFC-0008 "A breakpoint on a native, and on an alias" |
| Q42 | promoted | D134 — the feature is `relocation-test`, not recorded in a bundle |
| Q27 | promoted, 2026-10-27 | D221 — closed on measurement; `--stats` reports code bytes a body and the function cap's being reached; 717 bytes a body over the corpus, about 700 a repetition of `1 2 + drop` |
| Q43 | grounded in place, 2026-10-16 (0660a1b) | RFC-0005, the dated notes under its three [UNGROUNDED] markers |
| Q15 | promoted, and retired, 2026-10-21 | D201 — `unblock` is removed; `cargo xtask coverage`'s remainder sections name every in-scope word not implemented or not run, and why |


---

# Corpus evidence

Produced by `cargo xtask corpus`, which reads `.bund` files and Rust
registration sites and builds nothing. Re-run it to regenerate every number
below.

**This section reports evidence and resolves nothing.** The decisions it feeds
are recorded in `decisions.md`; of those it was gathered for, D1, D2, D5 and
D12 are now RESOLVED and D3 and D14 remain OPEN *(2026-10-19: both since RESOLVED — D3 as no eval-specific tier rule, D14 as method B″)*. In particular, no core word
list is proposed here: the frequency tables below are input to D14, not an
answer to it.

## Corpus and registry shape

132 programs — 120 under `reference/Bund/examples`, 12 under
`reference/Bund/tests` — totalling 3485 lines.

The reference binds names in six namespaces. Resolution order is
`reference/rust_multistackvm/src/multistackvm_apply.rs:16-60`: command, then
`$`-forced internal word, then alias, then lambda, then inline word.

| Namespace | Count | Registered by |
|---|---|---|
| inline words | 548 | `register_inline` |
| aliases | 70 | `register_alias` |
| methods | 37 | `register_method` |
| commands | 2 | `register_command` |
| classes | 14 | `register_class` |

Inline words come from three crates, not two. `i_direct` tries the VM's own
table (`reference/rust_multistackvm/src/multistackvm_inline.rs:42`) and on a
miss falls through to the stack layer's table
(`reference/rust_multistackvm/src/multistackvm_inline.rs:52`). That second
tier is `reference/rust_multistack`, and it holds the core stack words —
`take` at `reference/rust_multistack/src/stdlib/workbench.rs:81`, `drop` at
`reference/rust_multistack/src/stdlib/drop.rs:71`. A scan of only `Bund/src`
and `rust_multistackvm/src` reports both as unregistered, which is wrong.

`register_function`
(`reference/rust_multistack/src/ts_functions.rs:6`) is a seventh table that
`i_direct` never consults, so its names are not reachable as words.

## D1 — `.id` format contract

**The corpus does not exercise `.id` at all.** Zero invocations, and zero
occurrences in atom position (`:.id`). A direct `grep` over
`reference/Bund/examples` and `reference/Bund/tests` for `.id` confirms the
lexer's count.

`.id` is not an inline word. It is a *method*, registered at
`reference/Bund/src/stdlib/functions/oop/base_classes.rs:91` and installed on
the base `Object` class as a PTR attribute at
`reference/Bund/src/stdlib/functions/oop/base_classes.rs:98`. Its
implementation pushes `value.id` as a string
(`reference/Bund/src/stdlib/functions/oop/base_classes.rs:11-18`), where the
field is filled by `nanoid!()` at
`reference/rust_dynamic/src/id.rs:6`.

Consequence for D1: the corpus places **no constraint** on the format. It
neither prints an id, compares two ids, nor depends on their length or
alphabet. Whatever decides D1, it is not this evidence — see Q1.

Also unused: `id.ulid` (`reference/Bund/src/stdlib/functions/string`), which
would have been the other way a program could observe an identifier format.

**`id` is load-bearing, not a label.** The corpus cannot show this because it
never calls `.id`, but three internal readers depend on the field:

* **Equality** — for every non-scalar type, `==` *is* id comparison
  (`reference/rust_dynamic/src/eq.rs:53`; same fallback for mismatched scalar
  pairs at `:15,26,34,42`). Two structurally identical lists are unequal
  unless they share an id.
* **Ordering** — `reference/rust_dynamic/src/ord.rs:175,183,191,199` fall back
  to `self.id.cmp(&other.id)`. That arm is inconsistent with `PartialOrd` and
  currently unreachable; recorded as defect F12.
* **Hashing** — `reference/rust_dynamic/src/hash.rs:6` hashes the id and
  nothing else.

`Clone` preserves the id; `dup` mints a fresh one
(`reference/rust_dynamic/src/dup.rs:11`), as do `attr.rs:7`, `push.rs:165`,
`set.rs:16,31,43,58,76,91` and `bincode.rs:95`. Clone-equal versus dup-unequal
is the observable contract. This is what constrains D1's laziness: the cheap
token must answer equality, ordering and hashing without materialising a
string.

**`stamp` is likewise read outside `.timestamp`.** Iterating a METRICS value
materialises it into a `"ts"` field (`reference/rust_dynamic/src/iter.rs:67,82`,
`reference/rust_dynamic/src/carcdr.rs:127,203`). Neither path is
corpus-reachable — `metrics` and `sample` are unused — but both are live code,
and they mean a lazy stamp must still report *construction* time.

**And there is a third observation channel.** `Value`
derives `Serialize`/`Deserialize` and carries `id: String` and `stamp: f64` as
ordinary fields (`reference/rust_dynamic/src/value.rs:15-18`). `save.lambdas`
serialises whole Values with `to_binary`
(`reference/rust_dynamic/src/bincode.rs:8`) into a SQLite BLOB
(`reference/Bund/src/stdlib/helpers/world/lambdas.rs:81-84`), and
`load.lambdas` reads them back. Every id and stamp in a saved world is
therefore on disk, in a format a future version has to keep reading.

No corpus program exercises that path — `save.lambdas` and `load.lambdas` have
zero uses — so this is a latent contract, not an observed one. It is recorded
as Q8 because it bears on D1, D2 **and** D11 at once.

## D2 — `.timestamp` precision

**The corpus does not exercise `.timestamp` either.** Zero invocations of
`.timestamp` (`reference/Bund/src/stdlib/functions/oop/base_classes.rs:92`),
zero of `time.timestamp`
(`reference/rust_multistackvm/src/stdlib/time/timestamp.rs:36`), and zero of
`time.now`. Zero occurrences in atom position.

`.timestamp` pushes `value.stamp` as a **float**, not an integer
(`reference/Bund/src/stdlib/functions/oop/base_classes.rs:25`), and the field
is set from `timestamp_ms()` alongside the id at
`reference/rust_dynamic/src/id.rs:7`.

Consequence for D2: no program in the corpus constructs two values in sequence
and compares their stamps, so the "must two values differ" half of the
question is untouched by this evidence. See Q1.

## D3 — tier policy for `bund.eval` output

Runtime code construction is **rare but present**, and it is not confined to
`bund.eval`.

| Word | Uses | Programs | Registered |
|---|---|---|---|
| `bund.eval` | 1 | 1 | `reference/Bund/src/stdlib/functions/bund/bund_eval.rs:124` |
| `compile` | 1 | 1 | `reference/Bund/src/stdlib/functions/bund/bund_interpreter.rs:76` |
| `apply` | 1 | 1 | `reference/Bund/src/stdlib/functions/bund/bund_interpreter.rs:76` |
| `!` (alias of `execute`) | **69** | **39** | `reference/rust_multistackvm/src/stdlib/create_aliases.rs:5` |
| `bund.eval-file`, `bund.eval.`, `bund.eval-file.`, `!!` | 0 | 0 | — |
| `load.script`, `load.lambdas`, `save.lambdas` | 0 | 0 | — |
| `execute`, `execute.`, `!.` | 0 | 0 | — |

Two observations that matter more than the counts:

1. **`bund.eval` is used inside a lambda body**, at lambda depth 2 —
   `reference/Bund/examples/code_snippets/bund_shell.bund:24`. It is not a
   top-level convenience.
2. **`execute` is never spelled `execute`.** It is spelled `!`, and `!` is one
   of the five most-used words in the corpus: 69 invocations across 39 of 132
   programs, 13 of them inside a lambda body. Probing the registered name
   alone returns 0 and reads as "no dynamic dispatch", which is the opposite
   of what the corpus does.

The persistence words are entirely unexercised: `load.lambdas`, `save.lambdas`
and `load.script` have zero uses. Whatever D3 decides about them, no golden
currently covers them.

## Closed-world reachability

| Word | Uses | Programs | Registered |
|---|---|---|---|
| `register` | 35 | 20 | `reference/rust_multistackvm/src/stdlib/lambdas/registry.rs:88` |
| `unregister` | 1 | 1 | `reference/rust_multistackvm/src/stdlib/lambdas/registry.rs:89` |
| `alias` | 0 | 0 | `reference/rust_multistackvm/src/stdlib/alias.rs:72` |
| `unalias` | 0 | 0 | `reference/rust_multistackvm/src/stdlib/alias.rs:73` |

`register` is registered twice — at
`reference/rust_multistackvm/src/stdlib/classes/registry.rs:61` and at
`reference/rust_multistackvm/src/stdlib/lambdas/registry.rs:88`.
`register_inline` overwrites (`reference/rust_multistackvm/src/multistackvm_inline.rs:6`),
so the lambda registry is what runs.

The sharper evidence is not `register` but **word names built at run time**.
`reference/Bund/examples/bund_dynamic_demos/dynamic_demo_2.bund:29-34`
concatenates an integer with the string `"Function"`, converts the result to a
PTR, and calls it:

    1 convert.to_string "Function"  +
      ptr !

The same shape appears at
`reference/Bund/examples/bund_dynamic_demos/dynamic_demo_3.bund:33` and
`reference/Bund/examples/bund_dynamic_demos/dynamic_demo_4.bund:39`. `ptr` is
used 5 times across 3 programs
(`reference/rust_multistackvm/src/stdlib/artefacts.rs:136`). A callee named by
a computed string is not resolvable ahead of time.

### Q2 — the mechanism, and why it is independent of D3

`ptr` pulls a value, casts it to a string, and pushes a PTR carrying that
string as its name (`reference/rust_multistackvm/src/stdlib/artefacts.rs:80-93`;
the `apply` of a PTR falls to the push arm at
`reference/rust_multistackvm/src/multistackvm_apply.rs:88-99`). `!` is an alias
of `execute` (`reference/rust_multistackvm/src/stdlib/create_aliases.rs:5`),
which pulls that value and, for `PTR | STRING | CALL`, hands the string
straight to `vm.call(...)`
(`reference/rust_multistackvm/src/stdlib/execute.rs:26-30`) — full name
resolution, alias then lambda then inline.

Three properties follow, none of which involve `bund.eval`:

1. **The callee's name need not appear in the source.** In
   `dynamic_demo_2.bund:29-34` the string `"Function1"` is assembled from an
   integer and a literal. No scan of the program text finds it.
2. **`ptr` is not even required.** `execute` accepts a bare `STRING`
   (`reference/rust_multistackvm/src/stdlib/execute.rs:27`), so any string that
   reaches the top of the stack can become a call.
3. **`execute` is a general dispatcher, not just "call this lambda."** On a
   LIST it recurses over every element
   (`reference/rust_multistackvm/src/stdlib/execute.rs:36-48`); on
   `MAP | INFO | CONFIG | ASSOCIATION` it pulls a key off the stack and
   dispatches on it (`reference/rust_multistackvm/src/stdlib/execute.rs:53+`).

This is why the question is posed *independently of D3*. D3 asks what tier
`bund.eval` output runs at, and deciding it "permanently Tier 0" contains the
case where data becomes **new** code. `ptr !` creates no new code — it
dispatches to **existing** words by a name computed at run time. A program
containing zero `bund.eval` still cannot have its call graph closed. Whatever
D3 decides buys nothing here.

Scale: `!` is 69 uses across 39 of 132 programs, 13 inside lambda bodies —
pervasive. The computed-name form is narrow: `ptr` is 5 uses across 3
programs, all under `bund_dynamic_demos/`, whose stated purpose is to
demonstrate dynamism.

**Resolved by D16: the behaviour is preserved as it exists, and the world is
permanently open.** The narrowness of the computed-name form is not taken as a
licence to restrict it. Consequences — no AOT tree-shaking by word
reachability (RFC-0006), no static devirtualisation of `!` (RFC-0005), and a
word table that stays queryable by computed name at run time (RFC-0002) — are
recorded in full on D16.

Note that `register`/`unregister` (35 uses, 20 programs) also mutate the word
table at run time, but those names *are* visible in the source
(`:Function1 { ... } register`), so they are the tractable half of the problem.

On the backtick form specifically: it is a first-class grammar production, not
an alternative spelling. `ptr` is one of the twelve alternatives in `value`
(`reference/bund_language_parser/bund.pest:7-20`, rule at `:29`), it has a
dedicated parser handler
(`reference/bund_language_parser/src/vm/ptr.rs:7-10`), and `name` carries a
negative lookahead `!("`")` (`bund.pest:28`) reserving the character for it.
Bund2 implements it under the syntax-preservation mandate regardless of
corpus coverage. What the corpus gap costs is regression testing, not scope —
carried forward as Q9.

## D5 — lambda body mutability

**No program mutates a LAMBDA body after construction.** The mutators split
like this:

| Word | Uses | Programs |
|---|---|---|
| `set` | 265 | 65 |
| `+++.` (alias of `push.`) | 8 | 3 |
| `push`, `push.`, `+++` | 0 | 0 |

There are 45 sites where a closing `}` is immediately followed by a mutator.
Every one of them is the same shape, and **it is not lambda mutation**:

    :.init { :.class_name get "Constructor of {A}" format println } set register
    — reference/Bund/examples/object_oriented_programming/class_constructors_demo.bund:13

`set` pulls three values in the order stored-value, key, receiver
(`reference/rust_multistackvm/src/stdlib/values/value_dict.rs:10-27`). So the
lambda here is the *value being stored* and the receiver is the class beneath
it. The lambda body is never touched; a lambda is being filed into a
dictionary.

`push` cannot mutate a lambda either: it converts its receiver with
`conv(LIST)` before appending
(`reference/Bund/src/stdlib/functions/values/push.rs:34`), so `push` applied
to a LAMBDA yields a LIST rather than a mutated LAMBDA. Both words pull their
operands off the stack and push a result back
(`reference/Bund/src/stdlib/functions/values/push.rs:26-52`), which is value
semantics throughout.

Consequence for D5: the corpus contains no counter-example to write-once, and
also no case that *requires* write-once. It does not exhibit the mutation the
default assumes must be invalidated.

## D12 — the `*` fold-family

**The arithmetic fold family is entirely unused by the corpus.**

| Word | Uses | Registered |
|---|---|---|
| `*+`, `*+.` | 0 | `reference/rust_multistackvm/src/stdlib/math/add.rs:25,26` |
| `*-`, `*-.` | 0 | `reference/rust_multistackvm/src/stdlib/math/sub.rs:25,26` |
| `**`, `**.` | 0 | `reference/rust_multistackvm/src/stdlib/math/mul.rs:25,26` |
| `*/`, `*/.` | 0 | `reference/rust_multistackvm/src/stdlib/math/div.rs:25,26` |
| `*loop`, `*loop.` | 0 | `reference/rust_multistackvm/src/stdlib/logic/loop_fun.rs:122,123` |
| `Σ`, `Σ.` (aliases of `*+`, `*+.`) | 0 | `reference/rust_multistackvm/src/stdlib/create_aliases.rs:37,38` |
| `global*` | 0 | `reference/Bund/src/stdlib/functions/bus/globals.rs:110` |
| `lambda*` | 2 | `reference/Bund/src/stdlib/functions/bund/bund_fun.rs:219` |
| `input*` | 1 | `reference/Bund/src/stdlib/functions/io/input.rs:144` |
| `generator.sample*` | 25 | `reference/Bund/src/stdlib/functions/generators/mod.rs:70` |

The three `*` words the corpus does use are not arithmetic folds:

* `lambda*` folds the whole stack into a LAMBDA —
  `reference/Bund/examples/bund_dynamic_demos/create_lambda_on_the_fly.bund:17`.
  Both uses are at lambda depth 0.
* `input*` is a REPL read loop —
  `reference/Bund/examples/code_snippets/bund_shell.bund:30`.
* `generator.sample*` takes an explicit integer count immediately before it in
  every use — `:DATASET1 16 generator.sample*`
  (`reference/Bund/examples/ai/predict_from_gen.bund:5`), `generator 64
  generator.sample*`
  (`reference/Bund/examples/data_analysis_fmt_with_template.bund:18`). The `*`
  in its name is not whole-stack arity.

Note that `*` alone is ordinary multiplication
(`reference/rust_multistackvm/src/stdlib/math/mul.rs:23`), used 3 times; `**`
is the variadic one. The naming does not follow the sigil.

## D14 — core / library partition

Words are grouped by the subsystem that *implements* them, taken from the
registration path. Aliases are attributed to their target.

168 distinct words are invoked, 1707 invocations in total. **455 of the 617
distinct registered names are never used by the corpus** — see Q5. (617, not
618: `swap` is registered both as an inline word,
`reference/rust_multistack/src/stdlib/swap.rs`, and as an alias of `swap_one`,
`reference/rust_multistackvm/src/stdlib/create_aliases.rs:19`. Alias
resolution runs first — `reference/rust_multistackvm/src/multistackvm_apply.rs:39`
— so the alias is what the 33 corpus uses reach.)

### Subsystems by programs that would break without them

| Subsystem | Programs | Distinct words used |
|---|---|---|
| `vm/print` | 93 | 3 |
| `vm/values` | 78 | 7 |
| `vm/artefacts` | 68 | 9 |
| `vm/logic` | 56 | 12 |
| `vm/string` | 52 | **1** |
| `vm/execute` | 39 | 1 |
| `stack/dup` | 38 | 1 |
| `stack/swap` | 33 | 1 |
| `stack/workbench` | 29 | 2 |
| `vm/bund_object` | 27 | 1 |
| `bund/generators` | 22 | 3 |
| `bund/values` | 22 | 8 |
| `bund/conditional` | 21 | 8 |
| `vm/math` | 21 | 6 |
| `vm/lambdas` | 20 | 2 |
| `stack/drop` | 16 | 1 |
| `bund/bund` | 15 | 15 |
| `bund/forecast` | 13 | 7 |
| `bund/io` | 13 | 5 |
| `bund/system` | 13 | 3 |

The tail — `bund/filesystem` (10), `bund/ai` (9), `bund/string` (8),
`bund/console` (5), `bund/graph` (5), `bund/bus` (3), `bund/internaldb` (2),
`bund/debug_fun` (1), `bund/sysinfo` (1) — is where the domain libraries sit.

### The words the most programs depend on

Reported as counts. This table is **not** a proposed core list.

| Word | Programs | Subsystem |
|---|---|---|
| `println` | 91 | `vm/print` |
| `set` | 65 | `vm/values` |
| `format` | 52 | `vm/string` |
| `!` | 39 | `vm/execute` |
| `config` | 39 | `vm/artefacts` |
| `dup` | 38 | `stack/dup` |
| `swap` | 33 | `stack/swap` |
| `take` | 29 | `stack/workbench` |
| `.` | 27 | `stack/workbench` |
| `object` | 27 | `vm/bund_object` |
| `loop` | 25 | `vm/logic` |
| `register` | 20 | `vm/lambdas` |
| `drop` | 16 | `stack/drop` |
| `get` | 13 | `vm/values` |
| `if` | 13 | `vm/logic` |
| `+` | 12 | `vm/math` |
| `==` | 12 | `vm/logic` |
| `display` | 12 | `bund/system` |
| `print` | 12 | `vm/print` |
| `times` | 12 | `vm/logic` |
| `,` | 11 | `vm/values` |
| `fmt` | 11 | `bund/conditional` |
| `seq` | 11 | `bund/math` |

`config` is an alias of `dict`
(`reference/Bund/src/stdlib/functions/create_aliases.rs:26`); `,` is an alias
of `set` (`reference/rust_multistackvm/src/stdlib/create_aliases.rs:21`); `.`
is an alias of `return`
(`reference/rust_multistackvm/src/stdlib/create_aliases.rs:4`).

Conditionals and loops are thinner than expected. `vm/logic` registers 45
names and the corpus uses 12 of them:

| Word | Programs |
|---|---|
| `loop` | 25 |
| `if` | 13 |
| `==` | 12 |
| `times` | 12 |
| `?true*` (alias of `ifthenelse`, `reference/rust_multistackvm/src/stdlib/create_aliases.rs:10`) | 8 |
| `map` | 2 |
| `not` | 2 |
| `!=`, `<`, `>`, `for`, `while` | 1 each |

`for` (`reference/rust_multistackvm/src/stdlib/logic/for_fun.rs:101`) and
`while` (`reference/rust_multistackvm/src/stdlib/logic/while_fun.rs:96`) are
each exercised by exactly one program. The other 33 `vm/logic` names are never
used, including `and`, `or`, `while.`, `for.`, `ifthenelse` spelled directly,
`notifthenelse`, `?false` and its variants, and every workbench (`.`-suffixed)
form.

### Library-shaped subsystems that otherwise-basic programs reach into

A program counts here when it uses a subsystem outside the
stack/math/logic/lambda/oop set and everything *else* it touches is inside
that set. These are the D14 pressure points.

| Subsystem | Otherwise-basic programs | Words involved |
|---|---|---|
| `vm/string` | **13** | `format` |
| `bund/bund` | 6 | `?class` `?object` `args.parse` `save.model` |
| `bund/ai` | 5 | `classifier` `classify` `neuralnetwork` `predict` |
| `bund/bus` | 2 | `global` |
| `bund/console` | 2 | 16 `console.*` words |
| `bund/generators` | 2 | `generator` `generator.sample*` |
| `bund/string` | 2 | `string.random.lorem` `string.random.name` |
| `bund/system` | 2 | `display` |
| `vm/json` | 1 | `json.path` |

**`format` is the case the owner expected, and the evidence supports it.**
Registered at `reference/rust_multistackvm/src/stdlib/string/format.rs:135`,
it is used 119 times across 52 of 132 programs, and in 13 of those the program
touches nothing else outside the basic set. Examples:
`reference/Bund/examples/object_oriented_programming/class_constructors_demo.bund:13`,
`reference/Bund/examples/code_snippets/application_logic_demos.bund`,
`reference/Bund/examples/code_snippets/sorting_numbers_in_list.bund`.
`vm/string` contributes exactly **one** used word — `format` alone accounts
for the subsystem's entire 52-program footprint, while its other 8 names
(`format.`, `concat_with_space`/`sp`, `string.camel`, `string.lower`,
`string.snake`, `string.title`, `string.upper`) are never used.

**Correction — `format` is *not* reachable from the OOP layer.** An earlier
draft of this section implied it was, via `.template`. It is not. The OOP
`.format` method has its own implementation
(`reference/Bund/src/stdlib/functions/oop/display_class.rs:14-85`), which
resolves placeholder names from the object's own attributes
(`display_class.rs:22-44`). The `format` word
(`reference/rust_multistackvm/src/stdlib/string/format.rs:9`) pulls
placeholder values off the *stack* (`format.rs:28-36`). Both parse with
`leon::Template` (`display_class.rs:29`, `format.rs:17`), so they share a
template syntax and nothing else. Nothing internal calls
`stdlib_string_format` — the only reference to it outside its own file is its
registration (`reference/rust_multistackvm/src/stdlib/string/mod.rs:10`).

That matters for D14: deferring the `format` word would leave `.template`,
`.format` and `.display` working, and would break only the 52 programs that
call `format` directly. `format`'s claim on the core rests on corpus
dependency alone, not on structural reachability.

**`display` is the second case, and it is mis-filed rather than library.** It
is registered under `system/` at
`reference/Bund/src/stdlib/functions/system/display.rs:88`, but it renders
markdown to the terminal via `termimad::print_text`
(`reference/Bund/src/stdlib/functions/system/display.rs:11`) and delegates to
`conditional_fmt::conditional_run`
(`reference/Bund/src/stdlib/functions/system/display.rs:36`).
It is a printing word sitting in the same directory as `system.shell` and
`system.setproctitle`. 12 programs use it. See Q4.

**`fmt`** (11 programs, `reference/Bund/src/stdlib/functions/conditional/mod.rs:41`)
and **`?try`** (7 programs, `reference/Bund/src/stdlib/functions/conditional/mod.rs:37`)
are worth flagging alongside these: both live in `bund/conditional`, which the
grouping above treats as basic, but both are implemented in the `Bund` crate
rather than the VM.

## Hermetic partition

`tests/golden/HERMETIC.txt` applies two independent filters.

* **Hermetic** — every word invoked is pure, writes stdout, or writes a
  diagnostic to stderr. **80 of 132** programs pass.
* **In scope** — no word invoked has been deferred by a decision. D15 defers
  the `bund/console` subsystem, which removes 3 further programs:
  `ai/ollama_api_demo`, `code_snippets/string_wrap_demo` and
  `console/typewriter_demo`. (`console/spinner_demo` and
  `console/text_color_demo` were already non-hermetic — the spinner needs
  `sleep`, and three `console.text.*` words pick colours at random.)

**The conformance suite is the intersection: 77 of 132.**

Keeping the two axes separate matters. A colour-writing word is perfectly
hermetic — deterministic bytes on stdout — and still not something Bund2 will
emit. Folding scope into the effect classification would misreport both, so
`classify.rs` carries them as separate functions and `HERMETIC.txt` names
every program a scope decision removed rather than letting it vanish.

Effects are derived from each word's registration path, with per-word
overrides where the path misleads; the rules and their citations are in
`xtask/src/corpus/classify.rs`.

Disqualifying effects, by count of (program, word) pairs:

| Effect | Pairs |
|---|---|
| random | 47 |
| filesystem | 21 |
| network | 15 |
| bus | 5 |
| database | 5 |
| host | 5 |
| stdin | 3 |
| clock | 1 |
| process | 1 |

Randomness dominates, and almost all of it is one subsystem:
`bund/generators` uses `rand::thread_rng`
(`reference/Bund/src/stdlib/functions/generators/uniform.rs:49`) with no seed
input. `bund/math/rand.rs` is the other source, importing `rand_mt`,
`fastrand` and `rand_chacha`
(`reference/Bund/src/stdlib/functions/math/rand.rs:7-10`).

Two classification calls that a reader should check rather than take on trust:

* `log.*` (`reference/Bund/src/stdlib/functions/debug_fun/debug_trace.rs`) is
  treated as hermetic because `env_logger`
  (`reference/Bund/src/cmd/setloglevel.rs:10`) writes to stderr, and the
  golden format records stdout, not stderr. If goldens ever capture stderr,
  its default timestamped format makes these words non-hermetic.
* `bund/console` words are treated as stdout for the *hermetic* filter, and
  removed from the suite by the *scope* filter under D15. The spinner is an
  animation (`reference/Bund/src/stdlib/functions/console/spinner.rs:11`) and
  three `console.text.*` words pick colours at random
  (`reference/Bund/src/stdlib/functions/console/spinner.rs:278,310`).

## Q4 — the effect audit

The effect table keys off *registration paths*. A path says who wrote a word,
not what it does, so the classification needed checking rather than asserting.
`cargo xtask corpus` now cross-checks every used word's assigned effect against
the crates its registering file imports (`xtask/src/corpus/classify.rs`,
`EFFECT_MARKERS`). Import markers are indicators, not verdicts — a file may
import `rand` and use it in one function of ten — so the audit produces a
review list, not a ruling.

**One false hermetic, now fixed.** `string.random.name` and
`string.random.lorem` were classified pure by the `bund/string` default, but
`reference/Bund/src/stdlib/functions/string/random.rs:7-8` imports
`rand::thread_rng` and `passwords::PasswordGenerator`. Two programs —
`code_snippets/generate_100_random_first_names` and
`code_snippets/generate_25_loorem_ipsum_strings` — were in the golden suite
producing different output on every run. Reclassified as random; the suite
went from 79 to 77.

**One deliberate override, which the audit will keep flagging.**
`reference/Bund/src/stdlib/functions/bund/bund_exit.rs` imports
`std::process`, but the exit status is deterministic and goldens record it, so
`exit` stays hermetic. It is now named explicitly in the path rules rather
than inheriting `bund/bund -> pure` by fall-through.

**29 words are classified effectful with no import to support it.** These cost
coverage rather than correctness, and most are explained by the effect living
in a sibling file: `ai/mod.rs` registers `classifier` and `predict` while the
network calls sit in `ai/deepseek.rs` and friends, and `bus/crossbus.rs`
registers `send`/`recv` while zenoh is reached through
`reference/Bund/src/stdlib/helpers/zenoh`. Left as-is: over-strict costs a
golden, under-strict costs correctness.

Words whose directory misdescribes them, found by hand before the audit
existed and already carried as per-file rules: `display` (`system/`, but a
`termimad` renderer), `io/graph.rs` (`io/`, but a `rasciigraph` plot to
stdout), `io/banner.rs`, `bund/math/rand.rs`, `system/unixpath.rs` (pure
string surgery among process words), and the split inside `bund/bund` between
`bund_eval.rs` (pure) and `bund_load.rs`/`bund_save.rs` (filesystem).

### Resolution — approach A+D

Subsystem grouping stays as it is (A). It answers "which module could we not
ship", which is a real question and a different one from "what does this
ruling drag in"; bending one into the other loses both. Grouping by effect was
considered and rejected — effect is orthogonal to core-ness (`format` and
`string.distance.levenshtein` are both pure, one is core), and folding them
would repeat the error of conflating scope with effect.

Added instead (D): an **implementation-reachability pass**. For every
corpus-used word, `cargo xtask corpus` reports what its implementing file
references in other stdlib subsystems, so a per-word D14 ruling states its
closure instead of discovering it later. It scans `use` lines *and* inline
fully-qualified paths, because the reference uses both — `display` imports its
dependency (`reference/Bund/src/stdlib/functions/system/display.rs:6`) while
`.display` calls `stdlib_print_inline` fully qualified in the body
(`reference/Bund/src/stdlib/functions/oop/display_class.rs:93`). `crate::` is
resolved per crate: inside `Bund` it is `Bund/src/stdlib/`, and a capitalised
segment is a type or static, not a module — without both rules
`use crate::stdlib::BUND` reports the Bund global mutex as a VM subsystem.

**Result: of the 91 registration files providing the 168 corpus-used words, 81
are self-contained and 10 reach another subsystem.**

| File | Subsystem | Reaches | Corpus-used words |
|---|---|---|---|
| `system/display.rs` | `bund/system` | `bund/conditional` | `display` |
| `forecast/estimation.rs` | `bund/forecast` | `bund/math`, `bund/statistics` | `forecast.estimate!`, `sample.analysis` |
| `forecast/outliers.rs` | `bund/forecast` | `bund/math`, `bund/statistics` | `outlier.detect` |
| `forecast/outliers_dbscan.rs` | `bund/forecast` | `bund/math`, `bund/statistics` | `outlier.detect.dbscan` |
| `forecast/markov.rs` | `bund/forecast` | `bund/statistics` | `forecast.markov` |
| `forecast/mstl.rs` | `bund/forecast` | `bund/statistics` | `forecast.mstl` |
| `forecast/periodic_detector.rs` | `bund/forecast` | `bund/statistics` | `periodic.detect` |
| `math/interp.rs` | `bund/math` | `bund/statistics` | `math.interpolation` |
| `conditional/mod.rs` | `bund/conditional` | `vm/execute_types` | `?ifthenelse`, `?try`, `context`, `csv`, `curry`, `fmt`, `raise`, `sqlite` |
| `ai/deepseek.rs` | `bund/ai` | `bund/oop` | `deepseek.token` |

Three findings worth carrying into D14:

1. **`display` → `bund/conditional` is confirmed mechanically**, not just by
   the hand reading that produced D19.
2. **The whole `bund/forecast` family depends on `bund/statistics`**, a
   subsystem with 42 registered names and *zero* corpus uses. Any per-word
   ruling that preserves a forecast word preserves statistics machinery that
   no golden exercises.
3. **"Basic" leaks.** `bund/math` and `bund/conditional` are both in the
   TASK 3 basic set, yet `math.interpolation` reaches `bund/statistics` and
   the `bund/conditional` words reach `vm/execute_types`. The basic set is a
   reporting convenience, not a closed subsystem.

## Q5 — the coverage gap, and the second health number

**77 goldens exercise 162 of 617 registered names.** A Bund2 implementing only
those would print 77/77 from `cargo xtask conform` — 100% conformance — with
three quarters of the language unimplemented and nothing reporting it.

### Resolution

Two independent numbers. Neither is allowed to stand in for the other.

* **Conformance** (`cargo xtask conform`) — goldens passed over goldens. It
  stays a pure regression number over a fixed corpus. This is not a
  preference: CLAUDE.md requires the JIT and AOT milestones to move it by
  exactly zero, so that any movement is a bug. Fold word counts into that
  denominator and implementing a word moves the number, destroying the
  invariant that makes it useful.
* **Coverage** (`cargo xtask coverage`, implemented) — words with a test over
  words in scope. This is the completeness number, and the one that makes the
  gap visible.

### Current coverage

| | |
|---|---|
| registered names | 617 |
| out of scope by decision (D15) | 31 |
| **words in scope** | **586** |
| covered by a golden | 140 |
| covered by a hand-written test | 0 — not yet wired |
| **coverage** | **140 / 586 (23.9%)** |

The in-scope figures are lower than the raw ones because D15 removes all 31
`bund/console` words, 22 of which the corpus does exercise. Deferral removes
them from numerator and denominator alike.

### The 446 uncovered words

**51 are a suffix-variant of a covered word** — `format.`, `map.`, `car.`,
`loop.`, `if.`, `print.`, `println.`, `while.`, `times.`, `io.graph.`, the
`forecast.markov`/`,`/`.`/`.,` family, and so on. A `.` variant differs from
its base only by operand source — `StackOps::FromStack` versus
`FromWorkBench` (`reference/Bund/src/stdlib/functions/values/push.rs:11-25`) —
so one mechanical paired test per base word covers all 51. This is the
cheapest coverage available, and D18 preserves them as pairs regardless.

**395 have no covered base at all.** Genuinely untouched surface. Testing
these means probing the oracle for behaviour, not reading its source. By
subsystem, the largest are `bund/string` (47), `bund/statistics` (42),
`vm/math` (33), `vm/logic` (26), `bund/filesystem` (23), `bund/bund` (19),
`bund/math` (19), `bund/sysinfo` (19).

`bund/statistics` is the sharpest case: 42 uncovered words, and the
reachability pass shows the entire `bund/forecast` family depends on it, so
any per-word ruling preserving a forecast word commits to machinery with zero
coverage.

### Known limitation: coverage is per word, not per behaviour

The metric counts a word as covered when any golden invokes it. It cannot see
that a polymorphic word is only partly exercised.

`execute` — spelled `!`, 69 invocations across 39 of 132 programs — is the
worked example. It dispatches on eight arms
(`reference/rust_multistackvm/src/stdlib/execute.rs:26-97`):

| Arm | Reached by the corpus |
|---|---|
| `PTR` | yes — `reference/Bund/examples/bund_dynamic_demos/dynamic_demo_2.bund:31` |
| `LAMBDA` | yes — `reference/Bund/examples/bund_dynamic_demos/resolving_lambda.bund:33` |
| `CONDITIONAL` | yes — `reference/Bund/examples/code_snippets/application_conditional_demos.bund:13` |
| `OBJECT` | yes — `reference/Bund/examples/object_oriented_programming/value_demo.bund:19` |
| `STRING` | no |
| `CLASS` | no |
| `LIST` | no |
| `MAP\|INFO\|CONFIG\|ASSOCIATION` | no |
| non-executable (error) | no |

`!` therefore counts as covered while roughly half its dispatch is untested.
D21's probes close the testing gap; they do not make the metric finer. Read
the coverage number as an upper bound.

### `unblock` needs redesigning (Q15)

`cargo xtask unblock` is specified as "for each unimplemented word, count
hermetic examples it alone gates; sort descending — this is the M6 work
queue". That ranking can only ever see the 140 words the goldens touch. As
specified it would report an **empty work queue with 446 words
unimplemented**: you would implement the covered set, watch `conform` reach
77/77, and find nothing left to do.

Whatever replaces it has to rank against the coverage denominator rather than
the golden corpus. Carried as Q15 rather than fixed here, because the replacement ranking
depends on how D14 settles the in-scope set. The command's help text
in `xtask/src/main.rs` carries the warning so it cannot be implemented as
written by accident.

*Note, 2026-10-21:* resolved by **D201**, option A. The command and its
warning are removed; the queue it was to order is `coverage`'s remainder,
which read IMPLEMENTED 516/521 on that date.

## The `id` / `stamp` layout scan

Run to settle whether `id` and `stamp` must live inline in Bund2's value or
can move to a heap header — the largest number still undecided in the design.
Feeds RFC-0001; D1 and D2 already fixed *when* they are computed (lazily),
not *where* they live.

### Scope: the field's blast radius is far smaller than a grep suggests

A naive scan for `.id` across the crates returns 40 hits. **Only 23 are
`Value.id`** — 22 in `rust_dynamic` and one in `Bund`. The rest are different
structs entirely, and counting them would have overstated the problem:

| Site | Field | What it actually is |
|---|---|---|
| `reference/rust_multistack/src/stack.rs:24,29,34` | `Stack<T>.id` | a stack's *name*, returned by `stack_id()` |
| `reference/bundcore/src/bundcore.rs:12`, `bundvm.rs:20` | `BUND.id`, `BUNDVM.id` | per-instance nanoid, not per-value |
| `reference/Bund/src/stdlib/functions/ai/classifiers_classify.rs:34`, `neuralnetworks_predict.rs:32`, `profanity.rs:42` | `nn.id` | an `NNType` enum discriminant |
| `reference/Bund/src/stdlib/functions/generators/generator.rs:63,136` | `gen.id` | a `DType` enum discriminant |

`rust_multistackvm` and `bund_language_parser` read `Value.id` **zero** times.

### Every read of `Value.id`

| Site | Purpose | Hot path? |
|---|---|---|
| `reference/rust_dynamic/src/eq.rs:15,26,34,42,53` | equality fallback | **yes** |
| `reference/rust_dynamic/src/ord.rs:175,183,191,199` | ordering fallback | warm (F12: unreachable via `sort`) |
| `reference/rust_dynamic/src/hash.rs:6` | `Hash` impl | **yes**, see below |
| `reference/rust_dynamic/src/bincode.rs:101` | error text, "Unwrappable object {}" | no |
| `reference/Bund/src/stdlib/functions/oop/base_classes.rs:16` | the `.id` method | no |

Plus the derived `Serialize` and `Debug`, which are not field reads but do
expose it — serialisation is settled by D20, `Debug` is F14.

`Hash` is genuinely exercised: `Val::ValueMap` is `HashMap<Value, Value>`
(`reference/rust_dynamic/src/types.rs:79`), so a Value is used as its own key.

### Every read of `Value.stamp`

| Site | Purpose | Hot path? |
|---|---|---|
| `reference/Bund/src/stdlib/functions/oop/base_classes.rs:25` | the `.timestamp` method | no |
| `reference/rust_dynamic/src/iter.rs:67,82`, `carcdr.rs:127,203` | METRICS iteration materialises a `"ts"` field | no |
| `reference/rust_dynamic/src/timestamp.rs:8` (`get_timestamp`) | public API | **dead — no word reaches it** |
| `reference/rust_dynamic/src/timestamp.rs:22` (`timestamp_diff`) | public API | **dead — no word reaches it** |

### Result: both fields can move to the heap header

**`stamp`: unconditionally.** Every read is cold — one OOP method, four
metric-iteration sites needing `metrics`/`sample` (both unused by the corpus),
and two public functions no word in either crate calls. Nothing on any hot
path touches it.

**`id`: yes, and the reason is structural rather than a judgement call.** The
`==` fallback to `id` fires in exactly two situations
(`reference/rust_dynamic/src/eq.rs:6-57`):

1. **Both operands non-scalar** — LIST, DICT, OBJECT, LAMBDA and friends.
   These are heap-allocated already, so reading identity from their header
   costs no extra dereference: you are already there.
2. **Operands of mismatched kind** — `Val::I64` against a LIST, say. Here the
   comparison is **provably always false** and needs no identity at all.
   Distinct values always carry distinct ids, because every construction and
   every mutation mints a fresh one
   (`reference/rust_dynamic/src/set.rs:16,31,43,58,76,91`, `push.rs:165`,
   `attr.rs:7,13,19`, `dup.rs:11`, `bincode.rs:95`). Two values can share an
   id only by `Clone`, and a clone shares its operand's *type*, so it can
   never reach this arm.

So a Bund2 `==` that returns `false` on a kind mismatch without consulting
identity preserves the reference exactly, and scalars need carry no identity
at all. `ord.rs:167-204` has the same structure, and `Hash` is only reached
through VALUEMAP, whose keys are Values that already have a header.

**Consequence for RFC-0001: `BundValue` is 16 bytes, not 24.** The saving is
available for both fields, and the constraint D1 records — that the lazy
identity slot must be shared across clones and split where the reference
regenerates the id — is a property of the header, which clones share by
construction.

The one thing this does not license: dropping identity from the *serialised*
form. D20 settled that serialisation materialises, and the wire format keeps
both fields.

## Phase 0 baseline: the corpus cannot measure interpretation

`cargo xtask bench` over the 59-program suite, oracle target, 5 runs each
(`docs/bench-baseline.md`):

| | |
|---|---|
| programs timed | 59 |
| sum of per-program minima | 842.9 ms |
| mean per program (min) | 14.3 ms |
| fastest program | 13.3 ms |
| slowest program | 19.6 ms |

**The spread is the finding.** The fastest program in the suite —
`helloworld.bund` territory, a handful of words — takes 13.3 ms, and the
slowest takes 19.6 ms. That 13.3 ms is the floor for spawning the binary and
registering its stdlib, so **roughly 93% of every measurement is fixed cost**
and at most ~6 ms of any run is interpretation.

Two consequences worth stating before any performance criterion is written:

1. **A JIT that made interpretation instantaneous would move the corpus
   wall-clock by under 10%.** An RFC-0005 acceptance criterion phrased as "X%
   faster over the corpus" would be measuring process startup, and would
   either fail a good JIT or pass a bad one.
2. **The same applies to RFC-0001.** A 176-byte value shrinking to 16
   (`cargo xtask layout`) should show up in allocation counts and in
   interpretation time, neither of which this baseline isolates.

What the baseline *is* good for: catching a regression that makes startup or
registration dramatically worse, and giving `--target bund2` a like-for-like
comparison through the same harness.

What it is not good for: concluding anything about interpreter speed. That
needs either much larger programs than the corpus contains, or in-process
measurement — which is where Criterion becomes the right tool, in `benches/`,
once Bund2 has an interpreter to call. Recorded as Q14.

## Phase 0 baseline, re-run against Bund2 (Q14, answered)

Q14 asked whether, once D28 cut the dependency set, the corpus would resolve
interpretation well enough to write RFC-0001 and RFC-0005 criteria against.
Both targets, re-run through the same harness, release builds, 57 programs,
5 runs each, best of three whole-harness runs:

| | oracle | Bund2 |
|---|---|---|
| sum of per-program min | 845.2 ms | **153.9 ms** |
| mean per program | 14.8 ms | **2.7 ms** |
| floor — the fastest program | 13.7 ms | **2.3 ms** |
| implied interpretation, mean − floor | ~1.1 ms | **~0.4 ms** |

**D28 worked, and Bund2 is 5.5× faster over the corpus with no JIT at all.**
The startup floor fell from 13.7 ms to 2.3 ms, which is the whole of that
factor: the fixed cost is what D28 was about.

**The answer to Q14 is no, and in-process measurement says why in one line.**
`crates/bund2-bench` now calls the interpreter directly, and the fixed cost
turns out not to be what the paragraph above assumed:

| in process | median |
|---|---|
| `startup/registry/register_all` — the whole stdlib | **32 µs** |
| `startup/parse/mixed` | 4.5 µs |
| `corpus/sequence_generate_2` — a real program, evaluated | **9.3 µs** |
| `corpus/sorting_numbers_in_list` | 8.5 µs |

So registering 261 words costs 32 µs, against an end-to-end floor of 2.3 ms.
**Registration is ~1.4% of the fixed cost; the other 98.6% is process spawn** —
dynamic loading, not anything Bund2 does. The harness's own prose said "spawning
this binary and registering its stdlib" as though the two were comparable, and
they are three orders of magnitude apart.

And an ordinary corpus program *evaluates* in ~9 µs. Against a 2 300 µs spawn,
interpretation is **around 0.4% of what `cargo xtask bench` measures** — not the
15–37% the subprocess arithmetic suggested, because mean-minus-floor was picking
up a handful of heavy programs rather than a typical one. The run-to-run spread
of the whole harness (153.9 → 162.2 ms) is larger than the corpus's entire
interpreted content several times over.

The corpus therefore cannot resolve interpretation *at all*. A percentage
derived from it would be reporting dynamic-linker scheduling with a plausible
face on it.

So the consequence Q14 anticipated stands, for a better-evidenced reason:

- An RFC-0005 criterion phrased as "X% faster over the corpus" measures process
  startup and noise. It would fail a good JIT or pass a bad one.
- The same applies to RFC-0001's value-layout claims.
- `cargo xtask bench` keeps exactly the job it was good for: catching a
  regression that makes startup or registration dramatically worse, and giving
  the two targets a like-for-like end-to-end comparison. The 5.5× above is a
  fair use of it; a JIT speedup would not be.
- Performance criteria for RFC-0001 and RFC-0005 belong in `crates/bund2-bench`,
  in process, where the interpreter is called directly and startup is not in the
  sample. Groups are `startup`, `dispatch`, `arith`, `lambda`, `corpus` and
  `rendering`; `startup` is the one a JIT must **not** move.

**A second finding, from building that harness.** The first `corpus` group
included `pull_demo`, which reached `display` — and `display` renders markdown
through termimad. It measured **3.9 ms against 8.5 µs** for the corpus programs
beside it: roughly four hundred times an entire ordinary program, for one
rendered table, and 99.7% of the group it was in. Any JIT claim measured there
would have been a claim about terminal layout. It now sits in its own
`rendering` group under its own name. Recorded because it is the exact failure
this whole question is about — a number that is real, reproducible, and about
something other than what it appears to be.

**One tooling defect found while answering this.** The harness located
`target/release/bund2` but did not build it, so the first run of this
measurement timed a binary five days and sixty-four words stale, and the output
was indistinguishable from a current one. `xtask bench` now builds
`bund2-cli --release` before timing it, as `xtask effects` already did for
`bund2-cli` — a measurement whose subject is unidentified is worse than none,
because it gets quoted.

---

## Lexer fidelity

The `.bund` lexer in `xtask/src/corpus/lex.rs` mirrors
`reference/bund_language_parser/bund.pest`. Across all 132 programs it reports
**zero anomalies**: every token matched a rule in the grammar as written. The
lexer is covered by 11 unit tests, including that `{}` inside a string does
not open a lambda (`reference/Bund/tests/testing_ifthenelse.bund:1`) and that
`1e5` lexes as integer `1` followed by name `e5`, since `float`
(`bund.pest:23`) requires a `.` before any exponent.

---

# The Library Guide, read (Q17)

`docs/research/05-rfc-roadmap.md` §1.5 proposed
`reference/Bund/Documentation/Bund_Library_Guide` as the normative reference
against which "100% preserved" is judged. RFC-0000 declined to adopt it
because it had not been read. It has now been read, and the checkable part of
it is `cargo xtask guide`, so these numbers regenerate rather than drift.

## It is not a specification

99 word pages under `lib/`, against 617 callable names in the registry — **16%
of the language**. It documents no grammar, no evaluation order, no
resolution order, and no word outside those pages. Six of the 99 pages are
never rendered: `Library.typ:10-17` builds the book by iterating `index.csv`,
and `index.csv` names 93 directories, so `file.write.`, `load.script`,
`math.log10`, `seq.desc`, `string.tokenize.lines` and `string.tokenize.lines.`
exist as text no reader ever sees.

So it cannot carry the preservation standard. **Disposition: advisory, not
normative.** The corpus and the registry remain the oracle. Where the guide
and the implementation disagree, the implementation is what Bund2 preserves —
but the disagreement is worth recording, and three are recorded below.

## What it corroborates

- **The three-layer partition is the author's own.** `Library_introduction.typ:15-19`
  divides the standard library across `rust_multistack` (stack operations),
  `rust_multistackvm` (the VM core — "the core logic of the BUND language
  remains intact within this crate"), and the Bund runtime. Every word page
  ticks exactly one of those three in a "Defined in" box. Cross-referenced
  against `classify::subsystem`, which derives the same three from the
  registration path: **96 agree, 0 disagree, 3 unticked** (`dup_one_in`,
  `use`, `use.`). Two independent sources for D14's axis, in complete
  agreement. Note this settles the *axis*, not the *cut* — D14 stays OPEN *(2026-10-19: since RESOLVED, method B″)*.
- **The effect audit did not miss a hazard.** 18 pages carry a `#danger`
  warning written by hand. The audit derives hazard from the registration
  path. 13 of the 18 come out non-hermetic, and none of those 13 appears in
  any of the 57 suite programs.
- **The guide's own hazard notion is coarser than the audit's.** The other 5
  — `clear`, `clear_in`, `drop`, `drop_in`, `drop_stack` — are flagged
  "destructive operation with data", which is about losing your own stack,
  not touching the world. A golden captures final state, so those reproduce
  exactly. Conflating the two kinds would have stripped every program using
  `drop` from the suite; a first cut of the check did exactly that.
- **The audit is strictly stronger.** 12 documented words are non-hermetic
  with no `#danger` at all: `args`, `args.parse`, `debug.display_hostinfo`,
  `debug.shell`, `fs.cwd`, `io.textfile`, `io.textfile.`, `load.script`,
  `save`, `save.aliases`, `save.lambdas`, `save.stacks`. A reader of the guide
  would not be warned about any of them.

## What it says that the corpus does not

Three claims the guide makes that no corpus program exercises, each checked
against source:

1. **Stacks are circular buffers, not plain LIFO.**
   `Introduction_the_art_of_stack_operations.typ:15` — "BUND stores data in
   multiple named circular buffers... you can rotate the buffer in the left or
   right direction, data is consumed in a single direction only." Grounded:
   `Stack` wraps a `VecDeque` (`reference/rust_multistack/src/stack.rs:11`)
   and rotates with `rotate_left` / `rotate_right`
   (`reference/rust_multistack/src/stack_rotate.rs:9,19`). The stack *of*
   stacks is circular too, and selecting a named stack rotates it to the top
   (`Introduction_the_art_of_stack_operations.typ:43`).
2. **The workbench is a circular stack with no name.**
   `Introduction_the_art_of_stack_operations.typ:72`.
3. **FIFO stacks — advertised, unreachable.** `Introduction.typ:16` says BUND
   "offers you an ability to creae a stack with FIFO policy". `Stack::fifo`
   exists (`reference/rust_multistack/src/stack.rs:27`) and sets
   `policy = false` (`:30`); `add_named_fifo` wraps it
   (`reference/rust_multistack/src/ts_add.rs:20-27`). Nothing calls
   `add_named_fifo` — not `rust_multistackvm`, not the Bund runtime, not
   `rust_multistack` itself. Recorded as **F27**, with the latent `peek`
   inconsistency it hides.

## The one word the guide documents that cannot run

`stacks_left` has a full page — description, algorithm, and a worked sample
ending "// Now stacks are in order B C A" — and is registered only into the
stack layer's dead `functions` table
(`reference/rust_multistack/src/stdlib/rotate.rs:93`), which no dispatch path
consults. It is the only one of the 99 that does not resolve.

This is decisive for **D29**, which asks whether to revive or drop the four
dead words, and it splits them cleanly: `stacks_left` is documented as part of
the language and has two aliases pointing at it; `dup_in`, `from_workbench`
and `push_to` have no page, no alias, and no corpus use. D29 stays OPEN — the
call is the owner's *(2026-10-19: ruled — D29 RESOLVED, revive `stacks_left` alone)* — but the two groups are no longer symmetric.
| Q21 | resolved 2026-10-20 — no, and by ruling it need not: one wrapper (**D196**), the reference's unknown-word text (**D197**) | Measured against the oracle: it does not — Bund2 writes `Lambda content evaluation returned error: ` once, at the `try` body, where the reference writes it once per body the failure left (D196 has the programs and both texts). The original question: Does the frame loop reproduce the nested `bail!` concatenation that `?try` files into its `context` slot? Today `err.ctx` is assembled by `bail!` at every level a failure passed through (`reference/rust_multistackvm/src/multistackvm_lambda_eval.rs:17`, `reference/rust_multistackvm/src/stdlib/execute.rs:45`, `reference/bundcore/src/bundcore_eval.rs:33`), so the string encodes the Rust call nesting. RFC-0003 replaces that nesting with a frame stack and does not say which frame the unwinder stops at or how the text is rebuilt. Raised by RFC-0003's first review as P2 |
| Q22 | answered in Draft by RFC-0005 §S7 (2026-09-11 note: **two entries share the number Q22**, this one and the probe-coverage one near the top of this file; `docs/rfc/RFC-0003-syntax-ir-and-tier0.md:954` and `docs/rfc/RFC-0005-cranelift-tier.md:1417` mean this one, the compiled-cache question. Numbers are not reassigned, so cite it as "Q22 (cache)". It closes when RFC-0005 is Accepted.) | What is the compiled-cache promotion threshold and cap, and where are they stated? D3's amended resolution makes eval's tier eligibility a consequence of identity keying rather than a rule, which presumes a threshold and a bound that RFC-0005 owns. RFC-0005 must state them as load-bearing for D3, not as tuning. Raised by RFC-0003's first review |

## Open — added 2026-09-02

| # | Question | Raised in |
|---|----------|-----------|
