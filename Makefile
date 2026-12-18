.PHONY: help all clean test build release lint interrogate msrv-check fmt check-fmt markdownlint nixie \
	typecheck spelling test-workflow-contracts test-make-all verus-install verus verus-selftest \
	verus-mutation test-sse-clients

# The proof targets below are placed first so their install instructions sit
# beside the pins they describe. Without this, a bare `make` would install the
# verifier; the goal it ran before they existed is kept explicitly.
.DEFAULT_GOAL := test-workflow-contracts

TARGET ?= spycatcher-harness

CARGO_BIN ?= $(HOME)/.cargo/bin
LOCAL_BIN ?= $(HOME)/.local/bin
BUN_BIN ?= $(HOME)/.bun/bin
PATH := $(PATH):$(CARGO_BIN):$(BUN_BIN):$(LOCAL_BIN)
CARGO ?= $(firstword $(wildcard $(CARGO_BIN)/cargo) cargo)
BUILD_JOBS ?=
RUST_FLAGS ?=
RUST_FLAGS := -D warnings $(RUST_FLAGS)
# The build standard: every `rustflags` source in `.cargo/config.toml` carries
# the parallel frontend, and the Linux source adds `mold`. Assigning `RUSTFLAGS`
# replaces those sources outright, so the targets that assign it restate the
# flags here. The recipes add them to any inherited `RUSTFLAGS` (setup-rust
# exports one in CI) instead of replacing it. `make release` adds neither standard flag;
# coverage takes neither only when its caller exports `RUSTFLAGS`, as setup-rust
# does in CI.
STANDARD_THREADS_FLAG ?= -Zthreads=8
STANDARD_MOLD_FLAG ?= -Clink-arg=-fuse-ld=mold
BUILD_HOST_OS ?= $(shell uname -s)
# mold is added only when the machine doing the build is Linux (only Make can
# tell whether it has mold) and the compilation target is Linux too, which is
# the host unless `CARGO_BUILD_TARGET` names another triple. Android triples
# contain `-linux-` but report `target_os = "android"`, so they are not Linux.
STANDARD_TARGET_IS_LINUX = $(if $(CARGO_BUILD_TARGET),$(or $(filter host-tuple,$(CARGO_BUILD_TARGET)),$(and $(findstring -linux-,$(CARGO_BUILD_TARGET)),$(if $(findstring -android,$(CARGO_BUILD_TARGET)),,yes))),yes)
STANDARD_RUSTFLAGS = $(STANDARD_THREADS_FLAG)$(if $(filter Linux,$(BUILD_HOST_OS)),$(if $(STANDARD_TARGET_IS_LINUX), $(STANDARD_MOLD_FLAG)))
# Release builds add neither standard flag: assigning `RUSTFLAGS`, even to an
# empty inherited value, displaces every `rustflags` source in the
# configuration, and a caller's own value passes through untouched.
RELEASE_RUSTFLAGS = RUSTFLAGS="$${RUSTFLAGS-}"
# Debug builds keep a caller's exported flags and add the standard ones,
# since an inherited `RUSTFLAGS` would otherwise displace the configuration.
DEBUG_RUSTFLAGS = RUSTFLAGS="$${RUSTFLAGS:+$$RUSTFLAGS }$(STANDARD_RUSTFLAGS)"
# Gate targets also deny warnings, so they compose the caller's flags, the
# warning policy and the standard flags in one place.
GATE_RUSTFLAGS = RUSTFLAGS="$${RUSTFLAGS:+$$RUSTFLAGS }$(RUST_FLAGS) $(STANDARD_RUSTFLAGS)"
# A caller's flags compose with the baseline rather than replacing it, so
# `make lint RUSTDOC_FLAGS=...` cannot silently drop the warning policy.
RUSTDOC_FLAGS ?=
override RUSTDOC_FLAGS := --cfg docsrs -D warnings $(RUSTDOC_FLAGS)
CARGO_FLAGS ?= --all-targets --all-features
CLIPPY_FLAGS ?= $(CARGO_FLAGS) -- $(RUST_FLAGS)
TEST_FLAGS ?= $(CARGO_FLAGS)
TEST_CMD := $(if $(shell $(CARGO) nextest --version 2>/dev/null),nextest run,test)
# The ignored SSE client suite runs only through its own target. nextest and
# `cargo test` place "run ignored tests only" differently: nextest takes the
# test-binary selector before its own flag, while `cargo test` needs the flag
# after `--`. Both forms are spelled here rather than assumed; CI has no
# nextest, so the `cargo test` form is the one it uses.
HAVE_NEXTEST := $(shell $(CARGO) nextest --version 2>/dev/null)
MDLINT ?= $(shell command -v markdownlint-cli2 2>/dev/null || printf '%s' "$$HOME/.bun/bin/markdownlint-cli2")
# `make fmt` and `make check-fmt` call mdtablefix directly. `--git` selects the
# Markdown files Git tracks and `--include-untracked` adds the untracked files
# Git does not ignore, so a new document is formatted before it is staged.
# Both modes need mdtablefix 0.6.0 or later; CI pins the version at the
# install-mdtablefix step.
MDTABLEFIX ?= mdtablefix
MDTABLEFIX_SELECT = --git --include-untracked
MDTABLEFIX_RULES = --wrap --renumber --breaks --ellipsis --fences
NIXIE ?= nixie
WHITAKER ?= $(firstword $(wildcard $(LOCAL_BIN)/whitaker) whitaker)
UV ?= uv
UV_ENV = UV_CACHE_DIR=.uv-cache UV_TOOL_DIR=.uv-tools

