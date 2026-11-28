//! What this build gives the mod host: the mods it ships, the search toolbar's place, its version and its
//! notes file, and the mods folder with those mods in it. The host reads `addons::build_slots` and knows
//! none of this.
#[cfg(not(target_arch = "wasm32"))]
use super::addons::build_slots::{self, Slots};

/// This build's slots set (every thread's tests may ask again).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn slots() {
    build_slots::set(Slots {
        shipped: super::bundled::is_shipped_package,
        bundled: |addon| {
            let dir = addon.package_root.file_name().and_then(|n| n.to_str());
            super::bundled::PACKAGES.iter().any(|p| dir == Some(*p) && addon.id == *p)
        },
        search_anchor: super::map_toolbar::anchor,
        client_version: || include_str!("../../../../VERSION").trim().to_string(),
        update_notes: "FORK-UPDATE-NOTES.md",
    });
}

/// Before the host starts: the slots, then the mods folder with the mods this build ships in it.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn install() {
    slots();
    super::mods::auto_create_mods_dir();
    super::bundled::install_bundled_mods_if_needed();
}
