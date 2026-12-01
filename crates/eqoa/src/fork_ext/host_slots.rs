//! What this build gives the mod host: the mods it ships, the search toolbar's place, its version, the API names of
//! its own (`eqoa.actions.toggle_stats_box`) and its notes file, and the mods folder with those mods in it. The host reads `crate::modhost::build_slots` and knows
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
        extra_api: super::stats_box_action::install,
        honours: super::stats_box_action::honours,
        toggles: BUNDLED_TOGGLES,
        legacy_keys: LEGACY_KEYS,
        keys_taken: KEYS_TAKEN,
        scene_report,
        hud_right_side_names: &["stats_box"],
        #[cfg(test)]
        update_notes: "FORK-UPDATE-NOTES.md",
    });
}

/// The bundled mods' rows of this build's options page: (mod, setting, label, row id, default). Row 2000 was the stats
/// window mod's until it left the bundle (2026-11-27); it is not reused.
pub(crate) const BUNDLED_TOGGLES: &[crate::modhost::build_slots::BundledToggle] = &[
    ("eqoa_target_of_target", "target_of_target", "Target of Target", 2001, false),
    ("eqoa_mana_bars", "mana_bars", "Mana Bars", 2002, true),
    ("eqoa_hud_numbers", "hud_numbers", "HUD Numbers", 2003, true),
    ("eqoa_hud_numbers", "target_hp_percent", "Target HP %", 2004, true),
    ("eqoa_hud_numbers", "xp_details", "XP Details", 2005, true),
];

/// The keys the older client kept under `key.<name>=`, and the mods' own lines they became.
const LEGACY_KEYS: &[(&str, &str)] = &[
    ("key.stats_box=", "mod.eqoa_stats_box.toggle="),
    ("key.map_search=", "mod.eqoa_map_search.open="),
    ("key.map_stop=", "mod.eqoa_map_search.clear="),
];

/// Saved keys that were the default of a bundled binding until upstream's sync of 2026-11-25 gave the key to the game
/// (F4 is the Stat Window): Map Search's "Clear map guide" has none now.
const KEYS_TAKEN: &[(&str, &str, &str)] = &[("eqoa_map_search", "clear", "f4")];

