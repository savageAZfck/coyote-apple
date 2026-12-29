SHELL := /bin/bash
ROOT := $(CURDIR)
COYOTE ?= $(HOME)/coyote-apple/target/release/coyote-apple

.PHONY: all build gen test prove verify bench clean

all: prove

build:
	mkdir -p build artifacts/logs artifacts/certs artifacts/proofs docs
	rustc -O --edition 2021 tools/reverse_earth.rs -o build/reverse_earth
	chmod +x tests/*.sh tools/verify_proof_c11

test: build
	rustc --test -O --edition 2021 tools/reverse_earth.rs -o build/reverse_earth_tests
	./build/reverse_earth_tests

gen: build
	./build/reverse_earth emit

prove: build
	COYOTE="$(COYOTE)" bash tests/prove_earth.sh

verify: build
	COYOTE="$(COYOTE)" bash tests/verify_earth.sh

bench: build
	./build/reverse_earth bench --steps 100000 > artifacts/bench.json
	cat artifacts/bench.json

clean:
	rm -rf build artifacts
	rm -f src/shallow_water.cy src/sw_core.cy SHA256SUMS
