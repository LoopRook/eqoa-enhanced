    #[test]
    fn review_key_migration_keeps_existing_mod_collision() {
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
    fn migration_keeps_rebound_search_and_stop_keys() {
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
    /// A saved key is the player's, whatever the game has since taken: a saved F10 for the Mods & Addons row and a saved
    /// F4 for a mod's binding are neither dropped nor marked, and the file is not written by registering. The control: a
    /// key bound in Controls is written as `mod.<mod>.<binding>=<key>` and nothing else.
    #[test]
    fn a_saved_key_is_left_as_the_player_saved_it() {
        crate::modhost::build_slots::use_test_build();
        crate::settings::testing::reset(false);
        reset_in_memory();
        let saved = format!("mod.{}.mods_addons=f10
mod.eqoa_map_search.clear=f4
", MANAGER_ADDON);
        crate::settings::testing::put(KEYS_FILE, saved.as_bytes());
        register_manager_row();
        register("eqoa_map_search", "clear", "", "Clear map guide");
        let kept = String::from_utf8(crate::settings::testing::kept(KEYS_FILE).unwrap()).unwrap();
        assert_eq!(kept, saved, "registering writes nothing and marks nothing");
        assert!(!kept.contains("migrated."), "{kept}");
        assert!(set_key("eqoa_map_search", "clear", "f6"));
        let after = String::from_utf8(crate::settings::testing::kept(KEYS_FILE).unwrap()).unwrap();
        assert!(after.contains("mod.eqoa_map_search.clear=f6
") && !after.contains("migrated."), "control: {after}");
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

