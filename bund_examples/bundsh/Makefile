# Build a standalone `bundsh` binary from bundsh.bund, a shell whose language
# is Bund (RFC-0025 §S8, stage A).
#
#   make            build ./bundsh
#   make run        build it and start a session
#   make try        build it and drive one scripted session through a pipe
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

.PHONY: all run try clean FORCE

all: bundsh

# Cargo decides whether anything needs rebuilding.
$(BUND2): FORCE
	cd $(ROOT) && $(CARGO) build --release -p bund2-cli

bundsh: bundsh.bund $(BUND2)
	$(BUND2) build --file bundsh.bund --output $@

run: bundsh
	./bundsh

try: bundsh
	printf '1 2 +\nls\n!echo hello\n!ls | string.upper\nstack\nexit\n' | ./bundsh

clean:
	rm -f bundsh
