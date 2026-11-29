// Code in this file published in EQOA Enhanced 0.4.5 or earlier is MIT (see NOTICE). LoopRook's additions first published in 0.4.6 or later are under the GNU Affero General Public License v3 or later (see LICENSE); upstream and third-party code stays under its own license.
//! Fork-owned services. These modules accept plain data and do not depend on the app.
#[cfg(not(target_arch = "wasm32"))]
pub mod addons;
/// What `audio.rs` calls on the frames it has mixed: mod sound on Linux and macOS (`addons::sound_mix`); nothing on the web.
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) use addons::sound_mix::mix_into_stream as mix_mod_sound;
/// Windows plays mod sound through its own path (MCI), the web has none: nothing to mix there.
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub fn mix_mod_sound(_: &mut [i16]) {}
/// The mod-author commands (`eqoa mod-api`): the host's, run as this build's (its slots set first).
#[cfg(not(target_arch = "wasm32"))]
pub mod modtools {
    pub fn run(args: &[String]) -> Option<crate::Result<()>> {
        super::host_slots::slots();
        super::addons::modtools::run(args)
    }
}
#[cfg(target_arch = "wasm32")]
pub mod modtools {
    pub fn run(_: &[String]) -> Option<crate::Result<()>> {
        None
    }
}
#[cfg(not(target_arch = "wasm32"))]
pub mod app_icon;
#[cfg(not(target_arch = "wasm32"))]
pub mod bundled;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod loot_source;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod loot_by_id;
pub mod chat_history;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod host_slots;
pub(crate) mod option_rows;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod saved;
pub mod mods;
pub mod player_stats;
pub mod release;
#[cfg(not(target_arch = "wasm32"))]
pub mod report;
#[cfg(not(target_arch = "wasm32"))]
mod report_background;
// every target: the hold on the in-game crash report send covers the browser build too
pub mod report_consent;
pub mod report_crash_dir;
pub mod report_label;
pub mod report_no_upload;
#[cfg(target_arch = "wasm32")]
pub mod report {
    pub use super::report_label::enhanced_label;
}
pub mod report_core;
#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) mod session_replay;
#[cfg(test)]
mod seam_names_tests;
pub mod telemetry;
pub mod version;

/// The frame's HUD phase in stages, for the stall probe (`addons::stall_probe`): ends the stage before and starts
/// `label`'s; a stage that takes long is said in the log. Nothing on a page.
pub(crate) fn hud_stage(_label: &'static str) {
    #[cfg(not(target_arch = "wasm32"))]
    addons::stall_probe::stage(_label);
}

/// The last HUD stage of the frame ends.
pub(crate) fn hud_stage_end() {
    #[cfg(not(target_arch = "wasm32"))]
    addons::stall_probe::stage_end();
}

/// The client asked to loot corpse `id` (0x0015): the loot window's source, when its list arrives.
pub(crate) fn loot_requested(_id: u32) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        loot_source::requested(_id);
        addons::window_takeover::note_loot_request(_id);
    }
}

/// The layer this build puts over the game's frame (`App::overlay`): the mods'.
pub fn overlay() -> Option<Box<dyn crate::hooks::Overlay>> {
    #[cfg(not(target_arch = "wasm32"))]
    host_slots::install();
    #[cfg(not(target_arch = "wasm32"))]
    return Some(Box::new(addons::layer::Layer::from_env()));
    #[cfg(target_arch = "wasm32")]
    None
}

/// Returns whether the client is in plain gameplay (mode 0 or manual camera 38
/// with no dialog, menu, map, editor, or search claiming keyboard input).
pub fn is_plain_play(play: Option<&mut crate::play::Play>) -> bool {
    match play {
        #[cfg(not(target_arch = "wasm32"))]
        Some(p) => p.addon_input_available(),
        #[cfg(target_arch = "wasm32")]
        Some(p) => matches!(p.mode, 0 | 38) && !p.wants_ui(),
        None => false,
    }
}
// The names the host's lines in the game's own files use (`crate::modhost` is this module).
pub(crate) use bindpage as keys;
pub(crate) use map::{capture_without_frame, draw_minimap};
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use map::map_overlay;
pub(crate) use map_toolbar::note as toolbar_note;
pub(crate) use modtools as tools;
pub(crate) use prepare_controls as pad;
pub(crate) fn prepare_controls(
    _report: &mut crate::input::Report,
    _connected: bool,
    _gameplay: bool,
) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        addons::native_core::presentation();
        addons::input::observe_report(_report, _connected, _gameplay);
        // round A1: a mod window's pad focus takes the d-pad, confirm and back (after the report is seen, before the game)
        if _gameplay {
            addons::native_a6::note_pad(_report.buttons);
            addons::window_sessions::apply_pad(_report);
        }
        if _gameplay && addons::input::is_text_capture_active() {
            *_report = crate::input::Report::default();
        }
    }
}

#[cfg(test)]
mod touch_tests;

pub(crate) mod map;

pub(crate) mod bindpage;

/// Whether the minimap takes a click at `point`: not while its part is held back (`hideui`).
#[cfg(test)]
pub(crate) fn minimap_contains(map: &crate::map::Map, point: [f32; 2]) -> bool {
    crate::hideui::shows(crate::hideui::Part::Minimap) && map.mini_contains(point)
}

pub(crate) mod map_toolbar;
