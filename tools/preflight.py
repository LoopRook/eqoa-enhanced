#!/usr/bin/env python3
# Code in this file published in EQOA Enhanced 0.4.5 or earlier is MIT (see NOTICE). LoopRook's additions first published in 0.4.6 or later are under the GNU Affero General Public License v3 or later (see LICENSE); upstream and third-party code stays under its own license.
"""One command to run before every `ci_gates.py push`: the checks a runner would fail on, in the order of their cost.

    python tools/preflight.py          # everything (cargo checks included, shared target dir)
    python tools/preflight.py --fast   # (a)-(e): no cargo, a few seconds
    python tools/preflight.py --no-touch  # the cargo checks without touching the sources first

  (a) the fork footprint (`check_fork_footprint.py --base <reviewed_base>`)
  (b) the bundled mods' manifest (`update_bundled_manifest.py --check`)
  (c) the API tiers (`api_tiers.py --check`)
  (d) the names a host or pull-request line may not use (a Python copy of the seam-name tests, read from their words)
  (e) every test a workflow names (a filter, a `--skip`) exists in `crates/`
  (g) the shared mod documentation names no build (`check_shared_docs.py`)
  (f) `cargo check -p eqoa` for the tests, the normal build and wasm32

It stops at the first failure with one line saying why, and prints a table of what ran. Exit 0 only when all ran clean.
The desktop-off build (`cfg(desktop)` unset) is not a step: `crates/eqoa/build.rs` sets it from the target OS alone, so
turning it off means editing that file or installing another OS's std; neither is cheap or neutral.
"""
from __future__ import annotations

import argparse
import json
import os
import re
import shlex
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PY = sys.executable


# ---- (e) the tests the workflows name ------------------------------------------------------------------------------

# cargo's options that take a value as the next word (those with `=` carry it already)
_CARGO_VALUE_OPTS = {"-p", "--package", "--bin", "--target", "--test", "--features", "-F", "--manifest-path", "-j", "--jobs", "--profile", "--color"}
# libtest's (after `--`)
_TEST_VALUE_OPTS = {"--test-threads", "--skip", "--format", "--color", "--logfile", "--shuffle-seed", "-Z"}


_CORPUS: dict[Path, tuple[set[str], set[str]]] = {}


def rust_corpus(root: Path) -> tuple[set[str], set[str]]:
    """The names of every `fn` and every module (`mod x`, a file `x.rs`, a folder `x`) under `crates/`."""
    if root in _CORPUS:
        return _CORPUS[root]
    fns: set[str] = set()
    mods: set[str] = set()
    fn_re = re.compile(r"\bfn\s+([A-Za-z_][A-Za-z0-9_]*)")
    mod_re = re.compile(r"\bmod\s+([A-Za-z_][A-Za-z0-9_]*)")
    for path in (root / "crates").rglob("*.rs"):
        if "target" in path.parts:
            continue
        try:
            text = path.read_text(encoding="utf-8", errors="replace")
        except OSError:
            continue
        fns.update(fn_re.findall(text))
        mods.update(mod_re.findall(text))
        mods.add(path.stem)
        mods.add(path.parent.name)
    _CORPUS[root] = (fns, mods)
    return fns, mods


def cargo_test_words(command: str) -> list[str]:
    """The test filters of one `cargo ... test ...` command line: the positional words, before and after `--`."""
    m = re.search(r"\bcargo(?:\s+\+\S+)?\s+test\b", command)
    if not m:
        return []
    segment = command[m.end():]
    for stop in (" 2>&1", " |", " ;", " &&"):
        segment = segment.split(stop)[0]
    try:
        words = shlex.split(segment)
    except ValueError:
        words = segment.split()
    out: list[str] = []
    after_dashes = False
    i = 0
    while i < len(words):
        w = words[i]
        if w == "--":
            after_dashes = True
        elif w.startswith("-") or w.startswith("+"):
            takes = _TEST_VALUE_OPTS if after_dashes else _CARGO_VALUE_OPTS
            if "=" not in w and w in takes:
                i += 1
        elif not any(c in w for c in "$[]{}()*"):
            out.append(w)
        i += 1
    return out


def workflow_test_references(text: str) -> list[tuple[str, str]]:
    """(kind, name) of every test a workflow's text names: `filter` words of a `cargo test` line, and `skip` names."""
    refs: list[tuple[str, str]] = []
    for name in re.findall(r"--skip[ =]+([A-Za-z_][A-Za-z0-9_:]*)", text):
        refs.append(("skip", name))
    for line in text.splitlines():
        for word in cargo_test_words(line):
            refs.append(("filter", word))
    return refs


