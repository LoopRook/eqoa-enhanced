// Code in this file published in EQOA Enhanced 0.4.5 or earlier is MIT (see NOTICE). LoopRook's additions first published in 0.4.6 or later are under the GNU Affero General Public License v3 or later (see LICENSE); upstream and third-party code stays under its own license.
//! Fork-owned services. These modules accept plain data and do not depend on the app.
/// The mod-author commands (`eqoa mod-api`): the host's, run as this build's (its slots set first).
#[cfg(not(target_arch = "wasm32"))]
pub mod modtools {
    pub fn run(args: &[String]) -> Option<crate::Result<()>> {
        super::host_slots::slots();
        crate::modhost::commands::run(args)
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
pub mod chat_history;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod host_slots;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
pub(crate) mod example_mods;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod map_migration;
#[cfg(test)]
pub(crate) mod perf_alloc;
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

/// The layer this build puts over the game's frame (`App::overlay`): the mods'.
pub fn overlay() -> Option<Box<dyn crate::hooks::Overlay>> {
    #[cfg(not(target_arch = "wasm32"))]
    host_slots::install();
    #[cfg(not(target_arch = "wasm32"))]
    return Some(Box::new(crate::modhost::ui::layer::Layer::from_env()));
    #[cfg(target_arch = "wasm32")]
    None
}

pub(crate) mod map_toolbar;
