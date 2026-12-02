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
