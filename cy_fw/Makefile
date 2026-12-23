SHELL := /bin/bash
ROOT := $(CURDIR)
REPO_ROOT := $(abspath $(CURDIR)/..)
COYOTE ?= $(REPO_ROOT)/target/release/coyote-apple
FUZZ_INPUTS ?= 100000

.PHONY: clean build synth slice lift uncall prove fuzz seal score verify_cy_fw all

all: slice lift uncall prove fuzz seal score verify_cy_fw

build: build/cy_fw_synth_headers build/cy_fw_slice build/cy_fw_lift build/cy_fw_fuzz build/cy_fw_prove build/verify_proof build/cy_fw_uncall build/seal_bundles build/score_cy_fw build/verify_cy_fw build/cy_fw_select build/merge_proofs

build/cy_fw_synth_headers: tools/cy_fw_synth_headers.rs
	@mkdir -p build
	rustc -O tools/cy_fw_synth_headers.rs -o $@

build/cy_fw_slice: tools/cy_fw_slice.rs
	@mkdir -p build
	rustc -O tools/cy_fw_slice.rs -o $@

build/cy_fw_lift: tools/cy_fw_lift.rs
	@mkdir -p build
	rustc -O tools/cy_fw_lift.rs -o $@

build/cy_fw_fuzz: tools/cy_fw_fuzz.rs
	@mkdir -p build
	rustc -O tools/cy_fw_fuzz.rs -o $@

build/cy_fw_prove: tools/cy_fw_prove.rs
	@mkdir -p build
	rustc -O tools/cy_fw_prove.rs -o $@

build/verify_proof: tools/verify_proof.c
	@mkdir -p build
	cc -O2 -std=c11 -Wall -Wextra tools/verify_proof.c -o $@

build/cy_fw_uncall: tools/cy_fw_uncall.rs
	@mkdir -p build
	rustc -O tools/cy_fw_uncall.rs -o $@

build/seal_bundles: tools/seal_bundles.rs
	@mkdir -p build
	rustc -O tools/seal_bundles.rs -o $@

build/score_cy_fw: tools/score_cy_fw.rs
	@mkdir -p build
	rustc -O tools/score_cy_fw.rs -o $@

build/verify_cy_fw: tools/verify_cy_fw.rs
	@mkdir -p build
	rustc -O tools/verify_cy_fw.rs -o $@

build/cy_fw_select: tools/cy_fw_select.rs
	@mkdir -p build
	rustc -O tools/cy_fw_select.rs -o $@

build/merge_proofs: tools/merge_proofs.rs
	@mkdir -p build
	rustc -O tools/merge_proofs.rs -o $@

synth: build/cy_fw_synth_headers
	./build/cy_fw_synth_headers "$(ROOT)"

slice: build/cy_fw_slice
	./build/cy_fw_slice "$(ROOT)"

lift: synth build/cy_fw_lift
	COYOTE_APPLE_BIN="$(COYOTE)" ./build/cy_fw_lift "$(ROOT)"

uncall: build/cy_fw_uncall
	COYOTE_APPLE_BIN="$(COYOTE)" ./build/cy_fw_uncall "$(ROOT)"

prove: build/cy_fw_prove build/verify_proof
	COYOTE_APPLE_BIN="$(COYOTE)" ./build/cy_fw_prove "$(ROOT)"

fuzz: build/cy_fw_fuzz
	@mkdir -p build
	@printf '(version 1)\n(allow default)\n(deny file-read* (subpath "$(ROOT)/ground_truth"))\n(deny network*)\n' > build/fuzz.sandbox
	/usr/bin/sandbox-exec -f build/fuzz.sandbox \
	  ./build/cy_fw_fuzz --root "$(ROOT)" --deny-read "$$PWD/ground_truth" --inputs $(FUZZ_INPUTS)

seal: build/seal_bundles
	./build/seal_bundles

score: seal build/score_cy_fw
	./build/score_cy_fw

verify_cy_fw: build/verify_proof build/verify_cy_fw
	@mkdir -p build
	./build/verify_cy_fw

clean:
	rm -rf build
