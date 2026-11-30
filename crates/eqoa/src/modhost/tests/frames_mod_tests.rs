//! Round A3: the bundled Frames demo mod ships off, declares only what it uses, loads and draws without a
//! diagnostic on protocol-shaped state, and does nothing at all until it is enabled.
use crate::modhost::api::broker as action_broker;
use crate::modhost::ui::imgui::Bridge;
use crate::modhost::vm::discovery::{DiscoveredAddon, EntryMode};
use crate::modhost::vm::host::Host;
use crate::modhost::api::frames::{BuffLine, PetLine};
use crate::modhost::api::core::{CORE, Core};
use crate::modhost::api::events as native_events;
use dear_imgui_rs::Context;
use serde_json::json;
use std::path::PathBuf;

fn root() -> PathBuf {
    // as discovery makes it: the real path, so the entry is inside the script root
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../bundled-mods/eqoa_frames")
        .canonicalize()
        .unwrap()
}

fn manifest() -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(root().join("mod.json")).unwrap()).unwrap()
}

fn addon() -> DiscoveredAddon {
    let capabilities: Vec<String> = manifest()["capabilities"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap().to_string())
        .collect();
    DiscoveredAddon {
        id: "eqoa_frames".into(),
        name: "EQOA Frames (demo)".into(),
        entry: root().join("main.lua"),
        script_root: root(),
        package_root: root(),
        module_dirs: vec![root()],
        resource_dirs: vec![root()],
        api: Some("eqoa/1".into()),
        entry_mode: EntryMode::Once,
        capabilities_declared: true,
        requested_capabilities: capabilities,
        extensions: Default::default(),
        initially_enabled: false,
        mods_root: None,
    }
}

fn context() -> Context {
    let mut context = Context::create();
    context.set_ini_filename::<PathBuf>(None).unwrap();
    context.io_mut().set_display_size([1024.0, 768.0]);
    context.io_mut().set_delta_time(1.0 / 60.0);
    context.font_atlas().try_claim_legacy_renderer().unwrap().build();
    context
}

/// The world as the capture would leave it: the player has a pet and a target, and the A3 state holds effects,
/// a pet effect and a cast.
fn fixture() {
    CORE.with(|c| *c.borrow_mut() = Core::default());
    action_broker::reset_all_for_test();
    crate::modhost::api::frames::reset_for_test();
    CORE.with(|c| {
        let mut c = c.borrow_mut();
        c.view.in_world = true;
        c.view.player = json!({
            "id": 256, "name": "Me", "level": 20, "has_pet": true, "pet_id": 12289, "target_id": 8193,
            "hp": {"current": 90, "maximum": 100, "base": 100},
        });
        c.view.entities = vec![json!({
            "ref": {"$ref": "entity", "key": "8193", "generation": 0, "incarnation": 1},
            "id": 8193, "name": "Mira", "level": 22, "kind": "player", "is_creature": true,
            "position": {"x": 1.0, "y": 0.0, "z": 1.0}, "actor_position": {"x": 1.0, "y": 0.0, "z": 1.0},
        })];
    });
    crate::modhost::api::frames::sync_buffs(true, 5, || {
        vec![
            BuffLine { whose: 0, id: 9304, icon: 11, removable: true, name: "Dark Ward".into(), ends_tick: Some(1800), description: Some("Target, Increase armor by 30".into()) },
            BuffLine { whose: 1, id: 77, icon: 12, removable: false, name: "Plague".into(), ends_tick: None, description: None },
        ]
    });
    crate::modhost::api::frames::sync_pet(true, 5, || vec![PetLine { icon: 21, name: "Rage".into(), ends_tick: 900 }]);
    crate::modhost::api::frames::set_target(1, || json!({"id": 8193, "title": "Warlord", "guild": "Iron Tide", "consider": {
        "code": 3, "name": "blue", "color": {"r": 0.0, "g": 0.0, "b": 1.0, "a": 1.0}}}));
    crate::modhost::api::frames::cast_started(256, 8193, vec![], 0xAA, 2500, true);
    crate::modhost::api::frames::cast_started(8193, 256, vec![], 0xBB, 4000, false);
}

