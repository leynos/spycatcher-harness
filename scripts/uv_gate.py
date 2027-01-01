#!/usr/bin/env python3
"""Run ``uv`` reliably: clean environment, global cache, offline gates.

``uv_gate.py`` is a single stdlib-only file that repositories vendor
byte-for-byte as ``scripts/uv_gate.py``. It implements the procedure in
``uv-robust-execution.md``:

* ``prepare`` runs ``uv sync --locked --offline``. Only when uv proves one of
  four recoverable misses does it run **one** online ``uv sync --locked``: a
  required file missing from the cache (``cache-miss``), an offline resolution
  that needs uncached data (``offline-resolution``), a managed Python download
  that is available but blocked by the offline switch (``missing-python``), or a
  Git source that is not cached (``missing-git-source``).
* ``run`` runs ``uv run --frozen --offline <command>``. It never goes online
  and never retries, whatever the failure.
* ``tool`` runs ``uv tool run --offline`` for a pinned tool. Like ``prepare``,
  only its resolution probe can go online once on a proven miss. A tool spec is
  pinned by ``name==VERSION``, ``name@VERSION``, ``git+URL@<full commit SHA>`` or
  the direct reference ``name[extra] @ git+URL@<full commit SHA>``.
* ``script`` runs a PEP 723 inline-metadata script. ``uv sync --script
  --offline`` prepares its environment, going online once on a proven miss, and
  ``uv run --offline --script`` then runs it once. A ``<script>.lock`` beside the
  script is enforced with ``--locked`` and ``--frozen``; without one, every
  dependency in the inline block must be pinned exactly.

Every invocation uses a cleaned environment (no ``GIT_CONFIG_*`` variables,
tokens or ``BASH_ENV``, no ``~/.lody`` on ``PATH``, no Git prompts, and
``/usr/bin/git`` for Git-backed fetches) and the global uv cache. When the
cache and the project's virtual environment are on different filesystems it
sets ``UV_LINK_MODE=copy``.

The steps that may fetch (``prepare``, the ``tool`` probe and each online retry)
also read no global or system Git configuration, apart from ``safe.directory``.
The command that ``run`` or ``tool`` executes keeps the caller's.

The helper never refreshes a lock file, never purges a cache and never
retries a failed test, stale lock, authentication error or missing package.
Its exit status is uv's exit status; its own refusals exit with status 2.
Failures print one ``uv-gate: <class>: ...`` line on standard error after uv's
own output, which is passed through unchanged.

Two short, fixed queries have a timeout of ``CACHE_QUERY_SECONDS``:
``uv --no-config cache dir``, and ``git config --get-all safe.directory`` run
from the filesystem root. The commands uv runs for the caller have none,
because a test suite may run for a long time: the CI job's own timeout is their
bound.

Python 3.9 or later is enough: the file uses only the standard library.
"""

from __future__ import annotations

import contextlib
import enum
import os
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import typing as typ
import urllib.parse as urlparse
from pathlib import Path

if typ.TYPE_CHECKING:
    import collections.abc as cabc

    RunGit = cabc.Callable[[cabc.Mapping[str, str]], tuple[int, str]]

VERSION = "0.2.6"
REFUSAL_STATUS = 2
ALLOW_ONLINE_VARIABLE = "UV_GATE_ALLOW_ONLINE"
SYSTEM_GIT = Path("/usr/bin/git")
# `name@version` commands that name an interpreter, which uv reads as written.
INTERPRETERS = ("python", "python3", "pypy", "graalpy", "cpython")
TAIL_BYTES = 65536
# The cache query is short and fixed; the commands uv runs for the caller are
# bounded only by the caller's own job timeout, since a test suite may be slow.
CACHE_QUERY_SECONDS = 60
# How long to keep forwarding standard error after uv exits. A detached child
# can hold the pipe open for ever, so end of file is not waited for.
DRAIN_SECONDS = 5

# Inherited uv switches that would override the gate's own policy: offline or
# no-cache state defeats the online step and the global cache, and the
# refresh, frozen and locked switches change freshness behind the gate's back.
# fmt: off
STRIPPED_VARIABLES = frozenset((
    "GH_TOKEN", "GITHUB_TOKEN", "BASH_ENV", "UV_CACHE_DIR", "UV_TOOL_DIR",
    "UV_OFFLINE", "UV_NO_CACHE", "UV_FROZEN", "UV_LOCKED",
))
# fmt: on
STRIPPED_PREFIXES = ("GIT_CONFIG_", "UV_REFRESH", "UV_UPGRADE")

# Flags that would make a gate refresh, upgrade or purge instead of read the
# prepared environment. The procedure forbids all of them as automatic recovery.
# fmt: off
FORBIDDEN_FLAGS = (
    "--no-offline", "--no-cache", "--no-cache-dir", "--no-frozen", "--no-locked",
    "--cache-dir",  # the helper chooses the cache; the flag would override it
    "--force-reinstall",  # uv's hidden alias of --reinstall
    "--locked", "--frozen", "--offline",
)
# fmt: on
# Whole families, so ``--refresh-package`` and friends are refused too.
FORBIDDEN_PREFIXES = ("--refresh", "--upgrade", "--reinstall")
# Short aliases: ``-U`` (upgrade), ``-P`` (upgrade package), ``-n`` (no cache).
FORBIDDEN_SHORT = ("U", "P", "n")
FULL_SHA = re.compile(r"[0-9a-f]{40}")
# The PEP 723 block grammar, as that specification gives it.
SCRIPT_BLOCK = re.compile(
    r"(?m)^# /// (?P<type>[a-zA-Z0-9-]+)$\n(?P<content>(^#(| .*)$\n)+)^# ///$"
)
# Terminal escape sequences (CSI): colour codes uv may add to its own output.
ANSI_ESCAPE = re.compile(r"\x1b\[[0-?]*[ -/]*[@-~]")
PINNED_NAME = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]*(?:\[[^\]]+\])?")
PINNED_VERSION = re.compile(r"[A-Za-z0-9][A-Za-z0-9._+!-]*")
# PEP 508 direct reference to a Git URL: `name[extra] @ git+URL@ref`.
DIRECT_REFERENCE = re.compile(
    rf"(?P<name>{PINNED_NAME.pattern})\s*@\s*(?P<url>git\+\S+)"
)


