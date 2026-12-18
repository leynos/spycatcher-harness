//! Bounded subprocess execution for the `OpenAI` Python SDK compatibility check.
//!
//! The SDK script runs through `uv`, which may spawn further processes and
//! leaves descendants behind when it is interrupted. The child therefore gets
//! its own process group, which the deadline kills as a unit, termination and
//! reaping are bounded and any failure to do either is reported, and the pipe
//! readers are joined under a deadline rather than indefinitely. Keeping this
//! policy in its own module leaves the compatibility oracle focused on the SDK
//! observations.

use std::{
    error::Error,
    io::Read,
    process::{Child, Command, Output},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

#[cfg(unix)]
use rustix::{
    io::Errno,
    process::{Pid, Signal, kill_process_group},
};

/// How often the parent checks whether the child has exited.
const CHILD_POLL_INTERVAL: Duration = Duration::from_millis(50);

/// How long the deadline path waits for the killed child to be reaped.
///
/// `SIGKILL` normally ends the child at once. The grace period keeps the
/// blocking task near the deadline even when the kernel delays that or the
/// signal was rejected.
const REAP_GRACE: Duration = Duration::from_secs(2);

/// Runs `command` asynchronously, terminating its process group at `deadline`.
///
/// `tokio::time::timeout` around `spawn_blocking` cannot cancel the blocking
/// closure or the child it owns, and the runtime waits for blocking tasks at
/// shutdown, so a wedged `uv` download would outlive the deadline meant to
/// bound it. Owning the [`std::process::Child`] here means the deadline
/// terminates the process group and reaps the direct child.
pub(super) async fn run_with_deadline(
    command: Command,
    deadline: Duration,
) -> Result<Output, Box<dyn Error>> {
    // `tokio`'s `process` feature is deliberately not enabled, so the child
    // runs on the blocking pool. The closure's error type is `io::Error`, which
    // is `Send`; a boxed `dyn Error` would not cross the pool boundary.
    let output =
        tokio::task::spawn_blocking(move || run_child_with_deadline(command, deadline)).await??;
    Ok(output)
}

/// Runs `command` on this thread, enforcing `deadline` on its process group.
fn run_child_with_deadline(mut command: Command, deadline: Duration) -> std::io::Result<Output> {
    isolate_process_group(&mut command);
    let mut child = command.spawn()?;
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    // Drain both pipes while the child runs, so a chatty failure cannot block
    // it on a full pipe before it exits.
    let stdout_reader = spawn_reader(stdout);
    let stderr_reader = spawn_reader(stderr);
    let started = Instant::now();
    let join_deadline = started + deadline;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if Instant::now() >= join_deadline {
            let termination = terminate_process_group(&mut child);
            let reaped = reap_within(&mut child, Instant::now() + REAP_GRACE);
            return Err(deadline_error(deadline, termination, reaped));
        }
        thread::sleep(CHILD_POLL_INTERVAL);
    };
    // A descendant may still hold the pipes after the direct child exits;
    // killing the group closes them so the readers can reach end of file.
    terminate_process_group(&mut child)?;
    Ok(Output {
        status,
        stdout: join_reader(stdout_reader, join_deadline)?,
        stderr: join_reader(stderr_reader, join_deadline)?,
    })
}

/// Places the child in its own process group so a kill reaches its descendants.
#[cfg(unix)]
fn isolate_process_group(command: &mut Command) {
    use std::os::unix::process::CommandExt as _;

    command.process_group(0);
}

/// Leaves the child in the parent's group where group control is unavailable.
#[cfg(not(unix))]
fn isolate_process_group(_command: &mut Command) {}

/// Kills `child` and every descendant in its process group.
///
/// On Unix the child is its own group leader, so the group signal also reaches
/// grandchildren that inherited its pipes. Elsewhere only the direct child can
/// be signalled; the reader deadline still bounds cleanup. Returns an error
/// only when the signal was rejected, for example for lack of permission; a
/// group with no members left is the state this function exists to reach, not
/// a failure.
fn terminate_process_group(child: &mut Child) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        match kill_process_group(Pid::from_child(child), Signal::KILL) {
            Ok(()) | Err(Errno::SRCH) => Ok(()),
            Err(error) => Err(error.into()),
        }
    }
    #[cfg(not(unix))]
    {
        match child.kill() {
            // A child that was already reaped cannot be signalled again,
            // which is expected on the normal-exit path.
            Err(error) if error.kind() == std::io::ErrorKind::InvalidInput => Ok(()),
            outcome => outcome,
        }
    }
}

/// Reaps `child` if it exits before `deadline`.
///
/// Returns `Ok(true)` once the child has been reaped, `Ok(false)` when the
/// deadline arrives first, and an error when polling the child fails.
fn reap_within(child: &mut Child, deadline: Instant) -> std::io::Result<bool> {
    loop {
        if child.try_wait()?.is_some() {
            return Ok(true);
        }
        if Instant::now() >= deadline {
            return Ok(false);
        }
        thread::sleep(CHILD_POLL_INTERVAL);
    }
}

/// Builds the deadline error, retaining any termination or reap failure.
///
/// The timeout is the primary diagnosis, so a failure to signal the process
/// group or to reap the child is appended rather than replacing it.
fn deadline_error(
    deadline: Duration,
    termination: std::io::Result<()>,
    reaped: std::io::Result<bool>,
) -> std::io::Error {
    let mut failures = Vec::new();
    if let Err(error) = termination {
        failures.push(format!("terminating its process group failed: {error}"));
    }
    match reaped {
        Ok(true) => {}
        Ok(false) => failures.push("the child was not reaped within the grace period".to_owned()),
        Err(error) => failures.push(format!("reaping the child failed: {error}")),
    }
    if failures.is_empty() {
        std::io::Error::other(format!("the OpenAI SDK script exceeded {deadline:?}"))
    } else {
        std::io::Error::other(format!(
            "the OpenAI SDK script exceeded {deadline:?}: {}",
            failures.join("; ")
        ))
    }
}

/// Starts a thread that drains `pipe` to end of file.
fn spawn_reader(
    pipe: Option<impl Read + Send + 'static>,
) -> Option<JoinHandle<std::io::Result<Vec<u8>>>> {
    pipe.map(|mut open_pipe| {
        thread::spawn(move || {
            let mut bytes = Vec::new();
            open_pipe.read_to_end(&mut bytes).map(|_| bytes)
        })
    })
}

/// Waits for a pipe reader to finish before `deadline`.
///
/// A reader that has not reached end of file by `deadline` is detached rather
/// than joined, so a descendant that escaped the process group and still holds
/// the pipe cannot stall the caller past the deadline.
fn join_reader(
    reader: Option<JoinHandle<std::io::Result<Vec<u8>>>>,
    deadline: Instant,
) -> std::io::Result<Vec<u8>> {
    let Some(handle) = reader else {
        return Ok(Vec::new());
    };
    while !handle.is_finished() {
        if Instant::now() >= deadline {
            return Err(std::io::Error::other(
                "a pipe reader did not finish by the deadline",
            ));
        }
        thread::sleep(CHILD_POLL_INTERVAL);
    }
    handle
        .join()
        .map_err(|_| std::io::Error::other("a pipe reader panicked"))?
}

#[cfg(test)]
#[path = "child_process_tests.rs"]
mod tests;