def stale_test_references(refs: list[tuple[str, str]], fns: set[str], mods: set[str]) -> list[str]:
    """One line for each reference that names no test: a `fn` that is not there, or a module that is not declared."""
    stale = []
    for kind, name in refs:
        if kind == "skip":
            if name.split("::")[-1] not in fns:
                stale.append(f"--skip {name}: no `fn {name.split('::')[-1]}` under crates/")
            continue
        parts = [p for p in name.split("::") if p]
        if not parts:
            continue
        prefix_only = name.endswith("::")
        if "::" not in name and not prefix_only:
            # a bare word is a substring of a test's path: some fn must hold it
            if not any(name in f for f in fns):
                stale.append(f"filter {name}: no test function name holds it")
            continue
        modules = parts if prefix_only else parts[:-1]
        missing = [p for p in modules if p not in mods]
        if missing:
            stale.append(f"filter {name}: no module `{missing[0]}` under crates/")
        elif not prefix_only and parts[-1] not in fns:
            stale.append(f"filter {name}: no `fn {parts[-1]}` under crates/")
    return stale


def stale_workflow_tests(root: Path = ROOT) -> list[str]:
    fns, mods = rust_corpus(root)
    out = []
    for wf in sorted((root / ".github" / "workflows").glob("*.yml")):
        refs = workflow_test_references(wf.read_text(encoding="utf-8", errors="replace"))
        out.extend(f"{wf.name}: {s}" for s in stale_test_references(refs, fns, mods))
    return out


# ---- (d) the names a host or pull-request line may not use ---------------------------------------------------------

def _rust_const_strings(source: str, name: str) -> list[str]:
    m = re.search(rf"const\s+{name}\s*:\s*\[&str;\s*\d+\]\s*=\s*(\[.*?\]);", source, re.S)
    if not m:
        raise ValueError(f"the seam-name tests have no const {name}")
    return re.findall(r'"([^"]*)"', m.group(1))


def host_words(line: str) -> list[str]:
    """The words of a line as the host scan reads them: an escape such as `\\n` is no part of a word, and a word breaks at
    an underscore, a digit and a lower-to-upper step (`forge_snapshot` holds `forge`, `UiForge` holds `forge`)."""
    plain, i = [], 0
    while i < len(line):
        c = line[i]
        if c == "\\" and i + 1 < len(line) and line[i + 1].isascii() and line[i + 1].isalpha():
            plain.append(" ")
            i += 2
        else:
            plain.append(c)
            i += 1
    words = []
    for token in re.split(r"[^A-Za-z]+", "".join(plain)):
        if not token:
            continue
        words.append(token.lower())
        start = 0
        for k in range(1, len(token)):
            if token[k - 1].islower() and token[k].isupper():
                words.append(token[start:k].lower())
                start = k
        if start > 0:
            words.append(token[start:].lower())
    return words


def _is_licence(line: str) -> bool:
    t = line.lstrip()
    return t.startswith("// Code in this file published") or t.startswith("-- Code in this file published")


def host_lines_naming_the_build(source: str, forbidden: list[str]) -> list[tuple[int, str]]:
    bad = []
    for n, line in enumerate(source.replace("\r\n", "\n").split("\n"), 1):
        if _is_licence(line):
            continue
        if any(w in forbidden for w in host_words(line)):
            bad.append((n, line.strip()))
    return bad


def pr_lines_naming_the_fork(source: str, forbidden: list[str], hook_words: list[str] | None) -> list[tuple[int, str]]:
    """The whole-file scan (every line) when `hook_words` is None, else the scan of the lines carrying a hook word.
    Words are whole alphabetic words, in any case (`fork_ext` holds `fork` and `ext`)."""
    bad = []
    for n, line in enumerate(source.replace("\r\n", "\n").split("\n"), 1):
        t = line.lstrip()
        if t.startswith("// Code in this file published") or t.startswith("#[path"):
            continue
        if not any(w.lower() in forbidden for w in re.split(r"[^A-Za-z]+", line)):
            continue
        if hook_words is not None and not any(h in line for h in hook_words):
            continue
        bad.append((n, line.strip()))
    return bad


