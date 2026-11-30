# Provisional `eqoa/1` names

<!-- Generated from docs/modding/eqoa-1-tiers.json by a scan of the published mods. Do not edit by hand. -->

1390 of the 2248 `eqoa/1` names are provisional; 858 are proven.

A provisional name works and is covered by the client's automated tests, but no published mod uses it yet, so it has not been exercised in real play. After the final freeze a provisional name may still be corrected, and every correction is listed in the client's update notes. When a mod uses a provisional name in real play it becomes proven and gets the full promise of [VERSIONING.md](VERSIONING.md); a name never goes back from proven to provisional.

`ImGui.X` and `eqoa.imgui.X` are the same object under two names, so a mod's use of one proves the other.

## abilities

- `eqoa.abilities.RangeResult` (fields: `distance`, `in_range`)
- `eqoa.abilities.find`
- `eqoa.abilities.get`
- `eqoa.abilities.in_range`
- `eqoa.abilities.scope`
- `eqoa.abilities.scope.corpse`
- `eqoa.abilities.scope.group`
- `eqoa.abilities.scope.pet`
- `eqoa.abilities.scope.self`
- `eqoa.abilities.scope.target`
- `eqoa.abilities.scope.unknown`
- `eqoa.abilities.Ability` is proven; fields no published mod reads yet: `cast_time`, `cooldown`, `description`, `equipment_mask`, `icon_background`, `icon_foreground`, `id`, `level`, `lockout`, `name`, `power_cost`, `range`, `ref`, `scope`, `spellbook_slot`, `usable`

## actions

- `eqoa.actions.activate_row`
- `eqoa.actions.arrange_ability`
- `eqoa.actions.attack`
- `eqoa.actions.auction_bidders`
- `eqoa.actions.autorun`
- `eqoa.actions.batch_status`
- `eqoa.actions.blacksmith_close`
- `eqoa.actions.camera`
- `eqoa.actions.chat`
- `eqoa.actions.cycle_target`
- `eqoa.actions.dye_cancel`
- `eqoa.actions.dye_no_dye`
- `eqoa.actions.dye_pick`
- `eqoa.actions.emote`
- `eqoa.actions.fishing_cancel`
- `eqoa.actions.fishing_cast`
- `eqoa.actions.fishing_keep`
- `eqoa.actions.fishing_pull`
- `eqoa.actions.fishing_reel`
- `eqoa.actions.fishing_release`
- `eqoa.actions.follow`
- `eqoa.actions.input_text`
- `eqoa.actions.interact`
- `eqoa.actions.jump`
- `eqoa.actions.loot_abandon`
- `eqoa.actions.loot_assign`
- `eqoa.actions.loot_roll`
- `eqoa.actions.mastery_share`
- `eqoa.actions.merc_dismiss`
- `eqoa.actions.merc_equip`
- `eqoa.actions.merc_give`
- `eqoa.actions.merc_spell_set`
- `eqoa.actions.merc_spells_clear`
- `eqoa.actions.merc_stock`
- `eqoa.actions.merc_take`
- `eqoa.actions.merc_unequip`
- `eqoa.actions.prepare_weapon_set`
- `eqoa.actions.ready_check_answer`
- `eqoa.actions.select_row`
- `eqoa.actions.status`
- `eqoa.actions.stop`
- `eqoa.actions.swap_items`
- `eqoa.actions.target_target`
- `eqoa.actions.use_hotbar`
- `eqoa.actions.weapon_set`
- `eqoa.actions.ActionResult` is proven; fields no published mod reads yet: `completed_tick`, `dispatched_tick`, `kind`, `phase`, `queued_tick`
- `eqoa.actions.BatchResult` is proven; fields no published mod reads yet: `code`, `completed_tick`, `current_step`, `failed_step`, `ok`, `queued_tick`, `reason`, `state`

## api

- `eqoa.api`

## auction

- `eqoa.auction.Bidder` (fields: `bid`, `name`)
- `eqoa.auction.Sellable` (fields: `id`, `name`, `quantity`, `slot`, `value`)
- `eqoa.auction.Lot` is proven; fields no published mod reads yet: `bids`, `buyout`, `high_bid`, `leader`, `min_bid`, `mine`, `minutes_left`, `next_bid`, `quantity`, `seller`
- `eqoa.auction.Own` is proven; fields no published mod reads yet: `lot`
- `eqoa.auction.State` is proven; fields no published mod reads yet: `banked`, `bidders`, `bidders_lot`, `minutes`, `page`, `revision`, `tunar`

## binds

- `eqoa.binds.register`

## bit

- `bit.arshift`
- `bit.band`
- `bit.bnot`
- `bit.bor`
- `bit.bxor`
- `bit.lshift`
- `bit.rshift`
- `bit.tobit`

## blacksmith

- `eqoa.blacksmith.Item` (fields: `can_repair`, `condition`, `cost`, `id`, `inventory_key`, `name`, `quantity`, `slot`, `worn`)
- `eqoa.blacksmith.State` (fields: `coin`, `held`, `items`, `repair_pending`, `revision`, `total`)

## camera

- `eqoa.camera.Camera` (fields: `distance`, `heading`, `mode`, `pitch`, `position`)
- `eqoa.camera.compass`
- `eqoa.camera.get`
- `eqoa.camera.Projection` is proven; fields no published mod reads yet: `behind`, `depth`

