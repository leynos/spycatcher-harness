//! Bounded subprocess execution for the `OpenAI` Python SDK compatibility check.
//!
//! The SDK script runs through `uv`, which may spawn further processes and
//! leaves descendants behind when it is interrupted. The child therefore gets
//! its own process group, which the deadline kills as a unit, and the pipe
//! readers are joined under a deadline rather than indefinitely. Keeping this
//! policy in its own module leaves the compatibility oracle focused on the SDK
//! observations.

use std::{
    error::Error,
    io::Read,
    process::{Child, Command, Output, Stdio},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

#[cfg(unix)]
use cap_std::ambient_authority;
use rstest::rstest;
#[cfg(unix)]
use rustix::{
    io::Errno,
    process::{Pid, Signal, kill_process_group, test_kill_process},
};

/// How often the parent checks whether the child has exited.
const CHILD_POLL_INTERVAL: Duration = Duration::from_millis(50);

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
            terminate_process_group(&mut child);
            // Reap the killed child; a failure to reap must not mask the
            // deadline error that actually explains the run.
            child.wait().ok();
            return Err(std::io::Error::other(format!(
                "the OpenAI SDK script exceeded {deadline:?}"
            )));
        }
        thread::sleep(CHILD_POLL_INTERVAL);
    };
    // A descendant may still hold the pipes after the direct child exits;
    // killing the group closes them so the readers can reach end of file.
    terminate_process_group(&mut child);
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
/// be signalled; the reader deadline still bounds cleanup.
fn terminate_process_group(child: &mut Child) {
    #[cfg(unix)]
    {
        // `ESRCH` means the group has no members left, which is the state this
        // function exists to reach.
        kill_process_group(Pid::from_child(child), Signal::KILL).ok();
    }
    child.kill().ok();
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

/// A wedged child is terminated at the deadline rather than outliving it.
///
/// The timeout path returns as soon as the process group has been signalled
/// and the direct child reaped, leaving the reader threads detached; the group
/// signal closes every inherited pipe, so they reach end of file without being
/// joined.
#[rstest]
fn a_wedged_child_is_killed_at_the_deadline() {
    let mut command = Command::new("sh");
    command
        .arg("-c")
        .arg("sleep 60")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let started = Instant::now();

    let outcome = run_child_with_deadline(command, Duration::from_millis(200));

    let error = outcome.expect_err("a child that never exits must hit the deadline");
    assert!(
        error.to_string().contains("exceeded"),
        "the failure must name the deadline, got {error}",
    );
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "the deadline must bound the wait rather than the child's own runtime",
    );
}

/// A child that spawns a descendant cannot let that descendant outlive the
/// deadline.
#[cfg(unix)]
#[rstest]
fn a_deadline_kills_a_live_descendant() {
    let directory = tempfile::tempdir().expect("creating a temporary directory should succeed");
    let pid_path = directory.path().join("descendant.pid");
    let started = Instant::now();

    let outcome = run_child_with_deadline(
        spawning_descendant(&pid_path, "; wait"),
        Duration::from_secs(2),
    );

    assert!(
        outcome.is_err(),
        "a child waiting on a live descendant must hit the deadline",
    );
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "the deadline must bound the wait",
    );
    assert_descendant_gone(&pid_path);
}

/// A descendant that keeps the pipes open after its parent exits is killed, so
/// reader cleanup neither blocks nor hangs.
#[cfg(unix)]
#[rstest]
fn a_lingering_descendant_does_not_block_reader_cleanup() {
    let directory = tempfile::tempdir().expect("creating a temporary directory should succeed");
    let pid_path = directory.path().join("descendant.pid");
    let started = Instant::now();

    let output =
        run_child_with_deadline(spawning_descendant(&pid_path, ""), Duration::from_secs(10))
            .expect("the parent exits before the deadline");
    let elapsed = started.elapsed();

    assert!(
        output.status.success(),
        "the parent shell must exit cleanly, got {:?}",
        output.status,
    );
    assert!(
        elapsed < Duration::from_secs(5),
        "a descendant holding the pipes must not stall cleanup, took {elapsed:?}",
    );
    assert_descendant_gone(&pid_path);
}

/// A pipe reader with an open writer end must not block the join past the
/// deadline.
#[rstest]
fn reader_join_is_bounded_by_the_deadline() {
    let (reader, writer) = std::io::pipe().expect("creating a pipe should succeed");
    let handle = spawn_reader(Some(reader));
    let started = Instant::now();

    let error = join_reader(handle, Instant::now() + Duration::from_millis(100))
        .expect_err("an open write end must keep the reader blocked past the deadline");

    assert!(
        error.to_string().contains("deadline"),
        "the failure must name the reader deadline, got {error}",
    );
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "the join must return at the deadline rather than wait for the writer",
    );
    // Closing the write end releases the detached reader thread.
    drop(writer);
}

/// Builds a shell command that spawns a background `sleep` and records its pid.
///
/// `suffix` is appended after the pid write; pass `"; wait"` to keep the parent
/// alive until the deadline, or an empty string to let it exit at once.
#[cfg(unix)]
fn spawning_descendant(pid_path: &std::path::Path, suffix: &str) -> Command {
    let mut command = Command::new("sh");
    command
        .arg("-c")
        .arg(format!("sleep 30 & echo $! > \"$1\"{suffix}"))
        .arg("sh")
        .arg(pid_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    command
}

/// Asserts the descendant whose pid the shell wrote to `pid_path` is gone.
#[cfg(unix)]
fn assert_descendant_gone(pid_path: &std::path::Path) {
    let pid = read_pid(pid_path).expect("the shell should have written its descendant's pid");
    assert!(
        wait_until_gone(pid, Duration::from_secs(5)),
        "descendant {pid:?} must be killed with its parent's process group",
    );
}

/// Reads the descendant `pid` the shell script wrote to `path`.
#[cfg(unix)]
fn read_pid(path: &std::path::Path) -> std::io::Result<Pid> {
    let parent = path
        .parent()
        .ok_or_else(|| std::io::Error::other("pid path must have a parent"))?;
    let name = path
        .file_name()
        .and_then(std::ffi::OsStr::to_str)
        .ok_or_else(|| std::io::Error::other("pid file name must be UTF-8"))?;
    let directory = cap_std::fs::Dir::open_ambient_dir(parent, ambient_authority())?;
    let mut file = directory.open(name)?;
    let mut text = String::new();
    file.read_to_string(&mut text)?;
    let raw = text
        .trim()
        .parse::<i32>()
        .map_err(|_| std::io::Error::other(format!("pid file was not an integer: {text:?}")))?;
    Pid::from_raw(raw).ok_or_else(|| std::io::Error::other("pid must be positive"))
}

/// Polls until `pid` no longer exists or `timeout` elapses.
#[cfg(unix)]
fn wait_until_gone(pid: Pid, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    loop {
        if matches!(test_kill_process(pid), Err(Errno::SRCH)) {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        thread::sleep(CHILD_POLL_INTERVAL);
    }
}