class Kind(enum.Enum):
    """The classes of uv failure that the helper tells apart."""

    CACHE_MISS = "cache-miss"
    OFFLINE_RESOLUTION = "offline-resolution"
    STALE_LOCK = "stale-lock"
    MISSING_LOCK = "missing-lock"
    MISSING_PACKAGE = "missing-package"
    MISSING_REVISION = "missing-revision"
    MISSING_PYTHON = "missing-python"
    MISSING_GIT_SOURCE = "missing-git-source"
    AUTH = "auth"
    UNKNOWN = "unknown"


# Order matters: the first matching signature wins. Whitespace is matched
# loosely because uv wraps its messages at the terminal width.
SIGNATURES: tuple[tuple[Kind, re.Pattern[str]], ...] = (
    (Kind.STALE_LOCK, re.compile(r"lockfile\s+at\s+`?uv\.lock`?\s+needs\s+to\s+be")),
    (Kind.MISSING_LOCK, re.compile(r"Unable\s+to\s+find\s+lockfile")),
    (
        Kind.CACHE_MISS,
        re.compile(
            r"Network\s+connectivity\s+is\s+disabled,\s+but\s+the\s+requested\s+data"
            r"\s+wasn't\s+found\s+in\s+the\s+cache"
        ),
    ),
    (
        Kind.AUTH,
        re.compile(
            r"terminal\s+prompts\s+disabled|could\s+not\s+read\s+(?:Username|Password)"
            r"|Authentication\s+failed|Permission\s+denied\s+\(publickey\)"
            r"|Repository\s+not\s+found|\b40[13]\s+(?:Unauthorized|Forbidden)"
            r"|status\s+code\s+40[13]",
            re.IGNORECASE,
        ),
    ),
    (
        Kind.MISSING_REVISION,
        re.compile(
            r"failed\s+to\s+find\s+branch,\s+tag,\s+or\s+commit"
            r"|unknown\s+revision\s+or\s+path"
        ),
    ),
    (
        Kind.MISSING_PACKAGE,
        re.compile(r"was\s+not\s+found\s+in\s+the\s+package\s+registry"),
    ),
    (
        # Both lines are required: the header alone also appears when no download
        # exists, and only the hint proves that going online can fix it. Recorded
        # from uv 0.13.0; another wording is `unknown`.
        Kind.MISSING_PYTHON,
        re.compile(
            r"No\s+interpreter\s+found\s+for\s+[^\n]+?\s+in\s+managed\s+installations"
            r"(?s:.*)A\s+managed\s+Python\s+download\s+is\s+available\s+for\s+"
            r"[^\n]+?,\s+but\s+uv\s+is\s+set\s+to\s+offline\s+mode"
        ),
    ),
    (
        # uv's own sentence for a Git source that is not in the cache, recorded
        # from uv 0.13.0 (the version setup-uv installed on 2026-10-11). uv 0.9.21
        # prints only "Git operation failed" without the reason, which stays
        # `unknown`: that wording also covers a failed fetch, which a retry may
        # not fix. A different wording in any other uv version is `unknown` too.
        Kind.MISSING_GIT_SOURCE,
        re.compile(
            r"Remote\s+Git\s+fetches\s+are\s+not\s+allowed\s+because\s+network"
            r"\s+connectivity\s+is\s+disabled"
        ),
    ),
    (
        Kind.OFFLINE_RESOLUTION,
        re.compile(
            r"not\s+found\s+in\s+the\s+cache(?s:.*)network\s+was\s+disabled"
            r"|network\s+was\s+disabled(?s:.*)not\s+found\s+in\s+the\s+cache"
            # The variant for a package that a requirement needs but the cache
            # lacks: "needs to be downloaded from a registry" (uv says "need"
            # for a list of ranges, as in a tool resolve) with the hint
            # "registry packages may only be read from the cache".
            r"|needs?\s+to\s+be\s+downloaded\s+from\s+a\s+registry"
            r"(?s:.*)network\s+was\s+disabled"
        ),
    ),
)

# The failure classes that earn the one online attempt in `prepare` and `tool`.
# `run` never goes online, so none of them applies to it.
# fmt: off
ONLINE_RECOVERABLE = frozenset((
    Kind.CACHE_MISS, Kind.OFFLINE_RESOLUTION, Kind.MISSING_PYTHON,
    Kind.MISSING_GIT_SOURCE,
))
# fmt: on

ADVICE = {
    Kind.CACHE_MISS: "a required file is not in the uv cache",
    Kind.OFFLINE_RESOLUTION: (
        "offline resolution needs data that is not in the uv cache"
    ),
    Kind.STALE_LOCK: (
        "uv.lock is out of date. Run `uv lock` yourself and commit it; the gate "
        "never refreshes a lock file"
    ),
    Kind.MISSING_LOCK: (
        "uv.lock is missing. Create it with `uv lock`, commit it, and run again"
    ),
    Kind.MISSING_PYTHON: (
        "a managed Python interpreter is not installed and uv is offline"
    ),
    Kind.MISSING_GIT_SOURCE: ("a Git source is not in the uv cache and uv is offline"),
    Kind.MISSING_PACKAGE: (
        "a package or version does not exist in the registry; not retried"
    ),
    Kind.MISSING_REVISION: (
        "a Git revision does not exist at the pinned source; not retried"
    ),
    Kind.AUTH: (
        "authentication failed or the repository is not accessible with the "
        "current credentials; not retried. Fix the credential, not the gate"
    ),
    Kind.UNKNOWN: "uv failed for a reason the gate does not retry",
}


class GateError(Exception):
    """A refusal by the helper itself, reported with exit status 2."""


def _discard_stderr() -> None:
    """Point standard error at the null device once its reader has gone.

    A write that fails leaves its bytes buffered, and the interpreter would
    then fail again flushing them at exit and replace uv's status with 120.
    Redirecting descriptor 2 lets the buffer flush and later writes succeed.
    """
    with contextlib.suppress(OSError, ValueError):
        descriptor = os.open(os.devnull, os.O_WRONLY)
        os.dup2(descriptor, 2)
        os.close(descriptor)


