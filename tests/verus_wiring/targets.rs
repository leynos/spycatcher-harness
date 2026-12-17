//! Behavioural tests for the Verus Makefile targets.
//!
//! The wiring contract in `verus_wiring.rs` reads the Makefile as text. These
//! tests run the real `verus` and `install-verus` recipes with a stand-in
//! `prover-tools` executable passed through `PROVER_TOOLS`, so the invocation
//! and its exit status are observed without downloading Verus.

#![cfg(unix)]

use std::{
    io,
    process::{Command, Output},
};

#[path = "../build_standard/fake_program.rs"]
mod fake_program;

/// A stand-in that prints its arguments and exits successfully.
const ECHO_SCRIPT: &str = "#!/bin/sh\nprintf '%s\\n' \"$*\"\n";

/// A stand-in that prints its arguments and fails a `verus run`.
const FAILING_RUN_SCRIPT: &str = concat!(
    "#!/bin/sh\n",
    "printf '%s\\n' \"$*\"\n",
    "if [ \"$2\" = \"run\" ]; then\n",
    "  printf 'proof run failed\\n' >&2\n",
    "  exit 7\n",
    "fi\n",
    "exit 0\n",
);

/// Runs a real Makefile target with `fake` standing in for `prover-tools`.
fn run_target(target: &str, fake: &fake_program::FakeProgram) -> io::Result<Output> {
    Command::new("make")
        .arg("--no-print-directory")
        .arg("-f")
        .arg("Makefile")
        .arg(target)
        .arg(format!("PROVER_TOOLS={}", fake.path().as_str()))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        // An outer Make's jobserver or overrides would change what the recipe
        // expands to for reasons unrelated to this test.
        .env_remove("MAKEFLAGS")
        .env_remove("MFLAGS")
        .env_remove("MAKELEVEL")
        .env_remove("VERUS_FLAGS")
        .env_remove("VERUS_INSTALL_FLAGS")
        .output()
}

/// Checks that a successful target made exactly the expected prover calls.
#[track_caller]
fn assert_calls(output: &Output, target: &str, expected: &str) {
    assert!(
        output.status.success(),
        "`make {target}` failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let calls = String::from_utf8_lossy(&output.stdout);
    assert_eq!(calls.trim(), expected, "unexpected prover calls: {calls:?}");
}

/// Checks a failed proof run was reported by `make verus`.
#[track_caller]
fn assert_verus_failed(output: &Output) {
    assert!(
        !output.status.success(),
        "`make verus` ignored a failed prover"
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("verus run --proof-file verus/smoke/main.rs"),
        "the prover was not called with the proof: {stdout:?}"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("proof run failed"),
        "the prover's stderr was lost: {stderr:?}"
    );
}

/// `make verus` passes `verus run` and the proof flags to the prover.
#[test]
fn make_verus_runs_the_prover_with_the_proof_flags() -> io::Result<()> {
    let fake = fake_program::create_fake_program("verus-run", ECHO_SCRIPT)?;
    let output = run_target("verus", &fake)?;
    assert_calls(
        &output,
        "verus",
        "verus install\nverus run --proof-file verus/smoke/main.rs",
    );
    Ok(())
}

/// A non-zero prover exit status fails the Make invocation.
#[test]
fn make_verus_fails_when_the_prover_fails() -> io::Result<()> {
    let fake = fake_program::create_fake_program("verus-failing-run", FAILING_RUN_SCRIPT)?;
    let output = run_target("verus", &fake)?;
    assert_verus_failed(&output);
    Ok(())
}

/// `make install-verus` passes `verus install` and does not run the proof.
#[test]
fn make_install_verus_runs_only_the_installer() -> io::Result<()> {
    let fake = fake_program::create_fake_program("verus-install", ECHO_SCRIPT)?;
    let output = run_target("install-verus", &fake)?;
    assert_calls(&output, "install-verus", "verus install");
    Ok(())
}
