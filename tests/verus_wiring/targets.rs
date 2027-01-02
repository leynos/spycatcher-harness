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

/// A stand-in `uv` that also gives the gate helper its cache directory.
const UV_SCRIPT: &str = concat!(
    "#!/bin/sh\n",
    "if [ \"$*\" = \"--no-config cache dir\" ]; then\n",
    "  printf '%s\\n' \"$(dirname \"$0\")/cache\"\n",
    "  exit 0\n",
    "fi\n",
    "case \"$*\" in *\"-- python -I -c pass\") exit 0 ;; esac\n",
    "printf '%s\\n' \"$@\"\n",
);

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

/// Returns the `PROVER_TOOLS=path` argument for a Make invocation.
///
/// The Make recipe expands `PROVER_TOOLS` unquoted into a shell command, so a
/// path containing whitespace would be split into several words. That narrow
/// serving boundary rejects such a fixture with a clear error; direct-spawn
/// callers keep supporting it.
fn prover_tools_arg(fake: &fake_program::FakeProgram) -> io::Result<String> {
    let path = fake.path().as_str();
    if path.chars().any(char::is_whitespace) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("PROVER_TOOLS stand-in path contains whitespace: {path}"),
        ));
    }
    Ok(format!("PROVER_TOOLS={path}"))
}

/// Runs a real Makefile target with `fake` standing in for `prover-tools`.
fn run_target(target: &str, fake: &fake_program::FakeProgram) -> io::Result<Output> {
    make_command()
        .arg(target)
        .arg(prover_tools_arg(fake)?)
        .output()
}

/// Reads the real Makefile text for a test that derives expectations from it.
fn read_makefile() -> io::Result<String> {
    let root = cap_std::fs::Dir::open_ambient_dir(
        env!("CARGO_MANIFEST_DIR"),
        cap_std::ambient_authority(),
    )?;
    root.read_to_string("Makefile")
}

/// Returns the pinned `PROVER_TOOLS_SOURCE` value as the real Makefile defines it.
fn pinned_source() -> io::Result<String> {
    let text = read_makefile()?;
    super::reader::Makefile::new(&text)
        .variable("PROVER_TOOLS_SOURCE")
        .ok_or_else(|| io::Error::other("Makefile defines no PROVER_TOOLS_SOURCE"))
}

/// Checks that an option made `make verus` ignore a failed prover.
#[track_caller]
fn assert_hidden_failure(output: &Output, invocation: &str) {
    assert!(
        output.status.success(),
        "`{invocation}` should hide the failed prover: {}",
        String::from_utf8_lossy(&output.stderr)
    );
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
        script: UV_SCRIPT,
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
    let source = pinned_source()?;
    let expected = [
        "tool",
        "run",
        "--offline",
        "--python",
        "3.14",
        "--from",
        source.as_str(),
        "--",
        "prover-tools",
        "verus",
        "install",
        "tool",
        "run",
        "--offline",
        "--python",
        "3.14",
        "--from",
        source.as_str(),
        "--",
        "prover-tools",
        "verus",
        "run",
        "--proof-file",
        "verus/smoke/main.rs",
    ];
    assert_calls(&output, "verus", &expected);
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

/// Options that ignore a failed recipe make `make verus` exit successfully.
///
/// This proves why the wiring contract rejects `-i`, `--ignore-errors` and a
/// `MAKEFLAGS=-i` assignment: with a failing prover, plain `make verus` fails
/// (covered above), while these options turn the same failure green.
#[test]
fn make_verus_ignore_options_hide_a_failed_prover() -> io::Result<()> {
    let fake = fake_program::create_fake_program("verus-ignored-failure", FAILING_RUN_SCRIPT)?;
    let plain = run_target("verus", &fake)?;
    assert_verus_failed(&plain);
    let tools = prover_tools_arg(&fake)?;
    let ignored = make_command().args(["verus", "-i"]).arg(&tools).output()?;
    assert_hidden_failure(&ignored, "make verus -i");
    let flags_ignored = make_command()
        .args(["verus", "--ignore-errors"])
        .arg(&tools)
        .output()?;
    assert_hidden_failure(&flags_ignored, "make verus --ignore-errors");
    let env_ignored = make_command()
        .arg("verus")
        .arg(&tools)
        .env("MAKEFLAGS", "-i")
        .output()?;
    assert_hidden_failure(&env_ignored, "MAKEFLAGS=-i make verus");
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
