#!/usr/bin/env python3
"""Tests for the Claude Code guard hook `.claude/hooks/eqoa_guard.py` (commit preflight + build-slot check)."""
from __future__ import annotations

import importlib.util
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HOOK = ROOT / ".claude" / "hooks" / "eqoa_guard.py"

_spec = importlib.util.spec_from_file_location("eqoa_guard", HOOK)
guard = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(guard)


def run_hook(payload: dict, env: dict | None = None) -> subprocess.CompletedProcess:
    return subprocess.run(
        [sys.executable, str(HOOK)], input=json.dumps(payload), capture_output=True, text=True,
        env={**os.environ, **(env or {})}, timeout=120,
    )


def make_repo(folder: Path, preflight_exit: int | None) -> Path:
    """A git repository; with a tools/preflight.py exiting `preflight_exit` unless that is None."""
    subprocess.run(["git", "init", "-q", str(folder)], check=True)
    if preflight_exit is not None:
        (folder / "tools").mkdir()
        (folder / "tools" / "preflight.py").write_text(
            f"import sys\nprint('  a footprint  FAILED  shared file over budget' if {preflight_exit} else 'preflight ok')\n"
            f"sys.exit({preflight_exit})\n", encoding="utf-8")
    return folder


class CommitPattern(unittest.TestCase):
    def test_commits_are_recognised(self):
        for cmd in ('git commit -m "x"', 'git -c safe.directory=* commit -m x', 'git -C "C:/a b" commit --amend --no-edit',
                    'cd /c/x && git add -A && git commit -m y', 'git --no-pager commit -m z'):
            self.assertTrue(guard.GIT_COMMIT.search(cmd), cmd)

    def test_other_git_commands_are_not_commits(self):
        for cmd in ('git log --oneline', 'git status', 'git commit-tree abc', 'git show HEAD:commit.txt', 'git merge x'):
            self.assertFalse(guard.GIT_COMMIT.search(cmd), cmd)

    def test_commit_words_inside_quoted_text_are_not_commits(self):
        for cmd in ('echo "then git commit -m x"', "grep -n 'git commit' docs/x.md",
                    'echo \'{"command":"git -C /tmp/r commit -m x"}\' | python hook.py'):
            self.assertFalse(guard.GIT_COMMIT.search(cmd), cmd)

    def test_commits_after_env_prefixes_and_separators(self):
        for cmd in ("EQOA_PREFLIGHT_SKIP=sync git commit --no-edit", "git add -A; git commit -m x",
                    "(cd r && git commit -m x)", "$env:A='1'; git commit -m x", "& git commit -m x"):
            self.assertTrue(guard.GIT_COMMIT.search(cmd), cmd)

    def test_target_dir_follows_dash_c_then_leading_cd(self):
        base = Path(tempfile.gettempdir())
        self.assertEqual(guard.target_dir('git -C "sub dir" commit -m x', str(base)), base / "sub dir")
        self.assertEqual(guard.target_dir('cd other && git commit -m x', str(base)), base / "other")
        self.assertEqual(guard.target_dir('git commit -m x', str(base)), base)
        if sys.platform == "win32":
            self.assertEqual(guard.target_dir('cd "/c/Users/x y" && git commit', str(base)), Path("C:/Users/x y"))