## capabilities

- `eqoa.capabilities.Capability` (fields: `children`, `path`, `reason`, `revision`, `round`, `status`)
- `eqoa.capabilities.get`
- `eqoa.capabilities.list`

## casts

- `eqoa.casts.list`
- `eqoa.casts.Cast` is proven; fields no published mod reads yet: `caster`, `caster_id`, `duration`, `effect`, `own`, `target_id`, `targets`

## chat

- `eqoa.chat.ChatLink` (fields: `id`, `len`, `name`, `start`)
- `eqoa.chat.ChatTab` (fields: `index`, `kinds`, `name`)
- `eqoa.chat.channel_name`
- `eqoa.chat.get_channel`
- `eqoa.chat.ChatMessage` is proven; fields no published mod reads yet: `channel`, `color`, `kind`, `links`, `seq`, `text`, `time`
- `eqoa.chat.ChatTabs` is proven; fields no published mod reads yet: `tabs`

## ChatHistory

- `eqoa.ChatHistory`

## client

- `eqoa.client.DisplayMetrics` (fields: `height`, `render_scale`, `width`)
- `eqoa.client.display`
- `eqoa.client.Client` is proven; fields no published mod reads yet: `frame`, `generation`, `phase`, `time`, `world_id`

## combat

- `eqoa.combat.Counters` (fields: `dropped`, `received`)
- `eqoa.combat.get_counters`
- `eqoa.combat.CombatHit` is proven; fields no published mod reads yet: `attribution`, `color`, `hit_kind`

## cooldowns

- `eqoa.cooldowns.Cooldown` is proven; fields no published mod reads yet: `estimated_remaining`, `lockout`, `started_at`

## craft

- `eqoa.craft.Detail` (fields: `count`, `description`, `ingredients`, `level`, `name`, `rarity`, `recipe`, `tools`)
- `eqoa.craft.Ingredient` (fields: `have`, `name`, `need`)
- `eqoa.craft.Item` (fields: `id`, `in_tray`, `name`, `quantity`, `slot`)
- `eqoa.craft.Notice` (fields: `seq`, `text`)
- `eqoa.craft.Question` (fields: `recipe`, `text`)
- `eqoa.craft.Recipe` (fields: `component`, `component_name`, `difficulty`, `difficulty_name`, `id`, `level`, `name`, `order`, `skill`)
- `eqoa.craft.Skill` (fields: `id`, `level`, `name`, `rank`)
- `eqoa.craft.State` (fields: `detail`, `items`, `listed_skill`, `notice`, `pending`, `question`, `recipes`, `revision`, `skills`, `tray`)
- `eqoa.craft.Tool` (fields: `have`, `name`)
- `eqoa.craft.TrayItem` (fields: `id`, `name`, `slot`)

## duel

- `eqoa.duel.Invite` (fields: `class_id`, `class_name`, `guild`, `id`, `level`, `name`, `race_id`, `race_name`, `title`)
- `eqoa.duel.State` is proven; fields no published mod reads yet: `duration`, `enabled`, `opponent_id`, `queued`, `revision`

## dye

- `eqoa.dye`
- `eqoa.dye.State` (fields: `alpha`, `current`, `no_dye`, `open`, `revision`, `slots`, `target`, `title`, `token`)
- `eqoa.dye.get`

## effects

- `eqoa.effects.PetEffect` (fields: `icon`, `index`, `name`, `time_left`)
- `eqoa.effects.Buff` is proven; fields no published mod reads yet: `description`, `icon`, `index`, `ref`, `removable`, `spell_id`
- `eqoa.effects.Effect` is proven; fields no published mod reads yet: `icon`, `index`

## entities

- `eqoa.entities.distance`
- `eqoa.entities.get`
- `eqoa.entities.status`
- `eqoa.entities.status.diseased`
- `eqoa.entities.status.nameplate_hidden`
- `eqoa.entities.status.poisoned`
- `eqoa.entities.Entity` is proven; fields no published mod reads yet: `diseased`, `disposition`, `entity_type`, `poisoned`, `ref`, `status_flags`

## Error

- `eqoa.Error` is proven; fields no published mod reads yet: `capability`

## events

