import tempfile, unittest
from pathlib import Path
import check_shared_docs as c


def tree(files):
    d = tempfile.TemporaryDirectory()
    root = Path(d.name) / "modding"
    for name, text in files.items():
        p = root / name
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text, encoding="utf-8")
    return d, root


class SharedDocs(unittest.TestCase):
    def found(self, files):
        d, root = tree(files)
        with d:
            return c.findings(root)

    def test_clean_pages_pass(self):
        self.assertEqual(self.found({"A.md": "See [b](B.md#x) and [web](https://example.org/a).", "B.md": "Plain `eqoa/1` text. Client 1.0."}), [])

    def test_each_planted_word_fails_and_the_control_does_not(self):
        for word in ("EQOA Enhanced", "LoopRook", "the bundled mods", "bundled-mods/", "a Fork of it", "forkhud", "FORK-UPDATE-NOTES.md", "FrontiersForge", "frontiers_forge.x", "UiForge", "arpg_ui", "avoids_modern_ui", "Wereoxxs", "eqoa.ChatHistory()", "eqoa.actions.toggle_stats_box", "hud.visible('stats_box')", "*Provisional.* A name"):
            self.assertTrue(self.found({"A.md": f"text {word} text"}), word)
        for line in ("This build can replace it", "an earlier client read it", "Before this was settled it differed", "then the lower addon id", "none of that was in a release"):
            self.assertTrue(self.found({"A.md": line}), line)
        self.assertEqual(self.found({"A.md": "Open Mods & Addons, then the mod's Settings; a build number is fine"}), [], "control: the window's name and a neutral use of build")
        self.assertEqual(self.found({"A.md": "text about a fortress, the zone Forkwatch and a reinforcement"}), [])
        self.assertEqual(self.found({"A.md": "the HUD piece `plain_play` and boxes of stats"}), [], "control: a neutral piece name")

    def test_the_one_allowed_address_passes_and_the_words_still_fail_elsewhere(self):
        url = "https://github.com/LoopRook/eqoa-enhanced-suite"
        self.assertEqual(self.found({"A.md": f"[Example mods]({url}) written against this API."}), [], "the exact address passes")
        # controls: the same words anywhere else, and a different address, still fail
        self.assertTrue(self.found({"A.md": "Example mods of EQOA Enhanced"}), "the word elsewhere fails")
        self.assertTrue(self.found({"A.md": "See https://github.com/LoopRook/eqoa-enhanced for it"}), "another address fails")
        self.assertTrue(self.found({"A.md": f"[x]({url}) and then LoopRook says"}), "the allowed address does not excuse a word beside it")

    def test_round_labels_fail_and_ordinary_words_do_not(self):
        for text in ("(round A2)", "Round 8 added", "### Mail (round A10)", "from round A3 on", "round8"):
            self.assertTrue(self.found({"A.md": text}), text)
        self.assertEqual(self.found({"A.md": "a round of fighting, melee rounds, the wrong way round, a round minimap"}), [])

    def test_a_version_fails_other_numbers_do_not(self):
        self.assertTrue(self.found({"A.md": "from 0.7.0 on"}))
        self.assertTrue(self.found({"a.json": '{"client": "0.7.1"}'}))
        self.assertEqual(self.found({"A.md": "ids 1.0.2 and 10.7.0.1 and 0.5 seconds"}), [])

    def test_links_must_stay_inside_and_exist(self):
        self.assertTrue(self.found({"A.md": "[x](../../bundled-mods/m/main.lua)"}))
        self.assertTrue(self.found({"A.md": "[x](Missing.md)"}))
        self.assertTrue(self.found({"A.md": "[x](../modding-enhanced/NAMES.md)"}))
        self.assertEqual(self.found({"A.md": "[x](sub/B.md) [y](#top)", "sub/B.md": "ok"}), [])


if __name__ == "__main__":
    unittest.main()