def non_test_lines(source: str) -> list[tuple[int, str]]:
    """The lines of `source` that are not test code: an item marked `#[cfg(test)]` (a module, a function, a `use`) and the
    attributes before it are left out, to the end of its braces or its `;` (as `non_test_lines` in the seam-name tests)."""
    lines = source.replace("\r\n", "\n").split("\n")
    out, i = [], 0
    while i < len(lines):
        t = lines[i].lstrip()
        if t.startswith("#[cfg(test)]") or t.startswith("#[cfg(all(test"):
            j, depth, started = i + 1, 0, False
            while j < len(lines):
                u = lines[j]
                if not started and u.lstrip().startswith("#["):
                    j += 1
                    continue
                depth += u.count("{") - u.count("}")
                started = started or "{" in u
                if (started and depth <= 0) or (not started and u.rstrip().endswith(";")):
                    break
                j += 1
            i = j + 1
            continue
        out.append((i + 1, lines[i]))
        i += 1
    return out


def bundled_mod_ids(root: Path = ROOT) -> list[str]:
    folder = root / "bundled-mods"
    return sorted(p.name for p in folder.iterdir() if p.is_dir()) if folder.is_dir() else []


def bundled_mod_names_in_host_code(root: Path = ROOT) -> list[str]:
    """Lines of the host's non-test code (`modhost/`, not a file or folder of tests) that name a mod the build ships."""
    ids = bundled_mod_ids(root)
    host_dir = root / "crates" / "eqoa" / "src" / "modhost"
    found = []
    for path in sorted(host_dir.rglob("*.rs")):
        rel = path.relative_to(host_dir)
        if "test" in path.name or "tests" in rel.parts:
            continue
        for n, line in non_test_lines(path.read_text(encoding="utf-8", errors="replace")):
            if any(i in line for i in ids):
                found.append(f"modhost/{rel.as_posix()}:{n}: {line.strip()} (a bundled mod's id)")
    return found


def fork_name_findings(root: Path = ROOT) -> list[str]:
    """What the host's three seam-name tests (`modhost/seam_names_tests.rs`) would find, without cargo. The word lists and the
    files they read are taken from that file, so a word or a file added there is checked here."""
    test_file = root / "crates" / "eqoa" / "src" / "modhost" / "seam_names_tests.rs"
    src = test_file.read_text(encoding="utf-8")
    base = test_file.parent  # include_str! paths are relative to this folder
    host_forbidden = _rust_const_strings(src, "HOST_FORBIDDEN_WORDS")
    forbidden = [w.lower() for w in _rust_const_strings(src, "FORBIDDEN")]
    hook_words = _rust_const_strings(src, "HOOK_WORDS")
    found: list[str] = []
    # 1. every file under modhost/ (rs and lua), but the test file itself
    host_dir = root / "crates" / "eqoa" / "src" / "modhost"
    for path in sorted(host_dir.rglob("*")):
        if path.suffix in (".rs", ".lua") and path.name != "seam_names_tests.rs" and path.is_file():
            for n, text in host_lines_naming_the_build(path.read_text(encoding="utf-8", errors="replace"), host_forbidden):
                found.append(f"modhost/{path.relative_to(host_dir).as_posix()}:{n}: {text}")
    found.extend(bundled_mod_names_in_host_code(root))
    # 2. the files a pull request owns outright (every line) and the game's own files (the hook lines), by their include_str!
    pure_block = re.search(r"fn no_line_of_a_pull_requests_own_files_names_the_fork\(\).*?\n\}", src, re.S)
    own_block = re.search(r"fn no_hook_line_in_the_games_own_files_names_the_fork\(\).*?\n\}", src, re.S)
    for block, hooks in ((pure_block, None), (own_block, hook_words)):
        if not block:
            continue
        for rel in re.findall(r'include_str!\("([^"]+)"\)', block.group(0)):
            path = (base / rel).resolve()
            if not path.is_file():
                found.append(f"{rel}: named by the seam-name tests, not found")
                continue
            for n, text in pr_lines_naming_the_fork(path.read_text(encoding="utf-8", errors="replace"), forbidden, hooks):
                found.append(f"{path.relative_to(root).as_posix()}:{n}: {text}")
    return found


# ---- the steps -----------------------------------------------------------------------------------------------------

def reviewed_base(root: Path = ROOT) -> str:
    return json.loads((root / "docs" / "fork-footprint.json").read_text(encoding="utf-8"))["reviewed_base"]


