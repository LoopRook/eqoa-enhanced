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
        #[cfg(test)]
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

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::super::addons::build_slots::NEUTRAL;
    use std::fs;

    /// A host given no slots starts with no shipped mod: not one the build installs is its own, and no
    /// package is adopted as shipped. The control: this build's slots say each is.
    #[test]
    fn a_host_with_empty_slots_has_no_shipped_mod() {
        let temp = std::env::temp_dir().join(format!("eqoa-empty-slots-{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp);
        let (mods, config) = (temp.join("mods"), temp.join("config"));
        super::super::bundled::install_bundled_mods(&mods, Some(&config)).unwrap();
        let found = super::super::addons::discovery::discover(&mods);
        assert!(!found.addons.is_empty(), "the control has packages to ask about");
        let neutral = |a: &super::super::addons::discovery::DiscoveredAddon| (NEUTRAL.bundled)(a);
        assert!(found.addons.iter().all(|a| !neutral(a)), "empty slots: none is a shipped mod");
        assert!(found.addons.iter().all(|a| !(NEUTRAL.shipped)(&a.id, &a.package_root, &mods, &a.entry)), "empty slots: none is adopted");
        assert_eq!((NEUTRAL.search_anchor)(), None);
        assert_eq!(NEUTRAL.update_notes, "UPDATE-NOTES.md");
        // negative control: this build's slots call the same packages shipped
        super::slots();
        assert!(found.addons.iter().all(super::super::addons::build_slots::is_bundled), "this build's slots: all shipped");
        assert!(
            found.addons.iter().all(|a| super::super::addons::build_slots::is_shipped(&a.id, &a.package_root, &mods, &a.entry)),
            "this build's slots: each adopted as installed"
        );
        let _ = fs::remove_dir_all(&temp);
    }
}
