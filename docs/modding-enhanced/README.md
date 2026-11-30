# Modding in EQOA Enhanced

The client's mod documentation is the shared set in [../modding/](../modding/README.md): the reference, the
getting-started guide, the versioning promise and the generated support table. Those pages describe the API
and say nothing about any one build. This folder holds what is particular to EQOA Enhanced.

| Page | Read it for |
|---|---|
| [EXAMPLES.md](EXAMPLES.md) | What each bundled mod shows and which API areas it uses, and the example mods in [examples/](examples/) that are not shipped |
| [NAMES.md](NAMES.md) | The `eqoa` names only Enhanced has (they are not in the shared pages) and the permanent aliases |
| [HISTORY.md](HISTORY.md) | How `eqoa/1` became a stable candidate in Enhanced, and the FrontiersForge layer's retirement |

Where to find things in Enhanced: the `mods` folder opens from **Options → Extended → UI → Enhanced → Open
Mods Folder**, and the Mods & Addons window is also reached through **Options → Extended → UI → Enhanced →
Addon Manager**. The bundled mods are in `bundled-mods/`. Release notes are in `FORK-UPDATE-NOTES.md`.

Rule for these pages: a page in `docs/modding/` never links here; this folder links to those pages freely.

HUD: in Enhanced the local report button (the F3/HUD report offer, saved on this machine) is never hidden by
`eqoa.hud.hide`, whatever a mod hides.