- `eqoa.events.after`
- `eqoa.events.blacksmith.changed`
- `eqoa.events.buffs.changed`
- `eqoa.events.camera.changed`
- `eqoa.events.cast.ended`
- `eqoa.events.cast.started`
- `eqoa.events.cooldown.ended`
- `eqoa.events.cooldown.started`
- `eqoa.events.cooldown.updated`
- `eqoa.events.craft.changed`
- `eqoa.events.duel.changed`
- `eqoa.events.dye.changed`
- `eqoa.events.effects.changed`
- `eqoa.events.entity.removed`
- `eqoa.events.factions.changed`
- `eqoa.events.fishing.changed`
- `eqoa.events.input.pad`
- `eqoa.events.mail.changed`
- `eqoa.events.merc.changed`
- `eqoa.events.once`
- `eqoa.events.quests.changed`
- `eqoa.events.quests.goals_changed`
- `eqoa.events.raid.changed`
- `eqoa.events.settings.render`
- `eqoa.events.target.changed`
- `eqoa.events.timer`
- `eqoa.events.trade.changed`
- `eqoa.events.trade.request`
- `eqoa.events.windows.changed`
- `eqoa.events.Event` is proven; fields no published mod reads yet: `name`, `seq`, `tick`
- `eqoa.events.abilities.changed.data` is proven; data fields no published mod reads yet: `after`, `before`, `changed`
- `eqoa.events.action.result.data` is proven; data fields no published mod reads yet: `completed_tick`, `dispatched_tick`, `kind`, `phase`, `queued_tick`
- `eqoa.events.auction.changed.data` is proven; data fields no published mod reads yet: `open`, `revision`
- `eqoa.events.bank.changed.data` is proven; data fields no published mod reads yet: `changed`
- `eqoa.events.batch.progress.data` is proven; data fields no published mod reads yet: `code`, `completed_tick`, `current_step`, `failed_step`, `ok`, `queued_tick`, `reason`, `state`
- `eqoa.events.batch.result.data` is proven; data fields no published mod reads yet: `batch_id`, `code`, `completed`, `completed_tick`, `current_step`, `failed_step`, `ok`, `queued_tick`, `reason`, `state`, `total`
- `eqoa.events.blacksmith.changed.data` is proven; data fields no published mod reads yet: `after`, `before`, `changed`
- `eqoa.events.buffs.changed.data` is proven; data fields no published mod reads yet: `after`, `before`, `changed`
- `eqoa.events.camera.changed.data` is proven; data fields no published mod reads yet: `after`, `before`, `changed`
- `eqoa.events.cast.ended.data` is proven; data fields no published mod reads yet: `caster`, `caster_id`, `duration`, `effect`, `own`, `reason`, `target_id`, `targets`
- `eqoa.events.cast.started.data` is proven; data fields no published mod reads yet: `caster`, `caster_id`, `duration`, `effect`, `own`, `target_id`, `targets`
- `eqoa.events.chat.message.data` is proven; data fields no published mod reads yet: `channel`, `color`, `kind`, `links`, `seq`, `text`, `time`
- `eqoa.events.combat.hit.data` is proven; data fields no published mod reads yet: `attribution`, `color`, `hit_kind`
- `eqoa.events.confirm.closed.data` is proven; data fields no published mod reads yet: `confirm`, `owner`
- `eqoa.events.cooldown.ended.data` is proven; data fields no published mod reads yet: `ability`, `ability_id`, `display_key`, `lockout`
- `eqoa.events.cooldown.started.data` is proven; data fields no published mod reads yet: `ability`, `ability_id`, `display_key`, `lockout`
- `eqoa.events.cooldown.updated.data` is proven; data fields no published mod reads yet: `ability`, `ability_id`, `display_key`, `lockout`
- `eqoa.events.craft.changed.data` is proven; data fields no published mod reads yet: `open`, `revision`
- `eqoa.events.duel.changed.data` is proven; data fields no published mod reads yet: `after`, `before`, `changed`
- `eqoa.events.dye.changed.data` is proven; data fields no published mod reads yet: `open`, `revision`
- `eqoa.events.effects.changed.data` is proven; data fields no published mod reads yet: `after`, `before`, `changed`
- `eqoa.events.entity.added.data` is proven; data fields no published mod reads yet: `changed`, `ref`
- `eqoa.events.entity.changed.data` is proven; data fields no published mod reads yet: `before`, `ref`
- `eqoa.events.entity.removed.data` is proven; data fields no published mod reads yet: `before`, `changed`, `ref`
- `eqoa.events.events.dropped.data` is proven; data fields no published mod reads yet: `count`, `first_seq`, `last_seq`, `streams`
- `eqoa.events.factions.changed.data` is proven; data fields no published mod reads yet: `open`, `revision`
- `eqoa.events.fishing.changed.data` is proven; data fields no published mod reads yet: `open`, `revision`
- `eqoa.events.friends.changed.data` is proven; data fields no published mod reads yet: `before`, `changed`
- `eqoa.events.group.changed.data` is proven; data fields no published mod reads yet: `after`, `before`, `changed`
- `eqoa.events.guide.lost.data` is proven; data fields no published mod reads yet: `entity_id`, `label`, `owner`, `reason`, `world_id`
- `eqoa.events.guild.changed.data` is proven; data fields no published mod reads yet: `before`, `changed`
- `eqoa.events.hotbar.changed.data` is proven; data fields no published mod reads yet: `after`, `before`, `changed`
- `eqoa.events.ignored.changed.data` is proven; data fields no published mod reads yet: `before`, `changed`
- `eqoa.events.input.key.data` is proven; data fields no published mod reads yet: `combo`
- `eqoa.events.input.pad.data` is proven; data fields no published mod reads yet: `after`, `before`
- `eqoa.events.inventory.changed.data` is proven; data fields no published mod reads yet: `after`, `before`, `cause`, `changed`
- `eqoa.events.lfg.changed.data` is proven; data fields no published mod reads yet: `before`, `changed`
- `eqoa.events.lfg.result.data` is proven; data fields no published mod reads yet: `entries`
- `eqoa.events.loot.changed.data` is proven; data fields no published mod reads yet: `changed`
- `eqoa.events.mail.changed.data` is proven; data fields no published mod reads yet: `open`, `revision`
- `eqoa.events.map.changed.data` is proven; data fields no published mod reads yet: `after`, `before`, `changed`
- `eqoa.events.mastery.changed.data` is proven; data fields no published mod reads yet: `after`, `before`, `changed`
- `eqoa.events.merc.changed.data` is proven; data fields no published mod reads yet: `open`, `revision`
- `eqoa.events.merchant.changed.data` is proven; data fields no published mod reads yet: `changed`
- `eqoa.events.player.changed.data` is proven; data fields no published mod reads yet: `before`, `changed`
- `eqoa.events.pointer.pressed.data` is proven; data fields no published mod reads yet: `alt`
- `eqoa.events.pointer.wheel.data` is proven; data fields no published mod reads yet: `alt`, `ctrl`, `shift`
- `eqoa.events.quests.changed.data` is proven; data fields no published mod reads yet: `after`, `before`, `changed`
- `eqoa.events.quests.goals_changed.data` is proven; data fields no published mod reads yet: `after`, `before`, `changed`
- `eqoa.events.raid.changed.data` is proven; data fields no published mod reads yet: `open`, `revision`
- `eqoa.events.resource.failed.data` is proven; data fields no published mod reads yet: `handle`
- `eqoa.events.resource.ready.data` is proven; data fields no published mod reads yet: `handle`
- `eqoa.events.settings.render.data` is proven; data fields no published mod reads yet: `dt`
- `eqoa.events.state.reset.data` is proven; data fields no published mod reads yet: `initial`
- `eqoa.events.target.changed.data` is proven; data fields no published mod reads yet: `after`, `before`
- `eqoa.events.timer.data` is proven; data fields no published mod reads yet: `token`
- `eqoa.events.trade.accepted.data` is proven; data fields no published mod reads yet: `kind`
- `eqoa.events.trade.changed.data` is proven; data fields no published mod reads yet: `after`, `before`, `changed`
- `eqoa.events.trade.request.data` is proven; data fields no published mod reads yet: `id`, `kind`, `name`
- `eqoa.events.who.result.data` is proven; data fields no published mod reads yet: `count`, `entries`, `received`
- `eqoa.events.windows.changed.data` is proven; data fields no published mod reads yet: `after`, `before`, `changed`
- `eqoa.events.windows.key.data` is proven; data fields no published mod reads yet: `owner`
- `eqoa.events.windows.session.data` is proven; data fields no published mod reads yet: `data`, `opened_from`, `origin`, `owner`, `revision`
- `eqoa.events.world.entered.data` is proven; data fields no published mod reads yet: `initial`, `world_id`
- `eqoa.events.world.leaving.data` is proven; data fields no published mod reads yet: `world_id`

