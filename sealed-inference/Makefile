SHELL := /bin/bash
ROOT := $(CURDIR)
COYOTE ?= $(HOME)/coyote-apple/target/release/coyote-apple
B := $(ROOT)/build

.PHONY: all build gen test prove verify bench clean

all: prove

build:
	mkdir -p build artifacts artifacts/runs artifacts/logs artifacts/certs
	rustc -O --edition 2021 tools/gen_model.rs -o $(B)/gen_model
	cd tools/protocol && cargo build --release --offline
	cp tools/protocol/target/release/sealed-server $(B)/
	cp tools/protocol/target/release/sealed-client $(B)/
	cp tools/protocol/target/release/sealed-selftest $(B)/
	chmod +x $(B)/sealed-server $(B)/sealed-client $(B)/sealed-selftest $(B)/gen_model

gen: build
	$(B)/gen_model

test: build gen
	$(B)/gen_model --check
	cd tools/protocol && cargo test --release --offline

prove: build gen test
	COYOTE="$(COYOTE)" bash tests/prove_sealed.sh

verify:
	cd artifacts && shasum -a 256 -c SHA256SUMS

bench: prove
	./build/sealed-selftest params
	cat artifacts/bench.json

clean:
	rm -rf build artifacts coyote_out
