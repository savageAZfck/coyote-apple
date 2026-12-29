SHELL := /bin/bash
ROOT := $(CURDIR)
COYOTE ?= $(HOME)/coyote-apple/target/release/coyote-apple
PROGS := fib checksum mulconst arx mixer fold permnet

.PHONY: all build test prove verify bench clean

all: prove

build:
	mkdir -p build artifacts/logs artifacts/nets artifacts/proofs artifacts/certs
	rustc -O --edition 2021 tools/revmachine.rs -o build/revmachine
	for p in $(PROGS); do \
		./build/revmachine gen programs/$$p.asm src/machine_$$p.cy > /dev/null; \
	done

test: build
	rustc --test --edition 2021 tools/revmachine.rs -o build/revmachine_tests
	./build/revmachine_tests

prove: test
	COYOTE="$(COYOTE)" bash tests/prove_machine.sh

verify: prove

bench: build
	./build/revmachine bench --nets artifacts/nets --iters 20 --json artifacts/bench.json

clean:
	rm -rf build artifacts