def run(cmd: list[str], env: dict | None = None) -> tuple[bool, str]:
    """Run `cmd` in the repo; (ok, the last meaningful line of its output)."""
    p = subprocess.run(cmd, cwd=ROOT, env=env, capture_output=True, text=True, encoding="utf-8", errors="replace")
    out = (p.stdout + "\n" + p.stderr).strip().splitlines()
    lines = [l for l in out if l.strip()]
    pick = next((l for l in reversed(lines) if re.search(r"ERROR|FAIL|error|violation|differs|stale|out of date", l)), lines[-1] if lines else "")
    return p.returncode == 0, pick.strip()[:300]


def step_footprint() -> tuple[bool, str]:
    return run([PY, "-X", "utf8", "tools/check_fork_footprint.py", "--base", reviewed_base()])


def step_manifest() -> tuple[bool, str]:
    return run([PY, "-X", "utf8", "tools/update_bundled_manifest.py", "--check"])


def step_tiers() -> tuple[bool, str]:
    return run([PY, "-X", "utf8", "tools/api_tiers.py", "--check"])


def step_shared_docs() -> tuple[bool, str]:
    return run([PY, "-X", "utf8", "tools/check_shared_docs.py"])


def step_names() -> tuple[bool, str]:
    found = fork_name_findings()
    return (not found), (f"{len(found)} line(s) name the fork/build, first: {found[0]}" if found else "")


def step_workflow_tests() -> tuple[bool, str]:
    stale = stale_workflow_tests()
    return (not stale), (f"{len(stale)} stale test path(s), first: {stale[0]}" if stale else "")


def touch_sources(root: Path = ROOT) -> int:
    """Make this worktree's sources the newest: cargo's freshness is the file's time against the build's, and the shared
    target dir holds builds of every worktree, so a crate that another branch built a moment ago reads as up to date
    over THIS branch's older source (a false red or green: `texture_of` not found in a crate that has it). Returns the
    number of files touched."""
    n = 0
    for path in (root / "crates").rglob("*.rs"):
        if "target" not in path.parts and path.parent.name != "target":
            try:
                path.touch()
                n += 1
            except OSError:
                pass
    return n


def cargo_env() -> dict:
    env = dict(os.environ)
    env.setdefault("CARGO_TARGET_DIR", str(Path(os.environ.get("USERPROFILE", str(Path.home()))) / "Paseo" / "targets" / "shared"))
    return env


def step_cargo(args: list[str]) -> "callable":
    def go() -> tuple[bool, str]:
        return run(["cargo", "check", "-p", "eqoa", *args], env=cargo_env())
    return go


FAST_STEPS = [
    ("a footprint", step_footprint),
    ("b bundled manifest", step_manifest),
    ("c api tiers", step_tiers),
    ("d fork names", step_names),
    ("e workflow test paths", step_workflow_tests),
    ("g shared docs", step_shared_docs),
]
CARGO_STEPS = [
    ("f cargo check --tests", step_cargo(["--tests"])),
    ("f cargo check", step_cargo([])),
    ("f cargo check wasm32", step_cargo(["--target", "wasm32-unknown-unknown"])),
]


def run_steps(steps, out=sys.stdout) -> int:
    """Run `steps` in order, stopping at the first failure; print a table. Returns the exit code."""
    rows, code, reason = [], 0, ""
    for name, fn in steps:
        if code:
            rows.append((name, "skipped", ""))
            continue
        t0 = time.time()
        ok, why = fn()
        rows.append((name, "ok" if ok else "FAILED", f"{time.time() - t0:.1f} s"))
        if not ok:
            code, reason = 1, f"{name}: {why}"
    width = max(len(r[0]) for r in rows) if rows else 0
    for name, status, took in rows:
        print(f"  {name:<{width}}  {status:<8} {took}", file=out)
    print(("preflight FAILED: " + reason) if code else "preflight ok", file=out)
    return code


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--fast", action="store_true", help="(a)-(e) only: no cargo")
    ap.add_argument("--no-touch", action="store_true", help="do not touch this worktree's sources before the cargo checks")
    args = ap.parse_args(argv)
    if not args.fast and not args.no_touch:
        # see touch_sources: the shared target dir's builds are other worktrees'
        print(f"touched {touch_sources()} source files so cargo builds this worktree's, not another's")
    return run_steps(FAST_STEPS + ([] if args.fast else CARGO_STEPS))


if __name__ == "__main__":
    sys.exit(main())
