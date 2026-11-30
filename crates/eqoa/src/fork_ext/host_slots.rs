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
    migrate_host_entries();
}

/// A player of an earlier build has two entries of the host's under this build's names: the "Use the game's windows"
/// switch in `enhanced.opt`, and the Mods & Addons key under the owner `enhanced` (with its marker line). Once the host's
/// own are absent they are copied across; the old lines stay.
fn migrate_host_entries() {
    use crate::settings::{read_config, write_config};
    let text = |name: &str| read_config(name).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    let copy = |from: &str, to: &str, lines: &[(&str, &str)]| {
        let (old, mut new) = (text(from), text(to));
        let mut changed = false;
        for (was, is) in lines {
            if let (false, Some(line)) = (new.lines().any(|l| l.starts_with(is)), old.lines().find(|l| l.starts_with(was))) {
                new.push_str(&format!("{}{is}{}\n", if new.is_empty() || new.ends_with('\n') { "" } else { "\n" }, &line[was.len()..]));
                changed = true;
            }
        }
        if changed {
            let _ = write_config(to, new.as_bytes());
        }
    };
    copy("enhanced.opt", crate::modhost::api::window_takeover::SETTINGS_FILE, &[("use_game_windows=", "use_game_windows=")]);
    let keys = crate::modhost::controls::KEYS_FILE;
    copy(keys, keys, &[("mod.enhanced.mods_addons=", "mod.client.mods_addons="), ("migrated.enhanced.mods_addons=", "migrated.client.mods_addons=")]);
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

    /// A player of an earlier build keeps the "Use the game's windows" switch and the Mods & Addons key: they were saved under
    /// this build's names (`enhanced.opt`, the owner `enhanced`) and the host reads its own (`mods.opt`, the owner `client`).
    /// The migration copies them once (the old lines stay, an entry the host already has is not overwritten). The control:
    /// without it the same config reads the defaults.
    #[test]
    fn an_earlier_builds_switch_and_key_are_copied_to_the_hosts_own_once() {
        use crate::modhost::{api::window_takeover, controls};
        let seed = || {
            crate::settings::testing::reset(false);
            controls::reset_in_memory();
            window_takeover::forget_switch_for_test();
            crate::settings::testing::put("enhanced.opt", b"first_run_defaults_applied=on\nuse_game_windows=on\n");
            crate::settings::testing::put(controls::KEYS_FILE, b"mod.enhanced.mods_addons=shift+f9\nmigrated.enhanced.mods_addons=marker\nmod.other.thing=f2\n");
        };
        let read = || {
            controls::register_manager_row();
            (window_takeover::use_game_windows(), controls::get_key(controls::MANAGER_ADDON, controls::MANAGER_ID))
        };
        seed();
        assert_eq!(read(), (false, Some("shift+f10".to_string())), "control: with no migration the host reads its defaults");
        seed();
        super::migrate_host_entries();
        controls::reset_in_memory();
        window_takeover::forget_switch_for_test();
        assert_eq!(read(), (true, Some("shift+f9".to_string())), "the switch and the key came across");
        let kept = String::from_utf8(crate::settings::testing::kept(controls::KEYS_FILE).unwrap()).unwrap();
        assert!(kept.contains("mod.enhanced.mods_addons=shift+f9") && kept.contains("migrated.client.mods_addons=marker") && kept.contains("mod.other.thing=f2"), "{kept}");
        // once: a second run neither repeats a line nor overwrites what the host has since saved
        super::migrate_host_entries();
        let again = String::from_utf8(crate::settings::testing::kept(controls::KEYS_FILE).unwrap()).unwrap();
        assert_eq!(again.matches("mod.client.mods_addons=").count(), 1, "{again}");
        let host = String::from_utf8(crate::settings::testing::kept(window_takeover::SETTINGS_FILE).unwrap()).unwrap();
        assert_eq!(host.matches("use_game_windows=").count(), 1, "{host}");
        crate::settings::testing::reset(false);
        controls::reset_in_memory();
        window_takeover::forget_switch_for_test();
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
