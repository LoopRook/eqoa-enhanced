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

## Development rounds

`Capability.round` and the "Since round" column of the support table say in which development round a name was built. They are history: a mod should test `status` or `eqoa.revision`, never the round.

| Round | What it added |
|---|---|
| 2 | The core: client, player, entities, target, group, abilities, hotbars, cooldowns, effects, chat, combat, input; events and the life cycle; capabilities and diagnostics; ImGui, textures, fonts, sound, settings, log, private files, math helpers; the sandbox. |
| 3 | The HUD: `eqoa.hud` layout and drawing, `eqoa.options`, mod keys (`eqoa.binds`, `eqoa.input.bind`), `eqoa.player.stats`, `eqoa.windows.open`, the first two actions (`assist`, `target_target`). |
| 4 | The map: `eqoa.map` views, markers and guides, the pointer, large JSON files, sharing between mods (`shares`, `eqoa.mods.send`), import and export, option buttons. |
| 5 | Items: `eqoa.inventory`, `eqoa.bank`, `eqoa.loot`, `eqoa.merchant`, `eqoa.items`, `eqoa.gems` and their events. |
| 6 | Actions and the rest of the game's state: `eqoa.actions` and batches, `eqoa.quests`, `eqoa.mastery`, `eqoa.camera`, `eqoa.windows` and window takeover, class and disposition icons. (Round 6.5, counted as 6: declared capabilities for acting, takeover scopes, `open_loot`, `talk`, `Entity.npc_flags`.) |
| 7 | The finish before the freeze: `eqoa.files.list`, the player's waypoint (`eqoa.map.set_waypoint`, `eqoa.map.clear_waypoint`, `eqoa.map.waypoint`), the `combo` field of `input.key` and the key rules of §10, the manifest's `replaces` and the labels shown to the player, the rule that a slash line needs `eqoa.actions.command`, and the generated support table. |
| 8 | Window sessions and the game's windows. A1 (window sessions): (`eqoa.windows.open_session`, `session`, `close_session`, `pass`, `focus`, `release_focus`, `confirm`), the events `windows.session`, `windows.key` and `confirm.closed`, the actions `destroy`, `link_item` and `hide_look`, `drop_quest` now supported behind the player's own question, and the manifest's `provides`. A8 (crafting): `eqoa.craft.get` and the actions `craft_list`, `craft_inspect`, `craft_tray_add`, `craft_tray_remove`, `craft_tray_clear`, `craft_fill`, `craft_combine` and `craft_keep`, with the window kinds `recipe_book` and `experiment`. A10 (mail and the auction): `eqoa.mail.get`, `eqoa.auction.get` and the actions `mail_refresh`, `mail_read`, `mail_delete`, `mail_take`, `mail_send`, `auction_search`, `auction_page`, `auction_my_lots`, `auction_my_bids`, `auction_bidders`, `auction_bid`, `auction_buyout` and `auction_sell`, with the window kinds `mail_inbox`, `mail_compose` and `auction_search`; delete, bid, buyout, sell and a mail that carries tunar or an item ask the player first. A3 (frame data): effects with time left (`eqoa.effects.buffs`, `pet`), casts (`eqoa.casts`, `cast.started`, `cast.ended`), quest goals, training points, breath, target title and consider colour, raid roles; the actions `group_invite`, `pet_attack`, `pet_back_off`, `emote`, `jump`, `remove_effect`. A7 (community): `eqoa.social`, `eqoa.guild`, `eqoa.who`, `eqoa.lfg`, `friend_request` and `guild_invite` takeover with 45-second auto-refusal, optional-target `group_invite`, community actions (`friend_add`, `friend_remove`, `friend_accept`, `friend_refuse`, `ignore_add`, `ignore_remove`, `guild_invite`, `guild_promote`, `guild_demote`, `guild_kick`, `guild_set_motd`, `guild_accept`, `guild_refuse`), and client-drawn confirmations for `guild_kick`, `friend_accept` and `guild_accept`. A5 (the character window): `eqoa.actions.train_stats`, `request_factions` and `request_combat_record`; `mastery_buy` and `mastery_refund` supported behind the player's own question; the `"trainer"` and `"mastery"` window sessions; `eqoa.factions.list`, `eqoa.combat.record` and `Training.caps`. A9 (trade, duels, blacksmith): `eqoa.trade.get`, `eqoa.duel.get`, `eqoa.blacksmith.get`, the takeover kinds `trade_ask`, `trade`, `duel_invite`, `duel` and `blacksmith`, the actions `trade_answer`, `trade_add`, `trade_remove`, `trade_money`, `trade_accept` (behind the player's own question), `trade_unaccept`, `trade_cancel`, `duel_answer`, `blacksmith_repair` and `blacksmith_close`, and the events `trade.request`, `trade.changed`, `trade.accepted`, `trade.closed`, `duel.changed` and `blacksmith.changed`. A12 (world overlays, additive): `eqoa.camera.project`, `eqoa.camera.project_entity` and the `eqoa.hud.hide` elements `name_plates`, `damage_numbers` and `target_rings`. A11 (mercenary windows, the dye picker and fishing): `eqoa.merc.get`, `eqoa.dye.get`, `eqoa.fishing.get`, the seventeen actions of the section above, the takeover kinds `mercenary_items`, `mercenary_spells`, `dye_picker` and `fishing` (scope `all`), `confirm.closed` kinds `merc_dismiss` and `dye_pick`. The change events `craft.changed`, `mail.changed`, `auction.changed`, `raid.changed` and `factions.changed`, the raid ready check and loot rolls as `raid_ready` and `raid_roll` window sessions, and the documented `ImGuiWindowFlags` and `ImGuiCond` names were added (additive). The Stat Window hide (additive): the `eqoa.hud.hide` element `stat_window`. The game's key for a held piece (additive): the event `hud.piece_requested`. |
| 9 | A2 (NPC dialogs and offers, additive): the takeover kinds `text_dialog`, `response_dialog`, `group_invite`, `revive_offer` and `summon_offer` (scope `all` only), the session's `data`, the event reasons `answered`, `walked_away` and `idle`, `eqoa.actions.dialog_answer` and `close_window` taking a session `ref`, `confirm.closed` kinds `revive_offer` and `summon_offer`. |