fn frames(host: &Host, bridge: &Bridge, context: &mut Context, n: usize) -> usize {
    let mut vertices = 0;
    for _ in 0..n {
        context.frame();
        // the events of the frame, then the `render` event a once-mode mod draws in
        bridge
            .invoke(|| {
                native_events::dispatch(host)?;
                native_events::render(host)
            })
            .unwrap();
        vertices = context.render_legacy().draw_data().total_vtx_count();
    }
    vertices
}

#[test]
fn a3_frames_mod_ships_off_and_declares_exactly_the_actions_it_calls() {
    let manifest = manifest();
    assert_eq!(manifest["enabled"], false, "bundled demo mods start off");
    assert_eq!(manifest["id"], "eqoa_frames");
    let src = std::fs::read_to_string(root().join("main.lua")).unwrap();
    let mut used = std::collections::BTreeSet::new();
    let mut rest = src.as_str();
    while let Some(i) = rest.find("eqoa.actions.") {
        rest = &rest[i + "eqoa.actions.".len()..];
        let name: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
        used.insert(name);
    }
    let declared: std::collections::BTreeSet<String> = manifest["capabilities"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|c| c.as_str()?.strip_prefix("eqoa.actions.").map(str::to_string))
        .collect();
    assert!(!declared.contains("*"), "no blanket eqoa.actions.*");
    assert_eq!(declared, used, "declared actions must equal the actions the mod calls");
    // Mods & Addons tells the player what it can do on its own, by the names it declares
    let caps: Vec<String> = manifest["capabilities"].as_array().unwrap().iter().map(|c| c.as_str().unwrap().to_string()).collect();
    assert_eq!(
        crate::modhost::overlay::autonomous_action_label(&caps).as_deref(),
        Some("Actions: can act on its own (remove_effect, group_invite, pet_attack, pet_back_off)")
    );
    // control: the same mod without its action capabilities shows no such line
    let reads: Vec<String> = caps.iter().filter(|c| !c.starts_with("eqoa.actions.")).cloned().collect();
    assert_eq!(crate::modhost::overlay::autonomous_action_label(&reads), None);
    assert!(crate::test_build::bundled::PACKAGES.contains(&"eqoa_frames"));
    for file in ["mod.json", "main.lua", "README.md"] {
        assert!(
            crate::test_build::bundled::EMBEDDED_FILES.iter().any(|f| f.path == format!("eqoa_frames/{file}")),
            "{file} ships with the client"
        );
    }
}

#[test]
fn a3_frames_mod_loads_draws_and_raises_no_diagnostic_and_a_mod_that_is_not_run_draws_nothing() {
    fixture();
    let mut context = context();
    let host = Host::for_addon(&addon()).unwrap();
    let bridge = Bridge::install(&host).unwrap();
    // control: the mod is off (its entry has not run): the frame has no window and draws nothing
    assert_eq!(frames(&host, &bridge, &mut context, 3), 0, "nothing is drawn while the mod is not enabled");

    host.run_addon(&addon()).unwrap();
    let vertices = frames(&host, &bridge, &mut context, 4);
    let logs = host.drain_logs().unwrap();
    let probe: String = host
        .lua
        .load("local p, e = eqoa.player.get(); local t, e2 = eqoa.target.get(); return tostring(p) .. ' ' .. tostring(e and e.code) .. ' / ' .. tostring(t) .. ' ' .. tostring(e2 and e2.code)")
        .eval()
        .unwrap();
    assert!(vertices > 0, "the Effects, Casting and Target windows are drawn: logs {logs:?}, state {probe}");
    assert!(logs.is_empty(), "no diagnostic, no log: {logs:?}");
}