## files

- `eqoa.files.FileEntry` (fields: `kind`, `path`, `size`)
- `eqoa.files.list`
- `eqoa.files.null`
- `eqoa.files.remove`

## fishing

- `eqoa.fishing`
- `eqoa.fishing.Catch` (fields: `name`, `quantity`, `slot`)
- `eqoa.fishing.State` (fields: `casting`, `catch`, `fair_from`, `fair_to`, `list`, `message`, `open`, `perfect_from`, `perfect_to`, `power`, `ready`, `revision`, `state`)
- `eqoa.fishing.get`

## fonts

- `eqoa.fonts.default`
- `eqoa.fonts.FontInfo` is proven; fields no published mod reads yet: `reason`

## gems

- `eqoa.gems`
- `eqoa.gems.Gem` (fields: `rarity`, `stat`, `type`)
- `eqoa.gems.format`
- `eqoa.gems.get`
- `eqoa.gems.is_gem`

## group

- `eqoa.group.Invite` (fields: `id`, `name`)
- `eqoa.group.RaidMember` (fields: `hp_fraction`, `id`, `name`, `power_fraction`)
- `eqoa.group.RaidRole` (fields: `class_id`, `group`, `helper`, `id`, `leader`, `main_assist`, `merc`, `name`, `role`)
- `eqoa.group.raid_roles`
- `eqoa.group.Group` is proven; fields no published mod reads yet: `invites`, `raid`, `self_leader`
- `eqoa.group.Member` is proven; fields no published mod reads yet: `active`, `entity`, `hp_fraction`, `name`, `power`

## guild

- `eqoa.guild.Guild` (fields: `can_invite`, `can_set_motd`, `in_guild`, `members`, `motd`, `name`, `self_rank`, `self_rank_name`, `show_chat`)
- `eqoa.guild.GuildMember` (fields: `can_demote`, `can_kick`, `can_promote`, `class_id`, `class_name`, `id`, `level`, `name`, `online`, `race_id`, `race_name`, `rank`, `rank_name`)
- `eqoa.guild.GuildInvite` is proven; fields no published mod reads yet: `duration`, `inviter_id`

## hotbar

- `eqoa.hotbar`
- `eqoa.hotbar.Hotbar` (fields: `index`, `kind`, `selected`, `selected_slot`, `slots`)
- `eqoa.hotbar.HotbarSlot` (fields: `ability`, `index`, `item`, `kind`, `ui_icon`, `weapon_set`)
- `eqoa.hotbar.list`

## hud

