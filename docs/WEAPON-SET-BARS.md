# Native weapon-set bars

Owner-approved scope: add a Wereoxxs weapon-set bar, then safely update bundled
packages, in separate commits. Assess Modern UI and ARPG UI afterward; patch each
only when its own renderer/settings can be reused in about 60 lines.

The native source is `gear.rs` (four sets plus bare hands, server availability,
icons and badges), `hudmenu.rs` menu 3 (selection), and `Play::use_gear_set`
(existing 0x0022 request). The owner explicitly chose **carousel selection**,
not an inferred equipped set. All Lua indices are zero based, including bare
hands last. Empty saved sets remain empty slots, as in the native menu.

(2026-11-30: this page is the history of the first design. The API was reshaped into the eqoa/1 style: the read is
`eqoa.weapon_sets.get()` and the switch is `eqoa.actions.use_weapon_set(set)`; indices count from 1, bare hands is 5;
the CamelCase `eqoa.WeaponSets` table described here is gone. See EQOA-API-SPEC.md, "Weapon sets".)

The old `eqoa.WeaponSets` provided `IsAvailable()`, `GetCount()`, `GetSelected()`, `GetIcon(i)`, `GetBadge(i)`,
`GetName(i)`, `IsEmpty(i)` and `Use(i)`. `GetSelected` was the native carousel's selected entry, even when another menu
was up; it did not promise that the server equipped anything, and neither does `selected` now. The switch revalidates in
gameplay and calls `use_gear_set`; it neither confirms equipment nor invents cooldown or combat rules.

Implementation plan:

1. Add failing native-data/API/dispatch and bundled Wereoxxs on/off/absent tests.
2. Add a fork-owned snapshot/API and dispatch through the existing play hook.
   Reuse Wereoxxs bar config, renderer, click regions and saved layout. Preserve
   native keyboard/controller input and PCSX2 behavior without eqoa.
3. Run focused tests, update source hashes and player notes, commit the bar.
4. Add failing installer update/edit/new-file/deletion/settings tests. Extend the
   per-folder registry with shipped hashes; preserve legacy deletion records.
   Bound reads, reject links, use atomic writes and never delete player files.
   Commit separately after tests.
5. Assess and, if small, test/patch Modern UI and ARPG UI separately.
6. Run plain eqoa, reference/include-ignored, wasm, footprint and Python suites.
   Commit all changes; run the release build after the final commit. Report
   exact summaries, skips, commits and source references. No push/merge/tag.

The installer update makes the new Wereoxxs bar reach existing unedited installs.
A separate versioned update path is therefore no longer needed. Edited scripts
remain unchanged and are counted once per package in the startup log; players
with those copies must merge the changes themselves. `bundled.json` retains
per-folder package deletion records plus `shipped` per-folder/path SHA-256 history.
The historical manifest bootstraps bundles installed before hash recording.
Registry reads/writes are capped at 1 MiB, individual files at 16 MiB. Only
embedded paths are processed; obsolete files are never removed. Save state lives
in config/addons/profiles/<name>.json (manager_profiles.rs capture/persist and
named_profiles.rs Store), legacy state in config/addons/<key>.json, and file
writes in config/addons/<key>-files/files (storage.rs and file_io.rs).