#[test]
fn a3_frames_mod_draws_a_target_whose_consider_code_the_client_does_not_know() {
    fixture();
    // the server's second byte is outside the six colours: `consider` has a code and no name or colour
    crate::modhost::api::frames::set_target(0xA3, || json!({"id": 8193, "title": null, "guild": null, "consider": {"code": 9}}));
    let mut context = context();
    let host = Host::for_addon(&addon()).unwrap();
    let bridge = Bridge::install(&host).unwrap();
    host.run_addon(&addon()).unwrap();
    assert!(frames(&host, &bridge, &mut context, 3) > 0);
    let logs = host.drain_logs().unwrap();
    assert!(logs.is_empty(), "the Target window did not fail: {logs:?}");
    // control: the colour is there for a known code and the same mod draws it
    crate::modhost::api::frames::set_target(0xA4, || json!({"id": 8193, "consider": {"code": 3, "name": "blue",
        "color": {"r": 0.0, "g": 0.0, "b": 1.0, "a": 1.0}}}));
    assert!(frames(&host, &bridge, &mut context, 2) > 0);
    assert!(host.drain_logs().unwrap().is_empty());
}

#[test]
fn a3_frames_mod_keeps_drawing_when_the_server_sends_no_buff_window_and_when_nothing_is_targeted() {
    fixture();
    // no buff window, no pet strip, no target, no pet
    crate::modhost::api::frames::sync_buffs(false, 0, Vec::new);
    crate::modhost::api::frames::sync_pet(false, 0, Vec::new);
    crate::modhost::api::frames::set_target(2, || serde_json::Value::Null);
    CORE.with(|c| {
        let mut c = c.borrow_mut();
        c.view.player["target_id"] = serde_json::Value::Null;
        c.view.player["has_pet"] = json!(false);
    });
    let mut context = context();
    let host = Host::for_addon(&addon()).unwrap();
    let bridge = Bridge::install(&host).unwrap();
    host.run_addon(&addon()).unwrap();
    assert!(frames(&host, &bridge, &mut context, 3) > 0);
    let logs = host.drain_logs().unwrap();
    assert!(logs.is_empty(), "{logs:?}");
    // and outside the world it draws nothing and says nothing
    CORE.with(|c| c.borrow_mut().view.in_world = false);
    assert_eq!(frames(&host, &bridge, &mut context, 2), 0);
    assert!(host.drain_logs().unwrap().is_empty());
}

/// Whether a tooltip is up this frame: ImGui draws one in a window of its own whose name starts `##Tooltip`.
fn tooltip_up() -> bool {
    use dear_imgui_rs::sys;
    // SAFETY: the current context's window list is read, nothing is kept
    unsafe {
        let g = sys::igGetCurrentContext();
        (0..(*g).Windows.Size).any(|k| {
            let w = *(*g).Windows.Data.add(k as usize);
            (*w).Active && std::ffi::CStr::from_ptr((*w).Name).to_string_lossy().starts_with("##Tooltip")
        })
    }
}

/// An ImGui window's rectangle (x, y, width, height), by name.
fn window_rect(name: &std::ffi::CStr) -> [f32; 4] {
    use dear_imgui_rs::sys;
    // SAFETY: as `tooltip_up`
    unsafe {
        let w = sys::igFindWindowByName(name.as_ptr());
        assert!(!w.is_null(), "window {name:?} is drawn");
        [(*w).Pos.x, (*w).Pos.y, (*w).Size.x, (*w).Size.y]
    }
}

/// A player's left click at `at`: hover for two frames, press, release, as the manager's tests do.
fn click_at(host: &Host, bridge: &Bridge, context: &mut Context, at: [f32; 2]) {
    context.io_mut().add_mouse_pos_event(at);
    frames(host, bridge, context, 2);
    context.io_mut().add_mouse_button_event(dear_imgui_rs::MouseButton::Left, true);
    frames(host, bridge, context, 1);
    context.io_mut().add_mouse_button_event(dear_imgui_rs::MouseButton::Left, false);
    frames(host, bridge, context, 1);
}

