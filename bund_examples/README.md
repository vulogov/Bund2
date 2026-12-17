# Examples

Programs written in Bund, each in its own directory with a `Makefile` that
turns it into a standalone binary with `bund2 build` and a `README.md` that
explains it. They are not part of the conformance corpus; that lives under
`tests/`. These are here to be read, run and changed.

| Directory | What it is |
|---|---|
| [`fibonacci/`](fibonacci/) | The naive recursive Fibonacci, with the same algorithm in Python beside it and a `make bench` that times the two. The example used to measure the interpreter. |
| [`bund_repl/`](bund_repl/) | A read–eval–print loop written in Bund: `input*` reads the lines, `bund.eval` runs them in the same VM, `?try` keeps a failing line from ending the session, and a dictionary of lambdas is the command table. |
| [`bundsh/`](bundsh/) | A shell whose language is Bund, stage A of RFC-0025's `bundsh`, on today's words: a line is Bund, run by `bund.eval` in the shell's own VM; a line starting with `!` goes to `/bin/sh` through `sh` under `?try`; `!cmd | words` runs Bund over each line of a command's output, building its stage as a word from text; `ls` draws the files as a markdown table through `display`. Its README lists the walls it hits, no `cd`, no environment, no status, no `vi`, and the milestone that removes each. `expected.txt` is a scripted session, and a test compares the two. Stage B, `bundsh_b.bund`, takes each wall down with RFC-0025's words: `cd`, `export` and `env` on the VM's own directory and environment, `!cmd` through `proc.run` with its status kept in a coloured prompt, `!!cmd` through `proc.exec` for `vi`, `ls -l` as a `console.table` over `fs.stat`, `which`, and a `pipe` command; `expected_b.txt` is its session. The example for Bund as a shell. |
| [`jit_vs_tier0/`](jit_vs_tier0/) | One numeric loop built twice, into a Tier 0 bundle and a Cranelift JIT bundle, and a `make bench` that times the two: ten million iterations in 2.5 s on the interpreter and 0.42 s on the JIT. The example that shows what the JIT is for, and the shapes it does not speed up. |
| [`csv_stats/`](csv_stats/) | One column of a CSV file, read through the `csv` conditional, and its count, minimum, maximum and mean from the four statistics words, with their `,` forms keeping the list between questions. The example for reading data in. |
| [`profiler_demo/`](profiler_demo/) | Every feature of `debug.profile`, which writes the profile of the run so far: snapshots at the top level, from deep inside a recursion, and one file rewritten as a run goes on, beside the end-of-run report; a failed write caught by `?try`; the warning without `--profile`, and the stub under `--noio`. The example for profiling. |
| [`graph_demo/`](graph_demo/) | Every graph word — the reference's seven, the twelve Bund2 adds, their workbench forms and `io.graph` — over build tasks, roads, ferries and water mains: building and checking a graph, a build order and the cycle that breaks it, the groups a graph falls into, a minimum spanning tree, shortest paths and distances with negative weights, an exact maximum flow, a graph kept in a file with `encode.base64` and read back, and what the words refuse: weights that are not finite, wrong types named in the message, and `found=false` where the reference's `graph.path` crashes. Every answer in node order, so two runs print the same. The example for graphs. |
| [`object_oriented/`](object_oriented/) | Every part of Bund's object system, over shapes, a duck, small class trees and the built-in classes: defining, registering and resolving a class, objects, fields and methods, constructors and the order they run in, inheritance and multiple inheritance with the first match winning, a method written once that each object answers in its own way, the base classes' `.id`, `.timestamp`, `str` and `.template`, the classes that wrap one value with `wrap`, `unwrap`, `is` and `#`, `List`, `Floats` and `Intervals`, and what Bund2 adds: `<class> !`, `?is` and the workbench forms. The example for objects. |
| [`logic_demo/`](logic_demo/) | RFC-0013's seven worked examples of logic programming, run unattended: facts and a rule asked three ways, bridges that run Bund inside a rule, a graph word as a generator, a predicate made into a word, an expert system whose replies are seeded, a left-recursive predicate tabled and a KB saturated, and SEND + MORE = MONEY by constraint propagation. `expected.txt` is what it prints, and a test compares the two. The example for `kb.` words. |
| [`logic_programming/`](logic_programming/) | The Zebra Puzzle solved twice, by search over a list of houses and by CLP(FD) constraints over house numbers, with each part written in its own namespace, a named stack: `@lists` a small list library, `@search` and `@constraints` the two models, built from their stacks by `kb.consult*` and joined by `kb.merge`, and `@answers` where `move` brings both answers to be compared. `expected.txt` is what it prints, and a test compares the two. The example for named stacks with `kb.` words. |
| [`smysl_demo/`](smysl_demo/) | A SMYSL library about why an old mill grinds slowly, formed from Bund one MAP at a time and from SMYSL's own syntax, researched by its grounds and salience, a ground retracted, queried with `smysl.query` and the `smysl` conditional, written back out as text, then made a knowledge base with `smysl.kb` and reasoned over with `smysl.prove`, which writes its proof into the library as a grounded `finding`. Needs a `bund2` built with `--features smysl`; each run starts from no library. `expected.txt` is what it prints, and a test compares the two. The example for SMYSL corpora. |
| [`smysl/`](smysl/) | SMYSL and logic programming together, over why a village well ran dry: a library formed from a Markdown text, from SMYSL's own syntax and from Bund MAPs; checked, written out and parsed back; researched by lineage, salience and budget; a dossier and measures; every query shape; then the library as a knowledge base, with CLP(FD) over its ranks, tabled rules, a predicate as a word, bridges that call `smysl.trace` while solving, saturation and askable goals; `smysl.prove` writing findings, a proof by negation and a cited program fact back into the library, a rule resting on those findings, and a retraction the facts then show. Needs a `bund2` built with `--features smysl`. `expected.txt` and `expected.stderr.txt` are what it prints, and a test compares them. The long tour of SMYSL with `kb.` words. |
| [`smysl_demo_full/`](smysl_demo_full/) | Logic programming and SMYSL together with a local model, over why a reservoir turned green: a report and a Markdown text read by the model and committed when clean, a question answered over its dossier; the analyst's own units, checked, researched, measured and queried; every `kb.` word, from a KB written in a named stack and edited on the workbench, through control, bridges, tabling, saturation, an expert system that asks and proof trees, to a remediation plan by CLP(FD); and `smysl.prove` writing findings over the analyst's units and the model's back into the library, then a retraction and what it shakes. Needs a `bund2` built with `--features smysl-ollama` and a local Ollama with `llama3.2`. A model's answers are not fixed, so there is no `expected.txt`. Every `smysl.` and `kb.` word in one program. |
| [`threads_demo/`](threads_demo/) | Several Bund VMs, each on its own thread, joined by the local bus: a worker pool, where a driver VM sends Fibonacci jobs to a channel that four worker VMs share and reads their answers back as MAPs, and a pipeline, where numbers pass through a squaring VM and a summing VM and come back as running sums. Every VM runs Bund; the Rust host, a workspace binary, only starts them with `bund2_async::host::Host` and waits. The pool's order of answers varies between runs and its total does not; the pipeline prints the same lines every run. The example for embedding Bund2 and for the bus between VMs. |
| [`threads_demo_inner/`](threads_demo_inner/) | The same pool and pipeline with no Rust: one `demo.bund` starts its worker and stage VMs with `vm.spawn`, giving each its name, or its inbox, outbox and step, as start-up values, and joins them with `vm.join`, whose answer is the VM's final stack, a worker's name and how many jobs it handled. The example for the `vm.` words (D249). |
| [`biomath/`](biomath/) | RFC-0015's five worked examples of biomathematics and genetics, and a rule base over them: Hardy–Weinberg's exact test and an FDR correction, a primer's reverse complement and protein, eight Wright–Fisher replicates each in its own seeded VM on its own thread, an SIR epidemic by Dormand–Prince checked against the relation its final size comes from, a Leslie matrix's growth rate and stable stages, and rules that call `popgen.hwe` and tests through bridges. Every draw is seeded, so `expected.txt` is what it prints, and a test compares the two. The example for the `math.`, `stat.`, `bio.`, `popgen.`, `linalg.` and `ode.` words. |
| [`frames/`](frames/) | RFC-0017's frames, factors and missing values over a small dose trial: CSV text read into a frame with its gaps as NONE and a factor column, complete rows, a filter and a stable sort, `frame.aggregate` under `"omit"` and the refusal under `"refuse"`, inner and left joins, `frame.matrix` into `stat.lm`, CSV written back out, and where NONE can and cannot come from. Nothing is random, so `expected.txt` is what it prints, and a test compares the two. The example for the `frame.` and `na` words. |
| [`models/`](models/) | RFC-0018's models over frames: the dose trial of `frames/` coded as a design by `model.matrix`, fitted by `fit.lm`, checked by its residuals, leverages and Cook's distances, and predicted at new rows with confidence and prediction intervals, a site it never saw refused; then Dobson's trial, R's `glm` example, as a Poisson `fit.glm`, its outcome-only model compared by `model.compare`, and `model.anova`'s sequential table. Nothing is random, so `expected.txt` is what it prints, and a test compares the two. The example for the `model.`, `fit.lm` and `fit.glm` words. |
| [`inference/`](inference/) | RFC-0019's study, from planning to a likelihood: a three-diet trial's sample size from `power.t` and `power.anova`, its groups checked by Shapiro–Wilk, compared by the one-way F with η² and ω², Tukey's HSD and Cohen's d with its interval; diet 2's mean bootstrapped with percentile and BCa intervals and jackknifed, diets 1 and 2 permuted exactly and by Monte Carlo; and two models fitted by `fit.mle`, a normal against its closed form and an exponential rate with its profile interval. Every draw is seeded, so `expected.txt` is what it prints, and a test compares the two. The example for the `power.` and `boot.` words and `fit.mle`. |
| [`multivariate/`](multivariate/) | RFC-0020's multivariate words and density estimate over Anderson's irises: CSV text read into a frame and taken as a MATRIX by `frame.matrix`; principal components by `mva.pca`; an average-linkage tree from `cluster.dist` and `cluster.hclust`, cut by `cluster.cut` and counted against the species by `frame.aggregate`, and seeded `cluster.kmeans`; `stat.test.manova` under Pillai and Wilks; `mva.lda` and `mva.lda.predict`, the flowers classified and one new flower placed; and petal length's bandwidths by `stat.bw` and its density by `stat.density`. Every number but k-means's is R 4.6.2's, `expected.txt` is what it prints, and a test compares the two. The example for the `mva.` and `cluster.` words. |
| [`series_survival/`](series_survival/) | RFC-0021's time-series and survival words over three of R's data sets: Lake Huron's level fitted as an AR(2) by `ts.arima`, its residuals tested by Ljung–Box with `stat.test.box` and five years forecast by `ts.arima.predict`; `aml`'s relapse times read from CSV into a frame, a Kaplan–Meier curve per group by `surv.km` and the groups compared by `stat.test.logrank`; and `lung`'s survival coded by `model.matrix` and regressed on age and sex by `surv.cox`. Every number is R 4.6.2's with survival 3.8-12, `expected.txt` is what it prints, and a test compares the two. The example for the `ts.` and `surv.` words. |
| [`mixed_mcmc/`](mixed_mcmc/) | RFC-0022's mixed models and MCMC over R's `Orthodont`: the children's growth curves read from CSV and fitted by `fit.lme`, a line per child about the population's, every number R 4.6.2's with nlme 3.1-171; then the distances at age 14 as a small Bayesian model, a log posterior written as a lambda, sampled by `mcmc.metropolis` and `mcmc.slice`, four chains each seeded from `rng.derive`, and checked by `mcmc.ess` and `mcmc.rhat` and against the exact posterior. Every draw is seeded, so `expected.txt` is what it prints, and a test compares the two. The example for `fit.lme` and the `mcmc.` words. |
| [`glmm_mcmc/`](glmm_mcmc/) | RFC-0023's generalised linear mixed models and chain summaries over MASS's `bacteria`: the tests read from CSV, the treatment made a factor by `frame.factor`, and a positive test fitted on treatment and week by `fit.glmm`, MASS's `glmmPQL`, an intercept per child, every number R 4.6.2's with MASS 7.3-66; then the chance of a positive test before and after week 2 as a small Bayesian logistic model, sampled by `mcmc.slice`, four chains each seeded from `rng.derive`, and summarised by `mcmc.summary`, `mcmc.hpd` and `mcmc.geweke` and checked against the exact posterior. Every draw is seeded, so `expected.txt` is what it prints, and a test compares the two. The example for `fit.glmm` and the chain summaries. |
| [`epistemic_ledger/`](epistemic_ledger/) | RFC-0024's provenance and explanation over a knowledge base, on the outside draft's harbour ledger: four ships' dues derived by a rule, each fact tagged with a certainty by `kb.tag` under the `certainty` ring so a due answers the least certainty of its premises, each ship audited by `kb.verdict`, and the heron, whose cargo has no rate yet, reported as `unfounded` with the call nothing answered rather than left out; the day's total by `findall` inside the KB. Nothing is random, so `expected.txt` is what it prints, and a test compares the two. The example for `kb.ring`, `kb.tag` and `kb.verdict`. |