def say(message: str) -> None:
    """Print one ``uv-gate:`` line on standard error.

    A closed standard error, as under ``make test 2>&1 | head``, never changes
    the exit status: the line is dropped and the helper carries on.
    """
    try:
        sys.stderr.write(f"uv-gate: {message}\n")
        sys.stderr.flush()
    except (OSError, ValueError):
        _discard_stderr()


def classify(text: str) -> Kind:
    """Name the class of uv failure shown in ``text``.

    Parameters
    ----------
    text:
        The tail of uv's standard error.

    Returns
    -------
    Kind
        The first matching class, or ``Kind.UNKNOWN`` when none matches.

    Examples
    --------
    >>> classify("Unable to find lockfile at `uv.lock`.") is Kind.MISSING_LOCK
    True
    >>> classify("everything exploded") is Kind.UNKNOWN
    True
    """
    for kind, pattern in SIGNATURES:
        if pattern.search(text):
            return kind
    return Kind.UNKNOWN


def clean_environment(environ: cabc.Mapping[str, str], home: Path) -> dict[str, str]:
    """Return ``environ`` without inherited Git, token and uv-location state.

    Parameters
    ----------
    environ:
        The environment to clean; it is not modified.
    home:
        The home directory whose ``.lody`` tree is removed from ``PATH``.

    Returns
    -------
    dict[str, str]
        A new environment with ``GIT_TERMINAL_PROMPT=0`` set.
    """
    env = {
        key: value
        for key, value in environ.items()
        if key not in STRIPPED_VARIABLES and not key.startswith(STRIPPED_PREFIXES)
    }
    lody = os.path.normpath(home / ".lody")
    env["PATH"] = os.pathsep.join(
        item
        for item in env.get("PATH", "").split(os.pathsep)
        if not f"{os.path.normpath(item)}{os.sep}".startswith(lody + os.sep)
    )
    env["GIT_TERMINAL_PROMPT"] = "0"
    return env


