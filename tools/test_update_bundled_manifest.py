#!/usr/bin/env python3
# Code in this file published in EQOA Enhanced 0.4.5 or earlier is MIT (see NOTICE). LoopRook's additions first published in 0.4.6 or later are under the GNU Affero General Public License v3 or later (see LICENSE); upstream and third-party code stays under its own license.
"""Unit tests for update_bundled_manifest.py."""
import contextlib
import hashlib
import io
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

CRLF = bytes([13, 10])
LF = bytes([10])

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import update_bundled_manifest


class TestUpdateBundledManifest(unittest.TestCase):
    def setUp(self):
        self.temp_dir = tempfile.TemporaryDirectory(prefix="test-update-manifest-")
        self.addCleanup(self.temp_dir.cleanup)
        self.root = Path(self.temp_dir.name)

        repo_root = Path(__file__).resolve().parent.parent

        shutil.copytree(repo_root / "bundled-mods", self.root / "bundled-mods")
        # bundled-mods is stored byte for byte (-text): start the fixture all-LF so a test's own CR bytes are the only ones
        for path in (self.root / "bundled-mods").rglob("*"):
            if path.is_file() and path.suffix.lower() in {".json", ".lua", ".md", ".txt"}:
                path.write_bytes(path.read_bytes().replace(b"\r\n", b"\n"))
        (self.root / "tools").mkdir()
        shutil.copy2(repo_root / "tools" / "build_player_release.py", self.root / "tools" / "build_player_release.py")
        shutil.copy2(repo_root / "tools" / "test_player_release.py", self.root / "tools" / "test_player_release.py")

        # Initialize a git repo in the fixture
        subprocess.run(["git", "init", "-q"], cwd=str(self.root), check=True)
        subprocess.run(["git", "-c", "user.name=Test", "-c", "user.email=test@test.local", "add", "."], cwd=str(self.root), check=True)
        subprocess.run(["git", "-c", "user.name=Test", "-c", "user.email=test@test.local", "commit", "-qm", "initial"], cwd=str(self.root), check=True)
        # refresh the manifests for the all-LF fixture, so a test starts from a clean check
        update_bundled_manifest.update_bundled_manifests(root=self.root, check=False)

    def test_clean_branch_check_passes_and_byte_identical(self):
        source_before = (self.root / "bundled-mods" / "SOURCE.txt").read_bytes()
        build_before = (self.root / "tools" / "build_player_release.py").read_bytes()
        test_before = (self.root / "tools" / "test_player_release.py").read_bytes()

        exit_code = update_bundled_manifest.update_bundled_manifests(root=self.root, check=True)
        self.assertEqual(exit_code, 0)

        exit_code = update_bundled_manifest.update_bundled_manifests(root=self.root, check=False)
        self.assertEqual(exit_code, 0)

        self.assertEqual((self.root / "bundled-mods" / "SOURCE.txt").read_bytes(), source_before)
        self.assertEqual((self.root / "tools" / "build_player_release.py").read_bytes(), build_before)
        self.assertEqual((self.root / "tools" / "test_player_release.py").read_bytes(), test_before)

    def test_new_file_added_to_all_three_and_unrelated_text_preserved(self):
        new_file = self.root / "bundled-mods" / "eqoa_chat" / "new_asset.png"
        new_content = b"fake-png-content-12345"
        new_file.write_bytes(new_content)
        new_hash = hashlib.sha256(new_content).hexdigest()

        # Check should report differences
        exit_code = update_bundled_manifest.update_bundled_manifests(root=self.root, check=True)
        self.assertEqual(exit_code, 1)

        orig_source_header = (self.root / "bundled-mods" / "SOURCE.txt").read_text(encoding="utf-8").split("SHA-256 checksums:\n")[0]
        orig_build_text = (self.root / "tools" / "build_player_release.py").read_text(encoding="utf-8")
        orig_build_prefix = orig_build_text.split("BUNDLED_MOD_FILES = (")[0]
        orig_build_suffix = orig_build_text.split("BUNDLED_MOD_FILES = (")[1].split("\n)\n")[1]

        exit_code = update_bundled_manifest.update_bundled_manifests(root=self.root, check=False)
        self.assertEqual(exit_code, 0)

        source_text = (self.root / "bundled-mods" / "SOURCE.txt").read_text(encoding="utf-8")
        self.assertIn(f"{new_hash}  eqoa_chat/new_asset.png", source_text)
        new_source_header = source_text.split("SHA-256 checksums:\n")[0]
        self.assertEqual(orig_source_header, new_source_header)

        build_text = (self.root / "tools" / "build_player_release.py").read_text(encoding="utf-8")
        self.assertIn('"eqoa_chat/new_asset.png",', build_text)
        new_build_prefix = build_text.split("BUNDLED_MOD_FILES = (")[0]
        new_build_suffix = build_text.split("BUNDLED_MOD_FILES = (")[1].split("\n)\n")[1]
        self.assertEqual(orig_build_prefix, new_build_prefix)
        self.assertEqual(orig_build_suffix, new_build_suffix)

        test_text = (self.root / "tools" / "test_player_release.py").read_text(encoding="utf-8")
        self.assertIn('"eqoa_chat/new_asset.png",', test_text)

    def test_changed_file_gets_new_hash(self):
        target_file = self.root / "bundled-mods" / "eqoa_chat" / "README.md"
        new_content = b"Brand new README content for eqoa_chat!"
        target_file.write_bytes(new_content)
        new_hash = hashlib.sha256(new_content).hexdigest()

        exit_code = update_bundled_manifest.update_bundled_manifests(root=self.root, check=False)
        self.assertEqual(exit_code, 0)

        source_text = (self.root / "bundled-mods" / "SOURCE.txt").read_text(encoding="utf-8")
        self.assertIn(f"{new_hash}  eqoa_chat/README.md", source_text)

    def test_removed_file_disappears_from_all_three(self):
        target_file = self.root / "bundled-mods" / "eqoa_map_search" / "resources" / "SpaceMono-Regular.ttf"
        self.assertTrue(target_file.is_file())
        target_file.unlink()

        exit_code = update_bundled_manifest.update_bundled_manifests(root=self.root, check=False)
        self.assertEqual(exit_code, 0)

        source_text = (self.root / "bundled-mods" / "SOURCE.txt").read_text(encoding="utf-8")
        build_text = (self.root / "tools" / "build_player_release.py").read_text(encoding="utf-8")
        test_text = (self.root / "tools" / "test_player_release.py").read_text(encoding="utf-8")

        self.assertNotIn("eqoa_map_search/resources/SpaceMono-Regular.ttf", source_text)
        self.assertNotIn("eqoa_map_search/resources/SpaceMono-Regular.ttf", build_text)
        self.assertNotIn("eqoa_map_search/resources/SpaceMono-Regular.ttf", test_text)

    def test_stray_tmp_and_backup_files_are_ignored(self):
        # Create stray files that should NOT be added
        (self.root / "bundled-mods" / "eqoa_chat" / "notes.tmp").write_text("temporary note\n")
        (self.root / "bundled-mods" / "eqoa_chat" / "editor.lua~").write_text("backup\n")
        (self.root / "bundled-mods" / "root_stray.txt").write_bytes(b"stray in root\n")

        exit_code = update_bundled_manifest.update_bundled_manifests(root=self.root, check=True)
        # Should be 0 because stray files are ignored and no valid mod files changed
        self.assertEqual(exit_code, 0)

        source_text = (self.root / "bundled-mods" / "SOURCE.txt").read_text(encoding="utf-8")
        build_text = (self.root / "tools" / "build_player_release.py").read_text(encoding="utf-8")
        self.assertNotIn("notes.tmp", source_text)
        self.assertNotIn("editor.lua~", source_text)
        self.assertNotIn("root_stray.txt", source_text)
        self.assertNotIn("notes.tmp", build_text)

    def test_text_after_checksum_block_preserved_in_source_txt(self):
        source_path = self.root / "bundled-mods" / "SOURCE.txt"
        orig_text = source_path.read_text(encoding="utf-8")
        trailer = "\n# Trailing footer notes\nKeep this footer exactly.\n"
        source_path.write_text(orig_text + trailer, encoding="utf-8")

        # Add a new file to trigger rewrite
        (self.root / "bundled-mods" / "eqoa_chat" / "another_mod.lua").write_text("print('test')\n")

        exit_code = update_bundled_manifest.update_bundled_manifests(root=self.root, check=False)
        self.assertEqual(exit_code, 0)

        updated_text = source_path.read_text(encoding="utf-8")
        self.assertIn("eqoa_chat/another_mod.lua", updated_text)
        self.assertTrue(updated_text.endswith(trailer), "Trailer after checksum block must be preserved")

    def test_byte_preservation_for_crlf_and_lf(self):
        source_path = self.root / "bundled-mods" / "SOURCE.txt"
        
        # Test with LF
        lf_bytes = source_path.read_bytes().replace(b"\r\n", b"\n")
        source_path.write_bytes(lf_bytes)
        update_bundled_manifest.update_bundled_manifests(root=self.root, check=False)
        self.assertEqual(source_path.read_bytes(), lf_bytes)

        # Test with CRLF
        crlf_bytes = lf_bytes.replace(b"\n", b"\r\n")
        source_path.write_bytes(crlf_bytes)
        update_bundled_manifest.update_bundled_manifests(root=self.root, check=False)
        self.assertEqual(source_path.read_bytes(), crlf_bytes)

    def test_check_fails_and_names_a_text_file_saved_with_cr_bytes(self):
        readme = self.root / "bundled-mods" / "eqoa_frames" / "README.md"
        vendor = self.root / "bundled-mods" / "eqoa_map_search" / "resources" / "README.txt"
        lf_bytes = readme.read_bytes().replace(b"\r\n", b"\n")
        crlf_bytes = lf_bytes.replace(b"\n", b"\r\n")
        # the manifests are refreshed for the CRLF bytes, so only the CR itself is wrong
        readme.write_bytes(crlf_bytes)
        update_bundled_manifest.update_bundled_manifests(root=self.root, check=False)

        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            exit_code = update_bundled_manifest.update_bundled_manifests(root=self.root, check=True)
        self.assertEqual(exit_code, 1, "a CR byte in a shipped text file fails --check")
        self.assertIn("bundled-mods/eqoa_frames/README.md", out.getvalue(), "the check names the file")

        # control: the same file saved LF passes; a PNG's CR bytes are not text; a file under a `resources` folder stays CRLF as shipped
        readme.write_bytes(lf_bytes)
        vendor.write_bytes(vendor.read_bytes().replace(CRLF, LF).replace(LF, CRLF))
        (self.root / "bundled-mods" / "eqoa_map_search" / "resources" / "SpaceMono-Regular.ttf").write_bytes(b"\x89PNG\r\n\x1a\n")
        update_bundled_manifest.update_bundled_manifests(root=self.root, check=False)
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            exit_code = update_bundled_manifest.update_bundled_manifests(root=self.root, check=True)
        self.assertEqual(exit_code, 0, f"LF text passes: {out.getvalue()}")


if __name__ == "__main__":
    unittest.main()
