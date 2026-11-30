// Code in this file published in EQOA Enhanced 0.4.5 or earlier is MIT (see NOTICE). LoopRook's additions first published in 0.4.6 or later are under the GNU Affero General Public License v3 or later (see LICENSE); upstream and third-party code stays under its own license.
//! Fork-owned services. These modules accept plain data and do not depend on the app.
#[cfg(not(target_arch = "wasm32"))]
pub mod app_icon;
#[cfg(desktop)]
pub mod bundled;
pub(crate) mod chat_history;
#[cfg(desktop)]
#[cfg(test)]
#[path = "chat_history_tests.rs"]
mod chat_history_tests;
#[cfg(desktop)]
#[cfg(test)]
#[path = "build_names_tests.rs"]
mod build_names_tests;
#[cfg(desktop)]
#[cfg(test)]
#[path = "docs_tests.rs"]
mod docs_tests;
#[cfg(desktop)]
pub(crate) mod host_slots;
#[cfg(desktop)]
pub(crate) mod stats_box_action;
#[cfg(desktop)]
#[cfg(test)]
#[path = "stats_box_action_tests.rs"]
mod stats_box_action_tests;
#[cfg(desktop)]
#[cfg(test)]
pub(crate) mod example_mods;
#[cfg(desktop)]
pub(crate) mod map_migration;
pub mod mods;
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
pub mod telemetry;
pub mod version;

pub(crate) mod map_toolbar;