def _capture(
    argv: list[str],
    env: cabc.Mapping[str, str],
    timeout: float,
    cwd: str | None = None,
) -> tuple[int, str, str]:
    """Run a short query and return its status, output and standard error.

    Raises
    ------
    OSError
        When the command cannot be started.
    subprocess.TimeoutExpired
        When it does not answer; the process is killed first.
    """
    process = subprocess.Popen(  # noqa: S603  # fixed argv, no shell
        argv,
        env=dict(env),
        cwd=cwd,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    try:
        out, err = process.communicate(timeout=timeout)
    except subprocess.TimeoutExpired:
        process.kill()
        process.communicate()
        raise
    return process.returncode, out, err


def _run_git(
    env: cabc.Mapping[str, str], timeout: float = CACHE_QUERY_SECONDS
) -> tuple[int, str]:
    """List ``safe.directory`` with ``git config``, from the filesystem root.

    Parameters
    ----------
    env:
        The environment Git is found in and runs in.
    timeout:
        The longest to wait for Git, in seconds.

    Returns
    -------
    tuple[int, str]
        Git's exit status and NUL-terminated values. A host with no Git reports
        status 1, Git's own status for an unset key.

    Raises
    ------
    OSError
        When Git cannot be started.
    subprocess.TimeoutExpired
        When Git does not answer; the process is killed first.
    """
    # An inherited GIT_DIR or GIT_CONFIG would make Git read a repository's own
    # file here, and its values would come back with command-scope trust.
    env = {k: v for k, v in env.items() if k not in {"GIT_DIR", "GIT_CONFIG"}}
    git = shutil.which("git", path=env.get("PATH"))
    if git is None:
        return 1, ""
    argv = [git, "config", "--null", "--get-all", "safe.directory"]
    # Run from the filesystem root, so that no repository's settings are read.
    return _capture(argv, env, timeout, cwd=os.sep)[:2]


def safe_directories(
    env: cabc.Mapping[str, str], run_git: RunGit = _run_git
) -> list[str]:
    """Ask Git which directories the global and system settings trust.

    The query writes nothing and prints nothing.

    Parameters
    ----------
    env:
        The cleaned environment the query runs in.
    run_git:
        Returns Git's exit status and output. Tests inject it.

    Returns
    -------
    list[str]
        The values in order; none when the key is not set.

    Raises
    ------
    GateError
        When the settings cannot be read.
    """
    try:
        status, listed = run_git(env)
    except (OSError, UnicodeError, subprocess.TimeoutExpired) as exc:
        message = f"`git config` failed: {exc}"
        raise GateError(message) from exc
    if status not in {0, 1}:  # 1 means the key is not set
        message = f"`git config` exited with status {status}"
        raise GateError(message)
    return listed.split("\0")[:-1] if status == 0 else []


def isolated_git_environment(
    env: cabc.Mapping[str, str], trusted: cabc.Sequence[str]
) -> dict[str, str]:
    """Return ``env`` for a step that may fetch: no global or system Git config.

    A source must resolve the same way on every machine, so a personal
    ``url.insteadOf`` or credential helper is not read. ``trusted`` is carried
    over as ``safe.directory``, because it names no source and a build that
    asks Git for its version needs it in a container.

    Parameters
    ----------
    env:
        The cleaned environment; it is not modified.
    trusted:
        The ``safe.directory`` values to keep.

    Returns
    -------
    dict[str, str]
        The isolated environment.
    """
    isolated = {**env, "GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_NOSYSTEM": "1"}
    for index, value in enumerate(trusted):
        isolated[f"GIT_CONFIG_KEY_{index}"] = "safe.directory"
        isolated[f"GIT_CONFIG_VALUE_{index}"] = value
    if trusted:
        isolated["GIT_CONFIG_COUNT"] = str(len(trusted))
    return isolated


def device_of(path: Path) -> int:
    """Return the device number (``st_dev``) of ``path``.

    Raises
    ------
    OSError
        When ``path`` cannot be inspected; ``build_context`` turns this into a
        ``GateError`` at the command boundary.
    """
    return path.stat().st_dev


def needs_copy_mode(
    environment_dir: Path,
    cache_dir: Path,
    device: cabc.Callable[[Path], int] = device_of,
) -> bool:
    """Report whether two resolved directories are on different devices.

    ``uv`` hard-links cached files when the cache and the environment share a
    filesystem and copies them otherwise. The arguments are already resolved,
    so the only environmental access is ``device``.

    Parameters
    ----------
    environment_dir:
        The resolved directory that will hold the project environment (or the
        repository root while the environment does not exist yet).
    cache_dir:
        The resolved global cache directory.
    device:
        Returns the device number of a path. Tests inject it to feed two
        different devices without a second filesystem.

    Returns
    -------
    bool
        ``True`` when ``UV_LINK_MODE=copy`` is required.

    Raises
    ------
    OSError
        When a device query fails (propagated from ``device``).
    """
    return device(environment_dir) != device(cache_dir)


def probe_link_paths(
    cache: Path, environment_path: Path, repo: Path
) -> tuple[Path, Path]:
    """Resolve the two directories whose devices decide the link mode.

    The environment's own location is used when it exists, since a ``.venv``
    may be a symlink to another filesystem; otherwise the repository root is.

    Parameters
    ----------
    cache:
        The global cache directory.
    environment_path:
        The project's virtual environment, which may not exist yet.
    repo:
        The repository root, used when the environment does not exist.

    Returns
    -------
    tuple[Path, Path]
        The resolved environment (or repository) directory and cache directory.

    Raises
    ------
    GateError
        When a path cannot be inspected or resolved.
    """
    try:
        target = environment_path if environment_path.exists() else repo
        return target.resolve(), cache.resolve()
    except OSError as exc:
        message = f"cannot resolve the uv cache and project paths: {exc}"
        raise GateError(message) from exc


def copy_mode_required(
    cache: Path,
    environment_path: Path,
    repo: Path,
    device: cabc.Callable[[Path], int] = device_of,
) -> bool:
    """Probe the paths, then report whether copy mode is needed.

    Raises
    ------
    GateError
        When a path cannot be resolved or a device query fails.
    """
    environment_dir, cache_dir = probe_link_paths(cache, environment_path, repo)
    try:
        return needs_copy_mode(environment_dir, cache_dir, device)
    except OSError as exc:
        message = f"cannot compare the filesystems of the uv cache and project: {exc}"
        raise GateError(message) from exc


class Context:
    """The cleaned environment, the located uv and the selected cache."""

    def __init__(
        self, env: dict[str, str], uv: str, cache: Path, run_git: RunGit = _run_git
    ) -> None:
        """Hold the resolved execution context; ``run_git`` is how Git is asked."""
        self.run_git = run_git
        self.env = env
        self.uv = uv
        self.cache = cache
        self._shim_dir: str | None = None

    def with_env(self, env: dict[str, str]) -> Context:
        """Return a context that runs uv in ``env``; this one keeps the shim."""
        return Context(env, self.uv, self.cache, self.run_git)

    def install_git_shim(self) -> None:
        """Put ``/usr/bin/git`` first on ``PATH`` through a one-file shim dir."""
        if not (SYSTEM_GIT.is_file() and os.access(SYSTEM_GIT, os.X_OK)):
            return
        self._shim_dir = tempfile.mkdtemp(prefix="uv-gate-git-")
        (Path(self._shim_dir) / "git").symlink_to(SYSTEM_GIT)
        self.env["PATH"] = os.pathsep.join([self._shim_dir, self.env["PATH"]])

    def close(self) -> None:
        """Remove the Git shim directory, if one was made."""
        if self._shim_dir is not None:
            shutil.rmtree(self._shim_dir, ignore_errors=True)
            self._shim_dir = None


def _query_cache_dir(uv: str, env: dict[str, str]) -> str:
    """Ask uv for the global cache directory with no config and no override.

    uv's colour switches could wrap the path in escape codes, so the query runs
    with ``NO_COLOR=1`` (which uv ranks above ``FORCE_COLOR``) and any escape is
    stripped defensively.
    """
    try:
        status, stdout, stderr = _capture(
            [uv, "--no-config", "cache", "dir"],
            {**env, "NO_COLOR": "1"},
            CACHE_QUERY_SECONDS,
        )
    except (OSError, UnicodeError) as exc:
        message = f"cannot run {uv} to find the cache directory: {exc}"
        raise GateError(message) from exc
    except subprocess.TimeoutExpired as exc:
        message = (
            f"`{uv} --no-config cache dir` did not answer within {CACHE_QUERY_SECONDS}s"
        )
        raise GateError(message) from exc
    if status != 0 or not stdout.strip():
        message = (
            f"`{uv} --no-config cache dir` failed with status {status}: "
            f"{stderr.strip()}"
        )
        raise GateError(message)
    return ANSI_ESCAPE.sub("", stdout).rstrip("\r\n")


def _cache_location(
    environ: cabc.Mapping[str, str], uv: str, env: dict[str, str]
) -> Path:
    """Return the absolute global cache directory or refuse.

    On GitHub Actions the ``UV_CACHE_DIR`` that ``setup-uv`` and ``setup-rust``
    restore and save is used, because any other directory would be a cache that
    is never saved. Elsewhere an inherited value is ignored, as a stale override
    would defeat the global cache, and uv is asked.
    """
    inherited = environ.get("UV_CACHE_DIR", "")
    in_ci = environ.get("GITHUB_ACTIONS") == "true"
    cache = Path(inherited if in_ci and inherited else _query_cache_dir(uv, env))
    if not cache.is_absolute():
        message = f"the uv cache location {str(cache)!r} is not an absolute path"
        raise GateError(message)
    return cache


def _ensure_cache(cache: Path) -> None:
    """Create a validated cache path before probing its filesystem."""
    try:
        cache.mkdir(parents=True, exist_ok=True)
    except OSError as exc:
        message = f"cannot create the uv cache directory {cache}: {exc}"
        raise GateError(message) from exc


def _locate_uv(env: cabc.Mapping[str, str]) -> str:
    """Find uv on the cleaned ``PATH``, or refuse."""
    try:
        found = shutil.which("uv", path=env["PATH"])
        if found is not None:
            return str(Path(found).resolve())
    except OSError as exc:
        message = f"cannot look for uv on the cleaned PATH: {exc}"
        raise GateError(message) from exc
    message = "uv is not available on the cleaned PATH; install uv and retry"
    raise GateError(message)


def _with_git_shim(context: Context) -> Context:
    """Install the Git shim, closing the context and refusing on failure."""
    try:
        context.install_git_shim()
    except OSError as exc:
        context.close()
        message = f"cannot set up the Git shim directory: {exc}"
        raise GateError(message) from exc
    return context


def build_context(
    environ: cabc.Mapping[str, str],
    repo: Path,
    home: Path | None = None,
    device: cabc.Callable[[Path], int] = device_of,
) -> Context:
    """Build the cleaned environment, locate uv and select the cache.

    Parameters
    ----------
    environ:
        The inherited environment.
    repo:
        The repository root (normally the current directory).
    home:
        The home directory, defaulting to ``Path.home()``.
    device:
        Returns a path's device number; injected by tests, see
        ``needs_copy_mode``.

    Returns
    -------
    Context
        The ready context. Call ``Context.close`` when finished.

    Raises
    ------
    GateError
        When uv is absent from the cleaned ``PATH``, the cache directory
        cannot be found or created, or the filesystems cannot be compared.
    """
    env = clean_environment(environ, home or Path.home())
    uv = _locate_uv(env)
    cache = _cache_location(environ, uv, env)
    _ensure_cache(cache)
    env["UV_CACHE_DIR"] = str(cache)
    configured = env.get("UV_PROJECT_ENVIRONMENT")
    environment_path = (repo / configured) if configured else repo / ".venv"
    if copy_mode_required(cache, environment_path, repo, device):
        env["UV_LINK_MODE"] = "copy"
    return _with_git_shim(Context(env, uv, cache))


def _forward_stderr(chunk: bytes) -> bool:
    """Write ``chunk`` to our standard error; report whether forwarding can go on."""
    try:
        sys.stderr.buffer.write(chunk)
        sys.stderr.buffer.flush()
    except (OSError, ValueError):
        _discard_stderr()
        return False
    return True


def _pump(stream: typ.IO[bytes], tail: bytearray, exited: threading.Event) -> None:
    """Copy the child's standard error from ``stream`` to ours, keeping the tail.

    The reader owns ``stream`` and closes it only at end of file. An abandoned
    reader must keep its descriptor open, or a later child's pipe could be
    given the same number and be read by this one.

    A failed write stops the forwarding but never the reading: a child that
    blocks on a full pipe would otherwise hang ``process.wait()``. Nothing is
    forwarded once ``exited`` is set.
    """
    forwarding = True
    with stream:
        while chunk := os.read(stream.fileno(), 4096):
            tail.extend(chunk)
            del tail[:-TAIL_BYTES]
            forwarding = forwarding and not exited.is_set() and _forward_stderr(chunk)


def _drain(reader: threading.Thread, exited: threading.Event) -> None:
    """Wait a bounded time for the last of the child's standard error.

    A detached child can hold the pipe open for ever. Anything written after
    the wait is neither forwarded nor in the tail, which is said aloud.
    """
    reader.join(DRAIN_SECONDS)
    exited.set()
    if reader.is_alive():
        say(f"stderr was not fully read after {DRAIN_SECONDS} s; it may be incomplete.")


def _run_streaming(argv: list[str], env: dict[str, str]) -> tuple[int, str]:
    """Run ``argv``, passing standard error through while keeping its tail."""
    tail = bytearray()
    try:
        process = subprocess.Popen(  # noqa: S603  # fixed argv, no shell
            argv, env=env, stderr=subprocess.PIPE
        )
    except OSError as exc:
        message = f"cannot start {argv[0]}: {exc}"
        raise GateError(message) from exc
    stream = process.stderr
    if stream is None:  # pragma: no cover - PIPE was requested
        return process.wait(), ""

    exited = threading.Event()
    reader = threading.Thread(target=_pump, args=(stream, tail, exited), daemon=True)
    reader.start()
    try:
        status = process.wait()
    except BaseException:
        process.terminate()
        raise
    finally:
        _drain(reader, exited)
    return status, bytes(tail).decode("utf-8", errors="replace")


def _online_allowed(env: cabc.Mapping[str, str]) -> bool:
    """Report whether the single bounded online step may run."""
    return env.get(ALLOW_ONLINE_VARIABLE, "1") != "0"


TOOL_NAME = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]*")