- `eqoa.hud.GroupMemberLayout` (fields: `health`, `index`, `panel`, `power`)
- `eqoa.hud.LayoutPieces` (fields: `breath`, `chat`, `chat1`, `chat2`, `chat3`, `dps_meter`, `effects`, `equipment_bar`, `focus`, `quest_tracker`, `quick_menus`, `raid_prompts`, `settings`, `spell_bars`, `stat_window`, `target_info`, `utility_bars`)
- `eqoa.hud.SinglePanelLayout` (fields: `panel`)
- `eqoa.hud.Frame` is proven; fields no published mod reads yet: `height`, `width`, `window_height`, `window_width`
- `eqoa.hud.Layout` is proven; fields no published mod reads yet: `group_members`, `hud_unlocked`, `pc_mode`, `pet`, `pieces`
- `eqoa.hud.PlayerLayout` is proven; fields no published mod reads yet: `exp`, `health`, `power`
- `eqoa.hud.TargetLayout` is proven; fields no published mod reads yet: `health`

## icons

- `eqoa.icons.SurfaceInfo` (fields: `height`, `width`)
- `eqoa.icons.class`
- `eqoa.icons.disposition`
- `eqoa.icons.info`
- `eqoa.icons.ui`
- `eqoa.icons.IconOptions` is proven; fields no published mod reads yet: `trim_color`

## ImDrawList

- `ImDrawList.AddImageRounded`
- `ImDrawList.AddNgon`
- `ImDrawList.AddTriangle`

## ImGui

- `ImGui.BeginCombo`
- `ImGui.BeginGroup`
- `ImGui.BeginMainMenuBar`
- `ImGui.BeginMenu`
- `ImGui.BeginMenuBar`
- `ImGui.BeginPopup`
- `ImGui.BeginTabBar`
- `ImGui.BeginTabItem`
- `ImGui.BulletText`
- `ImGui.CollapsingHeader`
- `ImGui.ColorEdit3`
- `ImGui.ColorEdit4`
- `ImGui.Combo`
- `ImGui.EndCombo`
- `ImGui.EndGroup`
- `ImGui.EndMainMenuBar`
- `ImGui.EndMenu`
- `ImGui.EndMenuBar`
- `ImGui.EndPopup`
- `ImGui.EndTabBar`
- `ImGui.EndTabItem`
- `ImGui.GetCursorPos`
- `ImGui.GetFrameHeight`
- `ImGui.GetScrollMaxY`
- `ImGui.GetScrollY`
- `ImGui.GetTextLineHeightWithSpacing`
- `ImGui.GetWindowPos`
- `ImGui.Image`
- `ImGui.Indent`
- `ImGui.InputInt`
- `ImGui.InputText`
- `ImGui.IsMouseDragging`
- `ImGui.IsMouseHoveringRect`
- `ImGui.IsWindowFocused`
- `ImGui.IsWindowHovered`
- `ImGui.MenuItem`
- `ImGui.OpenPopup`
- `ImGui.PopClipRect`
- `ImGui.PopID`
- `ImGui.PopStyleColor`
- `ImGui.PopTextWrapPos`
- `ImGui.PushClipRect`
- `ImGui.PushID`
- `ImGui.PushStyleColor`
- `ImGui.PushTextWrapPos`
- `ImGui.RadioButton`
- `ImGui.SetCursorPos`
- `ImGui.SetKeyboardFocusHere`
- `ImGui.SetScrollHereY`
- `ImGui.SetScrollY`
- `ImGui.SetWindowPos`
- `ImGui.SliderFloat`
- `ImGui.TextUnformatted`
- `ImGui.TreeNode`
- `ImGui.TreePop`
- `ImGui.Unindent`
- `ImGui.vec4`

## imgui

- `eqoa.imgui.BeginCombo`
- `eqoa.imgui.BeginGroup`
- `eqoa.imgui.BeginMainMenuBar`
- `eqoa.imgui.BeginMenu`
- `eqoa.imgui.BeginMenuBar`
- `eqoa.imgui.BeginPopup`
- `eqoa.imgui.BeginTabBar`
- `eqoa.imgui.BeginTabItem`
- `eqoa.imgui.BulletText`
- `eqoa.imgui.CollapsingHeader`
- `eqoa.imgui.ColorEdit3`
- `eqoa.imgui.ColorEdit4`
- `eqoa.imgui.Combo`
- `eqoa.imgui.EndCombo`
- `eqoa.imgui.EndGroup`
- `eqoa.imgui.EndMainMenuBar`
- `eqoa.imgui.EndMenu`
- `eqoa.imgui.EndMenuBar`
- `eqoa.imgui.EndPopup`
- `eqoa.imgui.EndTabBar`
- `eqoa.imgui.EndTabItem`
- `eqoa.imgui.GetCursorPos`
- `eqoa.imgui.GetFrameHeight`
- `eqoa.imgui.GetScrollMaxY`
- `eqoa.imgui.GetScrollY`
- `eqoa.imgui.GetTextLineHeightWithSpacing`
- `eqoa.imgui.GetWindowPos`
- `eqoa.imgui.Image`
- `eqoa.imgui.Indent`
- `eqoa.imgui.InputInt`
- `eqoa.imgui.InputText`
- `eqoa.imgui.IsMouseDragging`
- `eqoa.imgui.IsMouseHoveringRect`
- `eqoa.imgui.IsWindowFocused`
- `eqoa.imgui.IsWindowHovered`
- `eqoa.imgui.MenuItem`
- `eqoa.imgui.OpenPopup`
- `eqoa.imgui.PopClipRect`
- `eqoa.imgui.PopID`
- `eqoa.imgui.PopStyleColor`
- `eqoa.imgui.PopTextWrapPos`
- `eqoa.imgui.PushClipRect`
- `eqoa.imgui.PushID`
- `eqoa.imgui.PushStyleColor`
- `eqoa.imgui.PushTextWrapPos`
- `eqoa.imgui.RadioButton`
- `eqoa.imgui.SetCursorPos`
- `eqoa.imgui.SetKeyboardFocusHere`
- `eqoa.imgui.SetScrollHereY`
- `eqoa.imgui.SetScrollY`
- `eqoa.imgui.SetWindowPos`
- `eqoa.imgui.SliderFloat`
- `eqoa.imgui.TextUnformatted`
- `eqoa.imgui.TreeNode`
- `eqoa.imgui.TreePop`
- `eqoa.imgui.Unindent`
- `eqoa.imgui.vec4`

