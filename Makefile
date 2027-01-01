.PHONY: help all clean test build release lint interrogate msrv-check fmt check-fmt markdownlint nixie \
	typecheck spelling test-workflow-contracts test-make-all install-verus verus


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
# Every uv call goes through the vendored helper, which cleans the environment,
# uses the global uv cache, runs offline first and goes online at most once. See
# https://github.com/leynos/shared-actions/tree/main/uv_gate for the contract.
# Called directly: typos-config-builder at a release tag, which the spelling
# baseline requires.
UV_GATE ?= python3 scripts/uv_gate.py
UV ?= uv
# The helper finds uv on PATH, so a caller's UV=/path/to/uv is honoured by putting
# that uv's directory first on PATH for every recipe.
export PATH := $(if $(findstring /,$(UV)),$(patsubst %/,%,$(dir $(UV))):)$(PATH)

# The repository's only Python is the `make all` contract test under tests/.
# Interrogate scans each target recursively, subject to its default exclusions.
INTERROGATE_VERSION ?= 1.7.0
INTERROGATE_TARGETS ?= tests scripts
# Level 2 prints a MISSED row per undocumented definition, which the
# `interrogate` target fails on: the rounded percentage alone can pass a lone gap.
INTERROGATE_FLAGS ?= -vv --fail-under 100
INTERROGATE ?= $(UV_GATE) tool --python 3.13 --from 'interrogate==$(INTERROGATE_VERSION)' -- interrogate

# The CV-005 CodeScene contracts live in shared-actions and run from a full
# commit, so a fix is a pin bump. `.github/cv005.toml` holds this repository's
# only parameters.
CV005_CONTRACTS_REF ?= 88977798a5c3bae1549afb99642529488c665276
CV005_CONTRACTS = $(UV_GATE) tool --python 3.13 --from 'git+https://github.com/leynos/shared-actions@$(CV005_CONTRACTS_REF)\#subdirectory=packages/cv005-contracts' -- cv005-contracts

# The estate prover toolchain: one installer and runner, pinned by commit, so
# every repository obtains Verus the same way. This literal is the only
# `rust-prover-tools` revision the repository names; concordat's
# `rust-prover-tooling` rule (PT-001) requires it to equal the estate pin.
# `make verus` stays out of `make all`, `make test` and `make lint`; the
# `Proofs` workflow and an explicit local run are its only callers.
PROVER_TOOLS_SOURCE ?= git+https://github.com/leynos/rust-prover-tools@592558f7183b554fc749696246984c5d7300d029
PROVER_TOOLS ?= $(UV_GATE) tool --python 3.14 --from "$(PROVER_TOOLS_SOURCE)" -- prover-tools
VERUS_FLAGS ?= --proof-file verus/smoke/main.rs
VERUS_INSTALL_FLAGS ?=

TYPOS_CONFIG_BUILDER_VERSION ?= v0.1.3
TYPOS_CONFIG_BUILDER = $(UV) tool run --python 3.14 --from \
	"git+https://github.com/leynos/typos-config-builder.git@$(TYPOS_CONFIG_BUILDER_VERSION)" \
	typos-config-builder

test-workflow-contracts: ## Check the CV-005 CodeScene workflow contracts
	$(CV005_CONTRACTS) check --repository .

test-make-all: ## Verify the comprehensive Make gate and its sequencing
	$(UV_GATE) tool --python 3.13 --from 'pytest==9.2.0' -- python tests/test_make_all.py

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

# Prover provisioning and proof runs delegate to the pinned `prover-tools`
# CLI. Installation, checksum verification and toolchain selection live there,
# not in this repository, so these targets stay thin. Diagnostics go to
# standard error; the proof's own output and exit status pass through.
install-verus: ## Install the pinned Verus release for local proof runs
	@printf 'prover-tools: source=%s\n' '$(PROVER_TOOLS_SOURCE)' >&2
	@printf 'prover-tools: target=install-verus\n' >&2
	@$(PROVER_TOOLS) verus install $(VERUS_INSTALL_FLAGS)

# `verus` installs a missing verifier itself, so under `-j` both targets could
# install at once. The pinned installer deletes and moves non-atomically and
# assumes it owns the directory, so concurrent installs can destroy each
# other's files. Making `install-verus` a prerequisite serialises them.
verus: install-verus ## Run the Verus proofs (outside test and lint)
	@printf 'prover-tools: source=%s\n' '$(PROVER_TOOLS_SOURCE)' >&2
	@printf 'prover-tools: target=verus\n' >&2
	@$(PROVER_TOOLS) verus run $(VERUS_FLAGS)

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