def describe_spec(spec: str) -> str:
    """Name a tool specification without its URL, credentials or version.

    A pinned Git specification can carry URL userinfo or query strings, so
    logs and refusals use only the package name, or a fixed label for Git URLs.
    """
    if spec.startswith("git+"):
        return "a git+ URL"
    found = TOOL_NAME.match(spec)
    return found.group(0) if found else "an unnamed tool"


def _report(kind: Kind, status: int, *, where: str, fetching: bool = False) -> None:
    """Explain a failure that the helper will not retry."""
    say(f"{kind.value}: {where} failed with status {status}. {ADVICE[kind]}.")
    if fetching and kind is Kind.AUTH:  # the step read no global or system config
        say(
            "fetching steps read no global or system Git configuration, so a "
            "credential helper set there is not used."
        )


def _is_forbidden_short(name: str) -> bool:
    """Report whether ``name`` is, or clusters, a forbidden single-dash alias.

    A first letter in ``FORBIDDEN_SHORT`` is always refused. A purely
    alphabetic cluster such as ``-qU`` is refused when any letter is
    forbidden, so a boolean flag cannot smuggle ``-U`` or ``-n`` behind
    another. That also refuses a value glued to a short option (``-pPyPy``),
    which fails closed; write ``-p PyPy`` instead.
    """
    if name[:1] != "-" or name[1:2] in {"", "-"}:
        return False
    letters = name[1:]
    return letters[0] in FORBIDDEN_SHORT or (
        letters.isalpha() and any(flag in FORBIDDEN_SHORT for flag in letters)
    )


def _is_forbidden(name: str) -> bool:
    """Report whether ``name`` overrides the gate's own policy."""
    return (
        name in FORBIDDEN_FLAGS
        or name.startswith(FORBIDDEN_PREFIXES)
        or _is_forbidden_short(name)
    )


