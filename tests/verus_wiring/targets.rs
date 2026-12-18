//! Behavioural tests for the Verus Makefile targets.
//!
//! The wiring contract in `verus_wiring.rs` reads the Makefile as text. These
//! tests run the real `verus` and `install-verus` recipes, both with a stand-in
//! `prover-tools` executable passed through `PROVER_TOOLS` and with the real
//! `PROVER_TOOLS` definition expanded by Make against a stand-in `uv`. The
//! stand-ins print one argument per line, so a recipe that collapsed the proof
//! flags into a single word would be caught.

#![cfg(unix)]

use std::{
    ffi::OsString,
    io,
    process::{Command, Output},
};

#[path = "../build_standard/fake_program.rs"]
mod fake_program;
#[path = "../common/process_env.rs"]
mod process_env;

/// A stand-in that prints each argument on its own line and exits successfully.
const ECHO_SCRIPT: &str = "#!/bin/sh\nprintf '%s\\n' \"$@\"\n";

/// A stand-in that prints each argument and fails a `verus run`.
const FAILING_RUN_SCRIPT: &str = concat!(
    "#!/bin/sh\n",
    "printf '%s\\n' \"$@\"\n",
    "if [ \"$2\" = \"run\" ]; then\n",
    "  printf 'proof run failed\\n' >&2\n",
    "  exit 7\n",
    "fi\n",
    "exit 0\n",
);

/// Builds a Make command rooted at the repository with outer variables cleared.
///
/// An outer Make's jobserver, overrides or variables would change what a recipe
/// expands to for reasons unrelated to this test, so they are removed.
fn make_command() -> Command {
    let mut command = Command::new("make");
    command
        .arg("--no-print-directory")
        .arg("-f")
        .arg("Makefile")
        .current_dir(env!("CARGO_MANIFEST_DIR"));
    for name in [
        "MAKEFLAGS",
        "MFLAGS",
        "MAKELEVEL",
        "UV",
        "UV_ENV",
        "PROVER_TOOLS",
        "PROVER_TOOLS_SOURCE",
        "VERUS_FLAGS",
        "VERUS_INSTALL_FLAGS",
    ] {
        command.env_remove(name);
    }
    command
}

/// Runs a real Makefile target with `fake` standing in for `prover-tools`.
fn run_target(target: &str, fake: &fake_program::FakeProgram) -> io::Result<Output> {
    make_command()
        .arg(target)
        .arg(format!("PROVER_TOOLS={}", fake.path().as_str()))
        .output()
}

/// Checks that a successful target made exactly the expected prover calls.
#[track_caller]
fn assert_calls(output: &Output, target: &str, expected: &[&str]) {
    assert!(
        output.status.success(),
        "`make {target}` failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let calls = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<&str> = calls.lines().collect();
    assert_eq!(lines, expected, "unexpected prover calls: {calls:?}");
}

/// Checks a failed proof run was reported by `make verus` with split arguments.
#[track_caller]
fn assert_verus_failed(output: &Output) {
    assert!(
        !output.status.success(),
        "`make verus` ignored a failed prover"
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    let expected = [
        "verus",
        "install",
        "verus",
        "run",
        "--proof-file",
        "verus/smoke/main.rs",
    ];
    assert_eq!(
        lines, expected,
        "the prover was not called with separate proof arguments: {stdout:?}"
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
        &[
            "verus",
            "install",
            "verus",
            "run",
            "--proof-file",
            "verus/smoke/main.rs",
        ],
    );
    Ok(())
}

/// The real `PROVER_TOOLS` definition expands to the pinned `uv` command.
///
/// A stand-in `uv` on `PATH` observes the expanded arguments without
/// overriding `PROVER_TOOLS` or any other Make variable.
#[test]
fn make_verus_expands_the_real_prover_tools_command() -> io::Result<()> {
    let spec = fake_program::ProgramSpec {
        label: "verus-uv",
        name: "uv",
        script: ECHO_SCRIPT,
    };
    let uv = fake_program::create_named_fake_program(&spec)?;
    let bin = uv
        .path()
        .parent()
        .ok_or_else(|| io::Error::other("the fake uv executable has no parent directory"))?;
    let path = process_env::read_ambient("PATH").map_or_else(
        || OsString::from(bin.as_str()),
        |original| {
            let mut joined = OsString::from(bin.as_str());
            joined.push(":");
            joined.push(original);
            joined
        },
    );
    let output = make_command().arg("verus").env("PATH", path).output()?;
    assert_calls(
        &output,
        "verus",
        &[
            "tool",
            "run",
            "--python",
            "3.14",
            "--from",
            "git+https://github.com/leynos/rust-prover-tools@592558f7183b554fc749696246984c5d7300d029",
            "prover-tools",
            "verus",
            "install",
            "tool",
            "run",
            "--python",
            "3.14",
            "--from",
            "git+https://github.com/leynos/rust-prover-tools@592558f7183b554fc749696246984c5d7300d029",
            "prover-tools",
            "verus",
            "run",
            "--proof-file",
            "verus/smoke/main.rs",
        ],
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
    assert_calls(&output, "install-verus", &["verus", "install"]);
    Ok(())
}
