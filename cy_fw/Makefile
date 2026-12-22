SHELL := /bin/bash
ROOT := $(CURDIR)
REPO_ROOT := $(abspath $(CURDIR)/..)
COYOTE ?= $(REPO_ROOT)/target/release/coyote-apple
FUZZ_INPUTS ?= 100000

.PHONY: clean build synth slice lift uncall prove fuzz seal score verify_cy_fw all

all: slice lift uncall prove fuzz seal score verify_cy_fw

build: build/cy_fw_synth_headers build/cy_fw_slice build/cy_fw_lift build/cy_fw_fuzz build/cy_fw_prove build/verify_proof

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

synth: build/cy_fw_synth_headers
	./build/cy_fw_synth_headers "$(ROOT)"

slice: build/cy_fw_slice
	./build/cy_fw_slice "$(ROOT)"

lift: synth build/cy_fw_lift
	COYOTE_APPLE_BIN="$(COYOTE)" ./build/cy_fw_lift "$(ROOT)"

uncall:
	python3 tools/cy_fw_uncall.py

prove: build/cy_fw_prove build/verify_proof
	COYOTE_APPLE_BIN="$(COYOTE)" ./build/cy_fw_prove "$(ROOT)"

fuzz: build/cy_fw_fuzz
	@mkdir -p build
	@printf '(version 1)\n(allow default)\n(deny file-read* (subpath "$(ROOT)/ground_truth"))\n(deny network*)\n' > build/fuzz.sandbox
	/usr/bin/sandbox-exec -f build/fuzz.sandbox \
	  ./build/cy_fw_fuzz --root "$(ROOT)" --deny-read "$$PWD/ground_truth" --inputs $(FUZZ_INPUTS)

seal:
	python3 tools/seal_bundles.py

score: seal
	python3 tools/score_cy_fw.py

verify_cy_fw: build/verify_proof
	@mkdir -p build
	python3 tools/verify_cy_fw.py

clean:
	rm -rf build