/// Clicks down the Target window a few pixels at a time; says whether any click queued that action.
fn target_window_queues(host: &Host, bridge: &Bridge, context: &mut Context, action: &str) -> bool {
    let [x, y, _w, h] = window_rect(c"Target");
    let mut dy = 24.0;
    while dy < h - 2.0 {
        click_at(host, bridge, context, [x + 20.0, y + dy]);
        if action_broker::queued_kinds_for_test().contains(&action) {
            return true;
        }
        dy += 6.0;
    }
    false
}

/// Owner report 2026-11-23: "Invite to group" showed for every target, including monsters and yourself. It is now
/// drawn only for another player who is not already in your group.
///
/// Runs the mod against the fixture with `target_id`/`kind` and, with `member`, that id in the group, then says
/// whether any click down the Target window queued the invite.
fn invite_offered(target_id: u64, kind: &str, member: bool) -> bool {
    fixture();
    CORE.with(|c| {
        let mut c = c.borrow_mut();
        c.view.player["target_id"] = json!(target_id);
        c.view.entities[0]["id"] = json!(target_id);
        c.view.entities[0]["kind"] = json!(kind);
        c.view.group = json!({
            "in_group": member, "self_leader": null,
            "members": if member { json!([{"id": 8193, "name": "Mira", "active": true}]) } else { json!([]) },
            "raid": [], "invites": [],
        });
    });
    let mut context = context();
    let host = Host::for_addon(&addon()).unwrap();
    let bridge = Bridge::install(&host).unwrap();
    host.run_addon(&addon()).unwrap();
    assert!(frames(&host, &bridge, &mut context, 2) > 0);
    let offered = target_window_queues(&host, &bridge, &mut context, "group_invite");
    assert!(host.drain_logs().unwrap().is_empty());
    offered
}

#[test]
fn a3_frames_mod_offers_invite_only_for_another_player_outside_the_group() {
    // control: another player outside the group gets the button, and clicking it queues the invite
    assert!(invite_offered(8193, "player", false), "a player outside the group can be invited");
    // and these do not: a monster, yourself, and someone already in your group
    assert!(!invite_offered(8193, "npc", false), "a monster is not offered the Invite button");
    assert!(!invite_offered(256, "player", false), "yourself is not offered the Invite button");
    assert!(!invite_offered(8193, "player", true), "a group member is not offered the Invite button");
}

/// Hovers `at` for a few frames and says whether a tooltip is up.
fn tip_at(host: &Host, bridge: &Bridge, context: &mut Context, at: [f32; 2]) -> bool {
    context.io_mut().add_mouse_pos_event(at);
    frames(host, bridge, context, 3);
    tooltip_up()
}

#[test]
fn a3_frames_mod_shows_an_effects_tip_only_while_the_pointer_is_on_an_effect() {
    fixture();
    let mut context = context();
    let host = Host::for_addon(&addon()).unwrap();
    let bridge = Bridge::install(&host).unwrap();
    host.run_addon(&addon()).unwrap();
    let buffs: String = host
        .lua
        .load("local b, e = eqoa.effects.buffs(); return b and (#b .. ' removable=' .. tostring(b[1].removable)) or ('none ' .. tostring(e and e.code))")
        .eval()
        .unwrap();
    assert!(buffs.starts_with("2 removable=true"), "the fixture gives the mod two effects: {buffs}");
    // the pointer is nowhere: no tip, though the first effect can be taken off (the owner's report: the tip was always
    // over the cursor while the window was up, and over another mod's window)
    frames(&host, &bridge, &mut context, 4);
    assert!(!tooltip_up(), "no tip with the pointer away");
    let [x, y, w, h] = window_rect(c"Effects");
    // the pointer over a different window of this mod (Casting, Target): still no tip
    for name in [c"Casting", c"Target"] {
        let [ox, oy, ow, oh] = window_rect(name);
        assert!(ox + ow > x + w || oy > y + h || ox > x + w, "{name:?} is a window of its own");
        assert!(!tip_at(&host, &bridge, &mut context, [ox + ow / 2.0, oy + oh / 2.0]), "no tip over {name:?}");
    }
    // the pointer over the Effects window's lines: a tip over the effect rows
    let mut found = None;
    let mut dy = 22.0;
    while dy < h && found.is_none() {
        if tip_at(&host, &bridge, &mut context, [x + 25.0, y + dy]) {
            found = Some(dy);
        }
        dy += 6.0;
    }
    let diag = unsafe {
        use dear_imgui_rs::sys;
        let g = sys::igGetCurrentContext();
        let hw = (*g).HoveredWindow;
        let name = if hw.is_null() { "none".to_string() } else { std::ffi::CStr::from_ptr((*hw).Name).to_string_lossy().into_owned() };
        format!("mouse {:?} hovered window {name} hoveredId {} wantCaptureMouse {}", (*g).IO.MousePos, (*g).HoveredId, (*g).IO.WantCaptureMouse)
    };
    assert!(found.is_some(), "a tip shows while the pointer is on an effect (window {x},{y} {w}x{h}); {diag}");
    // and it goes when the pointer leaves
    assert!(!tip_at(&host, &bridge, &mut context, [900.0, 700.0]), "the tip goes with the pointer");
    assert!(host.drain_logs().unwrap().is_empty());
}

