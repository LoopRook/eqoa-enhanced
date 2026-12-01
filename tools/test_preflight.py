#!/usr/bin/env python3
# Code in this file published in EQOA Enhanced 0.4.5 or earlier is MIT (see NOTICE). LoopRook's additions first published in 0.4.6 or later are under the GNU Affero General Public License v3 or later (see LICENSE); upstream and third-party code stays under its own license.
"""Unit tests for preflight.py, and the permanent check that no workflow names a test that is not there."""
import io
from pathlib import Path
import shutil
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))

import preflight

REAL_TEST = "play::modplay::native_tests::performance_busy_world_zero_addons_frame_and_packet_allocation_bound"


class WorkflowTestPaths(unittest.TestCase):
    def test_every_test_a_workflow_names_exists(self):
        # the permanent check: the branch gates' tools job fails here the day a rename leaves a workflow's test path stale
        self.assertEqual(preflight.stale_workflow_tests(), [])

    def corpus(self):
        return preflight.rust_corpus(preflight.ROOT)

    def stale(self, text):
        fns, mods = self.corpus()
        return preflight.stale_test_references(preflight.workflow_test_references(text), fns, mods)

    def test_the_real_test_path_is_read_and_found(self):
        refs = preflight.workflow_test_references(f"cargo +1.99.1 test --release --locked -p eqoa --bin eqoa --target x86_64-pc-windows-msvc {REAL_TEST} -- --exact --test-threads=1 --nocapture 2>&1")
        self.assertEqual(refs, [("filter", REAL_TEST)], "options and their values are not filters")
        self.assertEqual(self.stale(f"cargo test {REAL_TEST} -- --exact"), [])

    def test_a_stale_module_a_stale_fn_and_a_stale_skip_are_named(self):
        # controls: each of the three ways a rename leaves a path stale
        old_module = REAL_TEST.replace("modplay", "a_module_that_was_renamed_away")
        self.assertIn("no module `a_module_that_was_renamed_away`", self.stale(f"cargo test {old_module} -- --exact")[0])
        old_fn = REAL_TEST.replace("performance_busy_world", "a_test_that_was_deleted")
        self.assertIn("no `fn a_test_that_was_deleted", self.stale(f"cargo test {old_fn} -- --exact")[0])
        skip = self.stale("cargo test --workspace -- --skip a_skipped_test_that_was_renamed")
        self.assertTrue(skip and "--skip a_skipped_test_that_was_renamed" in skip[0], skip)
        self.assertEqual(self.stale("cargo test --workspace -- --skip the_foot_of_a_wall_darkened_and_open_ground_not"), [], "control: a real skip")

    def test_a_module_prefix_and_a_bare_word_are_checked_too(self):
        self.assertEqual(self.stale("cargo test -p eqoa --bin eqoa modhost:: -- --nocapture"), [])
        self.assertTrue(self.stale("cargo test -p eqoa --bin eqoa a_folder_nobody_made:: -- --nocapture"))
        self.assertEqual(self.stale("cargo test -- fork_ext::bundled:: audio::"), [], "words after `--` are filters")
        self.assertTrue(self.stale("cargo test no_such_bare_test_word_anywhere"))

    def test_shell_words_and_values_are_not_filters(self):
        words = preflight.cargo_test_words('cargo +1.99.1 test --locked -p eqoa --bin eqoa modhost:: -- --test-threads=1 --nocapture "${SKIPS[@]}" 2>&1 | tee x.log')
        self.assertEqual(words, ["modhost::"])
        self.assertEqual(preflight.cargo_test_words("cargo test --workspace --target x86_64-pc-windows-msvc -- --test-threads 1"), [])
        self.assertEqual(preflight.cargo_test_words("echo not a cargo line"), [])


