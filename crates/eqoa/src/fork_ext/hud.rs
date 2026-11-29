// Code in this file published in EQOA Enhanced 0.4.5 or earlier is MIT (see NOTICE). LoopRook's additions first published in 0.4.6 or later are under the GNU Affero General Public License v3 or later (see LICENSE); upstream and third-party code stays under its own license.
// Upstream portions up to 1e23e80 remain MIT (NOTICE).
//! HUD-number adapter; stock HUD layout remains in the parent.
use super::{HudState, UiRaster};
use render::ui::Vertical;
#[cfg(test)]
use render::ui::Anchor;
#[cfg(test)]
use vi::ui::{Raster, Vui};

/// A mod holds the game's own Stat Window (F4, `/stats`): it is not drawn, takes no click, and F4 does nothing.
/// The player's "Use the game's windows" switch gives the game's window back whatever a mod holds.
pub(crate) fn stat_window_visible() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        crate::fork_ext::addons::window_takeover::use_game_windows()
            || !crate::fork_ext::addons::visibility::effective_visibility().stat_window
    }
    #[cfg(target_arch = "wasm32")]
    {
        true
    }
}

/// What the player asked of the Stat Window with its key, `/stats` or `/stats on|off`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum StatAsk {
    Toggle,
    Show,
    Hide,
}

/// The key or `/stats` alone: the window turned (`Play::toggle_stat_window`).
pub(crate) fn stat_window_toggle_held() -> bool {
    stat_window_held(StatAsk::Toggle)
}

/// `/stats on` or `/stats off`, and a click on the window's X (`Play::set_stat_window`).
pub(crate) fn stat_window_set_held(on: bool) -> bool {
    stat_window_held(if on { StatAsk::Show } else { StatAsk::Hide })
}

/// The player asked for the Stat Window (F4 or the key it is rebound to, `/stats`): while a mod holds the window back
/// (`stat_window_visible` is false) the game does nothing, and the ask goes to the mod that holds it as
/// `hud.piece_requested` (`piece = "stat_window"`), which is how a mod that replaces the window answers the game's own
/// key. True when a mod holds it (the caller stops); false leaves the game's window as it always was.
fn stat_window_held(ask: StatAsk) -> bool {
    if stat_window_visible() {
        return false;
    }
    #[cfg(not(target_arch = "wasm32"))]
    crate::fork_ext::addons::window_sessions::queue_event(
        "hud.piece_requested",
        serde_json::json!({
            "piece": "stat_window",
            "action": match ask {
                StatAsk::Toggle => "toggle",
                StatAsk::Show => "show",
                StatAsk::Hide => "hide",
            },
        }),
    );
    #[cfg(target_arch = "wasm32")]
    let _ = ask;
    true
}


/// The group's compass patches the last HUD frame was given (`Hud::draw_patch` asks `compass_visible` first), for
/// the tests of the places they are filled from.
#[cfg(test)]
thread_local! {
    pub(crate) static PATCHES_DRAWN: std::cell::RefCell<Option<Vec<(u32, Option<[f32; 3]>)>>> = const { std::cell::RefCell::new(None) };
}

/// Whether chat-history mode (33) keeps the stock HUD carousel on screen.
/// Stock hides it; the fork keeps it while R2 (or the keyboard's C) reads the
/// history, whether or not an addon owns the chat window. The native history
/// box sits below the bar's menus, so they do not overlap.
pub(crate) fn chat_history_keeps_ability_bar(mode: i32) -> bool {
    mode == 33
}

/// Whether chat-history mode (33) keeps the HUD's right side (minimap, quest
/// tracker, Stats Box) on screen. Stock hides it; the fork keeps it with the
/// stock chat and with an addon-claimed chat alike.
pub(crate) fn chat_history_keeps_right_hud(mode: i32) -> bool {
    mode == 33
}

/// Whether the stock HUD carousel draws in this mode. `stock_modes` is the
/// stock mode list; chat-history mode 33 is added regardless of who owns the
/// chat window.
pub(crate) fn ability_bar_shown(stock_modes: bool, mode: i32) -> bool {
    stock_modes || chat_history_keeps_ability_bar(mode)
}

/// Taps a chat-history key for addons before the stock window consumes it.
pub(crate) fn chat_history_key(key: i32, down: bool) {
    crate::fork_ext::chat_history::key(key, down);
}

#[cfg_attr(not(test), allow(dead_code))]
#[derive(Debug)]
struct Readout {
    text: String,
    center: [i32; 2],
    scale: f32,
    color: [f32; 4],
    vertical: Vertical,
}
#[cfg_attr(not(test), allow(dead_code))]
fn readouts(s: &HudState, need: u32, flags: [bool; 3]) -> Vec<Readout> {
    let [target_hp_percent, xp_details, hud_numbers] = flags;
    let mut out = Vec::with_capacity(4);
    if hud_numbers {
        if crate::hideui::shows(crate::hideui::Part::Health) {
            let pct = ((s.self_hp as f32 / 255.0) * 100.0).round() as i32;
            out.push(Readout {
                text: format!("{pct}%"),
                center: [99, 35],
                scale: 0.6,
                color: [1.0; 4],
                vertical: Vertical::Top,
            });
        }
        if crate::hideui::shows(crate::hideui::Part::Power) && s.max_power > 0 {
            out.push(Readout {
                text: format!("{}/{}", s.power, s.max_power),
                center: [99, 45],
                scale: 0.6,
                color: [0.4, 0.7, 1.0, 1.0],
                vertical: Vertical::Top,
            });
        }
    }
    if xp_details && need > 0 && crate::hideui::shows(crate::hideui::Part::Exp) {
        let pct = (s.exp as f32 / need as f32 * 100.0).clamp(0.0, 100.0);
        out.push(Readout {
            text: format!("{}/{} ({:.1}%)", s.exp, need, pct),
            center: [99, 55],
            scale: 0.6,
            color: [1.0, 0.85, 0.35, 1.0],
            vertical: Vertical::Top,
        });
    }
    if target_hp_percent && s.target_name.is_some() && crate::hideui::shows(crate::hideui::Part::Target) {
        let pct = ((s.target_hp as f32 / 255.0) * 100.0).round() as i32;
        let color = if pct > 50 {
            [0.4, 1.0, 0.4, 1.0]
        } else if pct > 20 {
            [1.0, 0.9, 0.3, 1.0]
        } else {
            [1.0, 0.3, 0.3, 1.0]
        };
        out.push(Readout {
            text: format!("{pct}%"),
            center: [super::TARGET_AT[0] + 40, super::TARGET_AT[1] + 49],
            scale: 0.65,
            color,
            vertical: Vertical::Bottom,
        });
    }
    out
}

