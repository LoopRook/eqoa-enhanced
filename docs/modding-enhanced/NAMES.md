# Names only Enhanced has

These names are registered by the Enhanced build alone. They are not in the shared pages
([../modding/](../modding/README.md)), the shared support table or the shared frozen record. Their frozen
record is `eqoa-1-frozen-enhanced.json` in this folder, once the record is split. A mod that uses one of them
runs only on Enhanced; test for it with `eqoa.capabilities.has(path)` first.

## `eqoa.actions.toggle_stats_box`

Belongs to the Stats Box mod (id `eqoa_stats_box`, an example in [examples/](examples/) since 2026-11-27,
bundled before): it flips that mod's own `stats_box` option; any other mod gets `permission_denied`. It takes
no arguments and refuses one with `invalid_argument`.

## `"stats_box"`, a name of `eqoa.hud.visible(element)`

Enhanced answers `eqoa.hud.visible("stats_box")` as it answers the shared `"plain_play"`: whether the HUD's right-hand
side is up, as in plain play. The Stats Box example uses it. The shared host knows `"plain_play"` only; elsewhere
`"stats_box"` is an unknown piece (`false`). Test for the build before relying on it.

The CamelCase `WeaponSets` table was reshaped before the final freeze into `eqoa.weapon_sets.get()` and
`eqoa.actions.use_weapon_set`, which are in the shared pages; its old names are gone with no alias.