## ImGuiCond

- `ImGuiCond.Appearing`
- `ImGuiCond.None`
- `ImGuiCond.Once`

## ImGuiWindowFlags

- `ImGuiWindowFlags.AlwaysHorizontalScrollbar`
- `ImGuiWindowFlags.AlwaysVerticalScrollbar`
- `ImGuiWindowFlags.HorizontalScrollbar`
- `ImGuiWindowFlags.MenuBar`
- `ImGuiWindowFlags.NoDecoration`
- `ImGuiWindowFlags.NoMouseInputs`
- `ImGuiWindowFlags.NoNav`
- `ImGuiWindowFlags.NoNavFocus`
- `ImGuiWindowFlags.NoNavInputs`
- `ImGuiWindowFlags.NoScrollWithMouse`
- `ImGuiWindowFlags.None`

## input

- `eqoa.input.Pad` (fields: `buttons`, `left`, `raw_left`, `raw_right`, `right`)
- `eqoa.input.RawAxes` (fields: `x`, `y`)
- `eqoa.input.rotate_dpad`
- `eqoa.input.InputState` is proven; fields no published mod reads yet: `pad`

## items

- `eqoa.items.ContainerView` (fields: `rows`, `selected`, `selected_row`, `tab`, `tabs`)
- `eqoa.items.ItemStat` (fields: `id`, `name`, `value`)
- `eqoa.items.MasterLoot` (fields: `members`, `seconds`)
- `eqoa.items.MasterLootMember` (fields: `id`, `name`)
- `eqoa.items.MerchantOption` (fields: `key`, `label`, `selected`)
- `eqoa.items.Tab` (fields: `index`, `key`, `label`)
- `eqoa.items.attack_name`
- `eqoa.items.attack_types`
- `eqoa.items.attack_types.bow`
- `eqoa.items.attack_types.none`
- `eqoa.items.attack_types.one_hand_blunt`
- `eqoa.items.attack_types.one_hand_crossbow`
- `eqoa.items.attack_types.one_hand_pierce`
- `eqoa.items.attack_types.one_hand_slash`
- `eqoa.items.attack_types.thrown`
- `eqoa.items.attack_types.two_hand_blunt`
- `eqoa.items.attack_types.two_hand_crossbow`
- `eqoa.items.attack_types.two_hand_pierce`
- `eqoa.items.attack_types.two_hand_slash`
- `eqoa.items.slots`
- `eqoa.items.slots.alchemy`
- `eqoa.items.slots.armor_craft`
- `eqoa.items.slots.bait`
- `eqoa.items.slots.bow`
- `eqoa.items.slots.carpentry`
- `eqoa.items.slots.ear`
- `eqoa.items.slots.feet`
- `eqoa.items.slots.fishing`
- `eqoa.items.slots.forearm`
- `eqoa.items.slots.gloves`
- `eqoa.items.slots.head`
- `eqoa.items.slots.held`
- `eqoa.items.slots.jewel_craft`
- `eqoa.items.slots.legs`
- `eqoa.items.slots.neck`
- `eqoa.items.slots.none`
- `eqoa.items.slots.primary`
- `eqoa.items.slots.ring`
- `eqoa.items.slots.robe`
- `eqoa.items.slots.secondary`
- `eqoa.items.slots.shield`
- `eqoa.items.slots.tailoring`
- `eqoa.items.slots.thrown`
- `eqoa.items.slots.torso`
- `eqoa.items.slots.two_forearm`
- `eqoa.items.slots.two_hand`
- `eqoa.items.slots.waist`
- `eqoa.items.slots.weapon_craft`
- `eqoa.items.stat`
- `eqoa.items.stat_name`
- `eqoa.items.stats`
- `eqoa.items.stats.ac`
- `eqoa.items.stats.agi`
- `eqoa.items.stats.arcane_resist`
- `eqoa.items.stats.cha`
- `eqoa.items.stats.cold_resist`
- `eqoa.items.stats.dex`
- `eqoa.items.stats.disease_resist`
- `eqoa.items.stats.fire_resist`
- `eqoa.items.stats.fish`
- `eqoa.items.stats.hot`
- `eqoa.items.stats.hp`
- `eqoa.items.stats.int`
- `eqoa.items.stats.lightning_resist`
- `eqoa.items.stats.poison_resist`
- `eqoa.items.stats.pot`
- `eqoa.items.stats.pow`
- `eqoa.items.stats.sta`
- `eqoa.items.stats.str`
- `eqoa.items.stats.wis`
- `eqoa.items.Container` is proven; fields no published mod reads yet: `full`, `kind`, `master_loot`, `view`
- `eqoa.items.Item` is proven; fields no published mod reads yet: `allowed_classes`, `allowed_races`, `attack_name`, `attack_type`, `charges`, `class_mask`, `current_hp`, `damage`, `description`, `durability`, `equippable`, `equipped_slot`, `icon`, `index`, `level_required`, `list`, `lore`, `max_stack`, `maximum_hp`, `no_rent`, `no_trade`, `quick_slot`, `race_mask`, `range`, `slot_name`, `stats`, `tabs`, `value`, `wear_slot`
- `eqoa.items.MerchantState` is proven; fields no published mod reads yet: `button_hint`, `buy_rate`, `greeting`, `mode`, `selected_option`, `sell_rate`
- `eqoa.items.SlotInfo` is proven; fields no published mod reads yet: `id`, `order`

