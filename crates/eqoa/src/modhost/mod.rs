//! The mod host: what runs mods, what they may call, and what draws their windows.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod build_slots;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod desktop_dir;
#[cfg(not(target_arch = "wasm32"))]
pub mod tools;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod overlay;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod perf;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/change_events_tests.rs"]
pub(crate) mod change_events_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/sandbox_tests.rs"]
pub(crate) mod sandbox_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/autoloot_logic_tests.rs"]
pub(crate) mod autoloot_logic_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/bag_helpers_tests.rs"]
pub(crate) mod bag_helpers_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/batch8_mods_tests.rs"]
pub(crate) mod batch8_mods_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/bag_multi_tests.rs"]
pub(crate) mod bag_multi_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/bag_trade_tests.rs"]
pub(crate) mod bag_trade_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/bag_owner1127h_tests.rs"]
pub(crate) mod bag_owner1127h_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/bag_corpse_tab_tests.rs"]
pub(crate) mod bag_corpse_tab_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/chat_history_tests.rs"]
pub(crate) mod chat_history_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/docs_tests.rs"]
pub(crate) mod docs_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/icon_tests.rs"]
pub(crate) mod icon_tests;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod manager;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod profiles;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod api;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/a6_tests.rs"]
pub(crate) mod a6_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/a13_tests.rs"]
pub(crate) mod a13_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/window_conflict_tests.rs"]
pub(crate) mod window_conflict_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/a13_mod_tests.rs"]
pub(crate) mod a13_mod_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/a10_tests.rs"]
pub(crate) mod a10_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/a8_tests.rs"]
pub(crate) mod a8_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/a12_tests.rs"]
pub(crate) mod a12_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/nameplates_mod_tests.rs"]
pub(crate) mod nameplates_mod_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/a9_mod_tests.rs"]
pub(crate) mod a9_mod_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/session_contract_tests.rs"]
pub(crate) mod session_contract_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/a1_tests.rs"]
pub(crate) mod a1_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/a1_mod_tests.rs"]
pub(crate) mod a1_mod_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/click_through_tests.rs"]
pub(crate) mod click_through_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/menu_routes_tests.rs"]
pub(crate) mod menu_routes_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/reclaim_tests.rs"]
pub(crate) mod reclaim_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/a7_mod_tests.rs"]
pub(crate) mod a7_mod_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/a2_mod_tests.rs"]
pub(crate) mod a2_mod_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/a5_mod_tests.rs"]
pub(crate) mod a5_mod_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/quest_journal_wrap_tests.rs"]
pub(crate) mod quest_journal_wrap_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/frames_mod_tests.rs"]
pub(crate) mod frames_mod_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/native_tests.rs"]
pub(crate) mod native_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/perf_delta_tests.rs"]
pub(crate) mod perf_delta_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/perf_delta_event_tests.rs"]
pub(crate) mod perf_delta_event_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/round_3_picture_tests.rs"]
pub(crate) mod round_3_picture_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/round7c_fix_tests.rs"]
pub(crate) mod round7c_fix_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/round7h_tests.rs"]
pub(crate) mod round7h_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
pub(crate) mod gpu_test;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
pub(crate) mod fixture;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod probe;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/perf_core_events_tests.rs"]
pub(crate) mod perf_core_events_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/deferred_sync_tests.rs"]
pub(crate) mod deferred_sync_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/settings_write_tests.rs"]
pub(crate) mod settings_write_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/weapon_sets_tests.rs"]
pub(crate) mod weapon_sets_tests;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
#[path = "tests/wereoxxs_test.rs"]
pub(crate) mod wereoxxs_test;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod vm;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod ui;
/// What `audio.rs` calls on the frames it has mixed: mod sound on Linux and macOS (`ui::sound_mix`); nothing on the web.
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) use ui::sound_mix::mix_into_stream as mix_mod_sound;
/// Windows plays mod sound through its own path (MCI), the web has none: nothing to mix there.
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub fn mix_mod_sound(_: &mut [i16]) {}
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
#[path = "play/loot_source.rs"]
pub(crate) mod loot_source;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
#[path = "play/loot_open.rs"]
pub(crate) mod loot_open;
#[path = "play/stats.rs"]
pub mod stats;
pub(crate) mod option_rows;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod saved;
pub(crate) mod map;
pub(crate) mod controls;
#[cfg(test)]
mod seam_names_tests;
#[cfg(test)]
mod touch_tests;
// The two the fork's build supplies (what it installs before the host starts), under the host's names.
/// The layer the host puts over the game's frame (`App::overlay`): the mods'.
pub fn overlay() -> Option<Box<dyn crate::hooks::Overlay>> {
    #[cfg(not(target_arch = "wasm32"))]
    return Some(Box::new(ui::layer::Layer::from_env()));
    #[cfg(target_arch = "wasm32")]
    None
}
/// The frame's HUD phase in stages, for the stall probe (`probe`): ends the stage before and starts
/// `label`'s; a stage that takes long is said in the log. Nothing on a page.
pub(crate) fn hud_stage(_label: &'static str) {
    #[cfg(not(target_arch = "wasm32"))]
    probe::stage(_label);
}