def _refuse_forbidden(arguments: cabc.Sequence[str]) -> None:
    """Refuse flags that would refresh, upgrade or go online implicitly."""
    for argument in arguments:
        name = argument.split("=", 1)[0]
        if _is_forbidden(name):
            message = (
                f"{name} is not allowed: the gate controls locking, freshness "
                "and network use itself"
            )
            raise GateError(message)


def _carried_directories(ctx: Context) -> list[str]:
    """Return the ``safe.directory`` values a fetching step keeps.

    When Git cannot be read, say so and keep none: most fetching steps need no
    trusted directory, so the command goes on.
    """
    try:
        return safe_directories(ctx.env, ctx.run_git)
    except GateError as exc:
        say(f"cannot read safe.directory, so none is carried over: {exc}.")
        return []


def _offline_then_online(
    ctx: Context, offline: list[str], online: list[str], action: str
) -> int:
    """Run ``offline``, then ``online`` once, only for a proven recoverable miss.

    Reports name the online command by its first words after ``uv`` (``sync
    --locked`` or ``tool run``; the offline one adds ``--offline``), and
    ``action`` is what is said before the online attempt.
    ``UV_GATE_ALLOW_ONLINE=0`` forbids that attempt.
    """
    where = f"uv {online[1]} {online[2]}"
    status, text = _run_streaming(offline, ctx.env)
    if status == 0:
        return 0
    kind = classify(text)
    if kind not in ONLINE_RECOVERABLE:
        _report(kind, status, where=f"{where} --offline", fetching=True)
        return status
    if not _online_allowed(ctx.env):
        say(
            f"{kind.value}: {ADVICE[kind]}; the online retry is disabled by "
            f"{ALLOW_ONLINE_VARIABLE}=0."
        )
        return status
    say(f"{kind.value}: {ADVICE[kind]}; {action}.")
    status, text = _run_streaming(online, ctx.env)
    if status != 0:
        _report(classify(text), status, where=where, fetching=True)
    return status


def prepare(ctx: Context, sync_args: cabc.Sequence[str]) -> int:
    """Prepare dependencies offline, going online once for a proven miss.

    Parameters
    ----------
    ctx:
        The execution context.
    sync_args:
        Extra ``uv sync`` arguments (groups, extras, Python version) that the
        gates must also use.

    Returns
    -------
    int
        uv's exit status.
    """
    return _offline_then_online(
        ctx.with_env(isolated_git_environment(ctx.env, _carried_directories(ctx))),
        [ctx.uv, "sync", "--locked", "--offline", *sync_args],
        [ctx.uv, "sync", "--locked", *sync_args],
        "running one online `uv sync --locked`",
    )


def run_gate(
    ctx: Context, uv_args: cabc.Sequence[str], command: cabc.Sequence[str]
) -> int:
    """Run ``command`` in the prepared environment, offline and frozen.

    Parameters
    ----------
    ctx:
        The execution context.
    uv_args:
        Extra ``uv run`` arguments (groups, extras, Python version).
    command:
        The command to run.

    Returns
    -------
    int
        The command's exit status.
    """
    argv = [ctx.uv, "run", "--frozen", "--offline", *uv_args, "--", *command]
    status, text = _run_streaming(argv, ctx.env)
    if status != 0:
        kind = classify(text)
        if kind is not Kind.UNKNOWN:
            say(f"{kind.value}: {ADVICE[kind]}. Run `prepare` first if needed.")
    return status


def tool_spec(tool_args: cabc.Sequence[str], command: cabc.Sequence[str]) -> str:
    """Return the tool specification that ``uv tool run`` would execute.

    Parameters
    ----------
    tool_args:
        Options placed before ``--``; ``--from SPEC`` names the package.
    command:
        The words after ``--``; the first is the executable.

    Returns
    -------
    str
        The ``--from`` value, or the executable when ``--from`` is absent.

    Raises
    ------
    GateError
        When there is nothing to run.
    """
    for index, argument in enumerate(tool_args):
        if argument == "--from" and index + 1 < len(tool_args):
            return tool_args[index + 1]
        if argument.startswith("--from="):
            return argument.split("=", 1)[1]
    if not command:
        message = "tool needs `--from SPEC` or a command after `--`"
        raise GateError(message)
    return command[0]


def is_pinned(spec: str) -> bool:
    """Report whether ``spec`` pins an exact version or a full commit.

    Accepted: ``name==1.2.3``, ``name@1.2.3``, ``git+URL@<40 hex digits>`` and
    the same Git URL as a direct reference, ``name[extra] @ git+URL@<40 hex
    digits>``. Rejected: bare names, ranges, ``@latest`` and Git refs that are
    not a full commit SHA, in either Git form.

    Examples
    --------
    >>> is_pinned("ruff==0.16.4"), is_pinned("typos@1.2.3"), is_pinned("ruff")
    (True, True, False)
    >>> is_pinned("cibuildwheel>=2.16"), is_pinned("tool@latest")
    (False, False)
    >>> sha = "0123456789abcdef0123456789abcdef01234567"
    >>> is_pinned(f"tool[extra] @ git+https://example.invalid/t.git@{sha}")
    True
    >>> is_pinned("tool[extra] @ git+https://example.invalid/t.git@main")
    False
    """
    direct = DIRECT_REFERENCE.fullmatch(spec)
    if direct is not None:
        return is_pinned(direct.group("url"))
    if spec.startswith("git+"):
        # The revision is the text after the last `@` of the URL's path; an `@`
        # in a query string or fragment never names one.
        try:
            location = urlparse.urlsplit(spec).path
        except ValueError:  # never echo the message: it can hold a credential
            return False
        _, found, ref = location.rpartition("@")
        return bool(found and FULL_SHA.fullmatch(ref))
    return any(_is_exact_pin(spec, separator) for separator in ("==", "@"))


def _is_exact_pin(spec: str, separator: str) -> bool:
    """Report whether ``spec`` is ``name<separator>version`` with a real version."""
    name, found, version = spec.partition(separator)
    if not found or version == "latest":
        return False
    return bool(PINNED_NAME.fullmatch(name) and PINNED_VERSION.fullmatch(version))