## lfg

- `eqoa.lfg.LfgEntry` (fields: `class_id`, `class_name`, `id`, `level`, `name`, `position`, `race_id`, `race_name`, `world_id`)
- `eqoa.lfg.LfgState` is proven; fields no published mod reads yet: `available`, `busy`, `default_max_level`, `default_min_level`, `invites_open`, `members_invite`, `registered`

## mail

- `eqoa.mail.Message` is proven; fields no published mod reads yet: `returned`, `to`
- `eqoa.mail.State` is proven; fields no published mod reads yet: `count`, `delivered`, `names`, `offered`, `refusal`, `revision`

## map

- `eqoa.map.Bounds` (fields: `x_max`, `x_min`, `z_max`, `z_min`)
- `eqoa.map.waypoint`
- `eqoa.map.MapState` is proven; fields no published mod reads yet: `bounds`, `revision`
- `eqoa.map.Marker` is proven; fields no published mod reads yet: `level_max`, `level_min`
- `eqoa.map.Waypoint` is proven; fields no published mod reads yet: `owner`

## mastery

- `eqoa.mastery.MasterySkill` (fields: `category`, `cost`, `id`, `known`, `master_class`, `name`, `owned`, `parent_key`, `rank_key`)
- `eqoa.mastery.Mastery` is proven; fields no published mod reads yet: `bonuses`, `experience_share`, `progress_raw`, `stats`
- `eqoa.mastery.MasteryNode` is proven; fields no published mod reads yet: `category`, `cost`, `known`, `level_required`, `minimum_stats`, `name`, `owned`, `parent_key`, `points_spent_required`, `text`, `title`

## math

- `eqoa.math`
- `eqoa.math.bearing`
- `eqoa.math.degrees`
- `eqoa.math.facing`
- `eqoa.math.is_bit_zero`
- `eqoa.math.normalize`
- `eqoa.math.radians`
- `eqoa.math.signed_angle`

## merc

- `eqoa.merc`
- `eqoa.merc.Inventory` (fields: `ac`, `class`, `hp`, `level`, `max_hp`, `max_power`, `most`, `name`, `open`, `power`, `race`, `records`, `slot`, `stats`)
- `eqoa.merc.Record` (fields: `equip_slot`, `id`, `item_id`, `kind`, `name`, `quantity`)
- `eqoa.merc.Spell` (fields: `id`, `name`, `slot`)
- `eqoa.merc.Spells` (fields: `class`, `level`, `name`, `open`, `set`, `slot`, `slots`, `spells`)
- `eqoa.merc.State` (fields: `available`, `inventory`, `own_out`, `revision`, `spells`, `waiting`)
- `eqoa.merc.get`

## options

- `eqoa.options.Button` (fields: `id`, `item_id`, `label`)
- `eqoa.options.Toggle` (fields: `default`, `id`, `item_id`, `label`, `value`)
- `eqoa.options.set`

## player

- `eqoa.player.Breath` (fields: `fraction`, `underwater`)
- `eqoa.player.Location` (fields: `cell_x`, `cell_z`, `compass_id`, `name`, `place_id`, `world_id`)
- `eqoa.player.Resists` (fields: `arcane`, `base`, `cold`, `disease`, `fire`, `lightning`, `poison`)
- `eqoa.player.SevenStats` (fields: `agility`, `charisma`, `dexterity`, `intelligence`, `stamina`, `strength`, `wisdom`)
- `eqoa.player.StatFigures` (fields: `defense`, `melee`, `ranged`)
- `eqoa.player.StatRange` (fields: `high`, `low`, `text`)
- `eqoa.player.Training` (fields: `caps`, `points`, `stat_cap`)
- `eqoa.player.breath`
- `eqoa.player.Player` is proven; fields no published mod reads yet: `armor`, `dead`, `entity`, `experience_debt`, `fighting`, `horizontal_speed`, `location`, `mastery`, `resists`, `speed`, `velocity`
- `eqoa.player.StatItem` is proven; fields no published mod reads yet: `base`, `change`, `effect_change`, `max`, `min`, `stat_id`, `without_max`, `without_min`
- `eqoa.player.Stats` is proven; fields no published mod reads yet: `agility`, `arcane`, `armor`, `charisma`, `cold`, `columns`, `dexterity`, `disease`, `figures`, `fire`, `hot`, `hp_max`, `intelligence`, `lightning`, `max_hp`, `max_power`, `poison`, `pot`, `power`, `resists`, `stamina`, `strength`, `wisdom`
- `eqoa.player.Vital` is proven; fields no published mod reads yet: `base`

## quests