/// The last HUD stage of the frame ends.
pub(crate) fn hud_stage_end() {
    #[cfg(not(target_arch = "wasm32"))]
    probe::stage_end();
}

/// The client asked to loot corpse `id` (0x0015): the loot window's source, when its list arrives.
pub(crate) fn loot_requested(_id: u32) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        loot_source::requested(_id);
        api::window_takeover::note_loot_request(_id);
    }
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
pub(crate) use controls as keys;
pub(crate) use map::{capture_without_frame, draw_minimap};
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use map::map_overlay;
pub(crate) use prepare_controls as pad;
pub(crate) fn prepare_controls(
    _report: &mut crate::input::Report,
    _connected: bool,
    _gameplay: bool,
) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        api::core::presentation();
        ui::input::observe_report(_report, _connected, _gameplay);
        // round A1: a mod window's pad focus takes the d-pad, confirm and back (after the report is seen, before the game)
        if _gameplay {
            api::start_chat::note_pad(_report.buttons);
            api::window_sessions::apply_pad(_report);
        }
        if _gameplay && ui::input::is_text_capture_active() {
            *_report = crate::input::Report::default();
        }
    }
}
/// Whether the minimap takes a click at `point`: not while its part is held back (`hideui`).
#[cfg(test)]
pub(crate) fn minimap_contains(map: &crate::map::Map, point: [f32; 2]) -> bool {
    crate::hideui::shows(crate::hideui::Part::Minimap) && map.mini_contains(point)
}
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use overlay::Runtime;
static OPEN_REQUEST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static CLOSE_OPTIONS_ON_OPEN: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
pub(crate) fn request_open() {
    OPEN_REQUEST.store(true, std::sync::atomic::Ordering::Release);
    CLOSE_OPTIONS_ON_OPEN.store(true, std::sync::atomic::Ordering::Release);
}
static TOGGLE_REQUEST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The manager key was pressed in the world: the window opens, or closes if it is open. (Unlike
/// `request_open`, which Options' Addon Manager row uses and which closes Options, nothing else
/// is touched: the world is already showing.)
pub(crate) fn request_toggle() {
    TOGGLE_REQUEST.store(true, std::sync::atomic::Ordering::Release);
}
pub(crate) fn take_toggle_request() -> bool {
    TOGGLE_REQUEST.swap(false, std::sync::atomic::Ordering::AcqRel)
}
pub(crate) fn take_open_request() -> bool {
    OPEN_REQUEST.swap(false, std::sync::atomic::Ordering::AcqRel)
}
pub(crate) fn take_close_options_on_open() -> bool {
    CLOSE_OPTIONS_ON_OPEN.swap(false, std::sync::atomic::Ordering::AcqRel)
}

/// Runs a test's body on its own thread with a 16 MiB stack. The GPU addon harnesses hold a `Play`
/// (about 110 KB), a `Manager` and more by value (`Bv` about 170 KB, `Rm` about 190 KB), and a debug
/// build copies them several times while building one, so these tests sit near the 2 MiB default
/// test-thread stack; CI's build went over it (2026-11-19, STATUS_STACK_OVERFLOW, which aborts the
/// whole test binary). A panic in the body fails the test as before.
#[cfg(test)]
pub(crate) fn big_stack(body: fn()) {
    let joined = std::thread::Builder::new()
        .name(std::thread::current().name().unwrap_or("big-stack test").to_owned())
        .stack_size(16 << 20)
        .spawn(body)
        .expect("spawn the test's thread")
        .join();
    if let Err(panic) = joined {
        std::panic::resume_unwind(panic);
    }
}

