//! The known-good files every neutered fixture is derived from.
//!
//! Keeping the base text here means each case in the fixture table can be read
//! as the one change it makes, rather than as a wall of YAML.

/// A good fixture the neutered cases are derived from.
pub(super) const GOOD_MAKEFILE: &str = concat!(
    "PROVER_TOOLS_SOURCE ?= git+https://github.com/leynos/rust-prover-tools@592558f7183b554fc749696246984c5d7300d029\n",
    "PROVER_TOOLS ?= uv tool run --from \"$(PROVER_TOOLS_SOURCE)\" prover-tools\n",
    "VERUS_FLAGS ?= --proof-file verus/smoke/main.rs\n",
    "\n",
    "all: check-fmt lint test\n",
    "\n",
    "lint:\n",
    "\tcargo clippy\n",
    "\n",
    "test:\n",
    "\tcargo test\n",
    "\n",
    "verus:\n",
    "\t@$(PROVER_TOOLS) verus run $(VERUS_FLAGS)\n",
);

/// A good workflow the neutered cases are derived from.
pub(super) const GOOD_WORKFLOW: &str = concat!(
    "name: Proofs\n",
    "'on':\n",
    "  pull_request:\n",
    "    paths:\n",
    "      - 'verus/**'\n",
    "      - 'tools/verus/**'\n",
    "      - 'Makefile'\n",
    "      - '.github/workflows/proofs.yml'\n",
    "  push:\n",
    "    branches: [main]\n",
    "    paths:\n",
    "      - 'verus/**'\n",
    "      - 'tools/verus/**'\n",
    "      - 'Makefile'\n",
    "      - '.github/workflows/proofs.yml'\n",
    "  workflow_dispatch:\n",
    "jobs:\n",
    "  verus:\n",
    "    steps:\n",
    "      - uses: \
     leynos/shared-actions/.github/actions/install-prover-tools@\
     46fdc6895e463f3b4eb6f015cdb983ba4b4e705f\n",
    "      - run: make verus\n",
);
