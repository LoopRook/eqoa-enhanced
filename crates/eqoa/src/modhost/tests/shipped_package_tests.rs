    /// A bundled package whose files are the shipped ones re-adopts the wider grants a new
    /// release gives it, silently, and stays as the player had it; the same package with an edited file, or a
    /// third-party package borrowing a bundled id, is asked again like any other.
    #[test]
    fn round7c_shipped_bundled_package_adopts_its_own_wider_grants() {
        let Some(gpu) = Gpu::new() else {
            eprintln!("SKIP round7c bundled exemption: no GPU adapter");
            return;
        };
        let config = Scratch::new();
        let mods = Scratch::new();
        crate::test_build::bundled::install_bundled_mods(&mods.0, Some(&config.0)).unwrap();
        // (a disabled bundled package: Target of Target; the stats window mod played this part until it left the bundle, )
        round7c_bind_older_release(&config.0, &mods.0, &[("eqoa_bag_viewer", true), ("eqoa_target_of_target", false)]);
        let manager = gpu.manager(&mods.0, Some(config.0.clone()));
        let entry = |id: &str| manager.entries().iter().find(|e| e.metadata.id == id).unwrap().enabled_intent;
        assert!(entry("eqoa_bag_viewer"), "the shipped package stays enabled");
        assert!(!entry("eqoa_target_of_target"), "and a disabled one stays disabled");
        assert!(!round7c_permissions_line(&manager, "eqoa_bag_viewer"), "{:?}", manager.diagnostics());
        assert!(!round7c_permissions_line(&manager, "eqoa_target_of_target"), "{:?}", manager.diagnostics());
        drop(manager);

        // the player edited a shipped file: no longer the shipped package
        let edited = crate::test_build::bundled::EMBEDDED_FILES
            .iter()
            .find(|f| f.package == "eqoa_bag_viewer" && f.path.ends_with(".lua"))
            .unwrap();
        let path = mods.0.join(edited.path);
        let mut bytes = fs::read(&path).unwrap();
        bytes.extend_from_slice(b"\n-- edited by the player\n");
        fs::write(&path, bytes).unwrap();
        round7c_bind_older_release(&config.0, &mods.0, &[("eqoa_bag_viewer", true)]);
        let manager = gpu.manager(&mods.0, Some(config.0.clone()));
        let bag = manager.entries().into_iter().find(|e| e.metadata.id == "eqoa_bag_viewer").unwrap();
        assert!(!bag.enabled_intent, "an edited bundled package is asked again");
        assert!(round7c_permissions_line(&manager, "eqoa_bag_viewer"), "{:?}", manager.diagnostics());
        drop(manager);

        // a third-party package that copies the shipped files and id into its own folder
        let other_config = Scratch::new();
        let other = Scratch::new();
        let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../bundled-mods/eqoa_bag_viewer");
        copy_tree(&from, &other.0.join("bag_viewer_copy"));
        round7c_bind_older_release(&other_config.0, &other.0, &[("eqoa_bag_viewer", true)]);
        let manager = gpu.manager(&other.0, Some(other_config.0.clone()));
        let copy = manager.entries().into_iter().find(|e| e.metadata.id == "eqoa_bag_viewer").unwrap();
        assert!(!copy.enabled_intent, "a borrowed bundled id gets no exemption");
        assert!(round7c_permissions_line(&manager, "eqoa_bag_viewer"), "{:?}", manager.diagnostics());
    }
    /// The exemption holds only for the exact shipped package, at the bundled install
    /// location, with exactly the shipped files, and with discovery's manifest and entry among them.
    #[test]
    fn round7c_bundled_exemption_only_for_the_exact_shipped_package() {
        let Some(gpu) = Gpu::new() else {
            eprintln!("SKIP round7c exact shipped package: no GPU adapter");
            return;
        };
        let asked = (false, true);
        assert_eq!(round7c_bundle_case(&gpu, "eqoa_bag_viewer", true, |_| {}), (true, false), "the shipped package");
        assert_eq!(
            round7c_bundle_case(&gpu, "eqoa_bag_viewer", true, |m| round7c_hijack(&m.join("eqoa_bag_viewer"), "eqoa_bag_viewer")),
            asked,
            "scenario A, native: shipped files untouched, a manifest.json and entry added"
        );
        assert_eq!(
            round7c_bundle_case(&gpu, "eqoa_bag_viewer", true, |m| {
                fs::write(m.join("eqoa_bag_viewer/modules/extra.lua"), "-- added\n").unwrap()
            }),
            asked,
            "an extra file in a subfolder"
        );
        assert_eq!(
            round7c_bundle_case(&gpu, "eqoa_bag_viewer", true, |m| {
                fs::remove_file(m.join("eqoa_bag_viewer/README.md")).unwrap()
            }),
            asked,
            "a shipped file missing"
        );
    }
    #[test]
    fn disabled_bundled_hud_mod_removes_option_key_rows_and_drawing() {
        let _gpu = crate::GPU_TEST.lock().unwrap_or_else(|e| e.into_inner());
        let Some(mut gpu) = Gpu::new() else { return };
        let scripts = Scratch::new();
        let config = Scratch::new();
        let ids = [
            "eqoa_stats_box",
            "eqoa_target_of_target",
            "eqoa_mana_bars",
            "eqoa_hud_numbers",
        ];
        // the three bundled HUD mods and the stats window mod, now an example: the one of the four with a
        // Controls row, so it is the case that the row goes when the mod is turned off
        for file in crate::test_build::example_mods::with_bundled() {
            if ids
                .iter()
                .any(|id| file.path.starts_with(&format!("{id}/")))
            {
                let path = scripts.0.join(file.path);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, file.data).unwrap();
            }
        }
        crate::modhost::ui::toggles::reset_in_memory();
        crate::modhost::controls::reset_in_memory();
        let mut manager = gpu.manager(&scripts.0, Some(config.0.clone()));
        crate::modhost::api::core::CORE.with(|c| c.borrow_mut().view.in_world = true);
        crate::modhost::ui::hud_layout::set_hud_state(true, true, false, 93, 20);
        gpu.frame(&mut manager);
        assert_eq!(crate::modhost::controls::extra_rows(), 1);
        for (id, assertion) in [
            (
                "eqoa_stats_box",
                "assert(eqoa.options.get('stats_box')==false)",
            ),
            (
                "eqoa_target_of_target",
                "assert(eqoa.options.get('target_of_target')==false)",
            ),
            (
                "eqoa_mana_bars",
                "assert(eqoa.options.get('mana_bars')==true)",
            ),
            (
                "eqoa_hud_numbers",
                "assert(eqoa.options.get('hud_numbers') and eqoa.options.get('xp_details') and eqoa.options.get('target_hp_percent'))",
            ),
        ] {
            lua(&manager, id).load(assertion).exec().unwrap();
        }
        for id in ids {
            // the mod's own rows as it registered them: the fixed bundled ones and the dynamic ones (the stats window mod's, an
            // example mod since is dynamic): never an empty list, so the checks below are never vacuous
            let items = crate::modhost::ui::toggles::item_ids_of(id);
            assert!(!items.is_empty(), "{id} registered its option rows");
            assert!(
                items
                    .iter()
                    .all(|item| crate::modhost::ui::toggles::active_mod_item_ids().contains(item)),
                "{id}: its rows are on the build's options page while it is on"
            );
            crate::modhost::api::core::CORE.with(|c| c.borrow_mut().view.in_world = true);
            lua(&manager, id)
                .load("assert(eqoa.hud.panel({x=200,y=54,w=148,h=132}))")
                .exec()
                .unwrap();
            crate::modhost::ui::hud_layer::MOD_QUEUES
                .with(|q| assert!(!q.borrow()[id].is_empty(), "drawing before disable"));
            manager.queue(Command::Enable(id.into(), false));
            gpu.frame(&mut manager);
            assert!(
                items
                    .iter()
                    .all(|item| !crate::modhost::ui::toggles::active_mod_item_ids().contains(item))
            );
            crate::modhost::ui::hud_layer::MOD_QUEUES.with(|q| {
                assert!(
                    q.borrow().get(id).is_none_or(Vec::is_empty),
                    "no drawing after disable"
                )
            });
            if id == "eqoa_stats_box" {
                assert_eq!(crate::modhost::controls::extra_rows(), 0);
            }
        }
        assert!(
            manager.diagnostics().is_empty(),
            "{:?}",
            manager.diagnostics()
        );
        manager.shutdown();
        crate::modhost::ui::toggles::set_storage_root(None);
    }
