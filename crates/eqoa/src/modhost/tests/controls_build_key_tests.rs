    #[test]
    fn round4b_review_key_migration_keeps_existing_mod_collision() {
        crate::modhost::build_slots::use_test_build();
        let mut files = std::collections::HashMap::new();
        migrate_key_text(
            b"key.map_search=f8\n",
            b"mod.third_party.open=f8\n",
            |name, bytes| {
                files.insert(name.to_string(), bytes.to_vec());
                Ok(())
            },
        )
        .unwrap();
        let saved = String::from_utf8(files[KEYS_FILE].clone()).unwrap();
        assert!(
            saved.contains("mod.third_party.open=f8\n"),
            "another mod's explicit binding was overwritten"
        );
        assert!(
            saved.contains("mod.eqoa_map_search.open=f8\n"),
            "the player's rebound search key was lost"
        );
        assert_eq!(saved.lines().count(), 2);
        assert!(files[LEGACY_KEYS_FILE].is_empty());
    }
    #[test]
    fn round4b_migration_keeps_rebound_search_and_stop_keys() {
        crate::modhost::build_slots::use_test_build();
        let legacy = b"key.map_search=f8\nkey.map_stop=f9\nkey.jump=space\n";
        let mut files = std::collections::HashMap::new();
        migrate_key_text(legacy, b"mod.eqoa_map_search.clear=\n", |name, bytes| {
            files.insert(name.to_string(), bytes.to_vec());
            Ok(())
        })
        .unwrap();
        let saved = String::from_utf8(files[KEYS_FILE].clone()).unwrap();
        assert!(saved.contains("mod.eqoa_map_search.open=f8\n"));
        assert!(saved.contains("mod.eqoa_map_search.clear=\n"));
        assert!(!saved.contains("clear=f9"));
        assert_eq!(files[LEGACY_KEYS_FILE], b"key.jump=space\n");
        let mut writes = 0;
        migrate_key_text(b"key.jump=space\n", saved.as_bytes(), |_, _| {
            writes += 1;
            Ok(())
        })
        .unwrap();
        assert_eq!(writes, 0, "unrelated keys never trigger a migration write");
    }
    /// F10 and F4 belong to the game now. A saved F10 for the Mods & Addons row and a saved
    /// F4 for Map Search's "Clear map guide" (the old defaults) go back to their defaults while the game has the key; a key
    /// the player chose, or one the game gave up, stays.
    #[test]
    fn sync_old_default_keys_the_game_has_now_go_back_to_their_defaults() {
        crate::modhost::build_slots::use_test_build();
        crate::settings::testing::reset(false);
        reset_in_memory();
        crate::settings::testing::put(KEYS_FILE, format!("mod.{}.mods_addons=f10
mod.eqoa_map_search.clear=f4
mod.eqoa_map_search.open=f4
", MANAGER_ADDON).as_bytes());
        register_manager_row();
        register("eqoa_map_search", "clear", "", "Clear map guide");
        register("eqoa_map_search", "open", "f2", "Open");
        assert_eq!(get_key(MANAGER_ADDON, MANAGER_ID).as_deref(), Some("shift+f10"));
        assert_eq!(get_key("eqoa_map_search", "clear").as_deref(), Some(""), "unbound by default");
        assert_eq!(get_key("eqoa_map_search", "open").as_deref(), Some("f4"), "control: another binding's saved key is the player's, kept");
        let kept = String::from_utf8(crate::settings::testing::kept(KEYS_FILE).unwrap()).unwrap();
        assert!(!kept.contains("mods_addons=f10") && !kept.contains("clear=f4"), "{kept}");
        // control: a key the player chose stays
        reset_in_memory();
        crate::settings::testing::put(KEYS_FILE, format!("mod.{}.mods_addons=f8
mod.eqoa_map_search.clear=f6
", MANAGER_ADDON).as_bytes());
        register_manager_row();
        register("eqoa_map_search", "clear", "", "Clear map guide");
        assert_eq!(get_key(MANAGER_ADDON, MANAGER_ID).as_deref(), Some("f8"));
        assert_eq!(get_key("eqoa_map_search", "clear").as_deref(), Some("f6"));
        crate::settings::testing::reset(false);
        reset_in_memory();
    }
    /// M3 of the delta review: the drop of an old saved F10 / F4 happens once. After the first run a key the
    /// player binds (F10 for Mods & Addons in the PC interface) is never taken again, not at a restart in the other
    /// interface and not at one in the same. Negative control (run red): with the marker ignored, the Controller
    /// restart (where the game's Settings has F10 too) wiped the player's own F10.
    #[test]
    fn sync_the_old_key_drop_is_once_and_a_later_f10_in_either_interface_stays() {
        crate::modhost::build_slots::use_test_build();
        interface(true);
        crate::settings::testing::put(KEYS_FILE, format!("mod.{}.mods_addons=f10
mod.eqoa_map_search.clear=f4
", MANAGER_ADDON).as_bytes());
        register_manager_row();
        register("eqoa_map_search", "clear", "", "Clear map guide");
        assert_eq!(get_key(MANAGER_ADDON, MANAGER_ID).as_deref(), Some("shift+f10"), "the first run drops the old save");
        let first = String::from_utf8(crate::settings::testing::kept(KEYS_FILE).unwrap()).unwrap();
        assert!(!first.contains(&format!("mod.{}.mods_addons=", MANAGER_ADDON)) && !first.contains("clear=f4"), "{first}");
        assert!(first.contains(&format!("migrated.{}.mods_addons=", MANAGER_ADDON)) && first.contains("migrated.eqoa_map_search.clear="), "{first}");
        // the player now binds F10 and F4 himself, in the PC interface
        assert!(set_key(MANAGER_ADDON, MANAGER_ID, "f10"));
        assert!(set_key("eqoa_map_search", "clear", "f4"));
        for pc in [false, true, false] {
            // a restart in the other interface, then back (the files stay: not `interface()`)
            crate::settings::set_ui_mode(pc).unwrap();
            reset_in_memory();
            register_manager_row();
            register("eqoa_map_search", "clear", "", "Clear map guide");
            let kept = String::from_utf8(crate::settings::testing::kept(KEYS_FILE).unwrap()).unwrap();
            assert!(kept.contains(&format!("mod.{}.mods_addons=f10", MANAGER_ADDON)) && kept.contains("mod.eqoa_map_search.clear=f4"), "pc={pc}: {kept}");
        }
        crate::settings::testing::reset(false);
        reset_in_memory();
    }
    /// The first run in the Controller interface drops the old default too (the game has F10 there as well), and the
    /// marker is written even for a binding that had nothing saved, so a key bound later is the player's.
    #[test]
    fn sync_the_old_key_drop_also_runs_first_in_the_controller_and_marks_a_binding_with_no_save() {
        crate::modhost::build_slots::use_test_build();
        interface(false);
        crate::settings::testing::put(KEYS_FILE, format!("mod.{}.mods_addons=f10
", MANAGER_ADDON).as_bytes());
        register_manager_row();
        register("eqoa_map_search", "clear", "", "Clear map guide");
        assert_eq!(get_key(MANAGER_ADDON, MANAGER_ID).as_deref(), Some("shift+f10"));
        let kept = String::from_utf8(crate::settings::testing::kept(KEYS_FILE).unwrap()).unwrap();
        assert!(kept.contains("migrated.eqoa_map_search.clear="), "a binding with no saved key is marked too: {kept}");
        assert!(set_key("eqoa_map_search", "clear", "f4"));
        reset_in_memory();
        register_manager_row();
        register("eqoa_map_search", "clear", "", "Clear map guide");
        assert_eq!(get_key("eqoa_map_search", "clear").as_deref(), Some("f4"), "a later F4 stays");
        crate::settings::testing::reset(false);
        reset_in_memory();
    }
    #[test]
    fn legacy_mod_key_migration_writes_destination_before_cleanup_and_retries() {
        crate::modhost::build_slots::use_test_build();
        use std::collections::HashMap;
        let old = b"key.jump=space\nmod.third_party.open=f9\nkey.stats_box=j\nmod.eqoa_stats_box.toggle=f8\n";
        let saved = b"mod.third_party.open=f12\nmod.another.open=\n";
        for fail_at in [1, 2, usize::MAX] {
            let mut files = HashMap::from([
                (LEGACY_KEYS_FILE, old.to_vec()),
                (KEYS_FILE, saved.to_vec()),
            ]);
            let mut writes = Vec::new();
            let result = migrate_key_text(old, saved, |file, bytes| {
                writes.push(file.to_string());
                if writes.len() == fail_at {
                    return Err("injected write failure".into());
                }
                files.insert(
                    if file == KEYS_FILE {
                        KEYS_FILE
                    } else {
                        LEGACY_KEYS_FILE
                    },
                    bytes.to_vec(),
                );
                Ok(())
            });
            assert_eq!(writes[0], KEYS_FILE, "new store is always written first");
            assert_eq!(result.is_err(), fail_at != usize::MAX);
            if fail_at != usize::MAX {
                assert_eq!(
                    files[LEGACY_KEYS_FILE], old,
                    "failure keeps every old binding"
                );
            }
            if fail_at == 1 {
                assert_eq!(
                    writes.len(),
                    1,
                    "cleanup must not run after destination failure"
                );
                assert_eq!(files[KEYS_FILE], saved);
            }
            // A second start must safely finish either partially completed migration.
            let legacy = files[LEGACY_KEYS_FILE].clone();
            let destination = files[KEYS_FILE].clone();
            migrate_key_text(&legacy, &destination, |file, bytes| {
                files.insert(
                    if file == KEYS_FILE {
                        KEYS_FILE
                    } else {
                        LEGACY_KEYS_FILE
                    },
                    bytes.to_vec(),
                );
                Ok(())
            })
            .unwrap();
            assert_eq!(files[LEGACY_KEYS_FILE], b"key.jump=space\n");
            let destination = String::from_utf8(files[KEYS_FILE].clone()).unwrap();
            assert!(
                destination.contains("mod.eqoa_stats_box.toggle=f8\n"),
                "explicit old mod key wins over legacy Stats row"
            );
            assert!(
                destination.contains("mod.third_party.open=f12\n"),
                "already saved mod choice wins"
            );
            assert!(
                destination.contains("mod.another.open=\n"),
                "explicitly unbound values survive"
            );
            assert!(!destination.contains("key.stats_box="));
        }
    }

