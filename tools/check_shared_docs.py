#!/usr/bin/env python3
"""Refuse words of this build in the shared mod documentation (docs/modding/).

  python tools/check_shared_docs.py [--root docs/modding]

docs/modding/ is written for any build of the client and is copied whole into a pull request, so it must
name no build, version, bundled mod, fork file or fork history. What belongs to EQOA Enhanced goes to
docs/modding-enhanced/. Checked in every text file under the root:

  * the words Enhanced, LoopRook, bundled, fork (and words that start with it), FORK-UPDATE-NOTES,
    FrontiersForge, UiForge, Wereoxxs;
  * a development-round label (round 8, Round A2, round A11);
  * a version of the form 0.N.N;
  * an address of ours is allowed only as the exact one in `ALLOWED_URLS` (the example mods);
  * a relative markdown link that leaves the root or points at a file that does not exist.

Exit 0 when clean, 1 with one line per finding. Run by tools/preflight.py once the lead wires it in.
"""
import argparse, re, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SHARED = ROOT / "docs/modding"
TEXT = {".md", ".json", ".lua", ".txt"}
WORDS = re.compile(
    r"(?i)\b(enhanced|looprook|bundled\w*|fork(?:s|ed|ing|_\w+|-\w+|hud\w*)?|fork-update-notes|frontiersforge|frontiers_forge"
    r"|uiforge|arpg_ui|avoids_modern_ui|wereoxxs|chathistory|toggle_stats_box|stats_box|provisional)\b"
)
ROUND = re.compile(r"(?i)\bround ?A?[0-9]+")
# our history and our vocabulary: a pre-release past, "this build", "addon" (a mod is a mod; the window's name "Mods & Addons" is left)
HISTORY = re.compile(r"(?i)\b(this build|an? (earlier|older) (client|build)|before this was settled|in a release)\b|(?<!& )\baddons?\b")
VERSION = re.compile(r"(?<![\d.])0\.\d+\.\d+(?![\d.])")
LINK = re.compile(r"\]\(([^)\s]+)\)")
# The one address of ours the pages may name (the example mods); its text holds words the word check refuses elsewhere.
ALLOWED_URLS = ("https://github.com/LoopRook/eqoa-enhanced-suite",)


def findings(root):
    root = Path(root).resolve()
    out = []
    for path in sorted(p for p in root.rglob("*") if p.is_file() and p.suffix.lower() in TEXT):
        rel = path.relative_to(root).as_posix()
        text = path.read_text(encoding="utf-8", errors="replace")
        for n, line in enumerate(text.splitlines(), 1):
            checked = line
            for url in ALLOWED_URLS:
                checked = checked.replace(url, "<allowed address>")
            for m in WORDS.finditer(checked):
                out.append(f"{rel}:{n}: word '{m.group(0)}'")
            for m in HISTORY.finditer(line):
                out.append(f"{rel}:{n}: history or vocabulary '{m.group(0)}'")
            for m in ROUND.finditer(line):
                out.append(f"{rel}:{n}: process label '{m.group(0)}'")
            for m in VERSION.finditer(line):
                out.append(f"{rel}:{n}: version '{m.group(0)}'")
            if path.suffix.lower() == ".md":
                for m in LINK.finditer(line):
                    target = m.group(1).split("#")[0]
                    if not target or re.match(r"[a-zA-Z][a-zA-Z0-9+.-]*:", target):
                        continue
                    dest = (path.parent / target).resolve()
                    if root != dest and root not in dest.parents:
                        out.append(f"{rel}:{n}: link leaves the folder: {m.group(1)}")
                    elif not dest.exists():
                        out.append(f"{rel}:{n}: link to a missing file: {m.group(1)}")
    return out


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--root", default=str(SHARED))
    args = ap.parse_args(argv)
    found = findings(args.root)
    for line in found:
        print(line)
    if found:
        print(f"check_shared_docs: {len(found)} finding(s) in {args.root}", file=sys.stderr)
        return 1
    print("check_shared_docs: clean")
    return 0


if __name__ == "__main__":
    sys.exit(main())
