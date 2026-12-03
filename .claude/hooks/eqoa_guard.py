#!/usr/bin/env python3
"""Claude Code PreToolUse guard for Bash and PowerShell commands in this repository.

Two checks, each blocking (exit 2, reason on stderr) only on a real problem:

1. `git commit` runs `python tools/preflight.py --fast` (footprint, bundled-mod manifest, fork names,
   workflow test paths, shared docs; no cargo, about 15 s) in the repository being committed to.
   A failure blocks the commit. Repositories without tools/preflight.py are left alone.
   Escape hatch: put `EQOA_PREFLIGHT_SKIP=<reason>` in the command (for a mid-sync merge commit, say);
   say so in your report.

2. A direct cargo build/check/test/clippy/run (or a full, non-`--fast` preflight) is blocked while
   another process holds the shared build lock (`~/Paseo/cargo-build.lock`, made by tools/run_gates.py).
   `run_gates.py` itself waits for the lock, so it is never blocked.

Anything this script cannot parse is allowed: the guard must never stop unrelated work.
"""
from __future__ import annotations

import json
import os
import re
import shlex
import subprocess
import sys
from pathlib import Path

LOCK_DIR = Path.home() / "Paseo" / "cargo-build.lock"
PREFLIGHT_TIMEOUT_S = 200

# Where a command starts: the line's start or after ; & | ( or a newline, past any `VAR=value ` prefixes
# and PowerShell's `&` call operator. Words inside a quoted string (an echo, a grep) are not commands.
CMD_START = r"""(?:^|[;&|(\n])\s*(?:&\s*)?(?:[A-Za-z_][A-Za-z0-9_]*=(?:"[^"]*"|'[^']*'|\S*)\s+)*"""
GIT_COMMIT = re.compile(CMD_START + r"""git(?:\.exe)?(?:\s+(?:-c|-C)\s+(?:"[^"]*"|'[^']*'|\S+)|\s+--?[\w-]+(?:=\S+)?)*\s+commit(?![\w-])""")
GIT_DASH_C = re.compile(r"""\bgit\b[^;&|]*?\s-C\s+("[^"]*"|'[^']*'|\S+)""")
LEADING_CD = re.compile(r"""^\s*(?:cd|Set-Location|pushd)\s+("[^"]*"|'[^']*'|[^\s;&|]+)\s*(?:&&|;)""")
CARGO_BUILD = re.compile(CMD_START + r"cargo(?:\.exe)?(?:\s+\+\S+)?\s+(?:build|check|test|clippy|run|bench|nextest)\b")
FULL_PREFLIGHT = re.compile(CMD_START + r"(?:py|python3?)(?:\.exe)?(?:\s+-\S+(?:\s+utf8)?)*\s+\S*tools[/\\]preflight\.py\b(?![^;&|\n]*--fast)")


def unquote(word: str) -> str:
    try:
        parts = shlex.split(word)
        return parts[0] if parts else word
    except ValueError:
        return word.strip("\"'")


def cygpath(posix: str) -> str | None:
    """Git Bash's own spelling of a POSIX path (`/tmp/x`) as a Windows path, when Git Bash is installed."""
    try:
        out = subprocess.run(["cygpath", "-m", posix], capture_output=True, text=True, timeout=10)
    except (OSError, subprocess.SubprocessError):
        return None
    return out.stdout.strip() if out.returncode == 0 and out.stdout.strip() else None


def target_dir(command: str, cwd: str) -> Path:
    """The folder a `git commit` in `command` acts on: `git -C <dir>`, else a leading `cd <dir> &&`, else cwd."""
    base = Path(cwd or os.getcwd())
    m = GIT_DASH_C.search(command) or LEADING_CD.search(command)
    if m:
        raw = unquote(m.group(1))
        # Git Bash spells C:\ as /c/
        drive = re.match(r"^/([a-zA-Z])/(.*)$", raw)
        if drive and sys.platform == "win32":
            raw = f"{drive.group(1).upper()}:/{drive.group(2)}"
        elif raw.startswith("/") and sys.platform == "win32":
            raw = cygpath(raw) or raw
        raw = os.path.expandvars(os.path.expanduser(raw))
        p = Path(raw)
        return p if p.is_absolute() else base / p
    return base