/// What the Effects window's content measures, by the height ImGui laid its lines out to.
fn content_height(name: &std::ffi::CStr) -> f32 {
    use dear_imgui_rs::sys;
    // SAFETY: as `tooltip_up`
    unsafe {
        let w = sys::igFindWindowByName(name.as_ptr());
        assert!(!w.is_null(), "window {name:?} is drawn");
        (*w).ContentSize.y
    }
}

/// Owner test 2026-11-23: the pet's effects showed twice, once in the buff list (the lines whose `whose` is "pet") and
/// again in the separate Pet section. Each is shown once: the separate section stays only where the buff list has no
/// pet line. Negative control: with the pet's effect in the list and no section the window is shorter than when the
/// same effect is in the section (a server with no pet lines in its list), and the old code made it taller than both.
#[test]
fn a3_frames_mod_shows_each_pet_effect_once() {
    let name = c"Effects";
    // the list holds the player's Dark Ward and the pet's Plague, and the pet strip names Rage as well
    fixture();
    let mut context = context();
    let host = Host::for_addon(&addon()).unwrap();
    let bridge = Bridge::install(&host).unwrap();
    host.run_addon(&addon()).unwrap();
    frames(&host, &bridge, &mut context, 4);
    let both = content_height(name);
    // the same list with the pet strip empty: the pet effect is shown by the list alone
    crate::modhost::api::frames::sync_pet(true, 6, Vec::new);
    frames(&host, &bridge, &mut context, 3);
    let list_only = content_height(name);
    assert!((both - list_only).abs() < 0.5, "a pet effect in the list is not shown again in the Pet section: {both} vs {list_only}");
    // control: with no pet line in the list, the Pet section is shown (the window grows by its separator and line)
    crate::modhost::api::frames::sync_buffs(true, 7, || {
        vec![BuffLine { whose: 0, id: 9304, icon: 11, removable: true, name: "Dark Ward".into(), ends_tick: Some(1800), description: None }]
    });
    crate::modhost::api::frames::sync_pet(true, 8, || vec![PetLine { icon: 21, name: "Rage".into(), ends_tick: 900 }]);
    frames(&host, &bridge, &mut context, 3);
    let section = content_height(name);
    crate::modhost::api::frames::sync_pet(true, 9, Vec::new);
    frames(&host, &bridge, &mut context, 3);
    let none = content_height(name);
    assert!(section > none + 4.0, "control: a pet strip with no pet line in the list still gets its section ({section} vs {none})");
    assert!(host.drain_logs().unwrap().is_empty());
}

