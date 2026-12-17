# Build standalone binaries of bundsh, a shell whose language is Bund
# (RFC-0025 §S8): ./bundsh from bundsh.bund, stage A, and ./bundsh-b from
# bundsh_b.bund, stage B.
#
#   make            build ./bundsh and ./bundsh-b
#   make run        build stage A and start a session
#   make run-b      build stage B and start a session
#   make try        build stage A and drive one scripted session through a pipe
#   make try-b      the same for stage B
#   make clean
#
# `bund2 build` copies the bund2 binary that runs it and writes the program,
# deflated, into a region reserved inside that copy, so the bundle carries
# whatever runtime built it. Nothing is compiled: no Rust toolchain, C
# compiler or linker is needed here, only `bund2`.

ROOT   := $(abspath ../..)
include $(ROOT)/bund_examples/toolchain.mk
CARGO  ?= cargo

BUND2  := $(ROOT)/target/release/bund2

.PHONY: all run run-b try try-b clean FORCE

all: bundsh bundsh-b

# Cargo decides whether anything needs rebuilding.
$(BUND2): FORCE
	cd $(ROOT) && $(CARGO) build --release -p bund2-cli

bundsh: bundsh.bund $(BUND2)
	$(BUND2) build --file bundsh.bund --output $@

bundsh-b: bundsh_b.bund $(BUND2)
	$(BUND2) build --file bundsh_b.bund --output $@

run: bundsh
	./bundsh

run-b: bundsh-b
	./bundsh-b

try: bundsh
	printf '1 2 +\nls\n!echo hello\n!ls | string.upper\nstack\nexit\n' | ./bundsh

try-b: bundsh-b
	printf 'ls -l\ncd ..\npwd\ncd -\n!echo hello\n!exit 3\nstatus\nexport X=1\nenv X\nwhich sh\n| 3 1 2 fold\npipe sort\nexit\n' | ./bundsh-b

clean:
	rm -f bundsh bundsh-b