## Running an example

Any of them runs straight from its source, with `bund2` built:

    bund2 bund_examples/fibonacci/fibonacci.bund --n 20
    bund2 bund_examples/bund_repl/repl.bund
    bund2 bund_examples/bundsh/bundsh.bund
    bund2 bund_examples/bundsh/bundsh_b.bund
    bund2 bund_examples/jit_vs_tier0/kernel.bund --n 1000000
    cd bund_examples/csv_stats && bund2 stats.bund --column humidity
    cd bund_examples/profiler_demo && mkdir -p profiles && \
        bund2 script --profile profiles/end --file demo.bund -- --out profiles
    bund2 bund_examples/graph_demo/demo.bund
    cd bund_examples/object_oriented && bund2 demo.bund
    cd bund_examples/logic_demo && bund2 demo.bund
    cd bund_examples/logic_programming && bund2 zebra.bund
    cd bund_examples/smysl_demo && rm -rf mill && bund2 demo.bund   # a --features smysl build
    cd bund_examples/smysl && rm -rf ashby && bund2 demo.bund       # a --features smysl build
    cd bund_examples/smysl_demo_full && rm -rf fenwick && bund2 demo.bund   # smysl-ollama, and Ollama
    cd bund_examples/threads_demo_inner && bund2 demo.bund
    cd bund_examples/biomath && bund2 demo.bund
    cd bund_examples/frames && bund2 demo.bund
    cd bund_examples/models && bund2 demo.bund
    cd bund_examples/inference && bund2 demo.bund
    cd bund_examples/multivariate && bund2 demo.bund
    cd bund_examples/series_survival && bund2 demo.bund
    cd bund_examples/mixed_mcmc && bund2 demo.bund
    cd bund_examples/glmm_mcmc && bund2 demo.bund
    cd bund_examples/epistemic_ledger && bund2 demo.bund

