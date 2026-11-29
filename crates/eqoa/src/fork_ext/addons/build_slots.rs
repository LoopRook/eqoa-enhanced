//! What a build can set beside the host. Each slot starts neutral: a build that sets nothing ships no mod,
//! draws no search toolbar, and names its update notes `UPDATE-NOTES.md`. A build sets them once, before the
//! host starts (`set`); the host only reads them.
use super::discovery::DiscoveredAddon;
use std::path::Path;
use std::sync::RwLock;

pub(crate) struct Slots {
    /// Whether the package at `root` is exactly as this build installed it: its id, its root, the folder the
    /// build installs into, and the entry discovery chose.
    pub shipped: fn(&str, &Path, &Path, &Path) -> bool,
    /// Whether a discovered package is one this build ships.
    pub bundled: fn(&DiscoveredAddon) -> bool,
    /// The map's search toolbar, where the last frame put it: x, y, width, height.
    pub search_anchor: fn() -> Option<[f32; 4]>,
    /// The build's version for the support table.
    pub client_version: fn() -> String,
    /// The file the build's player notes are kept in, beside `Cargo.toml`'s workspace.
    #[cfg(test)]
    pub update_notes: &'static str,
}

fn none_shipped(_: &str, _: &Path, _: &Path, _: &Path) -> bool {
    false
}

fn none_bundled(_: &DiscoveredAddon) -> bool {
    false
}

fn no_anchor() -> Option<[f32; 4]> {
    None
}

fn package_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

pub(crate) const NEUTRAL: Slots = Slots {
    shipped: none_shipped,
    bundled: none_bundled,
    search_anchor: no_anchor,
    client_version: package_version,
    #[cfg(test)]
    update_notes: "UPDATE-NOTES.md",
};

static SLOTS: RwLock<Slots> = RwLock::new(NEUTRAL);

/// A build's slots, in place of the neutral ones.
pub(crate) fn set(slots: Slots) {
    *SLOTS.write().unwrap_or_else(|e| e.into_inner()) = slots;
}

/// The neutral slots again (a test of a host that has been given none).
#[cfg(test)]
pub(crate) fn clear() {
    set(NEUTRAL);
}

pub(crate) fn is_shipped(id: &str, root: &Path, install_root: &Path, entry: &Path) -> bool {
    (SLOTS.read().unwrap_or_else(|e| e.into_inner()).shipped)(id, root, install_root, entry)
}

pub(crate) fn is_bundled(addon: &DiscoveredAddon) -> bool {
    (SLOTS.read().unwrap_or_else(|e| e.into_inner()).bundled)(addon)
}

pub(crate) fn search_anchor() -> Option<[f32; 4]> {
    (SLOTS.read().unwrap_or_else(|e| e.into_inner()).search_anchor)()
}

pub(crate) fn client_version() -> String {
    (SLOTS.read().unwrap_or_else(|e| e.into_inner()).client_version)()
}

#[cfg(test)]
pub(crate) fn update_notes() -> &'static str {
    SLOTS.read().unwrap_or_else(|e| e.into_inner()).update_notes
}