/// Owner test 2026-11-23 (evening): "It was nice having that dimmer pet section instead of the Pet: buttons." The
/// player's own effects are buttons; the pet's effects are never buttons: they are the dimmer lines of the Pet section,
/// once each, whether they came in the buff list (`whose` 1) or from the pet strip. Negative control: the old window drew
/// a pet line of the list as a "Pet:" button and no section, which is a different height from the section's lines.
#[test]
fn a3_frames_mod_shows_the_pets_effects_as_the_dimmer_pet_section_never_as_buttons() {
    let name = c"Effects";
    let own = || vec![BuffLine { whose: 0, id: 9304, icon: 11, removable: true, name: "Dark Ward".into(), ends_tick: Some(1800), description: None }];
    let plague = || BuffLine { whose: 1, id: 77, icon: 12, removable: false, name: "Plague".into(), ends_tick: None, description: None };
    fixture();
    let mut context = context();
    let host = Host::for_addon(&addon()).unwrap();
    let bridge = Bridge::install(&host).unwrap();
    host.run_addon(&addon()).unwrap();
    // the pet's Plague comes in the buff list, and the pet strip is empty
    crate::modhost::api::frames::sync_buffs(true, 10, || {
        let mut v = own();
        v.push(plague());
        v
    });
    crate::modhost::api::frames::sync_pet(true, 10, Vec::new);
    frames(&host, &bridge, &mut context, 4);
    let from_list = content_height(name);
    // the same pet effect from the pet strip, the list holding only the player's own
    crate::modhost::api::frames::sync_buffs(true, 11, own);
    crate::modhost::api::frames::sync_pet(true, 11, || vec![PetLine { icon: 12, name: "Plague".into(), ends_tick: 900 }]);
    frames(&host, &bridge, &mut context, 4);
    let from_strip = content_height(name);
    assert!((from_list - from_strip).abs() < 0.5, "a pet effect of the list is drawn as the Pet section, as the strip's is: {from_list} vs {from_strip}");
    // a pet effect in the list never makes a second one from the strip (each once)
    crate::modhost::api::frames::sync_buffs(true, 12, || {
        let mut v = own();
        v.push(plague());
        v
    });
    frames(&host, &bridge, &mut context, 4);
    assert!((content_height(name) - from_list).abs() < 0.5, "list and strip together still show the effect once");
    assert!(host.drain_logs().unwrap().is_empty());
}

/// Performance round 2026-11-24: what the mod may call does not change while it runs, so each capability is asked once
/// (before: every drawn frame asked for each of them again). The mod's own file runs against a stand-in `eqoa` that
/// counts `eqoa.capabilities.has` (the first frame is the control: it must ask).
#[test]
fn perf_frames_mod_asks_each_capability_once_and_draws_the_same() {
    let lua = mlua::Lua::new();
    lua.load(
        r#"
        ASKED, DRAWN, HANDLERS = 0, 0, {}
        local noop = function() return false end
        ImGuiStandIn = setmetatable({
            Begin = function() DRAWN = DRAWN + 1; return true end,
            Text = function() DRAWN = DRAWN + 1 end,
        }, { __index = function() return noop end })
        eqoa = {
            imgui = ImGuiStandIn,
            capabilities = { has = function() ASKED = ASKED + 1; return true end },
            events = { on = function(name, fn) HANDLERS[name] = fn end },
            map = { get = function() return { open = false } end },
            player = { get = function() return { id = 1, has_pet = false } end },
            target = { get = function() return nil end, info = function() return nil end },
            effects = { buffs = function() return {} end, pet = function() return {} end, list = function() return {} end },
            casts = { get = function() return nil end },
            group = { get = function() return nil end },
            actions = {}, log = { write = function() end },
        }
        "#,
    )
    .exec()
    .unwrap();
    lua.load(&std::fs::read_to_string(root().join("main.lua")).unwrap()).exec().unwrap();
    lua.load("HANDLERS.render({})").exec().unwrap();
    let first: i64 = lua.load("return ASKED").eval().unwrap();
    let drawn: i64 = lua.load("return DRAWN").eval().unwrap();
    lua.load("ASKED, DRAWN = 0, 0").exec().unwrap();
    for _ in 0..30 {
        lua.load("HANDLERS.render({})").exec().unwrap();
    }
    let later: i64 = lua.load("return ASKED").eval().unwrap();
    let drawn_later: i64 = lua.load("return DRAWN").eval().unwrap();
    eprintln!("PERFF capabilities.has asks: first frame {first}, next 30 frames {later}");
    assert!(first >= 2, "control: the first frame asks which calls the mod may make ({first})");
    assert_eq!(later, 0, "later frames ask nothing");
    assert_eq!(drawn_later, drawn * 30, "and draw the same windows each frame");
}

