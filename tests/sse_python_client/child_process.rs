//! Bounded subprocess execution for the `OpenAI` Python SDK compatibility check.
//!
//! The SDK script runs through `uv`, which may spawn further processes and
//! leaves descendants behind when it is interrupted. The child therefore gets
//! its own process group, which the deadline kills as a unit, termination and
//! reaping stay inside the operation budget and any failure to do either is
//! reported, and the pipe readers are joined under that budget rather than
//! indefinitely. Keeping this policy in its own module leaves the compatibility
//! oracle focused on the SDK observations.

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

/// The largest part of an operation budget held back for cleanup.
///
/// `SIGKILL` normally ends the child at once, but if the kernel delays its
/// exit or the signal was rejected, the reap still has this much of the budget
/// to run. It is reserved from the run phase instead of added after the
/// deadline, so cleanup never pushes the operation past its stated budget.
const CLEANUP_RESERVE: Duration = Duration::from_secs(2);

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

/// Returns the part of `deadline` reserved for cleanup after a timeout.
///
/// A normal budget reserves the full [`CLEANUP_RESERVE`]; a short one reserves
/// a quarter so the child itself still gets most of the time.
fn cleanup_reserve(deadline: Duration) -> Duration { CLEANUP_RESERVE.min(deadline / 4) }

/// Runs `command` on this thread, enforcing `deadline` on its process group.
fn run_child_with_deadline(command: Command, deadline: Duration) -> std::io::Result<Output> {
    run_child_with_reaper(command, deadline, reap_within)
}

/// Runs `command` with `deadline` as the budget for the whole operation.
///
/// The run phase ends early enough to leave [`cleanup_reserve`] inside the
/// budget for killing the process group and reaping the child. `reap` receives
/// the absolute end of the budget, never a fresh grace period, so a delayed
/// reap cannot push cleanup past it. Production passes [`reap_within`]; tests
/// substitute `reap` to simulate a child whose reaping is delayed.
fn run_child_with_reaper(
    mut command: Command,
    deadline: Duration,
    reap: impl Fn(&mut Child, Instant) -> std::io::Result<bool>,
) -> std::io::Result<Output> {
    // The whole operation shares one budget, so the clock starts before the
    // spawn rather than after the child has already had a head start.
    let started = Instant::now();
    isolate_process_group(&mut command);
    let mut child = command.spawn()?;
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    // Drain both pipes while the child runs, so a chatty failure cannot block
    // it on a full pipe before it exits.
    let stdout_reader = spawn_reader(stdout);
    let stderr_reader = spawn_reader(stderr);
    let cleanup_deadline = started + deadline;
    let run_deadline = started + deadline.saturating_sub(cleanup_reserve(deadline));
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if Instant::now() >= run_deadline {
            let termination = terminate_process_group(&mut child);
            let reaped = reap(&mut child, cleanup_deadline);
            return Err(deadline_error(deadline, termination, reaped));
        }
        thread::sleep(CHILD_POLL_INTERVAL);
    };
    // A descendant may still hold the pipes after the direct child exits;
    // killing the group closes them so the readers can reach end of file.
    terminate_process_group(&mut child)?;
    Ok(Output {
        status,
        stdout: join_reader(stdout_reader, cleanup_deadline)?,
        stderr: join_reader(stderr_reader, cleanup_deadline)?,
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
        Ok(false) => failures.push("the child was not reaped by the deadline".to_owned()),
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
