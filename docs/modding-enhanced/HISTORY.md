# History of `eqoa/1` in EQOA Enhanced

## Stable candidate

From Enhanced 0.7.0 `eqoa/1` is a stable candidate: the guard test is on and no breaking changes are expected.
The shared pages ([../modding/VERSIONING.md](../modding/VERSIONING.md)) say what the promise covers; they say
"a stable candidate; final when the upstream client takes it", true of this build and of any other.

What Enhanced 0.7.0 shipped is the first published form of every name. Where a function answers a
situation with a different code from the one the reference gives for that situation, it keeps its 0.7.0
answer; the last column of the error-code table in [the reference](../modding/EQOA-API-SPEC.md) lists them.

A mod that shipped with Enhanced and was later kept as an example instead ([examples/](examples/), the Stats
Box) still counts as a published mod for the proven tier. Mods shipped with the client are in `bundled-mods/`
and listed in [EXAMPLES.md](EXAMPLES.md). Corrections to provisional names are listed in
`FORK-UPDATE-NOTES.md`, as a correction to a provisional name must be.

A downgrade of a supported name needs the owner's approval, a change to the frozen record in the open and a
line in `FORK-UPDATE-NOTES.md`.

## Retired: FrontiersForge compatibility

Retired in the Enhanced release after 0.7.1 (owner's decision, 2026-11-28). Packages written for FrontiersForge (the PCSX2 tool) and UiForge no longer load: the client has its own mod system, and the layer that ran those packages was not worth keeping up beside it. The `frontiers_forge.*` and `UiForge.*` names were never part of the `eqoa/1` promise ([VERSIONING.md](../modding/VERSIONING.md)); removing them was the one planned exception to "a supported name never disappears", used once, and the frozen record changed in the open (358 names out). The last copy of the layer is kept in the project archive (tag `archive-forge-layer-2026-11`).

Until the retirement a package without a `mod.json` was listed in Mods & Addons with the line "Made for
FrontiersForge (no mod.json). This client runs eqoa/1 mods only." and no way to enable it. The `entryMode`
`"frame"` mode of a mod remains and is still the default; new mods set `"once"`.

The same retirement, as the versioning page told it:

Retired in the Enhanced release after 0.7.1 (owner's decision, 2026-11-28). Packages written for FrontiersForge (the PCSX2 tool) and UiForge no longer load: the client has its own mod system, and the layer that ran those packages was not worth keeping up beside it. The `frontiers_forge.*` and `UiForge.*` names were never part of the `eqoa/1` promise; removing them was the one planned exception to "a supported name never disappears", used once, and the frozen record changed in the open (358 names out). The last copy of the layer is kept in the project archive (tag `archive-forge-layer-2026-11`).
