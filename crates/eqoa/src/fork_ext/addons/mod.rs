// Code in this file published in EQOA Enhanced 0.4.5 or earlier is MIT (see NOTICE). LoopRook's additions first published in 0.4.6 or later are under the GNU Affero General Public License v3 or later (see LICENSE); upstream and third-party code stays under its own license.
//! Native-only, explicitly opted-in Forge feasibility host.
pub(crate) mod bridge;
pub(crate) mod build_slots;
pub(crate) mod desktop_dir;
pub(crate) mod mods_folder;
#[path = "../modtools.rs"]
pub mod modtools;
mod capture;
pub(crate) mod game_health;
pub(crate) mod runtime;
pub(crate) mod layer;
pub(crate) mod sound;
pub(crate) mod visibility;
pub(crate) use runtime::Runtime;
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
pub(crate) mod ability;
pub(crate) mod addon_perf;
mod object_cache;
mod record_raw;
pub(crate) mod action_broker;
pub(crate) mod actions;
pub(crate) mod window_actions;
pub(crate) mod window_kinds;
pub(crate) mod window_takeover;
pub(crate) mod window_conflict;
pub(crate) mod raid_strips;
pub(crate) mod change_events;
#[cfg(test)]
mod change_events_tests;
#[cfg(test)]
mod sandbox_tests;
pub(crate) mod gesture;
mod async_json;
pub(crate) mod bit;
pub(crate) mod chat;
pub(crate) mod chat_history;
#[cfg(test)]
mod autoloot_logic_tests;
#[cfg(test)]
mod bag_helpers_tests;
#[cfg(test)]
mod batch8_mods_tests;
#[cfg(test)]
mod bag_multi_tests;
#[cfg(test)]
mod bag_trade_tests;
#[cfg(test)]
mod bag_owner1127h_tests;
#[cfg(test)]
mod bag_corpse_tab_tests;
#[cfg(test)]
mod chat_history_tests;
#[cfg(test)]
mod docs_tests;
#[cfg(test)]
pub(crate) mod example_mods;
pub(crate) mod combat;
pub(crate) mod discovery;
pub(crate) mod effects;
pub(crate) mod entity;
mod file_io;
mod exchange;
mod player_files;
mod map_migration;
mod option_buttons;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod fonts;
#[cfg(test)]
mod gpu_test;
mod gems;
pub(crate) mod group;
pub(crate) mod guides;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod health;
pub(crate) mod host;
pub(crate) mod hud_layer;
pub(crate) mod hud_layout;
mod hud_textures;
#[cfg(test)]
mod icon_tests;
pub(crate) mod icons;
pub(crate) mod input;
mod items_forge;
mod json_save;
pub(crate) mod manager;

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
pub(crate) mod map_views;
pub(crate) mod map_terrain;
pub(crate) mod map_waypoint;
pub(crate) mod named_profiles;
pub(crate) mod native;
pub(crate) mod native_core;
pub(crate) mod native_events;
pub(crate) mod native_items;
mod native_media;
pub(crate) mod native_projection;
pub(crate) mod native_r6a;
pub(crate) mod native_a3;
pub(crate) mod frame_actions;
pub(crate) mod native_a1;
pub(crate) mod native_a6;
#[cfg(test)]
mod a6_tests;
#[cfg(test)]
mod a13_tests;
#[cfg(test)]
mod window_conflict_tests;
#[cfg(test)]
mod a13_mod_tests;
pub(crate) mod native_a8;
pub(crate) mod native_a9;
pub(crate) mod native_a11;
pub(crate) mod native_a10;
#[cfg(test)]
mod a10_tests;
#[cfg(test)]
mod a8_tests;
pub(crate) mod native_a12;
#[cfg(test)]
mod a12_tests;
#[cfg(test)]
mod nameplates_mod_tests;
pub(crate) mod native_a7;
pub(crate) mod native_a5;
#[cfg(test)]
mod a9_mod_tests;
#[cfg(test)]
mod session_contract_tests;
#[cfg(test)]
mod a1_tests;
#[cfg(test)]
mod a1_mod_tests;
#[cfg(test)]
mod click_through_tests;
#[cfg(test)]
mod menu_routes_tests;
#[cfg(test)]
mod reclaim_tests;
#[cfg(test)]
mod a7_mod_tests;
#[cfg(test)]
mod a2_mod_tests;
#[cfg(test)]
mod a5_mod_tests;
#[cfg(test)]
mod quest_journal_wrap_tests;
pub(crate) mod window_sessions;
pub(crate) mod dialog_sessions;
pub(crate) mod confirm;
#[cfg(test)]
mod frames_mod_tests;
pub(crate) mod native_settings;
mod native_state;
#[cfg(test)]
pub(crate) mod native_tests;
#[cfg(test)]
mod perf_delta_tests;
#[cfg(test)]
mod perf_delta_event_tests;
pub(crate) mod options;
pub(crate) mod package;
pub(crate) mod player;
pub(crate) mod pointer_api;
pub(crate) mod pointer_order;
mod profile;
pub(crate) mod quest_log;
#[cfg(test)]
mod round_3_picture_tests;
#[cfg(test)]
mod round7c_fix_tests;
#[cfg(test)]
mod round7h_tests;
mod sandbox;
#[cfg(unix)]
pub(crate) mod rooted;
pub(crate) mod sound_mix;
mod spike;
pub(crate) mod storage;
pub(crate) mod write_queue;
pub(crate) mod stall_probe;
pub(crate) mod deferred_sync;
#[cfg(test)]
mod perf_core_events_tests;
#[cfg(test)]
mod deferred_sync_tests;
#[cfg(test)]
mod settings_write_tests;
mod textures;
pub(crate) mod weapon_sets;
#[cfg(test)]
mod weapon_sets_tests;
#[cfg(test)]
mod wereoxxs_test;

#[cfg(test)]
pub(crate) mod perf_alloc;