class ForkNames(unittest.TestCase):
    FORBIDDEN = ["fork", "forge", "enhanced", "frontiersforge", "uiforge", "looprook"]

    def test_the_real_tree_is_clean(self):
        self.assertEqual(preflight.fork_name_findings(), [])

    def test_each_name_is_caught_in_any_form_and_the_neutral_lines_pass(self):
        for word in ["fork_ext", "Fork", "forge_snapshot", "FORGE", "UiForge", "Enhanced", "enhanced.opt", "FrontiersForge", "LoopRook"]:
            self.assertEqual(len(preflight.host_lines_naming_the_build(f"    let a = crate::{word}::x();", self.FORBIDDEN)), 1, word)
            self.assertEqual(len(preflight.host_lines_naming_the_build(f"/// {word}", self.FORBIDDEN)), 1, word)
        for neutral in ["Ironforge", "Forkwatch", "forger", "forged", "forget_switch_for_test();", "pitchfork", "perform the settings"]:
            self.assertEqual(preflight.host_lines_naming_the_build(f"    {neutral}", self.FORBIDDEN), [], neutral)
        self.assertEqual(preflight.host_lines_naming_the_build("// Code in this file published in EQOA Enhanced 0.4.5", self.FORBIDDEN), [], "the notice line")
        self.assertEqual(len(preflight.host_lines_naming_the_build('    "\\nfork"', self.FORBIDDEN)), 1, "a word after an escape")

    def test_the_pull_request_scans_read_whole_files_and_hook_lines(self):
        forbidden = ["fork", "forge", "addon", "addons", "lua", "enhanced"]
        hooks = ["modplay::", "Observer"]
        self.assertEqual(len(preflight.pr_lines_naming_the_fork("/// the Lua addon\nlet a = 1;", forbidden, None)), 1)
        self.assertEqual(preflight.pr_lines_naming_the_fork("/// the Lua addon\nlet a = 1;", forbidden, hooks), [], "not a hook line")
        self.assertEqual(len(preflight.pr_lines_naming_the_fork("p.observers.push(fork_ext::x()); // Observer", forbidden, hooks)), 1)
        self.assertEqual(preflight.pr_lines_naming_the_fork('#[path = "fork_ext/play.rs"] mod modplay; // Observer', forbidden, hooks), [], "an attach line")
        self.assertEqual(preflight.pr_lines_naming_the_fork("// the evaluation of valuables", forbidden, None), [])

    def test_a_planted_line_in_a_copy_of_the_host_is_found(self):
        # control on the whole scan: a copy of the repo's host folder with one planted line fails it, the original does not
        tmp = Path(tempfile.mkdtemp())
        try:
            root = tmp / "repo"
            src = preflight.ROOT / "crates" / "eqoa" / "src"
            (root / "crates" / "eqoa" / "src").mkdir(parents=True)
            shutil.copytree(src / "modhost", root / "crates" / "eqoa" / "src" / "modhost")
            self.assertEqual(preflight.fork_name_findings(root) and [f for f in preflight.fork_name_findings(root) if "planted" in f], [])
            target = next((root / "crates" / "eqoa" / "src" / "modhost").glob("saved.rs"))
            target.write_text(target.read_text(encoding="utf-8") + "\n// planted: crate::fork_ext::x\n", encoding="utf-8")
            found = [f for f in preflight.fork_name_findings(root) if "planted" in f]
            self.assertEqual(len(found), 1, found)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class BundledModIds(unittest.TestCase):
    IDS = ["eqoa_bag_viewer", "eqoa_mana_bars"]

    def test_the_real_host_code_names_none(self):
        self.assertEqual(preflight.bundled_mod_names_in_host_code(), [])

    def test_non_test_lines_leave_out_test_items_and_keep_the_code_after_them(self):
        src = 'fn a() {}\n\n#[cfg(test)]\nmod tests {\n    fn t() { let _ = "eqoa_bag_viewer"; }\n}\n\nfn b() { let _ = "eqoa_mana_bars"; }\n'
        kept = [l for _, l in preflight.non_test_lines(src)]
        self.assertNotIn('    fn t() { let _ = "eqoa_bag_viewer"; }', kept)
        self.assertIn('fn b() { let _ = "eqoa_mana_bars"; }', kept, "code after a test module is read")
        use = [l for _, l in preflight.non_test_lines("#[cfg(test)]\nuse crate::x;\nfn real() {}\n")]
        self.assertEqual(use, ["fn real() {}", ""])

    def test_a_planted_id_in_a_copy_of_the_host_is_found_and_one_in_a_test_is_not(self):
        nl = chr(10)
        tmp = Path(tempfile.mkdtemp())
        try:
            root = tmp / "repo"
            host = root / "crates" / "eqoa" / "src" / "modhost"
            host.mkdir(parents=True)
            (root / "bundled-mods" / "eqoa_bag_viewer").mkdir(parents=True)
            in_test = nl.join(["fn a() {}", "#[cfg(test)]", 'mod tests { fn t() { "eqoa_bag_viewer"; } }', ""])
            (host / "controls.rs").write_text(in_test, encoding="utf-8")
            self.assertEqual(preflight.bundled_mod_names_in_host_code(root), [], "control: the id only in a test module")
            (host / "controls.rs").write_text('fn a() { let _ = "eqoa_bag_viewer"; }' + nl, encoding="utf-8")
            found = preflight.bundled_mod_names_in_host_code(root)
            self.assertEqual(len(found), 1, found)
            (host / "controls.rs").write_text("fn a() {}" + nl, encoding="utf-8")
            (host / "a_tests.rs").write_text('const X: &str = "eqoa_bag_viewer";' + nl, encoding="utf-8")
            self.assertEqual(preflight.bundled_mod_names_in_host_code(root), [], "a test file is not host code")
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class Runner(unittest.TestCase):
    def test_it_stops_at_the_first_failure_and_says_why(self):
        ran = []

        def step(name, ok, why=""):
            def go():
                ran.append(name)
                return ok, why
            return (name, go)

        out = io.StringIO()
        code = preflight.run_steps([step("one", True), step("two", False, "the reason"), step("three", True)], out)
        self.assertEqual(code, 1)
        self.assertEqual(ran, ["one", "two"], "the third never ran")
        text = out.getvalue()
        self.assertIn("preflight FAILED: two: the reason", text)
        self.assertIn("skipped", text)
        # control: all clean
        out = io.StringIO()
        self.assertEqual(preflight.run_steps([step("one", True), step("two", True)], out), 0)
        self.assertIn("preflight ok", out.getvalue())

    def test_fast_is_a_to_e_and_the_default_adds_the_cargo_checks(self):
        self.assertEqual([n[0] for n in preflight.FAST_STEPS], ["a footprint", "b bundled manifest", "c api tiers", "d fork names", "e workflow test paths", "g shared docs"])
        self.assertEqual(len(preflight.CARGO_STEPS), 3)
        self.assertTrue(all(n.startswith("f ") for n, _ in preflight.CARGO_STEPS))

    def test_the_reviewed_base_is_read_from_the_footprint_file(self):
        self.assertRegex(preflight.reviewed_base(), r"^[0-9a-f]{7,40}$")

    def test_touching_makes_this_worktrees_sources_the_newest(self):
        import os
        tmp = Path(tempfile.mkdtemp())
        try:
            src = tmp / "crates" / "x" / "src"
            src.mkdir(parents=True)
            keep = tmp / "crates" / "x" / "target"
            keep.mkdir()
            old = src / "lib.rs"
            old.write_text("fn a() {}")
            built = keep / "built.rs"
            built.write_text("fn b() {}")
            os.utime(old, (1_000_000, 1_000_000))
            os.utime(built, (1_000_000, 1_000_000))
            self.assertEqual(preflight.touch_sources(tmp), 1, "the source is touched, a file under target/ is not")
            self.assertGreater(old.stat().st_mtime, 2_000_000)
            self.assertEqual(int(built.stat().st_mtime), 1_000_000, "control: the one under target/ kept its time")
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_the_cargo_steps_use_the_shared_target_dir(self):
        import os
        env = preflight.cargo_env()
        self.assertTrue(env["CARGO_TARGET_DIR"])
        old = os.environ.pop("CARGO_TARGET_DIR", None)
        try:
            self.assertTrue(preflight.cargo_env()["CARGO_TARGET_DIR"].replace("\\", "/").endswith("Paseo/targets/shared"))
        finally:
            if old is not None:
                os.environ["CARGO_TARGET_DIR"] = old


if __name__ == "__main__":
    unittest.main()