/// 2026-11-24, owner's screenshot: EQOA Frames' Casting, Effects and Target windows stayed on top of the game's full map.
/// Map up: nothing is drawn; map closed: drawn again, the same (control).
#[test]
fn hide_under_map_frames_windows_are_not_drawn_while_the_game_map_is_up() {
    fixture();
    let mut context = context();
    let host = Host::for_addon(&addon()).unwrap();
    let bridge = Bridge::install(&host).unwrap();
    host.run_addon(&addon()).unwrap();
    frames(&host, &bridge, &mut context, 3);
    let shown = frames(&host, &bridge, &mut context, 1);
    assert!(shown > 0, "control: the windows are drawn with the map closed");
    CORE.with(|c| c.borrow_mut().view.map = json!({"enabled": true, "open": true, "minimap": false, "markers_on": true, "world_id": 1, "revision": 2}));
    assert_eq!(frames(&host, &bridge, &mut context, 3), 0, "map up: nothing is drawn");
    CORE.with(|c| c.borrow_mut().view.map = json!({"enabled": true, "open": false, "minimap": true, "markers_on": true, "world_id": 1, "revision": 3}));
    assert_eq!(frames(&host, &bridge, &mut context, 2), shown, "map closed: the same windows again");
    assert!(host.drain_logs().unwrap().is_empty());
}

// ---- owner 2026-11-26: the Effects window as a strip of icons ----

/// The game's short time under an icon: seconds under a minute, then minutes, then hours.
fn short_time(seconds: f64) -> String {
    if seconds < 60.0 {
        format!("{}s", seconds.max(0.0).ceil() as i64)
    } else if seconds < 3600.0 {
        format!("{}m", (seconds / 60.0).floor() as i64)
    } else {
        format!("{}h", (seconds / 3600.0).floor() as i64)
    }
}

/// `n` effects of the player's, alternately removable, with end times from seconds to hours.
fn effects_fixture(n: usize) {
    fixture();
    crate::modhost::api::frames::sync_buffs(true, 20, move || {
        (0..n)
            .map(|i| BuffLine {
                whose: 0,
                id: 100 + i as u32,
                icon: 11 + i as u32,
                removable: i % 2 == 0,
                name: format!("Effect {i}"),
                ends_tick: Some([450, 3_000, 9_000, 60_000, 400_000, 1_600_000][i % 6] + 30_000 * (i as u64 / 6)),
                description: None,
            })
            .collect()
    });
}

fn probe_cells(host: &Host) -> Vec<(String, String, f64, f64, f64, bool, bool, String)> {
    let n: i64 = host.lua.load("return #frames_probe.cells").eval().unwrap();
    (1..=n)
        .map(|i| {
            host.lua
                .load(format!("local c = frames_probe.cells[{i}]; return c.name, c.time, c.x, c.y, c.w, c.icon, c.hovered, c.letters or ''"))
                .eval()
                .unwrap()
        })
        .collect()
}

