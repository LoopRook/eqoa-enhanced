//! What this build gives the mod host: the mods it ships, the search toolbar's place, its version and its
//! notes file, and the mods folder with those mods in it. The host reads `crate::modhost::build_slots` and knows
//! none of this.
#[cfg(desktop)]
use crate::modhost::build_slots::{self, Slots};

/// This build's slots set (every thread's tests may ask again).
#[cfg(desktop)]
pub(crate) fn slots() {
    set(Slots {
        shipped: super::bundled::is_shipped_package,
        bundled: |addon| {
            let dir = addon.package_root.file_name().and_then(|n| n.to_str());
            super::bundled::PACKAGES.iter().any(|p| dir == Some(*p) && addon.id == *p)
        },
        search_anchor: super::map_toolbar::anchor,
        before_start: prepare,
        settings_file: "enhanced.opt",
        manager_owner: "enhanced",
        migrate_config: super::map_migration::migrate,
        client_version: || include_str!("../../../../VERSION").trim().to_string(),
        #[cfg(test)]
        update_notes: "FORK-UPDATE-NOTES.md",
    });
}

/// A build's slots, in place of the neutral ones.
#[cfg(desktop)]
fn set(slots: Slots) {
    *build_slots::SLOTS.write().unwrap_or_else(|e| e.into_inner()) = slots;
}

/// As the game starts, before the host does (`build_slots::before_start`, from `modhost::overlay`): the mods folder
/// with the mods this build ships in it. The command-line tools never reach it.
#[cfg(desktop)]
fn prepare() {
    super::mods::auto_create_mods_dir();
    super::bundled::install_bundled_mods_if_needed();
}

#[cfg(all(test, desktop))]
mod tests {
    use crate::modhost::build_slots::{self, NEUTRAL, Scoped};
    use std::fs;

    /// A host given no slots starts with no shipped mod, asked the way the manager and the profiles ask
    /// (`build_slots::is_shipped` / `is_bundled`), on a thread whose slots are the neutral ones. The control:
    /// the same packages, asked with this build's slots, are shipped and adopted.
    #[test]
    fn a_host_with_empty_slots_has_no_shipped_mod() {
        let temp = std::env::temp_dir().join(format!("eqoa-empty-slots-{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp);
        let (mods, config) = (temp.join("mods"), temp.join("config"));
        super::super::bundled::install_bundled_mods(&mods, Some(&config)).unwrap();
        let found = crate::modhost::vm::discovery::discover(&mods);
        assert!(!found.addons.is_empty(), "the control has packages to ask about");
        {
            let _empty = Scoped::new(NEUTRAL);
            assert!(found.addons.iter().all(|a| !build_slots::is_bundled(a)), "empty slots: none is a shipped mod");
            assert!(
                found.addons.iter().all(|a| !build_slots::is_shipped(&a.id, &a.package_root, &mods, &a.entry)),
                "empty slots: none is adopted"
            );
            assert_eq!(build_slots::search_anchor(), None);
            assert_eq!(build_slots::update_notes(), "UPDATE-NOTES.md");
        }
        // negative control: this build's slots call the same packages shipped
        super::slots();
        assert!(found.addons.iter().all(build_slots::is_bundled), "this build's slots: all shipped");
        assert!(
            found.addons.iter().all(|a| build_slots::is_shipped(&a.id, &a.package_root, &mods, &a.entry)),
            "this build's slots: each adopted as installed"
        );
        let _ = fs::remove_dir_all(&temp);
    }

    /// Every package this build ships is accepted by discovery with this build's layers: none is refused for a
    /// capability or a window it asks for (`discovery`'s honoured lists), and each is found.
    #[test]
    fn every_bundled_mod_is_accepted_by_this_build() {
        super::slots();
        let temp = std::env::temp_dir().join(format!("eqoa-bundled-accepted-{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp);
        let (mods, config) = (temp.join("mods"), temp.join("config"));
        super::super::bundled::install_bundled_mods(&mods, Some(&config)).unwrap();
        let found = crate::modhost::vm::discovery::discover(&mods);
        let _ = fs::remove_dir_all(&temp);
        assert!(found.diagnostics.is_empty(), "a shipped mod was refused: {:?}", found.diagnostics);
        for package in super::super::bundled::PACKAGES {
            assert!(found.addons.iter().any(|a| a.id == *package), "{package} was not found");
        }
    }

    /// The build's preparation (the mods folder and its mods) is a slot the game's start runs, not something the
    /// command-line tools reach: this build's slot is not the neutral one, which does nothing.
    #[test]
    fn the_build_prepares_its_mods_in_a_slot_the_game_start_runs() {
        super::slots();
        let set = build_slots::SLOTS.read().unwrap().before_start as usize;
        assert_ne!(set, NEUTRAL.before_start as usize, "this build sets its preparation");
    }

    /// `eqoa mod-api` stamps the build's version (the VERSION file) in the table, not the crate's: the build
    /// sets its slots (`slots`, which `main` calls before the tool dispatch) before anything reads them. The
    /// control: the host's own entry, with the slots empty, stamps the crate's version instead.
    #[test]
    fn the_mod_api_command_stamps_the_builds_version() {
        let want = include_str!("../../../../VERSION").trim().to_string();
        {
            let _empty = Scoped::new(NEUTRAL);
            let _ = crate::modhost::tools::run(&["mod-api".into(), "--bad".into()]);
            assert_eq!(build_slots::client_version(), env!("CARGO_PKG_VERSION"), "control: no slots, the crate's version");
        }
        super::set(build_slots::Slots { client_version: || "stale".into(), ..NEUTRAL });
        super::slots();
        let out = crate::modhost::tools::run(&["mod-api".into(), "--bad".into()]);
        assert!(matches!(out, Some(Err(_))), "the usage error, from the host's command");
        assert_eq!(build_slots::client_version(), want);
        assert_eq!(crate::modhost::tools::metadata_for_test("2000-01-01")["client_version"], want);
    }
}
