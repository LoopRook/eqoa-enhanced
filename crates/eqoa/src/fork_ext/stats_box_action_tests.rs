// Copyright LoopRook. SPDX-License-Identifier: AGPL-3.0-or-later
//! `eqoa.actions.toggle_stats_box()`, the build's own action (`stats_box_action`), and the names the build adds to the
//! mods' API. Moved from the host's tests when the names left the host: the host registers none of them.
use crate::modhost::vm::host::Host;

// Package metadata supplies identity exactly as discovery does in production.
fn option_test_host(id: &str) -> Host {
    option_test_host_with(id, &[])
}

/// The same host with the capabilities its manifest asks for.
fn option_test_host_with(id: &str, capabilities: &[&str]) -> Host {
    use crate::modhost::vm::discovery::{DiscoveredAddon, EntryMode};
    let root = std::env::temp_dir().join(format!("eqoa-option-test-mod-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("main.lua"), "-- fixture").unwrap();
    Host::for_addon(&DiscoveredAddon {
        id: id.into(),
        name: id.into(),
        entry: root.join("main.lua"),
        script_root: root.clone(),
        package_root: root.clone(),
        module_dirs: vec![root.clone()],
        resource_dirs: vec![root],
        api: Some("eqoa/1".into()),
        entry_mode: EntryMode::Once,
        capabilities_declared: true,
        requested_capabilities: capabilities.iter().map(|c| c.to_string()).collect(),
        extensions: Default::default(),
        initially_enabled: true,
        mods_root: None,
    })
    .unwrap()
}

fn status(host: &Host, path: &str) -> String {
    host.lua
        .load(format!("return eqoa.capabilities.get('{path}').status"))
        .eval()
        .unwrap()
}

#[test]
fn the_stats_box_action_reports_a_failed_save_and_works_once_storage_is_writable() {
    crate::fork_ext::host_slots::slots();
    crate::modhost::ui::toggles::set_storage_root(None);
    crate::settings::testing::reset(true);
    crate::modhost::ui::toggles::reset_in_memory();
    let denied = option_test_host("eqoa_stats_box");
    denied
        .execute(
            r#"
        local direct,direct_err = eqoa.actions.toggle_stats_box()
        assert(direct == nil and direct_err.code == 'permission_denied')
    "#,
        )
        .unwrap();
    let mut cap_addon = crate::modhost::vm::discovery::DiscoveredAddon {
        id: "eqoa_stats_box".into(),
        name: "eqoa_stats_box".into(),
        entry: std::env::temp_dir().join("eqoa-option-test-eqoa_stats_box").join("main.lua"),
        script_root: std::env::temp_dir().join("eqoa-option-test-eqoa_stats_box"),
        package_root: std::env::temp_dir().join("eqoa-option-test-eqoa_stats_box"),
        module_dirs: vec![std::env::temp_dir().join("eqoa-option-test-eqoa_stats_box")],
        resource_dirs: vec![std::env::temp_dir().join("eqoa-option-test-eqoa_stats_box")],
        api: Some("eqoa/1".into()),
        entry_mode: crate::modhost::vm::discovery::EntryMode::Once,
        capabilities_declared: true,
        requested_capabilities: vec!["eqoa.actions.toggle_stats_box".into()],
        extensions: Default::default(),
        initially_enabled: true,
        mods_root: None,
    };
    let host = Host::for_addon(&cap_addon).unwrap();
    cap_addon.requested_capabilities.clear();
    host.execute(
        r#"
        eqoa.options.toggle({id='stats_box',default=false})
        local ok,err = eqoa.options.set('stats_box',true)
        assert(ok == nil and err.code == 'io_error')
        assert(eqoa.options.get('stats_box') == false)
        local direct,direct_err = eqoa.actions.toggle_stats_box()
        assert(direct == nil and direct_err.code == 'io_error')
        eqoa.input.bind({id='toggle',label='Toggle Stats',default_key='b'}, function()
            last_state, last_action_err = eqoa.actions.toggle_stats_box()
        end)
    "#,
    )
    .unwrap();
    // the mod's option row: an ordinary mod option since the stats window mod left the bundle (2026-11-27; it had the fixed item 2000)
    let item = crate::modhost::ui::toggles::register_toggle("eqoa_stats_box", "stats_box", "stats_box", false).1;
    assert!(item > 2005, "a dynamic row, not the retired 2000: {item}");
    crate::modhost::api::core::CORE.with(|c| {
        c.borrow_mut().emit(
            "input.key",
            serde_json::json!({"key":"b","down":true,"repeat":false,"synthetic":false,"text":""}),
        )
    });
    crate::modhost::api::events::dispatch(&host).unwrap();
    host.execute(
        "assert(last_state == nil and last_action_err.code == 'io_error');assert(eqoa.options.get('stats_box') == false)",
    )
    .unwrap();
    assert!(!crate::modhost::ui::toggles::toggle_by_item(item));
    assert_eq!(crate::modhost::ui::toggles::value_by_item(item), Some(false));
    assert!(!crate::modhost::ui::toggles::set_toggle(
        "eqoa_stats_box",
        "stats_box",
        true
    ));
    assert_eq!(
        crate::modhost::ui::toggles::get_toggle("eqoa_stats_box", "stats_box"),
        Some(false)
    );
    // the mod's option is its own: the game's own Stat Window setting is never touched by it
    assert!(!crate::settings::stat_window(), "the game's own Stat Window setting is untouched");
    let logs = host.drain_logs().unwrap();
    assert!(
        logs.iter()
            .any(|line| line.contains("eqoa.options.set") && line.contains("io_error"))
    );
    assert!(logs.iter().any(|line| line.contains("eqoa.actions.toggle_stats_box") && line.contains("io_error")));

    // Positive control: the same API and Controls row work once storage is writable.
    crate::settings::testing::reset(false);
    // testing::reset clears bindpage in memory; re-register the Controls bind as the client session would.
    crate::modhost::controls::register("eqoa_stats_box", "toggle", "b", "Toggle Stats");
    for expected in [true, false] {
        crate::modhost::api::core::CORE.with(|c| {
            c.borrow_mut().emit(
                "input.key",
                serde_json::json!({"key":"b","down":true,"repeat":false,"synthetic":false,"text":""}),
            )
        });
        crate::modhost::api::events::dispatch(&host).unwrap();
        host.execute(&format!(
            "assert(last_state == {expected} and last_action_err == nil)"
        ))
        .unwrap();
    }
    host.execute(
        r#"
        local ok,save_err = eqoa.options.set('stats_box',true)
        assert(ok == true and save_err == nil)
    "#,
    )
    .unwrap();
    assert!(crate::modhost::ui::toggles::toggle_by_item(item));
    assert_eq!(crate::modhost::ui::toggles::value_by_item(item), Some(false));
    crate::modhost::ui::toggles::reset_in_memory();
    crate::settings::testing::reset(false);
}


#[test]
fn stats_box_status_message_matches_the_saved_state() {
    assert_eq!(
        super::stats_box_action::stats_box_message(true),
        "stats window shown"
    );
    assert_eq!(
        super::stats_box_action::stats_box_message(false),
        "stats window hidden"
    );
}


/// A mod other than the Stats Box example is denied the action even when it declares the capability: the check that
/// answers is the owner check (`belongs to eqoa_stats_box`), not the missing declaration. The controls: the same mods
/// without the declaration are told the declaration is missing (a different message), and the Stats Box mod with the
/// declaration is not denied by the owner check. Without the owner check in the action, the first loop fails.
#[test]
fn another_mod_is_denied_the_stats_box_action() {
    crate::fork_ext::host_slots::slots();
    crate::settings::testing::reset(false);
    crate::modhost::ui::toggles::set_storage_root(None);
    crate::modhost::ui::toggles::reset_in_memory();
    let call = "local v, e = eqoa.actions.toggle_stats_box(); assert(v == nil, 'the action ran'); assert(e.code == 'permission_denied', tostring(e.code)); assert(e.message:find('%s', 1, true), e.message)";
    for id in ["test", "mod", "third_party"] {
        // declared: only the owner check can deny it
        let declared = option_test_host_with(id, &["eqoa.actions.toggle_stats_box"]);
        declared.execute(&call.replace("%s", "belongs to eqoa_stats_box")).unwrap();
        // control: not declared, the denial is the missing declaration
        let undeclared = option_test_host(id);
        undeclared.execute(&call.replace("%s", "requires capability")).unwrap();
        undeclared
            .execute("local _, e = eqoa.actions.toggle_stats_box(); assert(not e.message:find('belongs to eqoa_stats_box', 1, true), e.message)")
            .unwrap();
    }
    // control: the owner with the declaration passes the owner check (it may fail later, in storage, never as a denial of owner)
    let owner = option_test_host_with("eqoa_stats_box", &["eqoa.actions.toggle_stats_box"]);
    owner
        .execute("local _, e = eqoa.actions.toggle_stats_box(); assert(e == nil or not e.message:find('belongs to eqoa_stats_box', 1, true), tostring(e and e.message))")
        .unwrap();
    crate::modhost::ui::toggles::reset_in_memory();
    crate::settings::testing::reset(false);
}

/// The names the build adds are bound because they are described, and noted as the build's: `eqoa.ChatHistory` and the
/// Stats Box action are in the build's own names and `api::build_names` has exactly them. The control: a host with the
/// slots empty has neither name and notes none.
#[test]
fn the_builds_names_are_bound_described_and_noted_as_the_builds() {
    crate::fork_ext::host_slots::slots();
    let host = Host::new().unwrap();
    for (path, lua) in [("eqoa.ChatHistory", "eqoa.ChatHistory"), ("eqoa.actions.toggle_stats_box", "eqoa.actions.toggle_stats_box")] {
        let bound: bool = host.lua.load(format!("return {lua} ~= nil")).eval().unwrap();
        assert_eq!((bound, status(&host, path).as_str()), (true, "supported"), "{path}");
    }
    let noted: Vec<String> = crate::modhost::api::build_names(&host.lua).into_iter().collect();
    assert_eq!(noted, ["eqoa.ChatHistory", "eqoa.actions.toggle_stats_box"]);
    // the control: the same host with the slots empty
    let _empty = crate::modhost::build_slots::Scoped::new(crate::modhost::build_slots::NEUTRAL);
    let plain = Host::new().unwrap();
    let bound: bool = plain.lua.load("return eqoa.ChatHistory ~= nil or eqoa.actions.toggle_stats_box ~= nil").eval().unwrap();
    assert!(!bound, "no slot, no name");
    assert!(crate::modhost::api::build_names(&plain.lua).is_empty(), "and none noted");
    for name in ["eqoa.ChatHistory", "eqoa.actions.toggle_stats_box"] {
        let has: bool = plain.lua.load(format!("return eqoa.capabilities.has('{name}')")).eval().unwrap();
        assert!(!has, "{name} is not a supported name with no slot");
    }
    assert!(!crate::modhost::build_slots::honours("eqoa.actions.toggle_stats_box"), "no slot honours it in a manifest");
    drop(_empty);
    crate::fork_ext::host_slots::slots();
    assert!(crate::modhost::build_slots::honours("eqoa.actions.toggle_stats_box"), "control: this build's slot does");
}