# Python lives in the `make all` contract test under tests/ and the Verus
# tooling under scripts/. Interrogate scans each target recursively, subject to
# its default exclusions.
INTERROGATE_VERSION ?= 1.7.0
INTERROGATE_TARGETS ?= tests scripts
# Level 2 prints a MISSED row per undocumented definition, which the
# `interrogate` target fails on: the rounded percentage alone can pass a lone gap.
INTERROGATE_FLAGS ?= -vv --fail-under 100
INTERROGATE ?= $(UV_ENV) $(UV) tool run --python 3.13 --from 'interrogate==$(INTERROGATE_VERSION)' interrogate

# The CV-005 CodeScene contracts live in shared-actions and run from a full
# commit, so a fix is a pin bump. `.github/cv005.toml` holds this repository's
# only parameters.
CV005_CONTRACTS_REF ?= 88977798a5c3bae1549afb99642529488c665276
CV005_CONTRACTS = $(UV_ENV) $(UV) tool run --python 3.13 \
	--from 'git+https://github.com/leynos/shared-actions@$(CV005_CONTRACTS_REF)\#subdirectory=packages/cv005-contracts' \
	cv005-contracts

TYPOS_CONFIG_BUILDER_VERSION ?= v0.1.3
TYPOS_CONFIG_BUILDER = $(UV_ENV) $(UV) tool run --python 3.14 --from \
	"git+https://github.com/leynos/typos-config-builder.git@$(TYPOS_CONFIG_BUILDER_VERSION)" \
	typos-config-builder

# Proof tooling. The Verus release and the `rust-prover-tools` runner are both
# pinned in `tools/`; CI installs the prover through the shared action, and a
# developer runs `make verus-install` once. The proof targets install nothing.
# `rust-prover-tools` at the pin declares Python>=3.14 in its package metadata,
# so a 3.13 interpreter cannot resolve it.
PROVER_TOOLS ?= $(UV_ENV) $(UV) tool run --python 3.14 \
	--from git+https://github.com/leynos/rust-prover-tools@$(shell cat tools/rust-prover-tools/REF) prover-tools
# `PROVER_RUN` is the pinned runner without path flags. `verus-mutation` hands
# it to the gate, which appends `--repo-root` and `--proof-file` itself so the
# pin resolves under the repository while the compile targets a scratch copy.
PROVER_RUN ?= env -u RUSTUP_TOOLCHAIN $(PROVER_TOOLS) verus run --no-install-missing
VERUS_RUN ?= $(PROVER_RUN) --repo-root .
VERUS_PROOF_FILE ?= verus/lib.rs
VERUS_SMOKE_FILE ?= verus/smoke.rs

verus-install: ## Install the pinned Verus verifier for local proof runs
	$(PROVER_TOOLS) verus install --repo-root .

verus: ## Verify the production-used frame kernel
	$(VERUS_RUN) --proof-file $(VERUS_PROOF_FILE)

verus-selftest: ## Confirm Verus rejects a deliberately false proof
	@output="$$(mktemp)"; \
	if $(VERUS_RUN) --proof-file $(VERUS_SMOKE_FILE) >"$$output" 2>&1; then \
		cat "$$output"; rm -f "$$output"; \
		echo "Verus smoke proof unexpectedly succeeded" >&2; exit 1; \
	fi; \
	if ! grep -Fq "Verus proofs failed" "$$output"; then \
		cat "$$output"; rm -f "$$output"; \
		echo "Verus smoke proof did not reach the verifier" >&2; exit 1; \
	fi; \
	cat "$$output"; rm -f "$$output"

verus-mutation: ## Confirm each kernel mutant is rejected with its predicate named
	$(UV_ENV) $(UV) run --python 3.13 --no-project --with 'cyclopts>=2.9' \
		--with plumbum python -m unittest discover -s scripts/tests
	PROVER_RUN='$(PROVER_RUN)' $(UV_ENV) $(UV) run --python 3.13 --no-project \
		scripts/verus_frame_mutation.py .

test-sse-clients: ## Run the OpenAI Python SDK compatibility check
ifdef HAVE_NEXTEST
	$(GATE_RUSTFLAGS) $(CARGO) nextest run --run-ignored only --test sse_python_client
else
	$(GATE_RUSTFLAGS) $(CARGO) test --test sse_python_client -- --ignored
endif

test-workflow-contracts: ## Check the CV-005 CodeScene workflow contracts
	$(CV005_CONTRACTS) check --repository .

