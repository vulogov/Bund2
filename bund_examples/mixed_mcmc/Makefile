# RFC-0022's Orthodont growth curves by fit.lme, and a small Bayesian model
# sampled by both samplers and checked by mcmc.ess and mcmc.rhat.
#
#   make         run demo.bund
#   make check   run it and compare with expected.txt
#   make clean

ROOT    := $(abspath ../..)
include $(ROOT)/bund_examples/toolchain.mk
CARGO   ?= cargo
BUND2   := $(ROOT)/target/release/bund2

.PHONY: all run check clean FORCE

all: run

# Cargo decides whether anything needs rebuilding.
$(BUND2): FORCE
	cd $(ROOT) && $(CARGO) build --release -p bund2-cli

run: $(BUND2)
	$(BUND2) demo.bund < /dev/null

check: $(BUND2)
	$(BUND2) demo.bund < /dev/null > run.txt
	cmp run.txt expected.txt && echo "the run printed expected.txt"

clean:
	rm -f run.txt