`threads_demo` is the one example with a Rust host, an embedding of Bund2.
It runs as a workspace binary:

    cargo run -p threads_demo -- 4

With the bare path, everything after it belongs to the program. The
`script --file` form takes the program's arguments after `--`:

    bund2 script --file bund_examples/fibonacci/fibonacci.bund -- --n 20

## Building one

Each `Makefile` builds `bund2` itself in release mode, then runs
`bund2 build --file <program> --output <binary>`:

    cd bund_examples/fibonacci && make
    ./fibonacci --n 25

`bund2 build` compiles nothing. It copies the `bund2` executable and writes the
program's text, deflated, into a region reserved inside every `bund2` binary;
the copy runs the program it finds in its own memory, and hands it the whole
command line. No Rust toolchain, C compiler or linker is needed on the machine
doing the building. On macOS the copy is re-signed with the system's
`codesign`; on Linux nothing more is needed. `bund2 build --inspect <binary>`
prints what a built binary carries: its program's size, the restrictions it
was built with, the `bund2` that built it and the oracle it conformed to.

A bundle carries whatever runtime built it, so the same program can be built
twice. `fibonacci/` and `jit_vs_tier0/` both do that: their Makefiles build a
second `bund2` with `--features jit` in its own target directory,
`target/jit`, and make a second bundle from it, so `make bench-jit` in the
first and `make bench` in the second time the Tier 0 interpreter and the
Cranelift JIT on one and the same program.

Every `Makefile` includes `toolchain.mk`, which builds with the Rust
release `rust-toolchain.toml` pins even when the shell sets its own
`RUSTUP_TOOLCHAIN`, as `mise` does. No override is needed.

## Adding one

Make a directory, put the program in it, copy a `Makefile` from a neighbour and
change the file names (keep its `include` of `toolchain.mk`), and write a `README.md` that says what the program does
and how it does it. Add the built binary's name to the directory's
`.gitignore`, as the others do. Then add a row to the table above.