/// The bundled Bag Viewer's rendered loot log, for the local scene runner (the host's `EQOA_SCENE_LOG=1`).
fn scene_report(lua_of: &dyn Fn(&str) -> Option<mlua::Lua>) {
    let Some(lua) = lua_of("eqoa_bag_viewer") else { return };
    let log = (|| -> mlua::Result<mlua::Table> {
        let require = lua.globals().get::<mlua::Function>("require")?;
        require.call::<mlua::Table>("bags")?.raw_get("log")
    })();
    match log {
        Ok(log) => {
            for row in log.sequence_values::<mlua::Table>().take(50).flatten() {
                if let Ok(text) = row.raw_get::<String>("text") {
                    crate::say(&format!("scene: Bag Viewer loot log {text}"));
                }
            }
        }
        Err(error) => crate::say(&format!("scene: Bag Viewer loot log unavailable: {error}")),
    }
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
/// own are absent they are MOVED across: the old line goes in the same write, so nothing can bring it back (a key the
/// host later drops, or Controls' Defaults, stays dropped). An old install's `keys.opt` is the host's to carry over first.
fn migrate_host_entries() {
    use crate::settings::{read_config, write_config};
    let _ = crate::modhost::controls::migrate_legacy_keys();
    let text = |name: &str| read_config(name).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    let mv = |from: &str, to: &str, lines: &[(&str, &str)]| {
        let mut old = text(from);
        let mut other = (from != to).then(|| text(to));
        let mut changed = false;
        for (was, is) in lines {
            let Some(i) = old.lines().position(|l| l.starts_with(was)) else { continue };
            let value = old.lines().nth(i).map_or("", |l| &l[was.len()..]).to_string();
            old = old.lines().enumerate().filter(|(k, _)| *k != i).map(|(_, l)| format!("{l}\n")).collect();
            let target = other.as_mut().unwrap_or(&mut old);
            if !target.lines().any(|l| l.starts_with(is)) {
                if !target.is_empty() && !target.ends_with('\n') {
                    target.push('\n');
                }
                target.push_str(&format!("{is}{value}\n"));
            }
            changed = true;
        }
        if changed {
            let _ = write_config(from, old.as_bytes());
            if let Some(other) = other {
                let _ = write_config(to, other.as_bytes());
            }
        }
    };
    mv("enhanced.opt", crate::modhost::api::window_takeover::SETTINGS_FILE, &[("use_game_windows=", "use_game_windows=")]);
    let keys = crate::modhost::controls::KEYS_FILE;
    mv(keys, keys, &[("mod.enhanced.mods_addons=", "mod.client.mods_addons="), ("migrated.enhanced.mods_addons=", "migrated.client.mods_addons=")]);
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
    /// The migration MOVES them, once: the old lines go in the same write, an entry the host already has is not overwritten,
    /// and what the host later drops (the old F10 default, Controls' Defaults) stays dropped on the next launch. The
    /// controls: without the migration the same config reads the defaults; a copy that leaves the old line behind brings the
    /// dropped key back on the second launch.
    #[test]
    fn an_earlier_builds_switch_and_key_are_moved_to_the_hosts_own_once() {
        use crate::modhost::{api::window_takeover, controls};
        let seed = |key: &str| {
            crate::settings::testing::reset(false);
            controls::reset_in_memory();
            window_takeover::forget_switch_for_test();
            crate::settings::testing::put("enhanced.opt", b"first_run_defaults_applied=on\nuse_game_windows=on\n");
            let keys = format!("mod.enhanced.mods_addons={key}\nmigrated.enhanced.mods_addons=marker\nmod.other.thing=f2\n");
            crate::settings::testing::put(controls::KEYS_FILE, keys.as_bytes());
        };
        let launch = |migrate: fn()| {
            controls::reset_in_memory();
            window_takeover::forget_switch_for_test();
            migrate();
            controls::register_manager_row();
            (window_takeover::use_game_windows(), controls::get_key(controls::MANAGER_ADDON, controls::MANAGER_ID))
        };
        let kept = |name: &str| String::from_utf8(crate::settings::testing::kept(name).unwrap()).unwrap();
        seed("shift+f9");
        assert_eq!(launch(|| {}), (false, Some("shift+f10".to_string())), "control: with no migration the host reads its defaults");
        seed("shift+f9");
        assert_eq!(launch(super::migrate_host_entries), (true, Some("shift+f9".to_string())), "the switch and the key came across");
        let keys = kept(controls::KEYS_FILE);
        assert!(!keys.contains("mod.enhanced.") && !keys.contains("migrated.enhanced."), "the old lines went: {keys}");
        assert!(keys.contains("migrated.client.mods_addons=marker") && keys.contains("mod.other.thing=f2"), "{keys}");
        assert!(!kept("enhanced.opt").contains("use_game_windows"), "the old switch went");
        // a second launch repeats nothing and overwrites nothing
        assert_eq!(launch(super::migrate_host_entries), (true, Some("shift+f9".to_string())));
        assert_eq!(kept(controls::KEYS_FILE).matches("mod.client.mods_addons=").count(), 1);
        // Controls' Defaults drops the key: the next launch does not bring it back
        controls::reset_defaults();
        assert_eq!(launch(super::migrate_host_entries).1, Some("shift+f10".to_string()), "a key dropped by Defaults stays dropped");
        // the old F10 default: the host drops it once (`KEYS_TAKEN_BY_THE_GAME`) and the second launch keeps it dropped
        seed("f10");
        assert_eq!(launch(super::migrate_host_entries).1, Some("shift+f10".to_string()), "launch 1: F10 is the game's, the key is the default");
        assert_eq!(launch(super::migrate_host_entries).1, Some("shift+f10".to_string()), "launch 2: it does not come back");
        // the control: a copy that keeps the old line brings the dropped key back on launch 2
        seed("f10");
        let copy_only = || {
            let old = String::from_utf8(crate::settings::testing::kept(controls::KEYS_FILE).unwrap()).unwrap();
            if !old.contains("mod.client.mods_addons=") && old.contains("mod.enhanced.mods_addons=f10") {
                crate::settings::testing::put(controls::KEYS_FILE, format!("{old}mod.client.mods_addons=f10\n").as_bytes());
            }
        };
        controls::reset_in_memory();
        copy_only();
        controls::register_manager_row();
        assert_eq!(controls::get_key(controls::MANAGER_ADDON, controls::MANAGER_ID), Some("shift+f10".to_string()));
        controls::reset_in_memory();
        copy_only();
        controls::register_manager_row();
        assert_eq!(controls::get_key(controls::MANAGER_ADDON, controls::MANAGER_ID), Some("f10".to_string()), "control: the copy-only version resurrects F10");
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
        assert_eq!(crate::modhost::tools::metadata_for_test("2000-01-01", true)["client_version"], want);
        assert!(crate::modhost::tools::metadata_for_test("2000-01-01", false)["client_version"].is_null(), "control: a file names no build");
    }

    /// The build gives the host its five option rows, its three older key names and the key the game took from Map Search.
    #[test]
    fn this_builds_slots_list_its_rows_and_keys() {
        super::slots();
        let rows = build_slots::toggles();
        assert_eq!(rows.iter().map(|r| r.3).collect::<Vec<_>>(), [2001, 2002, 2003, 2004, 2005]);
        assert_eq!(rows[1], ("eqoa_mana_bars", "mana_bars", "Mana Bars", 2002, true));
        assert_eq!(build_slots::legacy_keys().len(), 3);
        assert!(build_slots::legacy_keys().contains(&("key.map_search=", "mod.eqoa_map_search.open=")));
        assert_eq!(build_slots::keys_taken(), [("eqoa_map_search", "clear", "f4")]);
        // control: the neutral slots list none of them
        let _empty = Scoped::new(NEUTRAL);
        assert!(build_slots::toggles().is_empty() && build_slots::legacy_keys().is_empty() && build_slots::keys_taken().is_empty());
    }

    /// The build answers `hud.visible('stats_box')` as the HUD's right side being up, as `plain_play`; the host alone does not
    /// know the name (the control: neutral slots answer false for it, and still true for `plain_play`).
    #[test]
    fn this_build_names_the_right_side_of_the_hud_stats_box() {
        use crate::modhost::ui::hud_layout::{hud_element_visible as visible, set_hud_state};
        crate::hideui::show();
        set_hud_state(true, true, false, 0, 0);
        super::slots();
        assert!(visible("stats_box") && visible("plain_play"));
        set_hud_state(false, true, false, 0, 0);
        assert!(!visible("stats_box") && !visible("plain_play"), "down with the right side");
        set_hud_state(true, true, false, 0, 0);
        let _empty = Scoped::new(NEUTRAL);
        assert!(!visible("stats_box"), "control: the host alone does not know the name");
        assert!(visible("plain_play"));
    }
}