def _probe_options(tool_args: cabc.Sequence[str], spec: str) -> list[str]:
    """Return the options that make uv build ``spec``'s environment for the probe."""
    options = list(tool_args)
    if not any(arg == "--from" or arg.startswith("--from=") for arg in options):
        # uv accepts name@version as a command but --from expects a requirement.
        rewrite = _is_exact_pin(spec, "@") and spec.split("@")[0] not in INTERPRETERS
        options += ["--from", spec.replace("@", "==", 1) if rewrite else spec]
    return options


def tool(
    ctx: Context, tool_args: cabc.Sequence[str], command: cabc.Sequence[str]
) -> int:
    """Resolve a pinned environment, then run the requested tool once offline.

    Only the isolated interpreter probe can earn an online attempt. A tool
    can itself invoke uv or print a resolver diagnostic on an unrelated
    failure, so its stderr must never drive a second execution.

    Parameters
    ----------
    ctx:
        The execution context.
    tool_args:
        Options for ``uv tool run`` placed before ``--``.
    command:
        The executable and its arguments.

    Returns
    -------
    int
        The probe's status when it fails, otherwise the tool's exit status.

    Raises
    ------
    GateError
        When there is nothing to run.
    """
    spec = tool_spec(tool_args, command)
    base = [ctx.uv, "tool", "run"]
    probe = [*_probe_options(tool_args, spec), "--", "python", "-I", "-c", "pass"]
    status = _offline_then_online(
        ctx.with_env(isolated_git_environment(ctx.env, _carried_directories(ctx))),
        [*base, "--offline", *probe],
        [*base, *probe],
        f"warming {describe_spec(spec)} online once",
    )
    if status:
        return status
    status, _ = _run_streaming(
        [*base, "--offline", *tool_args, "--", *command], ctx.env
    )
    return status


def _script_block(script: Path, text: str) -> str:
    """Return the TOML of the one PEP 723 ``script`` block in ``text``."""
    blocks = [m for m in SCRIPT_BLOCK.finditer(text) if m["type"] == "script"]
    if len(blocks) != 1:
        message = (
            f"{script} needs exactly one PEP 723 `script` block; "
            "use `run` for a script without inline metadata"
        )
        raise GateError(message)
    return "".join(
        line[2:] if line.startswith("# ") else line[1:]
        for line in blocks[0]["content"].splitlines(keepends=True)
    )


def _script_metadata(script: Path) -> dict[str, typ.Any]:
    """Return the parsed PEP 723 ``script`` block of an unlocked script."""
    try:
        import tomllib
    except ImportError as exc:  # Python before 3.11
        message = (
            f"cannot check the pins of {script} without Python 3.11 or later; "
            f"run `uv lock --script {script}` and commit {script}.lock"
        )
        raise GateError(message) from exc
    try:
        return tomllib.loads(_script_block(script, script.read_text(encoding="utf-8")))
    except (OSError, UnicodeDecodeError, tomllib.TOMLDecodeError) as exc:
        message = f"cannot read the inline metadata of {script}: {exc}"
        raise GateError(message) from exc


def _is_pinned_requirement(requirement: object) -> bool:
    """Report whether one inline dependency, markers aside, is an exact pin."""
    if not isinstance(requirement, str):
        return False
    # A marker follows `;`; in a URL requirement it needs the space before it.
    spec = requirement.split(" ;" if "git+" in requirement else ";")[0].strip()
    if "git+" not in spec:
        # PEP 508 also allows `name (==1.0)`.
        spec = re.sub(r"\s*\(\s*(==[^()]*?)\s*\)$", r"\1", spec)
        spec = re.sub(r"\s*(==|@)\s*", r"\1", spec)
    return is_pinned(spec)


def _uv_settings(metadata: cabc.Mapping[str, typ.Any]) -> object:
    """Return the block's ``[tool.uv]`` table, or whatever stands in its place."""
    tool_table = metadata.get("tool", {})
    if not isinstance(tool_table, dict):
        return tool_table
    return tool_table.get("uv", {})


def _pin_fix(script: Path) -> str:
    """Name the two ways to fix an unlocked script that is refused."""
    return f"pin it exactly, or run `uv lock --script {script}` and commit the lock"


def _refuse_unpinned(script: Path, metadata: cabc.Mapping[str, typ.Any]) -> None:
    """Refuse inline metadata that does not fix every direct dependency."""
    _refuse_unpinned_dependencies(script, metadata)
    _refuse_uv_settings(script, metadata)


def _refuse_unpinned_dependencies(
    script: Path, metadata: cabc.Mapping[str, typ.Any]
) -> None:
    """Refuse a dependency list that holds anything but exact pins."""
    fix = _pin_fix(script)
    dependencies = metadata.get("dependencies", [])
    if not isinstance(dependencies, list):
        message = f"`dependencies` of {script} is not a list; {fix}"
        raise GateError(message)
    for requirement in dependencies:
        if not _is_pinned_requirement(requirement):
            shown = describe_spec(str(requirement))
            message = f"dependency {shown} of {script} is not pinned; {fix}"
            raise GateError(message)


def _refuse_uv_settings(script: Path, metadata: cabc.Mapping[str, typ.Any]) -> None:
    """Refuse a ``[tool.uv]`` setting that could undo a checked pin."""
    # Sources, overrides and the like can replace a checked pin; only the
    # release-date cut-off cannot.
    settings = _uv_settings(metadata)
    if not isinstance(settings, dict) or set(settings) - {"exclude-newer"}:
        fix = _pin_fix(script)
        message = f"{script} has [tool.uv] settings that can replace a pin; {fix}"
        raise GateError(message)


def script_is_locked(script: Path) -> bool:
    """Report whether ``script`` has a lock; refuse an unlocked, unpinned one.

    Parameters
    ----------
    script:
        A PEP 723 script.

    Returns
    -------
    bool
        True when ``<script>.lock`` exists, so the caller can enforce it.

    Raises
    ------
    GateError
        When the script is missing, or it has no lock and its inline block does
        not fix every direct dependency.
    """
    if not script.is_file():
        message = f"script {script} does not exist"
        raise GateError(message)
    if script.with_name(f"{script.name}.lock").is_file():
        return True
    _refuse_unpinned(script, _script_metadata(script))
    return False