test-make-all: ## Verify the comprehensive Make gate and its sequencing
	$(UV_ENV) $(UV) run --python 3.13 --no-project python tests/test_make_all.py

build: target/debug/$(TARGET) ## Build debug binary
release: target/release/$(TARGET) ## Build release binary

# The comprehensive check shares Cargo's cache and target directory across gates.
# Keep its prerequisites serial even when a caller supplies `make -j`.
.NOTPARALLEL: all
all: check-fmt lint test spelling test-workflow-contracts ## Perform a comprehensive check of code

clean: ## Remove build artefacts
	$(CARGO) clean

test: ## Run tests with warnings treated as errors
	$(GATE_RUSTFLAGS) $(CARGO) $(TEST_CMD) $(TEST_FLAGS) $(BUILD_JOBS)
	$(GATE_RUSTFLAGS) $(CARGO) test --doc --workspace --all-features

target/%/$(TARGET): ## Build binary in debug or release mode
	$(if $(findstring release,$(@)),$(RELEASE_RUSTFLAGS),$(DEBUG_RUSTFLAGS)) $(CARGO) build $(BUILD_JOBS) $(if $(findstring release,$(@)),--release) --bin $(TARGET)

# Interrogate rounds its percentage to one decimal, so `--fail-under 100` alone
# can pass a lone gap in a large repository; fail on any MISSED row as well.
interrogate: ## Enforce complete Python docstring coverage
	@report="$$($(INTERROGATE) $(INTERROGATE_FLAGS) $(INTERROGATE_TARGETS))"; \
	  status=$$?; \
	  printf '%s\n' "$$report"; \
	  test "$$status" -eq 0 || exit "$$status"; \
	  if printf '%s\n' "$$report" | grep -q '| *MISSED *|'; then \
	    printf '%s\n' 'interrogate: undocumented definitions remain; see the MISSED rows above' >&2; \
	    exit 1; \
	  fi

lint: yamllint actionlint ## Run Clippy, the Whitaker Dylint suite and the docstring gate, warnings denied
	$(MAKE) --no-print-directory interrogate
	$(GATE_RUSTFLAGS) RUSTDOCFLAGS="$(RUSTDOC_FLAGS)" $(CARGO) doc --no-deps
	$(GATE_RUSTFLAGS) $(CARGO) clippy $(CLIPPY_FLAGS)
	PATH="$(CARGO_BIN):$(LOCAL_BIN):$$PATH" $(GATE_RUSTFLAGS) $(WHITAKER) --all -- $(CARGO_FLAGS)

typecheck: ## Type-check without building
	$(GATE_RUSTFLAGS) $(CARGO) check $(CARGO_FLAGS)

# The published floor is stable, which rejects the build standard's `-Z`
# flags. The recipe passes the caller's `RUSTFLAGS` through untouched (empty
# when unset, so a local run never reads the configured `-Z` flags), so CI keeps
# the warning policy the toolchain action exports.
MSRV_TOOLCHAIN ?= 1.89.0

msrv-check: ## Check every target on the minimum supported Rust version
	$(RELEASE_RUSTFLAGS) $(CARGO) +$(MSRV_TOOLCHAIN) check --locked --workspace --all-targets --all-features

fmt: ## Format Rust and Markdown sources
	$(CARGO) fmt --all
	$(MDTABLEFIX) --in-place $(MDTABLEFIX_SELECT) $(MDTABLEFIX_RULES)
	$(MDLINT) --fix "**/*.md"

check-fmt: ## Verify formatting
	$(CARGO) fmt --all -- --check
	$(MDTABLEFIX) --check $(MDTABLEFIX_SELECT) $(MDTABLEFIX_RULES)

markdownlint: spelling ## Lint Markdown files and enforce spelling
	$(MDLINT) "**/*.md" "#.uv-cache" "#.uv-tools"

spelling: ## Enforce en-GB-oxendict spelling
	$(TYPOS_CONFIG_BUILDER) gate --repository .

nixie: ## Validate Mermaid diagrams
	$(NIXIE) --no-sandbox

help: ## Show available targets
	@grep -E '^[a-zA-Z_-]+:.*?##' $(MAKEFILE_LIST) | \
	awk 'BEGIN {FS=":"; printf "Available targets:\n"} {printf "  %-20s %s\n", $$1, $$2}'

YAMLLINT ?= yamllint
ACTIONLINT ?= actionlint

.PHONY: yamllint actionlint

# yamllint reads `.yamllint.yml`, which extends `.yamllint-estate.yml`, and
# resolves that path against the current directory, so run it from the root.
yamllint: SHELL := bash
yamllint: .SHELLFLAGS := -eo pipefail -c
yamllint: ## Lint every tracked YAML file strictly
	git ls-files -z '*.yml' '*.yaml' | xargs -0 -r $(YAMLLINT) --strict --

actionlint: ## Lint the GitHub Actions workflows, including their shell scripts
	$(ACTIONLINT)
