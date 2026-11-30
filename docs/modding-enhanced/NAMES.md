# Names only Enhanced has

These names are registered by the Enhanced build alone. They are not in the shared pages
([../modding/](../modding/README.md)), the shared support table or the shared frozen record. Their frozen
record is `eqoa-1-frozen-enhanced.json` in this folder, once the record is split. A mod that uses one of them
runs only on Enhanced; test for it with `eqoa.capabilities.has(path)` first.

## `eqoa.ChatHistory()`

Returns `{active, steps}`: the polled form of the `chat.history_scroll` event (`active:bool`, `steps:int`; the
player pressed the chat-history keys while the game's own chat window is up). New mods use the event.

## `eqoa.actions.toggle_stats_box`

Belongs to the Stats Box mod (id `eqoa_stats_box`, an example in [examples/](examples/) since 2026-11-27,
bundled before): it flips that mod's own `stats_box` option; any other mod gets `permission_denied`. It takes
no arguments and refuses one with `invalid_argument`.

## `eqoa.WeaponSets`

An older Enhanced extension kept as a permanent alias with its old shape: `eqoa.WeaponSets.IsAvailable`,
`GetCount`, `GetSelected`, `GetIcon`, `GetBadge`, `GetName`, `IsEmpty` and `Use` (sets counted from 0; `Use`
returns whether the switch was queued; it needs `eqoa.actions.weapon_set`). New mods use
`eqoa.actions.weapon_set` and `eqoa.hotbar`. This page changes when the weapon-sets branch
(`feat/weapon-sets-eqoa1`) lands, which replaces the alias with `eqoa.weapon_sets.get()` and
`eqoa.actions.use_weapon_set`.
