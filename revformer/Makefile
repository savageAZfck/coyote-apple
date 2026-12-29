SHELL := /bin/bash
ROOT := $(CURDIR)
COYOTE ?= $(HOME)/coyote-apple/target/release/coyote-apple

.PHONY: all build train test prove selftest bench verify clean

all: prove

build:
	mkdir -p build artifacts/logs artifacts/proofs artifacts/certs src
	rustc -O --edition 2021 tools/revformer.rs -o build/revformer
	chmod +x tests/*.sh

train: build
	./build/revformer train data/corpus.txt artifacts

selftest: build
	./build/revformer selftest

test: build
	rustc --test --edition 2021 tools/revformer.rs -o build/revformer_tests
	./build/revformer_tests

prove: build
	COYOTE="$(COYOTE)" bash tests/prove_revformer.sh

bench: build
	./build/revformer bench data/corpus.txt artifacts --samples 500 | tee artifacts/bench.log

verify: build
	shasum -a 256 -c artifacts/SHA256SUMS

clean:
	rm -rf build
	rm -rf artifacts
	mkdir -p artifacts
