SHELL := /bin/bash
ROOT := $(CURDIR)
COYOTE ?= $(HOME)/coyote-apple/target/release/coyote-apple

.PHONY: all build gen prove verify bench fuzz clean

all: prove

build:
	mkdir -p build artifacts/logs artifacts/proofs artifacts/certs artifacts/netlists
	rustc -O --edition 2021 tools/revexchange_v2.rs -o build/revexchange

gen: build
	./build/revexchange gen "$(ROOT)"

prove: build
	COYOTE="$(COYOTE)" bash tests/prove_exchange.sh

verify: build
	./build/revexchange verify "$(ROOT)"
	cd "$(ROOT)" && shasum -a 256 -c artifacts/SHA256SUMS

bench: build
	./build/revexchange bench "$(ROOT)"

fuzz: build
	./build/revexchange fuzz "$(ROOT)" 200

clean:
	rm -rf build artifacts
