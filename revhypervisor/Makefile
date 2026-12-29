SHELL := /bin/bash
ROOT := $(CURDIR)
COYOTE ?= $(HOME)/coyote-apple/target/release/coyote-apple

.PHONY: all build gen test prove verify bench clean

all: prove

build:
	mkdir -p build artifacts/logs artifacts/proofs artifacts/netlists artifacts/certs
	rustc -O --edition 2021 tools/gen_hypervisor.rs -o build/gen_hypervisor
	rustc -O --edition 2021 tools/hv_shell.rs -o build/hv_shell
	chmod +x tools/verify_proof_c11

gen: build
	./build/gen_hypervisor "$(ROOT)"

test: build
	rustc --test --edition 2021 tools/gen_hypervisor.rs -o build/gen_hypervisor_tests
	./build/gen_hypervisor_tests
	rustc --test --edition 2021 tools/hv_shell.rs -o build/hv_shell_tests
	./build/hv_shell_tests

prove: build
	COYOTE="$(COYOTE)" bash tests/prove_hypervisor.sh

verify: build
	(cd artifacts && shasum -a 256 -c SHA256SUMS)
	COYOTE="$(COYOTE)" ./build/hv_shell verify --out "$(ROOT)/artifacts"

bench: build
	./build/hv_shell bench --out "$(ROOT)/artifacts" --iters 200 | tee artifacts/logs/bench.log

clean:
	rm -rf build
