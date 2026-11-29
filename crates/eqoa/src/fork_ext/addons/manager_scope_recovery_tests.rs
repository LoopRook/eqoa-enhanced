// Code in this file published in EQOA Enhanced 0.4.5 or earlier is MIT (see NOTICE). LoopRook's additions first published in 0.4.6 or later are under the GNU Affero General Public License v3 or later (see LICENSE); upstream and third-party code stays under its own license.
// Included in manager::tests: exercise the real lifecycle, Lua and GPU bridge.
#[test]
fn forge_recovery_caught_error_keeps_addon_running_and_warns_once() {
    let Some(mut gpu) = Gpu::new() else {
        return;
    };
    let root = Scratch::new();
    root.package(
        "caught",
        true,
        r#"
        ticks=(ticks or 0)+1
        if real_error then error('uncaught real error') end
        assert(not pcall(function()
            ImGui.Begin('caught window')
            ImGui.PushStyleColor(ImGuiCol.Text,1,0,0,1)
            error('caught before End')
        end))
    "#,
    );
    let mut manager = gpu.manager(&root.0, None);
    for _ in 0..5 {
        gpu.begin();
        let raw = gpu.context.as_raw();
        let before = unsafe { ((*raw).CurrentWindowStack.Size, (*raw).ColorStack.Size) };
        manager.frame(Snapshot::default());
        assert_eq!(
            unsafe { ((*raw).CurrentWindowStack.Size, (*raw).ColorStack.Size) },
            before
        );
        gpu.render();
        manager.after_render();
        assert_eq!(
            manager.entries[0].status,
            Status::Enabled,
            "{:?}",
            manager.diagnostics()
        );
    }
    assert_eq!(
        lua(&manager, "caught")
            .globals()
            .get::<i32>("ticks")
            .unwrap(),
        5
    );
    assert_eq!(
        manager
            .diagnostics()
            .iter()
            .filter(|d| d.phase == "imgui")
            .count(),
        1
    );
    let log = fs::read_to_string(root.0.join("addons_error.log")).unwrap();
    assert_eq!(log.matches("unbalanced ImGui stacks recovered").count(), 1);
    lua(&manager, "caught")
        .globals()
        .set("real_error", true)
        .unwrap();
    gpu.frame(&mut manager);
    assert_eq!(
        manager.entries[0].status,
        Status::Failed,
        "an escaping Lua error must remain fatal"
    );
}

#[test]
fn forge_recovery_distinct_leaks_have_distinct_bounded_diagnostics() {
    let Some(mut gpu) = Gpu::new() else {
        return;
    };
    let root = Scratch::new();
    root.package(
        "caught",
        true,
        r#"
        ticks=(ticks or 0)+1
        assert(not pcall(function()
            ImGui.Begin('caught window')
            if ticks>2 then ImGui.BeginGroup() end
            error('caught')
        end))
    "#,
    );
    let mut manager = gpu.manager(&root.0, None);
    for _ in 0..6 {
        gpu.frame(&mut manager);
        assert_eq!(manager.entries[0].status, Status::Enabled);
    }
    let warnings: Vec<_> = manager
        .diagnostics()
        .iter()
        .filter(|d| d.phase == "imgui")
        .collect();
    assert_eq!(warnings.len(), 2, "{warnings:?}");
    assert!(warnings.iter().any(|d| d.message.contains("Group")));
}


#[test]
fn failed_option_saves_reach_manager_and_error_log_without_changing_switch() {
    crate::settings::testing::reset(false);
    super::super::options::reset_in_memory();
    let Some(mut gpu) = Gpu::new() else {
        return;
    };
    let root = Scratch::new();
    let config = Scratch::new();
    root.package(
        "save_failure",
        true,
        r#"
        eqoa.options.toggle({id='switch',label='Save Test',default=false})
        if attempt then
            local ok,err=eqoa.options.set('switch',true)
            assert(ok==nil and err.code=='io_error')
            assert(eqoa.options.get('switch')==false)
        end
    "#,
    );
    let mut manager = gpu.manager(&root.0, Some(config.0.clone()));
    gpu.frame(&mut manager);
    let key = super::super::storage::Storage::key_for_addon_id("save_failure");
    let blocked = config.0.join("addons").join(format!("{key}.json"));
    fs::create_dir_all(&blocked).unwrap();
    let (_, item) =
        super::super::options::register_toggle("save_failure", "switch", "Save Test", false);
    assert!(!super::super::options::toggle_by_item(item));
    // Drain the Controls failure alone, before Lua can generate its own error.
    gpu.frame(&mut manager);
    assert_eq!(super::super::options::value_by_item(item), Some(false));
    assert!(
        manager
            .diagnostics()
            .iter()
            .any(|d| d.id.as_deref() == Some("save_failure")
                && d.message.contains("eqoa.options.set")
                && d.message.contains("io_error"))
    );
    let log = fs::read_to_string(root.0.join("addons_error.log")).unwrap();
    assert!(
        log.contains("save_failure")
            && log.contains("eqoa.options.set")
            && log.contains("io_error")
    );
    assert_eq!(
        manager.entries[0].status,
        Status::Enabled,
        "a reported save failure must not kill the addon"
    );
    lua(&manager, "save_failure")
        .globals()
        .set("attempt", true)
        .unwrap();
    gpu.frame(&mut manager);
    assert_eq!(super::super::options::value_by_item(item), Some(false));
    assert_eq!(manager.entries[0].status, Status::Enabled);
    // Positive control uses the same registered UI row and persisted file.
    fs::remove_dir(&blocked).unwrap();
    lua(&manager, "save_failure")
        .globals()
        .set("attempt", false)
        .unwrap();
    assert!(super::super::options::toggle_by_item(item));
    lua(&manager, "save_failure")
        .load("assert(eqoa.options.get('switch')==true)")
        .exec()
        .unwrap();
    assert!(blocked.is_file());
    manager.shutdown();
    super::super::options::set_storage_root(None);
    crate::settings::testing::reset(false);
}