- `eqoa.quests.QuestGoal` (fields: `done`, `have`, `need`, `text`)
- `eqoa.quests.get`
- `eqoa.quests.Quest` is proven; fields no published mod reads yet: `index`
- `eqoa.quests.QuestGoals` is proven; fields no published mod reads yet: `ability`, `quest`

## raid

- `eqoa.raid`
- `eqoa.raid.LootRollData` (fields: `rolls`)
- `eqoa.raid.LootRollItem` (fields: `choices`, `deadline_ms`, `duration`, `icon`, `id`, `item_id`, `item_name`, `may_need`, `seconds_remaining`)
- `eqoa.raid.LootRollSession` (fields: `data`, `kind`, `origin`, `revision`)
- `eqoa.raid.RaidMember` (fields: `assist`, `group`, `helper`, `hp_fraction`, `id`, `leader`, `merc`, `name`, `power_fraction`)
- `eqoa.raid.RaidState` (fields: `assist_id`, `helper_id`, `helps`, `in_combat`, `in_raid`, `leader_id`, `leads`, `loot_rolls`, `loot_rule`, `members`, `ready_check`)
- `eqoa.raid.ReadyCheckData` (fields: `asker`, `choices`, `deadline_ms`, `duration`, `id`, `seconds_remaining`)
- `eqoa.raid.ReadyCheckSession` (fields: `data`, `kind`, `origin`, `revision`)
- `eqoa.raid.get`
- `eqoa.raid.loot_rolls`
- `eqoa.raid.ready_check`

## revision

- `eqoa.revision`

## settings

- `eqoa.settings.load`

## social

- `eqoa.social.Friend` (fields: `class_id`, `class_name`, `id`, `level`, `name`, `online`, `race_id`, `race_name`, `world`)
- `eqoa.social.Ignored` (fields: `id`, `name`)
- `eqoa.social.FriendRequest` is proven; fields no published mod reads yet: `duration`, `id`

## sound

- `eqoa.sound`
- `eqoa.sound.is_playing`
- `eqoa.sound.load`
- `eqoa.sound.play`
- `eqoa.sound.release`
- `eqoa.sound.set_volume`
- `eqoa.sound.stop`

## target

- `eqoa.target.Consider` is proven; fields no published mod reads yet: `code`, `name`

## textures

- `eqoa.textures.formats.png`
- `eqoa.textures.formats.rgba`
- `eqoa.textures.load`
- `eqoa.textures.release`
- `eqoa.textures.rgba`
- `eqoa.textures.TextureInfo` is proven; fields no published mod reads yet: `height`, `width`

## trade

- `eqoa.trade.Bag` is proven; fields no published mod reads yet: `no_trade`, `text`, `worn`
- `eqoa.trade.Item` is proven; fields no published mod reads yet: `quantity`, `text`
- `eqoa.trade.Partner` is proven; fields no published mod reads yet: `id`
- `eqoa.trade.State` is proven; fields no published mod reads yet: `can_accept`, `duration`, `initiated`, `max_items`, `revision`

## Vec2

- `eqoa.Vec2` (fields: `x`, `y`)

## weapon_sets

- `eqoa.weapon_sets`
- `eqoa.weapon_sets.WeaponSet` (fields: `badge`, `empty`, `index`, `name`, `ui_icon`)
- `eqoa.weapon_sets.WeaponSets` (fields: `selected`, `sets`)
- `eqoa.weapon_sets.get`

## who

- `eqoa.who.WhoEntry` (fields: `class_id`, `class_name`, `id`, `level`, `name`, `race_id`, `race_name`)
- `eqoa.who.WhoState` (fields: `entries`, `pending`, `received`)

## windows

- `eqoa.windows.ButtonHint` (fields: `button`, `label`)
- `eqoa.windows.Confirm` (fields: `id`, `kind`, `text`)
- `eqoa.windows.Dialog` (fields: `chat`, `kind`, `options`, `password`, `prompt_kind`, `selection`, `style`, `style_id`, `tag`, `text`, `title`)
- `eqoa.windows.MenuRow` (fields: `command`, `enabled`, `index`, `item`, `text`)
- `eqoa.windows.StartEntry` (fields: `command`, `enabled`, `entries`, `native`, `text`)
- `eqoa.windows.Window` (fields: `dialog`, `focused`, `hints`, `kind`, `ref`, `rows`, `scroll_top`, `selected_row`, `tab`, `tabs`, `title`, `visible`)
- `eqoa.windows.find`
- `eqoa.windows.format_hint`
- `eqoa.windows.get_window`
- `eqoa.windows.parse_hint`
- `eqoa.windows.release_focus`
- `eqoa.windows.ChatLink` is proven; fields no published mod reads yet: `len`, `start`
- `eqoa.windows.Session` is proven; fields no published mod reads yet: `focused`, `opened_from`, `origin`, `revision`, `title`
- `eqoa.windows.SessionData` is proven; fields no published mod reads yet: `alpha`, `asker`, `available`, `casting`, `catch`, `choices`, `current`, `deadline_ms`, `duration`, `entries`, `fair_from`, `fair_to`, `from`, `id`, `inventory`, `list`, `message`, `name`, `no_dye`, `open`, `own_out`, `perfect_from`, `perfect_to`, `ready`, `reply_to`, `rolls`, `slots`, `spells`, `state`, `target`, `title`, `token`, `waiting`
- `eqoa.windows.Windows` is proven; fields no published mod reads yet: `active`, `mode`, `windows`