def repo_root(folder: Path) -> Path | None:
    try:
        out = subprocess.run(
            ["git", "-c", "safe.directory=*", "-C", str(folder), "rev-parse", "--show-toplevel"],
            capture_output=True, text=True, timeout=20,
        )
    except (OSError, subprocess.SubprocessError):
        return None
    if out.returncode != 0 or not out.stdout.strip():
        return None
    return Path(out.stdout.strip())


def process_alive(pid: int) -> bool:
    """Same rule as tools/run_gates.py: unsure counts as alive. Never os.kill on Windows (it terminates)."""
    if sys.platform == "win32":
        import ctypes

        kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
        handle = kernel32.OpenProcess(0x1000, False, pid)
        if not handle:
            return ctypes.get_last_error() != 87
        try:
            code = ctypes.c_ulong()
            if not kernel32.GetExitCodeProcess(handle, ctypes.byref(code)):
                return True
            return code.value == 259
        finally:
            kernel32.CloseHandle(handle)
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    except OSError:
        return True
    return True


def lock_holder(lock_dir: Path | None = None) -> int | None:
    """The pid of a live holder of the build lock, or None when the lock is free (or only stale)."""
    lock_dir = LOCK_DIR if lock_dir is None else lock_dir
    if not lock_dir.is_dir():
        return None
    try:
        tokens = [p.name for p in lock_dir.iterdir()]
    except OSError:
        return None
    for name in tokens:
        m = re.match(r"^pid-(\d+)", name)
        if m and process_alive(int(m.group(1))):
            return int(m.group(1))
    return None


def check_commit(command: str, cwd: str) -> str | None:
    if not GIT_COMMIT.search(command) or "EQOA_PREFLIGHT_SKIP=" in command:
        return None
    root = repo_root(target_dir(command, cwd))
    if root is None or not (root / "tools" / "preflight.py").is_file():
        return None
    try:
        run = subprocess.run(
            [sys.executable, "-X", "utf8", "tools/preflight.py", "--fast"],
            cwd=root, capture_output=True, text=True, timeout=PREFLIGHT_TIMEOUT_S,
        )
    except subprocess.TimeoutExpired:
        return None  # a slow machine is not a failed check
    except OSError:
        return None
    if run.returncode == 0:
        return None
    tail = "\n".join((run.stdout + run.stderr).strip().splitlines()[-25:])
    return (
        f"Commit blocked: `python tools/preflight.py --fast` failed in {root}.\n{tail}\n\n"
        "Fix what it names (regenerate the manifest, keep fork names out of host lines, stay in the "
        "footprint budget), then commit again. Only for a commit that must land red (a mid-sync merge), "
        "add EQOA_PREFLIGHT_SKIP=<reason> to the command and say so in your report."
    )


def check_build_slot(command: str) -> str | None:
    if not (CARGO_BUILD.search(command) or FULL_PREFLIGHT.search(command)):
        return None
    if "run_gates.py" in command:
        return None  # it waits for the lock itself
    pid = lock_holder()
    if pid is None:
        return None
    return (
        f"Build slot busy: process {pid} holds the shared cargo lock ({LOCK_DIR}). One cargo build at a "
        "time across all agents. Wait for it to finish, use `python tools/run_gates.py` (which waits for "
        "the lock), run `python tools/preflight.py --fast` (no cargo), or push to the CI runners with "
        "`python tools/ci_gates.py push <branch>`."
    )


def main() -> int:
    try:
        data = json.load(sys.stdin)
    except (ValueError, OSError):
        return 0
    if data.get("tool_name") not in ("Bash", "PowerShell"):
        return 0
    command = (data.get("tool_input") or {}).get("command") or ""
    if not command:
        return 0
    for reason in (check_build_slot(command), check_commit(command, data.get("cwd") or "")):
        if reason:
            print(reason, file=sys.stderr)
            return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
