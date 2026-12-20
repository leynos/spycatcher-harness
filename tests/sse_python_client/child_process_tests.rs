//! Tests for bounded subprocess execution and process-group cleanup.

use std::{
    cell::Cell,
    io::Read,
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

#[cfg(unix)]
use cap_std::ambient_authority;
use rstest::rstest;
#[cfg(unix)]
use rustix::{
    io::Errno,
    process::{Pid, test_kill_process},
};

use super::{
    CHILD_POLL_INTERVAL,
    CLEANUP_RESERVE,
    cleanup_reserve,
    deadline_error,
    isolate_process_group,
    join_reader,
    reap_within,
    run_child_with_deadline,
    run_child_with_reaper,
    spawn_reader,
    terminate_process_group,
};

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

/// A child that does not exit is not reaped once the reap deadline passes.
#[rstest]
fn reap_within_returns_false_at_the_deadline() {
    let mut command = Command::new("sh");
    command
        .arg("-c")
        .arg("sleep 30")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    isolate_process_group(&mut command);
    let mut child = command
        .spawn()
        .expect("spawning a sleep child should succeed");
    let started = Instant::now();

    let reaped = reap_within(&mut child, Instant::now() + Duration::from_millis(100));

    assert!(
        matches!(&reaped, Ok(false)),
        "a running child must not be reported as reaped, got {reaped:?}",
    );
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "the reap wait must be bounded by the deadline",
    );
    terminate_process_group(&mut child).expect("killing the sleep child's group should succeed");
    let cleaned_up = reap_within(&mut child, Instant::now() + Duration::from_secs(5));
    assert!(
        matches!(&cleaned_up, Ok(true)),
        "the killed child must be reaped, got {cleaned_up:?}",
    );
}

/// The cleanup reserve grows with the budget but stays inside it.
#[rstest]
#[case::sixty_seconds(Duration::from_secs(60), CLEANUP_RESERVE)]
#[case::eight_seconds(Duration::from_secs(8), CLEANUP_RESERVE)]
#[case::four_seconds(Duration::from_secs(4), Duration::from_secs(1))]
#[case::two_hundred_millis(Duration::from_millis(200), Duration::from_millis(50))]
#[case::ten_millis(Duration::from_millis(10), Duration::from_micros(2_500))]
fn cleanup_reserve_stays_within_the_budget(#[case] budget: Duration, #[case] expected: Duration) {
    let reserve = cleanup_reserve(budget);

    assert_eq!(
        reserve, expected,
        "a {budget:?} budget must reserve {expected:?} for cleanup, got {reserve:?}",
    );
    assert!(
        reserve < budget,
        "cleanup must leave some of the {budget:?} budget for the run phase",
    );
}

/// Delayed reaping is cut off at the operation budget, not at a fresh grace
/// period started after it.
///
/// The injected reaper simulates a child whose exit cannot be observed
/// promptly: it waits until the deadline it was handed and reports no reap.
/// A reap grace added after the run phase would hand it a later deadline and
/// return after the budget; the recorded deadline must stay within it.
#[rstest]
fn delayed_reaping_is_bounded_by_the_operation_budget() {
    let budget = Duration::from_secs(1);
    let observed_deadline = Cell::new(None);
    let reap = |_child: &mut Child, reap_deadline: Instant| {
        observed_deadline.set(Some(reap_deadline));
        while Instant::now() < reap_deadline {
            thread::sleep(CHILD_POLL_INTERVAL);
        }
        Ok(false)
    };
    let mut command = Command::new("sh");
    command
        .arg("-c")
        .arg("sleep 60")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let started = Instant::now();

    let error = run_child_with_reaper(command, budget, reap)
        .expect_err("a child that never exits must hit the deadline");
    let elapsed = started.elapsed();

    let reap_deadline = observed_deadline
        .get()
        .expect("the deadline path must invoke the reaper");
    // The operation clocks itself slightly after the test's `started`, so allow
    // that scheduling gap. A fresh grace period would overshoot by seconds.
    let slack = Duration::from_millis(100);
    assert!(
        reap_deadline <= started + budget + slack,
        "the reaper's deadline {reap_deadline:?} must not extend past the budget end {:?}",
        started + budget,
    );
    assert!(
        error.to_string().contains("exceeded") && error.to_string().contains("not reaped"),
        "the failure must name the deadline and the missing reap, got {error}",
    );
    assert!(
        elapsed < budget + Duration::from_millis(500),
        "cleanup must finish within the {budget:?} budget rather than after it, took {elapsed:?}",
    );
}

/// Termination and reap failures are reported alongside the deadline.
#[rstest]
fn deadline_error_reports_termination_and_reap_failures() {
    let termination_failure = deadline_error(
        Duration::from_secs(1),
        Err(std::io::Error::other("signal rejected")),
        Ok(false),
    )
    .to_string();
    assert!(
        termination_failure.contains("exceeded")
            && termination_failure.contains("signal rejected")
            && termination_failure.contains("not reaped"),
        "the deadline error must retain the failed termination and reap, got {termination_failure}",
    );

    let reap_failure = deadline_error(
        Duration::from_secs(1),
        Ok(()),
        Err(std::io::Error::other("wait failed")),
    )
    .to_string();
    assert!(
        reap_failure.contains("exceeded") && reap_failure.contains("wait failed"),
        "the deadline error must retain the reap failure, got {reap_failure}",
    );

    let clean = deadline_error(Duration::from_secs(1), Ok(()), Ok(true)).to_string();
    assert!(
        clean.contains("exceeded") && !clean.contains("failed"),
        "a clean termination must leave the deadline message unsuffixed, got {clean}",
    );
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