class CommitPreflight(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def test_failing_preflight_blocks_the_commit(self):
        repo = make_repo(self.dir / "r", preflight_exit=1)
        res = run_hook({"tool_name": "Bash", "tool_input": {"command": 'git commit -m "x"'}, "cwd": str(repo)})
        self.assertEqual(res.returncode, 2, res.stderr)
        self.assertIn("preflight.py --fast", res.stderr)
        self.assertIn("over budget", res.stderr)

    def test_passing_preflight_allows_the_commit(self):
        repo = make_repo(self.dir / "r", preflight_exit=0)
        res = run_hook({"tool_name": "Bash", "tool_input": {"command": 'git commit -m "x"'}, "cwd": str(repo)})
        self.assertEqual(res.returncode, 0, res.stderr)

    def test_commit_via_dash_c_checks_that_repository(self):
        repo = make_repo(self.dir / "r", preflight_exit=1)
        res = run_hook({"tool_name": "PowerShell", "tool_input": {"command": f'git -C "{repo}" commit -m x'},
                        "cwd": str(self.dir)})
        self.assertEqual(res.returncode, 2, res.stderr)

    def test_repository_without_preflight_is_left_alone(self):
        repo = make_repo(self.dir / "r", preflight_exit=None)
        res = run_hook({"tool_name": "Bash", "tool_input": {"command": "git commit -m x"}, "cwd": str(repo)})
        self.assertEqual(res.returncode, 0, res.stderr)

    def test_skip_marker_lets_a_red_commit_through(self):
        repo = make_repo(self.dir / "r", preflight_exit=1)
        res = run_hook({"tool_name": "Bash", "tool_input": {"command": "EQOA_PREFLIGHT_SKIP=mid-sync git commit --no-edit"},
                        "cwd": str(repo)})
        self.assertEqual(res.returncode, 0, res.stderr)

    def test_non_commit_command_does_not_run_preflight(self):
        repo = make_repo(self.dir / "r", preflight_exit=1)
        res = run_hook({"tool_name": "Bash", "tool_input": {"command": "git status"}, "cwd": str(repo)})
        self.assertEqual(res.returncode, 0, res.stderr)


class BuildSlot(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.lock = Path(self.tmp.name) / "cargo-build.lock"
        self.saved = guard.LOCK_DIR
        guard.LOCK_DIR = self.lock

    def tearDown(self):
        guard.LOCK_DIR = self.saved
        self.tmp.cleanup()

    def hold(self, pid: int):
        self.lock.mkdir()
        (self.lock / f"pid-{pid}-abc.token").touch()

    def test_cargo_is_blocked_while_a_live_process_holds_the_lock(self):
        self.hold(os.getpid())
        for cmd in ("cargo test -p eqoa", "cargo check --tests", "cd x && cargo +nightly build", "python tools/preflight.py",
                    "CARGO_TARGET_DIR=/x cargo test", "& cargo.exe clippy", "python -X utf8 tools/preflight.py --no-touch"):
            reason = guard.check_build_slot(cmd)
            self.assertIsNotNone(reason, cmd)
            self.assertIn(str(os.getpid()), reason)

    def test_free_lock_allows_cargo(self):
        self.assertIsNone(guard.check_build_slot("cargo test -p eqoa"))

    def test_stale_lock_of_a_dead_process_allows_cargo(self):
        proc = subprocess.Popen([sys.executable, "-c", "pass"])
        proc.wait()
        self.hold(proc.pid)
        self.assertIsNone(guard.check_build_slot("cargo test -p eqoa"))

    def test_lock_free_commands_pass_while_locked(self):
        self.hold(os.getpid())
        for cmd in ("python tools/preflight.py --fast", "python tools/run_gates.py --filter x", "cargo --version",
                    "cargo fmt", "git status", 'grep -rn "cargo test" docs', "echo 'run cargo build later'",
                    'grep -n "tools/preflight.py" docs/DEV-TOOLS.md'):
            self.assertIsNone(guard.check_build_slot(cmd), cmd)

    def test_hook_exits_2_on_a_blocked_cargo_command(self):
        lock = Path(self.tmp.name) / "home" / "Paseo" / "cargo-build.lock"
        lock.mkdir(parents=True)
        (lock / f"pid-{os.getpid()}-abc.token").touch()
        home = str(Path(self.tmp.name) / "home")
        res = run_hook({"tool_name": "Bash", "tool_input": {"command": "cargo test -p eqoa"}, "cwd": self.tmp.name},
                       env={"USERPROFILE": home, "HOME": home})
        self.assertEqual(res.returncode, 2, res.stderr)
        self.assertIn("Build slot busy", res.stderr)


class Robustness(unittest.TestCase):
    def test_bad_input_and_other_tools_are_allowed(self):
        self.assertEqual(subprocess.run([sys.executable, str(HOOK)], input="not json", capture_output=True,
                                        text=True).returncode, 0)
        self.assertEqual(run_hook({"tool_name": "Edit", "tool_input": {"file_path": "x"}}).returncode, 0)
        self.assertEqual(run_hook({"tool_name": "Bash", "tool_input": {}}).returncode, 0)


if __name__ == "__main__":
    unittest.main()