#[test]
fn owner1126_effects_window_draws_one_icon_per_effect_with_the_short_time_wrapped_at_the_width() {
    effects_fixture(9);
    let mut context = context();
    let host = Host::for_addon(&addon()).unwrap();
    let bridge = Bridge::install(&host).unwrap();
    host.run_addon(&addon()).unwrap();
    frames(&host, &bridge, &mut context, 4);
    let cells = probe_cells(&host);
    assert_eq!(cells.len(), 9, "nine effects draw nine icons");
    // each shows the time left in the short form, read from the same API record
    for (i, c) in cells.iter().enumerate() {
        let left: f64 = host.lua.load(format!("return eqoa.effects.buffs()[{}].time_left", i + 1)).eval().unwrap();
        assert_eq!(c.1, short_time(left), "{}: {left} s", c.0);
        assert_eq!(c.0, format!("Effect {i}"));
    }
    let times: Vec<&str> = cells.iter().map(|c| c.1.as_str()).collect();
    assert!(times.iter().any(|t| t.ends_with('s')) && times.iter().any(|t| t.ends_with('m')) && times.iter().any(|t| t.ends_with('h')), "seconds, minutes and hours all appear: {times:?}");
    // no icon art in this world: a framed square with the first letters, never blank
    assert!(cells.iter().all(|c| !c.5 && c.7 == "Ef"), "{cells:?}");
    // wrapped at the window's width: more than one row, none past the right edge
    let (cols, right): (i64, f64) = host.lua.load("return frames_probe.cols, frames_probe.right").eval().unwrap();
    let mut rows: Vec<i64> = cells.iter().map(|c| c.3.round() as i64).collect();
    rows.dedup();
    assert!(cols < 9 && rows.len() > 1, "9 icons wrap to {} rows at {cols} a row", rows.len());
    assert!(cells.iter().all(|c| c.2 + c.4 <= right + 0.5), "no icon runs past the window's right edge ({right})");
    // control: three effects fit one row (the wrap is the width's doing)
    crate::modhost::api::frames::sync_buffs(true, 21, || {
        (0..3).map(|i| BuffLine { whose: 0, id: 1 + i, icon: 11, removable: false, name: format!("E{i}"), ends_tick: Some(900), description: None }).collect()
    });
    frames(&host, &bridge, &mut context, 3);
    let few = probe_cells(&host);
    let mut rows: Vec<i64> = few.iter().map(|c| c.3.round() as i64).collect();
    rows.dedup();
    assert_eq!((few.len(), rows.len()), (3, 1), "control: three icons share a row");
    assert!(host.drain_logs().unwrap().is_empty());
}

#[test]
fn owner1126_effects_icons_name_the_effect_on_hover_and_only_a_removable_one_comes_off_on_a_click() {
    effects_fixture(4);
    let mut context = context();
    let host = Host::for_addon(&addon()).unwrap();
    let bridge = Bridge::install(&host).unwrap();
    host.run_addon(&addon()).unwrap();
    frames(&host, &bridge, &mut context, 4);
    let centre = |host: &Host, i: usize| {
        let c = &probe_cells(host)[i];
        [(c.2 + c.4 / 2.0) as f32, (c.3 + c.4 / 2.0) as f32]
    };
    // the pointer on the second icon: it is the one hovered, a tip is up, and the tip is that effect's
    let at = centre(&host, 1);
    assert!(tip_at(&host, &bridge, &mut context, at), "a hover card on the icon");
    let hovered: Vec<String> = probe_cells(&host).iter().filter(|c| c.6).map(|c| c.0.clone()).collect();
    assert_eq!(hovered, vec!["Effect 1".to_string()], "the card names the icon under the pointer");
    assert!(!tip_at(&host, &bridge, &mut context, [900.0, 700.0]), "the card goes with the pointer");
    // a click on the non-removable one queues nothing (control); on the removable one it queues the take-off
    click_at(&host, &bridge, &mut context, centre(&host, 1));
    assert!(!action_broker::queued_kinds_for_test().contains(&"remove_effect"), "control: Effect 1 cannot be taken off");
    click_at(&host, &bridge, &mut context, centre(&host, 0));
    assert!(action_broker::queued_kinds_for_test().contains(&"remove_effect"), "Effect 0 is removable: the click takes it off");
    assert!(host.drain_logs().unwrap().is_empty());
}