def run_script(
    ctx: Context, uv_args: cabc.Sequence[str], command: cabc.Sequence[str]
) -> int:
    """Prepare a PEP 723 script's environment, then run the script once offline.

    Parameters
    ----------
    ctx:
        The execution context.
    uv_args:
        Interpreter options, given to both ``uv`` commands.
    command:
        The script, then its arguments.

    Returns
    -------
    int
        The preparation's status when it fails, otherwise the script's.
    """
    locked = script_is_locked(Path(command[0]))
    sync = [ctx.uv, "sync", "--script", command[0], *uv_args]
    if locked:
        sync.append("--locked")
    status = _offline_then_online(
        ctx.with_env(isolated_git_environment(ctx.env, _carried_directories(ctx))),
        [*sync, "--offline"],
        sync,
        "running one online `uv sync --script`",
    )
    if status:
        return status
    frozen = ["--frozen"] if locked else []
    status, _ = _run_streaming(
        [ctx.uv, "run", "--offline", *frozen, *uv_args, "--script", "--", *command],
        ctx.env,
    )
    return status


def _refuse_script_options(options: cabc.Sequence[str]) -> None:
    """Allow only the interpreter choice before ``--`` in a ``script`` request."""
    words = iter(options)
    for word in words:
        if word in {"--python", "-p"} and next(words, None) is not None:
            continue
        if word.startswith("--python="):
            continue
        message = f"script accepts only --python before `--`, not {word!r}"
        raise GateError(message)


USAGE = """\
usage: uv_gate.py prepare [UV_SYNC_ARGS...]
       uv_gate.py run [UV_RUN_ARGS...] -- COMMAND [ARGS...]
       uv_gate.py tool [--from SPEC] [UV_TOOL_RUN_ARGS...] -- EXECUTABLE [ARGS...]
       uv_gate.py script [--python VERSION] -- SCRIPT.py [ARGS...]

prepare  uv sync --locked --offline; one online `uv sync --locked` only when
         uv proves a file is missing from the cache.
run      uv run --frozen --offline; never online, never retried.
tool     Resolve the pinned tool, warming online once on a proven cache miss.
         Run the command exactly once offline.
script   Prepare a PEP 723 script's environment, online once on a proven cache
         miss, then run it once offline. Needs SCRIPT.py.lock or exact pins.

Set UV_GATE_ALLOW_ONLINE=0 to forbid the online step entirely.
"""


def _split(arguments: cabc.Sequence[str]) -> tuple[list[str], list[str]]:
    """Split ``arguments`` at the first ``--``."""
    items = list(arguments)
    if "--" not in items:
        return items, []
    index = items.index("--")
    return items[:index], items[index + 1 :]


def main(
    argv: cabc.Sequence[str] | None = None,
    environ: cabc.Mapping[str, str] | None = None,
) -> int:
    """Run the helper and return its exit status.

    Parameters
    ----------
    argv:
        Arguments after the program name; defaults to ``sys.argv[1:]``.
    environ:
        The inherited environment; defaults to ``os.environ``.

    Returns
    -------
    int
        uv's exit status, or 2 when the helper itself refuses.
    """
    args = list(sys.argv[1:] if argv is None else argv)
    if args[:1] in (["-V"], ["--version"]):
        sys.stdout.write(f"uv_gate {VERSION}\n")
        return 0
    if not args or args[0] in {"-h", "--help"}:
        sys.stderr.write(USAGE)
        return REFUSAL_STATUS if not args else 0
    subcommand, rest = args[0], args[1:]
    if subcommand not in {"prepare", "run", "tool", "script"}:
        say(f"unknown subcommand {subcommand!r}")
        sys.stderr.write(USAGE)
        return REFUSAL_STATUS
    status, refused = _dispatch(subcommand, rest, environ)
    outcome = "refused" if refused else "ok" if status == 0 else "failed"
    say(f"metric uv-gate.{subcommand}={outcome}")
    return status


def validate_request(subcommand: str, rest: cabc.Sequence[str]) -> None:
    """Check a request without touching the environment or the filesystem.

    Parameters
    ----------
    subcommand:
        One of ``prepare``, ``run``, ``tool`` or ``script``.
    rest:
        The arguments after the subcommand.

    Raises
    ------
    GateError
        For a forbidden flag, a missing command or script, or an unpinned tool.
    """
    before, after = (list(rest), []) if subcommand == "prepare" else _split(rest)
    _refuse_forbidden(before)
    if subcommand in {"run", "script"} and not after:
        message = f"{subcommand} needs a command after `--`"
        raise GateError(message)
    if subcommand == "script":
        _refuse_script_options(before)
    if subcommand == "tool":
        _validate_tool(before, after)


def _validate_tool(before: cabc.Sequence[str], after: cabc.Sequence[str]) -> None:
    """Refuse a ``tool`` request that is unpinned or would read standard input."""
    words = list(before)
    if "--with-requirements=-" in words or any(
        words[index : index + 2] == ["--with-requirements", "-"]
        for index in range(len(words))
    ):
        message = (
            "`--with-requirements -` is refused: the probe would consume "
            "standard input; name a requirements file"
        )
        raise GateError(message)
    spec = tool_spec(before, after)
    if not is_pinned(spec):
        message = (
            f"tool spec for {describe_spec(spec)} is not pinned; use "
            "name==VERSION, name@VERSION or git+URL@<full commit SHA>"
        )
        raise GateError(message)


def _dispatch(
    subcommand: str,
    rest: cabc.Sequence[str],
    environ: cabc.Mapping[str, str] | None,
) -> tuple[int, bool]:
    """Run ``subcommand``; return its status and whether the helper refused."""
    context: Context | None = None
    try:
        validate_request(subcommand, rest)
        if subcommand == "script":
            # Refuse an unpinned script before anything touches the cache.
            script_is_locked(Path(_split(rest)[1][0]))
        context = build_context(os.environ if environ is None else environ, Path.cwd())
        if subcommand == "prepare":
            return prepare(context, rest), False
        before, after = _split(rest)
        if subcommand == "run":
            return run_gate(context, before, after), False
        if subcommand == "script":
            return run_script(context, before, after), False
        return tool(context, before, after), False
    except GateError as exc:
        say(str(exc))
        return REFUSAL_STATUS, True
    finally:
        if context is not None:
            context.close()


if __name__ == "__main__":
    sys.exit(main())
