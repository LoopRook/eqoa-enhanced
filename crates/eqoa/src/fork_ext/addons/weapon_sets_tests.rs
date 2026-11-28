// Code in this file published in EQOA Enhanced 0.4.5 or earlier is MIT (see NOTICE). LoopRook's additions first published in 0.4.6 or later are under the GNU Affero General Public License v3 or later (see LICENSE); upstream and third-party code stays under its own license.
use super::host::Host;

#[test]
fn weapon_sets_api_is_unavailable_without_native_data() {
    let host = Host::new().unwrap();
    host.execute("assert(eqoa and eqoa.WeaponSets, 'missing native API'); local w=eqoa.WeaponSets; assert(not w.IsAvailable()); assert(w.GetCount()==0); assert(w.GetSelected()==nil); assert(not w.Use(0)); assert(w.GetIcon(0)==nil)").unwrap();
}

#[test]
fn weapon_sets_api_returns_native_icons_selection_and_availability() {
    use super::{host::Snapshot, weapon_sets::WeaponSetsSnapshot};
    let host = Host::new().unwrap();
    let mut gear = crate::gear::Gear::default();
    gear.set(2, "Bow".into(), 7, u32::MAX);
    let inv = net::dump::ItemList {
        items: vec![net::dump::NetItem {
            item: net::dump::Item {
                id: 7,
                attack_type: 7,
                ..Default::default()
            },
            ..Default::default()
        }],
        ..Default::default()
    };
    let mut menus = crate::hudmenu::HudMenus::default();
    menus.menus[3].sel = 4;
    let native = WeaponSetsSnapshot::from_native(&gear, &inv, &menus, true, &Default::default(), 0);
    host.snapshot.set(Snapshot {
        weapon_sets: native,
        ..Default::default()
    });
    let icon = host.lua.create_table().unwrap();
    icon.set(
        "GetTexture",
        host.lua
            .create_function(|_, id: i32| Ok((id, 22, 22)))
            .unwrap(),
    )
    .unwrap();
    host.lua
        .set_named_registry_value("__forge_icon_mod", icon)
        .unwrap();
    host.lua
        .globals()
        .set("expected", gear.icon(2, &inv))
        .unwrap();
    host.execute("local w=eqoa.WeaponSets; assert(w.IsAvailable());assert(w.GetCount()==5);assert(w.GetSelected()==4);assert(w.IsEmpty(0));assert(not w.IsEmpty(2));assert(w.GetIcon(2)==expected);assert(w.GetIcon(0)==nil);assert(w.GetIcon(-1)==nil);assert(w.GetIcon(5)==nil);assert(w.GetName(2)=='Bow');assert(not w.Use(0));assert(not w.Use(5));assert(w.Use(2))").unwrap();
    assert_eq!(super::weapon_sets::take_pending(), vec![2]);
    assert!(
        !WeaponSetsSnapshot::from_native(&gear, &inv, &menus, false, &Default::default(), 0)
            .available
    );
    gear.on = false;
    assert!(
        !WeaponSetsSnapshot::from_native(&gear, &inv, &menus, true, &Default::default(), 0)
            .available
    );
}

#[test]
fn review_regression_weapon_sets_uses_native_bare_hands_word() {
    use super::{host::Snapshot, weapon_sets::WeaponSetsSnapshot};
    let host = Host::new().unwrap();
    let mut gear = crate::gear::Gear::default();
    gear.on = true;
    let mut lines = vec!["x"; 159];
    lines[158] = "server bare hands";
    let words = vi::strtab::StringTable::parse(lines.join("\n").as_bytes()).unwrap();
    let native = WeaponSetsSnapshot::from_native(
        &gear,
        &Default::default(),
        &Default::default(),
        true,
        &words,
        0,
    );
    host.snapshot.set(Snapshot {
        weapon_sets: native,
        ..Default::default()
    });
    host.execute("assert(eqoa.WeaponSets.GetName(4)=='server bare hands')")
        .unwrap();
}
