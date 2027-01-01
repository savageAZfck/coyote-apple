# Pure-Rust sixth-stratum proof target. No Python, no network, $0 API cost.

SHELL := /bin/bash
CARGO ?= cargo
QUANTUM_OUT ?= target/quantum_prove

.PHONY: prove quantum-test full-width-check revcheck cy-fw-build cy-fw-synth cy-fw-slice cy-fw-lift cy-fw-uncall cy-fw-prove cy-fw-fuzz cy-fw-seal cy-fw-score cy-fw-verify cy-fw-clean linux-check linux-build linux-verify linux-package

prove: full-width-check quantum-test
	$(CARGO) build --quiet
	./target/debug/coyote-apple quantum prove --curve all --profile minimize-t --window 4 --out $(QUANTUM_OUT)
	./target/debug/coyote-apple quantum dag --curve P-256 --profile minimize-width --window 1 >/dev/null
	./target/debug/coyote-apple quantum dag --curve P-256 --profile minimize-depth --window 8 >/dev/null
	./target/debug/coyote-apple quantum cost --curve P-256 --profile minimize-t --window 4 --arch planar --markdown >/dev/null
	./target/debug/coyote-apple quantum executor-check >/dev/null
	./target/debug/coyote-apple revcheck examples/arx_mv.cy --tol 0

# Required full-width gate-execution checks across P-192..P-521.
# Runs every test whose name contains full_width (arithmetic, point add,
# scalar multiplication). The general quantum suite skips these so prove
# runs each test exactly once.
full-width-check:
	$(CARGO) test --bin coyote-apple full_width -- --nocapture --test-threads=1

quantum-test:
	$(CARGO) test --bin coyote-apple quantum -- --nocapture --skip full_width

revcheck:
	./target/debug/coyote-apple revcheck examples/arx_mv.cy --tol 0

# cy-fw — fail-closed Linux driver/bus slice lift, proof, and fuzz pipeline.
CY_FW ?= $(CURDIR)/cy_fw
CY_FW_COYOTE ?= $(CURDIR)/target/release/coyote-apple

cy-fw-build:
	$(MAKE) -C $(CY_FW) build COYOTE=$(CY_FW_COYOTE)

cy-fw-synth:
	$(MAKE) -C $(CY_FW) synth COYOTE=$(CY_FW_COYOTE)

cy-fw-slice:
	$(MAKE) -C $(CY_FW) slice COYOTE=$(CY_FW_COYOTE)

cy-fw-lift:
	$(MAKE) -C $(CY_FW) lift COYOTE=$(CY_FW_COYOTE)

cy-fw-uncall:
	$(MAKE) -C $(CY_FW) uncall COYOTE=$(CY_FW_COYOTE)

cy-fw-prove:
	$(MAKE) -C $(CY_FW) prove COYOTE=$(CY_FW_COYOTE)

cy-fw-fuzz:
	$(MAKE) -C $(CY_FW) fuzz COYOTE=$(CY_FW_COYOTE)

cy-fw-seal:
	$(MAKE) -C $(CY_FW) seal COYOTE=$(CY_FW_COYOTE)

cy-fw-score:
	$(MAKE) -C $(CY_FW) score COYOTE=$(CY_FW_COYOTE)

cy-fw-verify:
	$(MAKE) -C $(CY_FW) verify_cy_fw COYOTE=$(CY_FW_COYOTE)

cy-fw-clean:
	$(MAKE) -C $(CY_FW) clean COYOTE=$(CY_FW_COYOTE)

# Linux (musl) cross-build, verification, and packaging from macOS.
# Reproducible static binaries for x86_64 and aarch64; pinned SHA-256 inputs.
linux-check:
	./tools/linux_cross.sh check

linux-build:
	./tools/linux_cross.sh build

linux-verify: linux-build
	./tools/linux_verify.sh

linux-package: linux-build
	./tools/linux_cross.sh package