pub(crate) fn draw(vui: &crate::ui::Vui, ui: &mut UiRaster<'_>, _s: &HudState, target_alpha: f32) {
    // the group's patches this frame was given, for the tests of where they are filled from
    #[cfg(test)]
    PATCHES_DRAWN.with(|p| *p.borrow_mut() = Some(_s.patches.iter().map(|m| (m.id, m.pos)).collect()));
    #[cfg(not(target_arch = "wasm32"))]
    {
        crate::fork_ext::addons::hud_layer::draw_with_target_alpha(vui, ui, target_alpha);
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (vui, ui, target_alpha);
    }
}

/// What the HUD asked of the fork's visibility before it asked `hideui`, for the tests that still ask it
/// that way: each answers from the parts held back now.
#[cfg(test)]
mod asked {
    use super::super::{HudState, Pick};
    use crate::hideui::{Part, shows};
    use vi::ui::{Raster, Vui};

    macro_rules! visible {
        ($($name:ident: $part:expr),* $(,)?) => {$(
            #[allow(dead_code)]
            pub(crate) fn $name(_s: &HudState) -> bool { shows($part) }
        )*};
    }
    visible! {
        health_visible: Part::Health, power_bar_visible: Part::Power, main_exp_bar_visible: Part::Exp,
        secondary_exp_bar_visible: Part::ExpSecond, target_visible: Part::Target, group_visible: Part::Group,
        pet_visible: Part::Pet, group_compass_marks_visible: Part::GroupMarks, compass_visible: Part::Compass,
    }
    macro_rules! hidden {
        ($($name:ident: $part:expr),* $(,)?) => {$(
            #[allow(dead_code)]
            pub(crate) fn $name() -> bool { !shows($part) }
        )*};
    }
    hidden! { plates_hidden: Part::Plates, damage_hidden: Part::Damage, rings_hidden: Part::Rings, raid_hidden: Part::Raid, meter_hidden: Part::Meter }
    pub(crate) fn exp_bar_visible(_s: &HudState) -> bool { shows(Part::Exp) && shows(Part::ExpSecond) }
    pub(crate) fn chat_window_visible() -> bool { shows(Part::Chat) }
    pub(crate) fn ability_bar_visible() -> bool { shows(Part::AbilityBar) }
    pub(crate) fn utility_bar_visible() -> bool { shows(Part::UtilityBars) }
    pub(crate) fn active_effects_visible() -> bool { shows(Part::Effects) }
    pub(crate) fn skip_pick(what: Pick) -> bool { !super::super::pick_shows(what) }
    pub(crate) fn hud_menu_visible(menus: &crate::hudmenu::HudMenus) -> bool { menus.shown() }
    pub(crate) fn utility_point(menus: &mut crate::hudmenu::HudMenus, at: [f32; 2]) -> Option<crate::hudmenu::Key> {
        if shows(Part::UtilityBars) { menus.point_utility(at) } else { None }
    }
    pub(crate) fn draw_hud_menus(menus: &mut crate::hudmenu::HudMenus, vui: &Vui, r: &mut dyn Raster, now: i64, name: &dyn Fn(u32, i64) -> Vec<u16>) {
        if menus.shown() { menus.draw(vui, r, now, name); }
    }
    pub(crate) fn draw_active_effects(vui: &Vui, r: &mut dyn Raster, fx: &net::dump::Effects) {
        if shows(Part::Effects) { crate::influence::draw(vui, r, fx); }
    }
    pub(crate) fn draw_chat_window(wnd: &mut crate::chat::WndChat, vui: &Vui, r: &mut dyn crate::ui::Layout, now: u32, dt: f32) {
        crate::fork_ext::chat_history::tick(dt);
        if !shows(Part::Chat) {
            wnd.mode = 0;
            wnd.set_scroll(0);
        }
        if shows(Part::Chat) { wnd.draw(vui, r, now, dt); } else { wnd.draw(vui, &mut crate::chat::Unseen, now, dt); }
    }
}
#[cfg(test)]
pub(crate) use asked::*;

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{Hud, HudState, MemberState, PatchMember, PetState};
    use crate::fork_ext::addons::claims::InstanceToken;
    use crate::fork_ext::addons::visibility::HudClaimsRegistry;

    fn set_claims(elements: &[&str]) {
        let mut reg = HudClaimsRegistry::new();
        let token = InstanceToken::next().unwrap();
        for el in elements {
            reg.disable(el, token, "test");
        }
        crate::fork_ext::addons::visibility::publish_claims(&reg);
    }

    fn clear_claims() {
        crate::fork_ext::addons::visibility::publish_claims(&HudClaimsRegistry::new());
    }

    #[derive(Default)]
    struct BlitRecorder {
        blits: Vec<(u32, [i32; 2])>,
        centered: Vec<(String, [i32; 2])>,
    }

    impl crate::ui::Layout for BlitRecorder {}
    impl Raster for BlitRecorder {
        fn blit(&mut self, id: u32, _flags: u32, at: [i32; 2], _a: [i32; 2], _b: [i32; 2], _mode: i32, _alpha: f32) {
            self.blits.push((id, at));
        }
        fn stretch_blit(&mut self, id: u32, _flags: u32, at: [i32; 2], _size: [i32; 2], _a: [i32; 2], _b: [i32; 2], _mode: i32, _alpha: f32) {
            self.blits.push((id, at));
        }
        fn fill_fan(&mut self, _color: [f32; 4], _corners: [[i32; 2]; 4]) {}
        fn blit_full(&mut self, id: u32, _flags: u32, at: [i32; 2], _mode: i32, _alpha: f32) {
            self.blits.push((id, at));
        }
        fn draw_string(&mut self, at: [i32; 2], _color: [f32; 4], s: &[u16]) {
            self.centered.push((String::from_utf16_lossy(s), at));
        }
        fn draw_centered_string(&mut self, at: [i32; 2], _color: [f32; 4], s: &[u16], _mode: u32) {
            self.centered.push((String::from_utf16_lossy(s), at));
        }
        fn string_width(&self, _s: &[u16]) -> i32 { 0 }
        fn point_size(&self) -> i32 { 12 }
        fn viewport(&self) -> [i32; 4] { [0, 0, 639, 447] }
        fn set_viewport(&mut self, _v: [i32; 4]) {}
    }

    fn test_vui() -> Vui {
        let atlas = (0..252)
            .map(|_| vi::ui::UiTexEntry {
                uv1: [16, 16],
                ..Default::default()
            })
            .collect();
        Vui::new(Default::default(), Default::default(), atlas)
    }

    /// A layer on the machine's GPU (any backend) with device and queue so
    /// tests can upload placeholder surfaces; None without an adapter.
    fn layer_with_device() -> Option<(render::ui::Ui, render::wgpu::Device, render::wgpu::Queue)> {
        let instance = render::wgpu::Instance::new(render::wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let adapter = pollster::block_on(instance.request_adapter(&render::wgpu::RequestAdapterOptions::default())).ok()?;
        let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).ok()?;
        let ui = render::ui::Ui::new(&device, render::TARGET_FORMAT, render::DEPTH_FORMAT);
        Some((ui, device, queue))
    }

    fn test_assets(ui: &mut render::ui::Ui, device: &render::wgpu::Device, queue: &render::wgpu::Queue) -> crate::ui::UiAssets {
        let mut assets = crate::ui::UiAssets::default();
        let tex_null = ui.add_texture(device, queue, 1, 1, &[255; 4]);
        let tex_sheet1 = ui.add_texture(device, queue, 1, 1, &[255; 4]);
        let tex_patch = ui.add_texture(device, queue, 1, 1, &[255; 4]);
        // Empty atlas rows resolve to "(null)" through Vui::entry_id.
        assets.surfaces.insert(vi::ui::icon_id("(null)"), tex_null);
        assets.surfaces.insert(vi::ui::icon_id(""), tex_null);
        assets.surfaces.insert(vi::ui::icon_id("sheet1"), tex_sheet1);
        assets.surfaces.insert(vi::ui::icon_id("Patch_Art"), tex_patch);
        assets
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn forge_visibility_queries_mirror_claims() {
        clear_claims();
        assert!(compass_visible(&HudState::default()));
        assert!(group_compass_marks_visible(&HudState::default()));
        assert!(target_visible(&HudState::default()));
        assert!(group_visible(&HudState::default()));
        assert!(pet_visible(&HudState::default()));
        assert!(power_bar_visible(&HudState::default()));
        assert!(exp_bar_visible(&HudState::default()));
        assert!(chat_window_visible());
        assert!(ability_bar_visible());
        assert!(active_effects_visible());

        set_claims(&[
            "compass_face",
            "compass_back",
            "group_compass_marks",
            "target_nameplate",
            "group_member_panel",
            "pet_panel",
            "power_bar",
            "main_exp_bar",
            "secondary_exp_bar",
            "chat_window",
            "hotbar_draw_compact",
            "hotbar_draw_expanded",
            "active_effects",
        ]);
        assert!(!compass_visible(&HudState::default()));
        assert!(!group_compass_marks_visible(&HudState::default()));
        assert!(!target_visible(&HudState::default()));
        assert!(!group_visible(&HudState::default()));
        assert!(!pet_visible(&HudState::default()));
        assert!(!power_bar_visible(&HudState::default()));
        assert!(!exp_bar_visible(&HudState::default()));
        assert!(!chat_window_visible());
        assert!(!ability_bar_visible());
        assert!(!active_effects_visible());

        clear_claims();
        assert!(compass_visible(&HudState::default()));
        assert!(chat_window_visible());
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn forge_active_effects_wrapper_draws_only_while_unclaimed() {
        let vui = test_vui();
        let mut fx = net::dump::Effects::default();
        fx.count = 1;
        fx.icon[0] = 123;

        clear_claims();
        let mut r = BlitRecorder::default();
        draw_active_effects(&vui, &mut r, &fx);
        let shown = r.blits.len();
        assert!(shown > 0, "active effects bar draws when unclaimed");

        set_claims(&["active_effects"]);
        let mut r = BlitRecorder::default();
        draw_active_effects(&vui, &mut r, &fx);
        assert_eq!(r.blits.len(), 0, "active effects bar does not draw when claimed");

        clear_claims();
        let mut r = BlitRecorder::default();
        draw_active_effects(&vui, &mut r, &fx);
        assert_eq!(r.blits.len(), shown, "releasing the claim restores drawing");
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn forge_chat_window_wrapper_draws_only_while_unclaimed() {
        let vui = test_vui();
        let mut wnd = crate::chat::WndChat::new();
        wnd.mode = 1;
        for i in 0..6 {
            wnd.text.add_text(&crate::ui::wide(&format!("hello {i}")), [1.0; 4], 0, |_| 0);
        }

        clear_claims();
        let mut r = BlitRecorder::default();
        draw_chat_window(&mut wnd, &vui, &mut r, 0, 0.0);
        let shown = r.blits.len() + r.centered.len();
        assert!(shown > 0, "chat window draws when unclaimed");

        set_claims(&["chat_window"]);
        let mut hidden_wnd = crate::chat::WndChat::new();
        for i in 0..6 {
            hidden_wnd.text.add_text(&crate::ui::wide(&format!("line {i}")), [1.0; 4], 0, |_| 0);
        }
        assert_eq!(hidden_wnd.text.line(0).unwrap().kind, 1);
        let mut r = BlitRecorder::default();
        // Step at t=1000ms with dt=0.5s: window opens and animates height while hidden
        draw_chat_window(&mut hidden_wnd, &vui, &mut r, 1000, 0.5);
        assert_eq!(r.blits.len() + r.centered.len(), 0, "chat window does not draw when claimed");
        assert!(hidden_wnd.contains([422.0, 440.0]), "open/close state still advances while hidden");
        // Hold R2 scroll-up key (19) and step 0.5s while hidden. Upstream's `set_scroll(0)` (the wrapper's, every hidden
        // frame) now lets go of the held key, so the hidden stock box makes no scroll cue of its own (it used to
        // repeat the cue behind the player's back); the mods' history repeat runs on its own clock and still advances.
        hidden_wnd.set_scroll(1);
        hidden_wnd.key_down(19);
        hidden_wnd.cues.clear();
        crate::fork_ext::chat_history::reset();
        chat_history_key(19, true);
        draw_chat_window(&mut hidden_wnd, &vui, &mut r, 25_000, 0.5);
        assert_eq!(r.blits.len() + r.centered.len(), 0, "still no draw calls while hidden");
        assert_eq!(hidden_wnd.text.line(0).unwrap().kind, 0, "text.age still advances while hidden");
        assert!(hidden_wnd.cues.is_empty(), "the hidden stock box makes no scroll cue: its held key was let go");
        assert!(crate::fork_ext::chat_history::total() >= 2, "the mods' history repeat still advances while hidden");
        crate::fork_ext::chat_history::reset();

        clear_claims();
        let mut r = BlitRecorder::default();
        draw_chat_window(&mut wnd, &vui, &mut r, 0, 0.0);
        assert_eq!(r.blits.len() + r.centered.len(), shown, "releasing the claim restores drawing");
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn forge_hud_menus_wrapper_draws_only_ability_bars_while_unclaimed() {
        use crate::hudmenu::HudMenus;
        let vui = test_vui();
        let mut menus = HudMenus::default();
        menus.build(&Default::default(), &Default::default(), &Default::default(), Default::default());
        // Menu 0 is the first ability bar.
        menus.sel = 0;

        clear_claims();
        let mut r = BlitRecorder::default();
        draw_hud_menus(&mut menus, &vui, &mut r, 0, &|_, _| Vec::new());
        let shown = r.blits.len();
        assert!(shown > 0, "ability bar menu draws when unclaimed");

        set_claims(&["hotbar_draw_compact", "hotbar_draw_expanded"]);
        let mut r = BlitRecorder::default();
        draw_hud_menus(&mut menus, &vui, &mut r, 0, &|_, _| Vec::new());
        assert_eq!(r.blits.len(), 0, "ability bar menu does not draw when claimed");

        // Items menu (2) and weapon sets (3) must NOT draw while ability bars are claimed.
        menus.sel = 2;
        let mut r = BlitRecorder::default();
        draw_hud_menus(&mut menus, &vui, &mut r, 0, &|_, _| Vec::new());
        assert_eq!(r.blits.len(), 0, "items menu does not draw while ability bars are claimed");

        menus.sel = 3;
        let mut r = BlitRecorder::default();
        draw_hud_menus(&mut menus, &vui, &mut r, 0, &|_, _| Vec::new());
        assert_eq!(r.blits.len(), 0, "weapon sets menu does not draw while ability bars are claimed");

        clear_claims();
        menus.sel = 0;
        let mut r = BlitRecorder::default();
        draw_hud_menus(&mut menus, &vui, &mut r, 0, &|_, _| Vec::new());
        assert_eq!(r.blits.len(), shown, "releasing the claim restores drawing");
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn forge_health_visibility_suppresses_only_health_gauge_and_percent_label() {
        clear_claims();
        let state = HudState {
            self_hp: 128,
            power: 4,
            max_power: 10,
            exp: 20,
            target_name: Some("Target".into()),
            target_hp: 128,
            ..Default::default()
        };
        let shown = readouts(&state, 100, [true, true, true]);
        assert!(health_visible(&state));
        assert_eq!(shown.len(), 4);
        crate::hideui::hold(crate::hideui::Parts::NONE.with(crate::hideui::Part::Health));
        assert!(
            !health_visible(&state),
            "native health gauge uses this same predicate"
        );
        let hidden = readouts(&state, 100, [true, true, true]);
        assert_eq!(hidden.len(), 3);
        assert_eq!(
            hidden
                .iter()
                .map(|r| (&r.text, r.center))
                .collect::<Vec<_>>(),
            shown[1..]
                .iter()
                .map(|r| (&r.text, r.center))
                .collect::<Vec<_>>(),
            "power, XP and target labels unchanged"
        );
        crate::hideui::hold(crate::hideui::Parts::NONE);
        assert_eq!(readouts(&state, 100, [true, true, true]).len(), 4);

        set_claims(&["power_bar"]);
        let no_power = readouts(&state, 100, [true, true, true]);
        assert_eq!(
            no_power.iter().map(|r| r.text.as_str()).collect::<Vec<_>>(),
            ["50%", "20/100 (20.0%)", "50%"]
        );

        set_claims(&["secondary_exp_bar"]);
        assert_eq!(
            readouts(&state, 100, [true, true, true]).len(),
            4,
            "secondary exp claim leaves main XP readout visible"
        );

        set_claims(&["main_exp_bar"]);
        let no_xp = readouts(&state, 100, [true, true, true]);
        assert_eq!(
            no_xp.iter().map(|r| r.text.as_str()).collect::<Vec<_>>(),
            ["50%", "4/10", "50%"]
        );

        set_claims(&["target_nameplate"]);
        let no_target = readouts(&state, 100, [true, true, true]);
        assert_eq!(
            no_target.iter().map(|r| r.text.as_str()).collect::<Vec<_>>(),
            ["50%", "4/10", "20/100 (20.0%)"]
        );

        clear_claims();
        assert_eq!(readouts(&state, 100, [true, true, true]).len(), 4);
    }
    #[test]
    fn number_readouts_keep_text_positions_and_independent_switches() {
        let s = HudState {
            self_hp: 128,
            power: 123,
            max_power: 456,
            exp: 50,
            target_name: Some("Rat".into()),
            target_hp: 128,
            ..Default::default()
        };
        let all = readouts(&s, 100, [true; 3]);
        assert_eq!(
            all.iter().map(|r| r.text.as_str()).collect::<Vec<_>>(),
            ["50%", "123/456", "50/100 (50.0%)", "50%"]
        );
        assert_eq!(all[0].center, [99, 35]);
        assert_eq!(
            all[3].center,
            [
                super::super::TARGET_AT[0] + 40,
                super::super::TARGET_AT[1] + 49
            ]
        );
        assert_eq!(all[3].color, [1.0, 0.9, 0.3, 1.0]);
        assert_eq!(all[3].scale, 0.65);
        assert!(
            readouts(&s, 100, [false; 3]).is_empty(),
            "disabled preferences draw no labels"
        );
        let no_values = HudState {
            max_power: 0,
            target_name: None,
            ..s.clone()
        };
        assert_eq!(
            readouts(&no_values, 0, [true; 3]).len(),
            1,
            "unknown power/xp/target has no invented value"
        );
        let target_only = readouts(&s, 100, [true, false, false]);
        assert_eq!(target_only.len(), 1);
        assert_eq!(target_only[0].text, "50%");
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn forge_hud_compass_hides_at_draw_site_on_widescreen() {
        let _gpu = crate::GPU_TEST.lock().unwrap_or_else(|e| e.into_inner());
        let Some((mut ui, device, queue)) = layer_with_device() else {
            eprintln!("SKIP: no graphics adapter");
            return;
        };
        let assets = test_assets(&mut ui, &device, &queue);
        let vui = test_vui();
        let size = (1280, 720);
        let side = render::ui::side(size);
        let sheet1 = assets.surface(vi::ui::icon_id("sheet1")).unwrap();
        let patch_art = assets.surface(vi::ui::icon_id("Patch_Art")).unwrap();

        let state = HudState {
            has_self: true,
            heading: 0.0,
            camera: [0.0, 0.0, 0.0],
            waypoint: Some([0.0, -100.0]),
            patches: vec![crate::hud::PatchMember {
                id: 2,
                index: 1,
                pos: Some([10.0, 0.0, 20.0]),
            }],
            ..Default::default()
        };

        let is_compass_quad = |q: &render::ui::Quad| -> bool {
            q.tex == sheet1
                || q.tex == patch_art
                || q.color == crate::map::WAYPOINT
                || (q.pos[0][0] <= 65.0 - side && q.pos[0][1] <= 85.0)
        };

        clear_claims();
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &state);
        let unclaimed_quads = ui.quads.len();
        let compass_quads = ui.quads.iter().filter(|q| is_compass_quad(q)).count();
        assert!(compass_quads >= 4, "all compass quads (ring/needle, face, patch, dot) draw when unclaimed: got {compass_quads}");
        assert!(ui.quads.iter().any(|q| q.tex == sheet1), "compass face quad present");
        assert!(ui.quads.iter().any(|q| q.color == crate::map::WAYPOINT), "pink waypoint dot present");
        assert!(ui.quads.iter().any(|q| q.pos[0][0] <= 65.0 - side && q.pos[0][1] <= 85.0), "compass ring/needle quad present");

        set_claims(&["compass_face", "compass_back"]);
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &state);
        let claimed_compass_quads = ui.quads.iter().filter(|q| is_compass_quad(q)).count();
        assert_eq!(claimed_compass_quads, 0, "NO compass quads (ring, needle, dot included) remain when claimed, got {claimed_compass_quads}");
        assert!(!ui.quads.iter().any(|q| q.tex == sheet1), "no compass face quad when claimed");
        assert!(!ui.quads.iter().any(|q| q.tex == patch_art), "no compass patch or dot quads when claimed");
        assert!(!ui.quads.iter().any(|q| q.color == crate::map::WAYPOINT), "no pink dot quad when claimed");
        assert!(!ui.quads.iter().any(|q| q.pos[0][0] <= 65.0 - side && q.pos[0][1] <= 85.0), "no compass ring or needle quad when claimed");

        clear_claims();
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &state);
        assert_eq!(ui.quads.len(), unclaimed_quads, "releasing the claims restores all drawing");
        let restored_compass_quads = ui.quads.iter().filter(|q| is_compass_quad(q)).count();
        assert_eq!(restored_compass_quads, compass_quads, "all compass quads return when released");
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn forge_hud_power_bar_hides_at_draw_site() {
        let _gpu = crate::GPU_TEST.lock().unwrap_or_else(|e| e.into_inner());
        let Some((mut ui, device, queue)) = layer_with_device() else {
            eprintln!("SKIP: no graphics adapter");
            return;
        };
        let assets = test_assets(&mut ui, &device, &queue);
        let vui = test_vui();
        let size = (1280, 720);
        let with_power = HudState { power: 5, max_power: 10, ..Default::default() };

        set_claims(&["power_bar"]);
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &with_power);
        let baseline = ui.quads.len();

        clear_claims();
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &with_power);
        let unclaimed = ui.quads.len();
        assert!(unclaimed > baseline, "power bar draws when unclaimed");

        set_claims(&["power_bar"]);
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &with_power);
        assert_eq!(ui.quads.len(), baseline, "power bar does not draw when claimed");

        clear_claims();
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &with_power);
        assert_eq!(ui.quads.len(), unclaimed, "releasing the claim restores drawing");
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn forge_hud_exp_bars_hides_at_draw_site() {
        let _gpu = crate::GPU_TEST.lock().unwrap_or_else(|e| e.into_inner());
        let Some((mut ui, device, queue)) = layer_with_device() else {
            eprintln!("SKIP: no graphics adapter");
            return;
        };
        let assets = test_assets(&mut ui, &device, &queue);
        let vui = test_vui();
        let size = (1280, 720);
        let with_exp = HudState { level: 1, exp: 50, max_power: 0, ..Default::default() };

        set_claims(&["main_exp_bar", "secondary_exp_bar"]);
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &with_exp);
        let baseline = ui.quads.len();

        clear_claims();
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &with_exp);
        let unclaimed = ui.quads.len();
        assert!(unclaimed > baseline, "exp bars draw when unclaimed");

        set_claims(&["main_exp_bar"]);
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &with_exp);
        let main_hidden = ui.quads.len();
        assert!(
            main_hidden > baseline && main_hidden < unclaimed,
            "claiming main_exp_bar hides only the main exp bar"
        );

        set_claims(&["secondary_exp_bar"]);
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &with_exp);
        let secondary_hidden = ui.quads.len();
        assert!(
            secondary_hidden > baseline && secondary_hidden < unclaimed,
            "claiming secondary_exp_bar hides only the secondary exp bar"
        );

        set_claims(&["main_exp_bar", "secondary_exp_bar"]);
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &with_exp);
        assert_eq!(ui.quads.len(), baseline, "exp bars do not draw when claimed");

        clear_claims();
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &with_exp);
        assert_eq!(ui.quads.len(), unclaimed, "releasing the claim restores drawing");
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn forge_hud_group_panel_hides_at_draw_site() {
        let _gpu = crate::GPU_TEST.lock().unwrap_or_else(|e| e.into_inner());
        let Some((mut ui, device, queue)) = layer_with_device() else {
            eprintln!("SKIP: no graphics adapter");
            return;
        };
        let assets = test_assets(&mut ui, &device, &queue);
        let vui = test_vui();
        let size = (1280, 720);

        clear_claims();
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &HudState { group_count: 1, ..Default::default() });
        let baseline = ui.quads.len();

        let with_group = HudState {
            group_count: 2,
            group: vec![MemberState { id: 2, name: "Ally".into(), is_target: false, hp: Some((128, false, false)), power: None, marks: 0, effects: Vec::new() }],
            ..Default::default()
        };
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &with_group);
        let unclaimed = ui.quads.len();
        assert!(unclaimed > baseline, "group panel draws when unclaimed");

        set_claims(&["group_member_panel"]);
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &with_group);
        assert_eq!(ui.quads.len(), baseline, "group panel and member power gauge do not draw when claimed");

        clear_claims();
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &with_group);
        assert_eq!(ui.quads.len(), unclaimed, "releasing the claim restores drawing");
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn forge_hud_pet_panel_hides_at_draw_site() {
        let _gpu = crate::GPU_TEST.lock().unwrap_or_else(|e| e.into_inner());
        let Some((mut ui, device, queue)) = layer_with_device() else {
            eprintln!("SKIP: no graphics adapter");
            return;
        };
        let assets = test_assets(&mut ui, &device, &queue);
        let vui = test_vui();
        let size = (1280, 720);

        clear_claims();
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &HudState { group_count: 1, ..Default::default() });
        let baseline = ui.quads.len();

        let with_pet = HudState {
            group_count: 1,
            pet: Some(PetState { name: "Bub".into(), is_target: false, creature: None, power: None, effects: Vec::new() }),
            ..Default::default()
        };
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &with_pet);
        let unclaimed = ui.quads.len();
        assert!(unclaimed > baseline, "pet panel draws when unclaimed");

        set_claims(&["pet_panel"]);
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &with_pet);
        assert_eq!(ui.quads.len(), baseline, "pet panel does not draw when claimed");

        clear_claims();
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &with_pet);
        assert_eq!(ui.quads.len(), unclaimed, "releasing the claim restores drawing");
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn forge_hud_target_nameplate_hides_at_draw_site() {
        let _gpu = crate::GPU_TEST.lock().unwrap_or_else(|e| e.into_inner());
        let Some((mut ui, device, queue)) = layer_with_device() else {
            eprintln!("SKIP: no graphics adapter");
            return;
        };
        let assets = test_assets(&mut ui, &device, &queue);
        let vui = test_vui();
        let size = (1280, 720);
        let without_target = HudState::default();
        let with_target = HudState {
            target_name: Some("Casil".into()),
            target_hp: 128,
            target_info: Some(0),
            ..Default::default()
        };

        set_claims(&["target_nameplate"]);
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &without_target);
        let baseline = ui.quads.len();

        clear_claims();
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &with_target);
        let unclaimed = ui.quads.len();
        assert!(unclaimed > baseline, "target nameplate draws when unclaimed");

        set_claims(&["target_nameplate"]);
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &with_target);
        let claimed = ui.quads.len();
        assert_eq!(claimed, baseline, "target nameplate, target of target, and target gauges do not draw when claimed");

        clear_claims();
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &with_target);
        assert_eq!(ui.quads.len(), unclaimed, "releasing the claim restores drawing");
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn forge_hud_group_compass_marks_hides_at_draw_site() {
        let _gpu = crate::GPU_TEST.lock().unwrap_or_else(|e| e.into_inner());
        let Some((mut ui, device, queue)) = layer_with_device() else {
            eprintln!("SKIP: no graphics adapter");
            return;
        };
        let assets = test_assets(&mut ui, &device, &queue);
        let vui = test_vui();
        let size = (1280, 720);

        clear_claims();
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &HudState { has_self: true, heading: 0.0, ..Default::default() });
        let baseline = ui.quads.len();

        let with_marks = HudState {
            has_self: true,
            heading: 0.0,
            camera: [0.0, 0.0, 0.0],
            patches: vec![PatchMember { index: 1, id: 2, pos: Some([0.0, 0.0, 100.0]) }],
            ..Default::default()
        };
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &with_marks);
        let unclaimed = ui.quads.len();
        assert!(unclaimed > baseline, "group compass marks draw when unclaimed");

        set_claims(&["group_compass_marks"]);
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &with_marks);
        assert_eq!(ui.quads.len(), baseline, "group compass marks do not draw when claimed");

        clear_claims();
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &with_marks);
        assert_eq!(ui.quads.len(), unclaimed, "releasing the claim restores drawing");
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn forge_hud_default_no_addon_quad_count_1280x720() {
        let _gpu = crate::GPU_TEST.lock().unwrap_or_else(|e| e.into_inner());
        let Some((mut ui, device, queue)) = layer_with_device() else {
            eprintln!("SKIP: no graphics adapter");
            return;
        };
        let assets = test_assets(&mut ui, &device, &queue);
        let vui = test_vui();
        let size = (1280, 720);

        crate::fork_ext::addons::visibility::publish(false);
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &HudState::default());
        let default_quads = ui.quads.len();
        // The fontless fixture gives the report bar width 28 with two 16px
        // caps: upstream raster culling correctly drops its -4px middle.
        // Disabling that cull restores the historical 17/41 counts.
        let expected_quads = if crate::report_policy::enabled() { 16 } else { 14 };
        assert_eq!(default_quads, expected_quads, "stock default HUD quad count at 1280x720 with no addon");

        let full_state = HudState {
            has_self: true,
            self_hp: 200,
            power: 80,
            max_power: 100,
            level: 10,
            exp: 500,
            heading: 0.5,
            chat_open: true,
            group_count: 2,
            group: vec![MemberState { id: 2, name: "Ally".into(), is_target: false, hp: Some((200, false, false)), power: None, marks: 0, effects: Vec::new() }],
            pet: Some(PetState { name: "Bub".into(), is_target: false, creature: Some((200, false, false)), power: None, effects: Vec::new() }),
            target_name: Some("Casil".into()),
            target_hp: 128,
            target_info: Some(0),
            patches: vec![PatchMember { index: 1, id: 2, pos: Some([0.0, 0.0, 100.0]) }],
            ..Default::default()
        };
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &full_state);
        let full_quads = ui.quads.len();
        // Removed hardcoded fork additions (target of target: 5 quads, target mana bar: 3 quads,
        // member mana bar: 3 quads = 11 quads total) from stock Hud::draw in Stage C.
        let expected_full = if crate::report_policy::enabled() { 29 } else { 27 };
        assert_eq!(full_quads, expected_full, "stock populated HUD quad count at 1280x720 with no addon");

        set_claims(crate::fork_ext::addons::visibility::ALL_UI_ELEMENTS);
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &full_state);
        assert!(ui.quads.len() < default_quads, "claiming all elements suppresses stock HUD quads");

        crate::fork_ext::addons::visibility::publish(false);
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &HudState::default());
        assert_eq!(ui.quads.len(), default_quads);
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &full_state);
        assert_eq!(ui.quads.len(), full_quads);
    }

    #[test]
    #[ignore = "D4: needs an eqoa/1 fixture"]
    #[cfg(not(target_arch = "wasm32"))]
    fn forge_hud_claims_draw_again_after_pause_reload_and_shutdown() {
        use crate::fork_ext::addons::{
            claims::HealthSnapshot,
            host::Snapshot,
            manager::{Command, Manager},
        };
        use dear_imgui_rs::{Context, sys};
        use dear_imgui_wgpu::{WgpuInitInfo, WgpuRenderer};
        use std::{
            cell::RefCell,
            fs,
            rc::Rc,
            sync::atomic::{AtomicU64, Ordering},
        };

        let _gpu = crate::GPU_TEST.lock().unwrap_or_else(|e| e.into_inner());
        let Some((mut ui, device, queue)) = layer_with_device() else {
            eprintln!("SKIP: no graphics adapter");
            return;
        };
        let assets = test_assets(&mut ui, &device, &queue);
        let vui = test_vui();
        let size = (1280, 720);
        let compass_state = HudState { has_self: true, heading: 0.0, ..Default::default() };

        clear_claims();
        set_claims(&["compass_face", "compass_back"]);
        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &compass_state);
        let baseline_compass = ui.quads.len();
        clear_claims();

        ui.begin(size);
        let mut hud = Hud::new();
        hud.draw(&vui, &mut assets.raster(&mut ui), &compass_state);
        let unclaimed_compass = ui.quads.len();
        assert!(unclaimed_compass > baseline_compass);

        let mut wnd = crate::chat::WndChat::new();
        wnd.mode = 1;
        wnd.text.add_text(&crate::ui::wide("hello"), [1.0; 4], 0, |_| 0);
        let mut r = BlitRecorder::default();
        draw_chat_window(&mut wnd, &vui, &mut r, 0, 0.0);
        let unclaimed_chat = r.blits.len() + r.centered.len();
        assert!(unclaimed_chat > 0);

        let mut menus = crate::hudmenu::HudMenus::default();
        menus.build(&Default::default(), &Default::default(), &Default::default(), Default::default());
        menus.sel = 0;
        let mut r = BlitRecorder::default();
        draw_hud_menus(&mut menus, &vui, &mut r, 0, &|_, _| Vec::new());
        let unclaimed_menus = r.blits.len();
        assert!(unclaimed_menus > 0);

        static NEXT: AtomicU64 = AtomicU64::new(0);
        let scratch = std::env::temp_dir().join(format!(
            "eqoa-forge-hud-release-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let addon_dir = scratch.join("mods/a");
        let config_dir = scratch.join("config");
        fs::create_dir_all(&addon_dir).unwrap();
        fs::create_dir_all(&config_dir).unwrap();
        fs::write(
            addon_dir.join("main.lua"),
            r#"
                local UI = require("frontiers_forge.ui")
                UI.DisableCompass("test")
                UI.DisableChatWindow("test")
                UI.DisableAbilityBar("test")
            "#,
        )
        .unwrap();
        fs::write(
            addon_dir.join("mod.json"),
            r#"{"schemaVersion":1,"runtime":"lua","api":"eqoa/1","id":"a","name":"a","entry":"main.lua","enabled":true}"#,
        )
        .unwrap();

        let original_context = unsafe { sys::igGetCurrentContext() };
        let mut context = Context::create();
        context.set_ini_filename::<std::path::PathBuf>(None).unwrap();
        let renderer = Rc::new(RefCell::new(
            WgpuRenderer::new(
                WgpuInitInfo::new(
                    device.clone(),
                    queue.clone(),
                    render::wgpu::TextureFormat::Rgba8Unorm,
                ),
                &mut context,
            )
            .unwrap(),
        ));
        let mut manager = Manager::new(
            scratch.join("mods"),
            Some(config_dir),
            &device,
            &queue,
            renderer,
        );
        let ready = Snapshot {
            in_game: true,
            health: HealthSnapshot::new(true, 100, 100),
            ..Default::default()
        };

        let mut step_manager = |mgr: &mut Manager| {
            context.io_mut().set_display_size([256.0, 192.0]);
            context.io_mut().set_display_framebuffer_scale([1.0, 1.0]);
            context.io_mut().set_delta_time(1.0 / 60.0);
            context.frame();
            mgr.frame(ready);
            let _ = context.end_frame();
            mgr.after_render();
        };

        let assert_all_hidden = |ui: &mut render::ui::Ui, wnd: &mut crate::chat::WndChat, menus: &mut crate::hudmenu::HudMenus, phase: &str| {
            ui.begin(size);
            let mut hud = Hud::new();
            hud.draw(&vui, &mut assets.raster(ui), &compass_state);
            assert_eq!(ui.quads.len(), baseline_compass, "{phase}: compass must be hidden");
            let mut r = BlitRecorder::default();
            draw_chat_window(wnd, &vui, &mut r, 0, 0.0);
            assert_eq!(r.blits.len() + r.centered.len(), 0, "{phase}: chat must be hidden");
            let mut r = BlitRecorder::default();
            draw_hud_menus(menus, &vui, &mut r, 0, &|_, _| Vec::new());
            assert_eq!(r.blits.len(), 0, "{phase}: ability bar must be hidden");
        };

        let assert_all_drawn = |ui: &mut render::ui::Ui, wnd: &mut crate::chat::WndChat, menus: &mut crate::hudmenu::HudMenus, phase: &str| {
            ui.begin(size);
            let mut hud = Hud::new();
            hud.draw(&vui, &mut assets.raster(ui), &compass_state);
            assert_eq!(ui.quads.len(), unclaimed_compass, "{phase}: compass must draw again");
            let mut r = BlitRecorder::default();
            draw_chat_window(wnd, &vui, &mut r, 0, 0.0);
            assert_eq!(r.blits.len() + r.centered.len(), unclaimed_chat, "{phase}: chat must draw again");
            let mut r = BlitRecorder::default();
            draw_hud_menus(menus, &vui, &mut r, 0, &|_, _| Vec::new());
            assert_eq!(r.blits.len(), unclaimed_menus, "{phase}: ability bar must draw again");
        };

        // 1. Active frame claims compass + chat + ability bars
        step_manager(&mut manager);
        assert_all_hidden(&mut ui, &mut wnd, &mut menus, "claimed");

        // 2. Pause (suspend_health + publish(false)) -> all draw again
        manager.suspend_health();
        crate::fork_ext::addons::visibility::publish(false);
        assert_all_drawn(&mut ui, &mut wnd, &mut menus, "after pause");

        // 3. Re-step -> claims active again, then Reload -> all draw again on reload boundary
        step_manager(&mut manager);
        assert_all_hidden(&mut ui, &mut wnd, &mut menus, "re-claimed before reload");
        manager.queue(Command::Reload("a".into()));
        step_manager(&mut manager);
        assert_all_drawn(&mut ui, &mut wnd, &mut menus, "after reload");

        // 4. Re-step -> reloaded VM claims again, then Shutdown -> all draw again
        step_manager(&mut manager);
        assert_all_hidden(&mut ui, &mut wnd, &mut menus, "re-claimed after reload");
        manager.shutdown();
        assert_all_drawn(&mut ui, &mut wnd, &mut menus, "after shutdown");

        drop(manager);
        drop(context);
        unsafe { sys::igSetCurrentContext(original_context) };
        let _ = fs::remove_dir_all(&scratch);
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn utility_bar_clicks_do_nothing_while_an_addon_hides_the_bars() {
        use crate::hudmenu::{Bars, Entry, Key, MenuDef, UtilityLayout, UPPER_LEFT_AT};
        crate::settings::testing::reset(false);
        let vui = test_vui();
        let mut menus = crate::hudmenu::HudMenus::default();
        menus.stacked = true;
        let item = Entry { icon_back: -1, art: -1, icon2: -1, x08: -1, msg: 0x2030000, id: 3 };
        menus.defs[2] = MenuDef { count: 1, entries: vec![item] };
        let bars = Bars { abilities: 2, gear: false };
        clear_claims();
        let mut r = BlitRecorder::default();
        menus.draw_utility(&vui, &mut r, bars, UtilityLayout::UpperLeft, UPPER_LEFT_AT);
        let at = [UPPER_LEFT_AT[0] as f32 + 2.0, UPPER_LEFT_AT[1] as f32 + 2.0];

        // shown: the click finds the cell
        assert_eq!(utility_point(&mut menus, at), Some(Key::Use), "shown bars take the click");
        // hidden by a mod: the same stale cell does nothing
        set_claims(&["hotbar_draw_compact", "hotbar_draw_expanded"]);
        assert_eq!(utility_point(&mut menus, at), None, "hidden bars take no click");
        clear_claims();
        assert_eq!(utility_point(&mut menus, at), Some(Key::Use), "shown again, the click works");
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn forge_hud_carousel_item_and_weapon_menus_hide_when_ability_bars_claimed() {
        let vui = test_vui();
        let name = |_msg: u32, _id: i64| -> Vec<u16> { Vec::new() };

        for sel in [2, 3] {
            let mut menus = crate::hudmenu::HudMenus::default();
            menus.sel = sel;

            // 1. Unclaimed: item menu (2) and weapon-set menu (3) are visible and draw
            clear_claims();
            assert!(hud_menu_visible(&menus), "unclaimed menu {sel} must be visible");
            let mut r = BlitRecorder::default();
            draw_hud_menus(&mut menus, &vui, &mut r, 0, &name);
            assert!(
                !r.blits.is_empty(),
                "unclaimed menu {sel} must emit draw blits, got 0"
            );

            // 2. Claimed: item menu (2) and weapon-set menu (3) must be hidden!
            set_claims(&["hotbar_draw_compact", "hotbar_draw_expanded"]);
            assert!(
                !hud_menu_visible(&menus),
                "claimed menu {sel} must NOT be visible"
            );
            let mut r = BlitRecorder::default();
            draw_hud_menus(&mut menus, &vui, &mut r, 0, &name);
            assert_eq!(
                r.blits.len(),
                0,
                "claimed menu {sel} must emit 0 draw blits when ability bars are claimed"
            );

            // 3. Clear claim: restores visibility
            clear_claims();
            assert!(hud_menu_visible(&menus), "restoring claim must restore visibility of menu {sel}");
            let mut r = BlitRecorder::default();
            draw_hud_menus(&mut menus, &vui, &mut r, 0, &name);
            assert!(
                !r.blits.is_empty(),
                "restoring claim must restore draw blits for menu {sel}"
            );
        }
    }

}
