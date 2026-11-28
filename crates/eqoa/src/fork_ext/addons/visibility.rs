// Code in this file published in EQOA Enhanced 0.4.5 or earlier is MIT (see NOTICE). LoopRook's additions first published in 0.4.6 or later are under the GNU Affero General Public License v3 or later (see LICENSE); upstream and third-party code stays under its own license.
//! Managed desired visibility is separate from the standalone effective registry.
use super::{
    health::{self, HealthBarClaimsRegistry, HealthSnapshot, InstanceToken},
    host::Host,
};
use mlua::Value;
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    rc::Rc,
};

pub const ALL_UI_ELEMENTS: &[&str] = &[
    "health_bar",
    "power_bar",
    "main_exp_bar",
    "secondary_exp_bar",
    "compass_face",
    "compass_back",
    "target_nameplate",
    "group_member_panel",
    "group_compass_marks",
    "pet_panel",
    "chat_window",
    "hotbar_draw_compact",
    "hotbar_draw_expanded",
    "active_effects",
];

/// Shared registry tracking suppression claims across all HUD elements.
#[derive(Default, Debug)]
pub struct HudClaimsRegistry {
    // element_name -> (InstanceToken -> HashSet<owner_label>)
    claims: HashMap<String, HashMap<InstanceToken, HashSet<String>>>,
    identities: HashMap<InstanceToken, String>,
}

impl HudClaimsRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_hidden(&self, element: &str) -> bool {
        self.claims.get(element).map_or(false, |instances| {
            instances.values().any(|set| !set.is_empty())
        })
    }

    pub fn release_instance(&mut self, token: InstanceToken) {
        for instances in self.claims.values_mut() {
            instances.remove(&token);
        }
    }

    pub fn disable(&mut self, element: &str, token: InstanceToken, owner: &str) {
        self.claims
            .entry(element.to_string())
            .or_default()
            .entry(token)
            .or_default()
            .insert(owner.to_string());
    }

    #[allow(dead_code)]
    pub fn enable(&mut self, element: &str, token: InstanceToken, owner: &str) {
        if let Some(instances) = self.claims.get_mut(element) {
            if let Some(set) = instances.get_mut(&token) {
                set.remove(owner);
                if set.is_empty() {
                    instances.remove(&token);
                }
            }
        }
    }

    pub fn get_hidden_by(&self, element: &str) -> Vec<String> {
        let mut owners = Vec::new();
        if let Some(instances) = self.claims.get(element) {
            for set in instances.values() {
                for label in set {
                    if !owners.contains(label) {
                        owners.push(label.clone());
                    }
                }
            }
        }
        owners.sort();
        owners
    }

    #[allow(dead_code)]
    pub fn total_claims_count(&self) -> usize {
        self.claims
            .values()
            .map(|instances| instances.values().map(|set| set.len()).sum::<usize>())
            .sum()
    }
}

thread_local! {
    /// Each running mod's VM with the instance its hide claims are kept under and the registry they are in, so an event
    /// meant for the mod that holds a piece (`hud.piece_requested`) finds it. Entries of a mod that is gone are dropped
    /// on the next look.
    static HOLDERS: RefCell<Vec<(u64, InstanceToken, std::rc::Weak<RefCell<HudClaimsRegistry>>)>> = const { RefCell::new(Vec::new()) };
}

/// Does the mod running as VM `vm` hold a hide claim on the HUD element `element` right now (the claim `hidden_by` lists)?
pub(crate) fn vm_holds(vm: u64, element: &str) -> bool {
    HOLDERS.with(|h| {
        let mut h = h.borrow_mut();
        h.retain(|(_, _, registry)| registry.strong_count() > 0);
        h.iter().filter(|(v, _, _)| *v == vm).any(|(_, token, registry)| {
            registry.upgrade().is_some_and(|r| {
                native_leaves(element).is_some_and(|leaves| {
                    let r = r.borrow();
                    leaves.iter().any(|leaf| {
                        r.claims.get(*leaf).and_then(|instances| instances.get(token)).is_some_and(|set| !set.is_empty())
                    })
                })
            })
        })
    })
}

struct Intent {
    desired: HashMap<String, HashSet<String>>,
    active: bool,
    suspended: bool,
    token: InstanceToken,
    registry: Rc<RefCell<HealthBarClaimsRegistry>>,
    hud_claims: Rc<RefCell<HudClaimsRegistry>>,
    native_generation: u64,
}

impl Intent {
    fn project(&self, snapshot: HealthSnapshot) {
        let mut health_reg = self.registry.borrow_mut();
        let mut hud_reg = self.hud_claims.borrow_mut();
        health_reg.release_instance(self.token);
        hud_reg.release_instance(self.token);
        if self.active && !self.suspended && snapshot.is_available() {
            for (element, labels) in &self.desired {
                for label in labels {
                    hud_reg.disable(element, self.token, label);
                    if element == "health_bar" {
                        health_reg
                            .disable(self.token, Some(label), true)
                            .expect("bounded validated intent");
                    }
                }
            }
        }
    }
}

pub(crate) struct VisibilityLease {
    pub snapshot: Rc<Cell<HealthSnapshot>>,
    intent: Rc<RefCell<Intent>>,
}

impl VisibilityLease {
    pub fn new(
        registry: Rc<RefCell<HealthBarClaimsRegistry>>,
    ) -> Result<Self, super::health::TokenExhaustionError> {
        Self::with_hud_claims(registry, Rc::new(RefCell::new(HudClaimsRegistry::new())))
    }

    pub fn with_hud_claims(
        registry: Rc<RefCell<HealthBarClaimsRegistry>>,
        hud_claims: Rc<RefCell<HudClaimsRegistry>>,
    ) -> Result<Self, super::health::TokenExhaustionError> {
        Ok(Self {
            snapshot: Rc::new(Cell::new(HealthSnapshot::unavailable())),
            intent: Rc::new(RefCell::new(Intent {
                desired: HashMap::new(),
                active: false,
                suspended: false,
                token: InstanceToken::next()?,
                registry,
                hud_claims,
                native_generation: 0,
            })),
        })
    }

    pub fn update(&self, health: HealthSnapshot, active: bool) {
        self.snapshot.set(health);
        let mut intent = self.intent.borrow_mut();
        let (world, generation) = super::native_core::CORE.with(|c| {
            let c = c.borrow();
            (c.view.in_world, c.generation)
        });
        if !world || generation != intent.native_generation {
            for labels in intent.desired.values_mut() {
                labels.retain(|label| !label.starts_with("eqoa:"));
            }
            intent.native_generation = generation;
        }
        intent.active = active;
        intent.suspended = false;
        intent.project(health);
    }

    pub fn suspend(&self) {
        let mut i = self.intent.borrow_mut();
        i.suspended = true;
        i.project(self.snapshot.get());
    }

    pub fn clear(&self) {
        let mut i = self.intent.borrow_mut();
        i.active = false;
        i.desired.clear();
        i.project(self.snapshot.get());
    }
}

impl Drop for VisibilityLease {
    fn drop(&mut self) {
        self.clear();
    }
}

fn disable_element(
    intent: &mut Intent,
    snapshot: HealthSnapshot,
    element: &str,
    owner: Option<String>,
) -> mlua::Result<bool> {
    let label = owner.as_deref().unwrap_or(health::ANONYMOUS_OWNER);
    if label.len() > health::MAX_OWNER_LABEL_BYTES {
        return Err(mlua::Error::runtime("owner label exceeds 128 bytes limit"));
    }
    if !intent.active {
        return Ok(false);
    }
    let set = intent.desired.entry(element.to_string()).or_default();
    if !set.contains(label) && set.len() >= health::MAX_OWNERS_PER_VM {
        return Err(mlua::Error::runtime(
            "VM owner claims limit exceeded (max 32)",
        ));
    }
    set.insert(label.to_owned());
    intent.project(snapshot);
    Ok(snapshot.is_available() && !intent.suspended)
}

fn enable_element(
    intent: &mut Intent,
    snapshot: HealthSnapshot,
    element: &str,
    owner: Option<String>,
) -> bool {
    let label = owner.as_deref().unwrap_or(health::ANONYMOUS_OWNER);
    if let Some(set) = intent.desired.get_mut(element) {
        set.remove(label);
    }
    intent.project(snapshot);
    true
}

pub(crate) fn install_managed_health_adapter(
    host: &Host,
    lease: &VisibilityLease,
) -> mlua::Result<()> {
    if host
        .lua
        .named_registry_value::<mlua::Table>("eqoa_modules")
        .is_ok()
    {
        install_native(host, lease)?;
    }
    let token = lease.intent.borrow().token;
    let registry = lease.intent.borrow().registry.clone();
    if !host.has_host_module("frontiers_forge.player") {
        health::install_health_adapter(host, token, lease.snapshot.clone(), registry)?;
    }

    let ui = host.lua.create_table()?;
    let intent = lease.intent.clone();
    let snapshot = lease.snapshot.clone();

    // 1. Single element functions
    macro_rules! bind_element {
        ($disable_name:literal, $enable_name:literal, $elem_key:literal) => {{
            let intent_d = intent.clone();
            let snapshot_d = snapshot.clone();
            ui.set(
                $disable_name,
                host.lua.create_function(move |_, owner: Option<String>| {
                    let mut i = intent_d.borrow_mut();
                    let s = snapshot_d.get();
                    disable_element(&mut i, s, $elem_key, owner)
                })?,
            )?;
            let intent_e = intent.clone();
            let snapshot_e = snapshot.clone();
            ui.set(
                $enable_name,
                host.lua.create_function(move |_, owner: Option<String>| {
                    let mut i = intent_e.borrow_mut();
                    let s = snapshot_e.get();
                    Ok(enable_element(&mut i, s, $elem_key, owner))
                })?,
            )?;
        }};
    }

    bind_element!("DisableHealthBar", "EnableHealthBar", "health_bar");
    bind_element!("DisablePowerBar", "EnablePowerBar", "power_bar");
    bind_element!("DisableMainExpBar", "EnableMainExpBar", "main_exp_bar");
    bind_element!(
        "DisableSecondaryExpBar",
        "EnableSecondaryExpBar",
        "secondary_exp_bar"
    );
    bind_element!(
        "DisableTargetNameplate",
        "EnableTargetNameplate",
        "target_nameplate"
    );
    bind_element!(
        "DisableGroupMemberPanel",
        "EnableGroupMemberPanel",
        "group_member_panel"
    );
    bind_element!(
        "DisableGroupCompassMarkers",
        "EnableGroupCompassMarkers",
        "group_compass_marks"
    );
    bind_element!("DisablePetPanel", "EnablePetPanel", "pet_panel");
    bind_element!(
        "DisableActiveEffectsDisplay",
        "EnableActiveEffectsDisplay",
        "active_effects"
    );
    bind_element!("DisableChatWindow", "EnableChatWindow", "chat_window");

    // 2. Compound element functions
    // Experience bars
    let intent_d = intent.clone();
    let snapshot_d = snapshot.clone();
    ui.set(
        "DisableExperienceBars",
        host.lua.create_function(move |_, owner: Option<String>| {
            let mut i = intent_d.borrow_mut();
            let s = snapshot_d.get();
            let m = disable_element(&mut i, s, "main_exp_bar", owner.clone())?;
            let sec = disable_element(&mut i, s, "secondary_exp_bar", owner)?;
            Ok(m && sec)
        })?,
    )?;
    let intent_e = intent.clone();
    let snapshot_e = snapshot.clone();
    ui.set(
        "EnableExperienceBars",
        host.lua.create_function(move |_, owner: Option<String>| {
            let mut i = intent_e.borrow_mut();
            let s = snapshot_e.get();
            let m = enable_element(&mut i, s, "main_exp_bar", owner.clone());
            let sec = enable_element(&mut i, s, "secondary_exp_bar", owner);
            Ok(m && sec)
        })?,
    )?;

    // Compass
    let intent_d = intent.clone();
    let snapshot_d = snapshot.clone();
    ui.set(
        "DisableCompass",
        host.lua.create_function(move |_, owner: Option<String>| {
            let mut i = intent_d.borrow_mut();
            let s = snapshot_d.get();
            let face = disable_element(&mut i, s, "compass_face", owner.clone())?;
            let back = disable_element(&mut i, s, "compass_back", owner)?;
            Ok(face && back)
        })?,
    )?;
    let intent_e = intent.clone();
    let snapshot_e = snapshot.clone();
    ui.set(
        "EnableCompass",
        host.lua.create_function(move |_, owner: Option<String>| {
            let mut i = intent_e.borrow_mut();
            let s = snapshot_e.get();
            let face = enable_element(&mut i, s, "compass_face", owner.clone());
            let back = enable_element(&mut i, s, "compass_back", owner);
            Ok(face && back)
        })?,
    )?;

    // Ability Bar
    let intent_d = intent.clone();
    let snapshot_d = snapshot.clone();
    ui.set(
        "DisableAbilityBar",
        host.lua.create_function(move |_, owner: Option<String>| {
            let mut i = intent_d.borrow_mut();
            let s = snapshot_d.get();
            let c = disable_element(&mut i, s, "hotbar_draw_compact", owner.clone())?;
            let e = disable_element(&mut i, s, "hotbar_draw_expanded", owner)?;
            Ok(c && e)
        })?,
    )?;
    let intent_e = intent.clone();
    let snapshot_e = snapshot.clone();
    ui.set(
        "EnableAbilityBar",
        host.lua.create_function(move |_, owner: Option<String>| {
            let mut i = intent_e.borrow_mut();
            let s = snapshot_e.get();
            let c = enable_element(&mut i, s, "hotbar_draw_compact", owner.clone());
            let e = enable_element(&mut i, s, "hotbar_draw_expanded", owner);
            Ok(c && e)
        })?,
    )?;

    // Group Display
    let intent_d = intent.clone();
    let snapshot_d = snapshot.clone();
    ui.set(
        "DisableGroupDisplay",
        host.lua.create_function(move |_, owner: Option<String>| {
            let mut i = intent_d.borrow_mut();
            let s = snapshot_d.get();
            let p = disable_element(&mut i, s, "group_member_panel", owner.clone())?;
            let m = disable_element(&mut i, s, "group_compass_marks", owner)?;
            Ok(p && m)
        })?,
    )?;
    let intent_e = intent.clone();
    let snapshot_e = snapshot.clone();
    ui.set(
        "EnableGroupDisplay",
        host.lua.create_function(move |_, owner: Option<String>| {
            let mut i = intent_e.borrow_mut();
            let s = snapshot_e.get();
            let p = enable_element(&mut i, s, "group_member_panel", owner.clone());
            let m = enable_element(&mut i, s, "group_compass_marks", owner);
            Ok(p && m)
        })?,
    )?;

    // Global UI
    let intent_d = intent.clone();
    let snapshot_d = snapshot.clone();
    ui.set(
        "DisableUI",
        host.lua.create_function(move |_, owner: Option<String>| {
            let mut i = intent_d.borrow_mut();
            let s = snapshot_d.get();
            let mut all = true;
            for el in ALL_UI_ELEMENTS {
                all = disable_element(&mut i, s, el, owner.clone())? && all;
            }
            Ok(all)
        })?,
    )?;
    let intent_e = intent.clone();
    let snapshot_e = snapshot.clone();
    ui.set(
        "EnableUI",
        host.lua.create_function(move |_, owner: Option<String>| {
            let mut i = intent_e.borrow_mut();
            let s = snapshot_e.get();
            let mut all = true;
            for el in ALL_UI_ELEMENTS {
                all = enable_element(&mut i, s, el, owner.clone()) && all;
            }
            Ok(all)
        })?,
    )?;

    // 3. Query function
    let hud_claims_q = lease.intent.borrow().hud_claims.clone();
    ui.set(
        "GetHiddenBy",
        host.lua.create_function(move |lua, element_name: String| {
            let owners = hud_claims_q.borrow().get_hidden_by(&element_name);
            let tbl = lua.create_table()?;
            for (idx, owner) in owners.into_iter().enumerate() {
                tbl.set(idx + 1, owner)?;
            }
            Ok(tbl)
        })?,
    )?;

    // 4. Disposition and Class Icon helpers
    install_icon_helpers(host, &ui)
}

pub(crate) const CLASS_ICON_TEX_IDS: [u32; 15] = [
    0x17, // 0: Warrior
    0x13, // 1: Ranger
    0x12, // 2: Paladin
    0x15, // 3: Shadowknight
    0x10, // 4: Monk
    0x0B, // 5: Bard
    0x14, // 6: Rogue
    0x0D, // 7: Druid
    0x16, // 8: Shaman
    0x0C, // 9: Cleric
    0x0F, // 10: Magician
    0x11, // 11: Necromancer
    0x0E, // 12: Enchanter
    0x18, // 13: Wizard
    0xFB, // 14: Alchemist
];

pub(crate) fn disposition_tex_id(d: i64) -> u32 {
    if d <= 1 {
        0x73
    } else if (4..=6).contains(&d) {
        0x75
    } else {
        0x74
    }
}

fn parse_lua_int(val: Option<Value>) -> Option<i64> {
    match val {
        Some(Value::Integer(i)) => Some(i),
        Some(Value::Number(n)) if n.is_finite() => Some(n as i64),
        Some(Value::String(s)) => s.to_str().ok().and_then(|v| v.parse::<i64>().ok()),
        _ => None,
    }
}

fn fetch_ui_texture(lua: &mlua::Lua, tex_id: Option<u32>) -> mlua::Result<(Value, Value, Value)> {
    let Some(id) = tex_id else {
        return Ok((Value::Nil, Value::Nil, Value::Nil));
    };
    let icon_mod: mlua::Table = if let Ok(m) = lua.named_registry_value::<mlua::Table>("__forge_icon_mod") {
        m
    } else {
        lua.globals()
            .get::<mlua::Table>("package")?
            .get::<mlua::Table>("loaded")?
            .get("frontiers_forge.icon")?
    };
    let get_ui: mlua::Function = icon_mod.get("GetUITexture")?;
    get_ui.call(id)
}

fn draw_ui_icon(
    lua: &mlua::Lua,
    tex_id: Option<u32>,
    scale_arg: Option<Value>,
) -> mlua::Result<bool> {
    let scale = match scale_arg {
        None | Some(Value::Nil) => 1.0_f64,
        Some(Value::Integer(n)) => n as f64,
        Some(Value::Number(n)) if n.is_finite() => n,
        _ => return Ok(false),
    };
    let (tex, w, h) = fetch_ui_texture(lua, tex_id)?;
    let (Some(w), Some(h)) = (
        match w {
            Value::Integer(n) => Some(n as f64),
            Value::Number(n) => Some(n),
            _ => None,
        },
        match h {
            Value::Integer(n) => Some(n as f64),
            Value::Number(n) => Some(n),
            _ => None,
        },
    ) else {
        return Ok(false);
    };
    if !matches!(tex, Value::UserData(_)) {
        return Ok(false);
    }
    let imgui: mlua::Table = lua.globals().get("ImGui")?;
    let image: mlua::Function = imgui.get("Image")?;
    image.call::<()>((tex, w * scale, h * scale))?;
    Ok(true)
}

fn install_icon_helpers(host: &Host, ui: &mlua::Table) -> mlua::Result<()> {
    super::native::bind_compat(
        &host.lua,
        ui,
        "frontiers_forge.ui.GetDispositionFaceTexId",
        6,
        host.lua.create_function(|_, val: Option<Value>| {
            Ok(parse_lua_int(val).map(disposition_tex_id))
        })?,
    )?;

    super::native::bind_compat(
        &host.lua,
        ui,
        "frontiers_forge.ui.GetClassIconTexId",
        6,
        host.lua.create_function(|_, val: Option<Value>| {
            Ok(parse_lua_int(val)
                .filter(|&c| c >= 0)
                .and_then(|c| CLASS_ICON_TEX_IDS.get(c as usize).copied()))
        })?,
    )?;

    super::native::bind_compat(
        &host.lua,
        ui,
        "frontiers_forge.ui.GetClassIconTexture",
        6,
        host.lua.create_function(|lua, val: Option<Value>| {
            let tex_id = parse_lua_int(val)
                .filter(|&c| c >= 0)
                .and_then(|c| CLASS_ICON_TEX_IDS.get(c as usize).copied());
            fetch_ui_texture(lua, tex_id)
        })?,
    )?;

    super::native::bind_compat(
        &host.lua,
        ui,
        "frontiers_forge.ui.DrawDispositionIcon",
        6,
        host.lua
            .create_function(|lua, (val, scale): (Option<Value>, Option<Value>)| {
                draw_ui_icon(lua, parse_lua_int(val).map(disposition_tex_id), scale)
            })?,
    )?;

    super::native::bind_compat(
        &host.lua,
        ui,
        "frontiers_forge.ui.DrawClassIcon",
        6,
        host.lua
            .create_function(|lua, (val, scale): (Option<Value>, Option<Value>)| {
                let tex_id = parse_lua_int(val)
                    .filter(|&c| c >= 0)
                    .and_then(|c| CLASS_ICON_TEX_IDS.get(c as usize).copied());
                draw_ui_icon(lua, tex_id, scale)
            })?,
    )?;

    host.register_host_module("frontiers_forge.ui", Value::Table(ui.clone()))
}

pub(crate) fn native_leaves(element: &str) -> Option<Vec<&'static str>> {
    Some(match element {
        "minimap" => vec!["minimap"],
        "player" => vec![
            "health_bar",
            "power_bar",
            "main_exp_bar",
            "secondary_exp_bar",
            "compass_face",
            "compass_back",
            "group_compass_marks",
        ],
        "health" => vec!["health_bar"],
        "power" => vec!["power_bar"],
        "experience_main" => vec!["main_exp_bar"],
        "experience_secondary" => vec!["secondary_exp_bar"],
        "compass" => vec!["compass_face", "compass_back"],
        "target" => vec!["target_nameplate"],
        "group_panel" => vec!["group_member_panel"],
        "group_markers" => vec!["group_compass_marks"],
        "raid_list" => vec!["raid_list"],
        "pet" => vec!["pet_panel"],
        "effects" => vec!["active_effects"],
        "hotbar" => vec!["hotbar_draw_compact", "hotbar_draw_expanded"],
        "spell_bars" => vec!["spell_bars"],
        "utility_bars" => vec!["utility_bars"],
        "chat" => vec!["chat_window"],
        "quest_tracker" => vec!["quest_tracker"],
        "dps_meter" => vec!["dps_meter"],
        "breath" => vec!["breath"],
        // round A12: what the game draws in the world, for a mod that draws its own
        "name_plates" => vec!["name_plates"],
        "damage_numbers" => vec!["damage_numbers"],
        "target_rings" => vec!["target_rings"],
        // the game's own Stat Window (F4, `/stats`), which a mod such as the Stats Box replaces
        "stat_window" => vec!["stat_window"],
        "all" => ALL_UI_ELEMENTS.to_vec(),
        "all_pieces" => {
            let mut all = ALL_UI_ELEMENTS.to_vec();
            all.extend_from_slice(&[
                "raid_list",
                "quest_tracker",
                "dps_meter",
                "breath",
                "spell_bars",
                "utility_bars",
            ]);
            all
        }
        _ => return None,
    })
}

pub(super) fn is_hud_disclosure(token: &str) -> bool {
    token.strip_prefix("hud.").is_some_and(|piece| native_leaves(piece).is_some())
}

fn install_native(host: &Host, lease: &VisibilityLease) -> mlua::Result<()> {
    use super::{
        native::{bind, error},
        native_events::{token, valid_token},
    };
    let lua = &host.lua;
    lease
        .intent
        .borrow()
        .hud_claims
        .borrow_mut()
        .identities
        .insert(lease.intent.borrow().token, host.addon_id());
    HOLDERS.with(|h| {
        h.borrow_mut().push((
            super::native_events::bus(lua).borrow().vm,
            lease.intent.borrow().token,
            Rc::downgrade(&lease.intent.borrow().hud_claims),
        ));
    });
    let claims = Rc::new(RefCell::new(HashMap::<u64, (u64, Vec<&'static str>)>::new()));
    let active = claims.clone();
    let intent = lease.intent.clone();
    let snapshot = lease.snapshot.clone();
    bind(
        lua,
        "hud",
        "hide",
        lua.create_function(move |lua, element: mlua::Value| {
            let Some(element) = element
                .as_string()
                .and_then(|s| s.to_str().ok().map(|s| s.to_string()))
            else {
                return error(
                    lua,
                    "eqoa.hud.hide",
                    "invalid_argument",
                    "element must be a string",
                );
            };
            let Some(leaves) = native_leaves(&element) else {
                return error(
                    lua,
                    "eqoa.hud.hide",
                    "invalid_argument",
                    "unknown HUD element",
                );
            };
            let (world, generation) = super::native_core::CORE.with(|c| {
                let c = c.borrow();
                (c.view.in_world, c.generation)
            });
            if !world {
                return error(
                    lua,
                    "eqoa.hud.hide",
                    "not_in_world",
                    "enter a loaded world first",
                );
            }
            let t = token(lua, "hud");
            let label = format!("eqoa:{}", t.id);
            if !intent.borrow().active {
                return error(
                    lua,
                    "eqoa.hud.hide",
                    "unavailable",
                    "HUD claim consumer is inactive",
                );
            }
            if leaves.iter().any(|leaf| {
                intent
                    .borrow()
                    .desired
                    .get(*leaf)
                    .is_some_and(|labels| labels.len() >= health::MAX_OWNERS_PER_VM)
            }) {
                return error(lua, "eqoa.hud.hide", "quota", "HUD claim limit reached");
            }
            for leaf in &leaves {
                disable_element(
                    &mut intent.borrow_mut(),
                    snapshot.get(),
                    leaf,
                    Some(label.clone()),
                )?;
            }
            active.borrow_mut().insert(t.id, (generation, leaves));
            lua.pack_multi((lua.create_userdata(t)?, mlua::Value::Nil))
        })?,
    )?;
    let active = claims;
    let intent = lease.intent.clone();
    let snapshot = lease.snapshot.clone();
    bind(
        lua,
        "hud",
        "show",
        lua.create_function(move |lua, value: mlua::Value| {
            let Some(t) = valid_token(lua, &value, "hud") else {
                return error(
                    lua,
                    "eqoa.hud.show",
                    "stale_handle",
                    "token belongs to another VM or service",
                );
            };
            let claim = active.borrow_mut().remove(&t.id);
            let generation = super::native_core::CORE.with(|c| c.borrow().generation);
            if let Some((old, leaves)) = claim {
                let alive = leaves.iter().any(|leaf| {
                    intent
                        .borrow()
                        .desired
                        .get(*leaf)
                        .is_some_and(|labels| labels.contains(&format!("eqoa:{}", t.id)))
                });
                for leaf in leaves {
                    enable_element(
                        &mut intent.borrow_mut(),
                        snapshot.get(),
                        leaf,
                        Some(format!("eqoa:{}", t.id)),
                    );
                }
                return lua.pack_multi((old == generation && alive, mlua::Value::Nil));
            }
            lua.pack_multi((false, mlua::Value::Nil))
        })?,
    )?;
    let registry = lease.intent.borrow().hud_claims.clone();
    bind(
        lua,
        "hud",
        "hidden_by",
        lua.create_function(move |lua, element: String| {
            let Some(leaves) = native_leaves(&element) else {
                return error(
                    lua,
                    "eqoa.hud.hidden_by",
                    "invalid_argument",
                    "unknown HUD element",
                );
            };
            let registry = registry.borrow();
            let mut ids = std::collections::BTreeSet::new();
            for leaf in leaves {
                if let Some(instances) = registry.claims.get(leaf) {
                    for (token, claims) in instances {
                        if !claims.is_empty() {
                            if let Some(id) = registry.identities.get(token) {
                                ids.insert(id.clone());
                            }
                        }
                    }
                }
            }
            let t = lua.create_table()?;
            for id in ids {
                t.raw_push(id)?;
            }
            lua.pack_multi((t, mlua::Value::Nil))
        })?,
    )?;
    Ok(())
}

pub(crate) fn install_standalone_ui_adapter(host: &Host) -> mlua::Result<()> {
    let registry = Rc::new(RefCell::new(HealthBarClaimsRegistry::new()));
    let lease = VisibilityLease::new(registry).map_err(|e| mlua::Error::runtime(e.to_string()))?;
    lease.update(host.snapshot.get().health, true);
    install_managed_health_adapter(host, &lease)
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct PublishedVisibility {
    pub minimap: bool,
    pub health_bar: bool,
    pub power_bar: bool,
    pub main_exp_bar: bool,
    pub secondary_exp_bar: bool,
    pub compass: bool,
    pub target: bool,
    pub group_panel: bool,
    pub group_compass_marks: bool,
    pub raid_list: bool,
    pub pet: bool,
    pub chat: bool,
    pub ability_bar: bool,
    pub spell_bars: bool,
    pub utility_bars: bool,
    pub active_effects: bool,
    pub quest_tracker: bool,
    pub dps_meter: bool,
    pub breath: bool,
    pub name_plates: bool,
    pub damage_numbers: bool,
    pub target_rings: bool,
    pub stat_window: bool,
}

#[allow(dead_code)]
impl PublishedVisibility {
    pub fn player_hidden(&self) -> bool {
        self.compass
            && self.health_bar
            && self.power_bar
            && self.main_exp_bar
            && self.secondary_exp_bar
    }

    pub fn any_hidden(&self) -> bool {
        self.minimap
            || self.health_bar
            || self.power_bar
            || self.main_exp_bar
            || self.secondary_exp_bar
            || self.compass
            || self.target
            || self.group_panel
            || self.group_compass_marks
            || self.raid_list
            || self.pet
            || self.chat
            || self.ability_bar
            || self.spell_bars
            || self.utility_bars
            || self.active_effects
            || self.quest_tracker
            || self.dps_meter
            || self.breath
            || self.name_plates
            || self.damage_numbers
            || self.target_rings
            || self.stat_window
    }
}

const REPORT_ELEMENTS: &[&str] = &[
    "health_bar",
    "power_bar",
    "main_exp_bar",
    "secondary_exp_bar",
    "compass_face",
    "compass_back",
    "target_nameplate",
    "group_member_panel",
    "group_compass_marks",
    "pet_panel",
    "chat_window",
    "hotbar_draw_compact",
    "hotbar_draw_expanded",
    "active_effects",
    "raid_list",
    "quest_tracker",
    "dps_meter",
    "breath",
    "spell_bars",
    "utility_bars",
    "name_plates",
    "damage_numbers",
    "target_rings",
    "stat_window",
];

thread_local! {
    static REPORT_CLAIMS: Cell<u32> = const { Cell::new(0) };
    static PLAY_READY: Cell<bool> = const { Cell::new(true) };
    static PUBLISHED_VIS: Cell<PublishedVisibility> = const { Cell::new(PublishedVisibility {
        minimap: false,
        health_bar: false,
        power_bar: false,
        main_exp_bar: false,
        secondary_exp_bar: false,
        compass: false,
        target: false,
        group_panel: false,
        group_compass_marks: false,
        raid_list: false,
        pet: false,
        chat: false,
        ability_bar: false,
        spell_bars: false,
        utility_bars: false,
        active_effects: false,
        quest_tracker: false,
        dps_meter: false,
        breath: false,
        name_plates: false,
        damage_numbers: false,
        target_rings: false,
        stat_window: false,
    }) };
}

pub(crate) fn publish(hidden: bool) {
    REPORT_CLAIMS.set(u32::from(hidden));
    PLAY_READY.set(true);
    PUBLISHED_VIS.set(PublishedVisibility {
        health_bar: hidden,
        ..PublishedVisibility::default()
    });
}

pub(crate) fn publish_claims(claims: &HudClaimsRegistry) {
    REPORT_CLAIMS.set(
        REPORT_ELEMENTS
            .iter()
            .enumerate()
            .fold(0u32, |bits, (i, element)| {
                bits | (u32::from(claims.is_hidden(element)) << i)
            }),
    );
    PLAY_READY.set(true);
    PUBLISHED_VIS.set(PublishedVisibility {
        minimap: claims.is_hidden("minimap"),
        health_bar: claims.is_hidden("health_bar"),
        power_bar: claims.is_hidden("power_bar"),
        main_exp_bar: claims.is_hidden("main_exp_bar"),
        secondary_exp_bar: claims.is_hidden("secondary_exp_bar"),
        compass: claims.is_hidden("compass_face") || claims.is_hidden("compass_back"),
        target: claims.is_hidden("target_nameplate"),
        group_panel: claims.is_hidden("group_member_panel"),
        group_compass_marks: claims.is_hidden("group_compass_marks"),
        raid_list: claims.is_hidden("raid_list"),
        pet: claims.is_hidden("pet_panel"),
        chat: claims.is_hidden("chat_window"),
        ability_bar: claims.is_hidden("hotbar_draw_compact")
            || claims.is_hidden("hotbar_draw_expanded"),
        spell_bars: claims.is_hidden("spell_bars"),
        utility_bars: claims.is_hidden("utility_bars"),
        active_effects: claims.is_hidden("active_effects"),
        quest_tracker: claims.is_hidden("quest_tracker"),
        dps_meter: claims.is_hidden("dps_meter"),
        breath: claims.is_hidden("breath"),
        name_plates: claims.is_hidden("name_plates"),
        damage_numbers: claims.is_hidden("damage_numbers"),
        target_rings: claims.is_hidden("target_rings"),
        stat_window: claims.is_hidden("stat_window"),
    });
    sync_held();
}

pub(crate) fn set_play_ready(ready: bool) {
    PLAY_READY.set(ready);
    sync_held();
}

/// The HUD parts a published visibility holds back (`hideui`). The player's
/// "Use the game's windows" switch gives the Stat Window back whatever is held.
pub(crate) fn held_parts(v: &PublishedVisibility) -> crate::hideui::Parts {
    use crate::hideui::Part;
    let mut parts = crate::hideui::Parts::NONE;
    let mut hold = |held: bool, part: Part| {
        if held {
            parts = parts.with(part);
        }
    };
    hold(v.compass, Part::Compass);
    hold(v.health_bar, Part::Health);
    hold(v.power_bar, Part::Power);
    hold(v.main_exp_bar, Part::Exp);
    hold(v.secondary_exp_bar, Part::ExpSecond);
    hold(v.group_panel, Part::Group);
    hold(v.group_compass_marks, Part::GroupMarks);
    hold(v.raid_list, Part::Raid);
    hold(v.pet, Part::Pet);
    hold(v.target, Part::Target);
    hold(v.minimap, Part::Minimap);
    hold(v.quest_tracker, Part::Quests);
    hold(v.dps_meter, Part::Meter);
    hold(v.active_effects, Part::Effects);
    hold(v.chat, Part::Chat);
    hold(v.breath, Part::Breath);
    // the ability bars hold the spell and utility bars with them
    hold(v.ability_bar, Part::AbilityBar);
    hold(v.ability_bar || v.spell_bars, Part::SpellBars);
    hold(v.ability_bar || v.utility_bars, Part::UtilityBars);
    hold(v.stat_window && !super::window_takeover::use_game_windows(), Part::StatWindow);
    hold(v.name_plates, Part::Plates);
    hold(v.damage_numbers, Part::Damage);
    hold(v.target_rings, Part::Rings);
    parts
}

/// What the HUD holds back now, from what is published and whether a play is
/// ready: the answer the game's observer gives each frame, and the one a
/// change of either gives at once.
pub(crate) fn sync_held() {
    crate::hideui::hold(held_parts(&effective_visibility()));
}

pub(crate) fn effective_visibility() -> PublishedVisibility {
    if PLAY_READY.get() {
        PUBLISHED_VIS.get()
    } else {
        PublishedVisibility::default()
    }
}

pub(crate) fn published_visibility() -> PublishedVisibility {
    PUBLISHED_VIS.get()
}

pub(crate) fn report_claims() -> String {
    let bits = REPORT_CLAIMS.get();
    let names: Vec<_> = REPORT_ELEMENTS
        .iter()
        .enumerate()
        .filter_map(|(i, name)| (bits & (1u32 << i) != 0).then_some(*name))
        .collect();
    if names.is_empty() {
        "none".into()
    } else {
        names.join(", ")
    }
}

pub(crate) fn published_health_hidden() -> bool {
    PUBLISHED_VIS.get().health_bar
}

#[cfg(test)]
mod tests {
    use super::*;

    fn host() -> Host {
        use super::super::discovery::DiscoveredAddon;
        Host::for_addon(&DiscoveredAddon {
            id: "visibility".into(),
            name: "visibility".into(),
            entry: "main.lua".into(),
            script_root: ".".into(),
            package_root: ".".into(),
            module_dirs: vec![],
            resource_dirs: vec![],
            api: None,
            entry_mode: Default::default(),
            capabilities_declared: true,
            requested_capabilities: vec![],
            extensions: Default::default(),
            initially_enabled: true,
            mods_root: None,
        })
        .unwrap()
    }

    #[test]
    fn forge_visibility_pending_ready_two_owners_suspend_disable_and_explicit_enable() {
        let registry = Rc::new(RefCell::new(HealthBarClaimsRegistry::new()));
        let a = VisibilityLease::new(registry.clone()).unwrap();
        let b = VisibilityLease::new(registry.clone()).unwrap();
        let host_a = host();
        let host_b = host();
        install_managed_health_adapter(&host_a, &a).unwrap();
        install_managed_health_adapter(&host_b, &b).unwrap();
        a.update(HealthSnapshot::unavailable(), true);
        host_a
            .execute(
                "ui=require('frontiers_forge.ui');assert(ui.DisableHealthBar('hearts')==false)",
            )
            .unwrap();
        assert!(!registry.borrow().is_hidden());
        let ready = HealthSnapshot::new(true, 0, 100);
        a.update(ready, true);
        assert!(
            registry.borrow().is_hidden(),
            "pending Initialize intent promotes without another callback"
        );
        b.update(ready, true);
        host_b
            .execute("ui=require('frontiers_forge.ui');assert(ui.DisableHealthBar('hearts'))")
            .unwrap();
        a.clear();
        assert!(registry.borrow().is_hidden(), "neighbor keeps its claim");
        b.suspend();
        assert!(!registry.borrow().is_hidden());
        b.update(ready, true);
        assert!(registry.borrow().is_hidden());
        b.clear();
        b.update(ready, true);
        assert!(
            !registry.borrow().is_hidden(),
            "disable does not resurrect intent"
        );
        a.update(HealthSnapshot::unavailable(), true);
        host_a
            .execute("ui.DisableHealthBar('hearts');ui.EnableHealthBar('hearts')")
            .unwrap();
        a.update(ready, true);
        assert!(
            !registry.borrow().is_hidden(),
            "explicit Enable removes pending too"
        );
        a.clear();
        host_a
            .execute("assert(ui.DisableHealthBar('inactive')==false)")
            .unwrap();
        a.update(ready, true);
        assert!(
            !registry.borrow().is_hidden(),
            "inactive callback cannot leave intent"
        );
    }

    #[test]
    fn forge_visibility_pending_labels_bounded_and_drop_clears_effective_claims() {
        let registry = Rc::new(RefCell::new(HealthBarClaimsRegistry::new()));
        let lease = VisibilityLease::new(registry.clone()).unwrap();
        let host = host();
        install_managed_health_adapter(&host, &lease).unwrap();
        lease.update(HealthSnapshot::unavailable(), true);
        assert!(
            host.execute("require('frontiers_forge.ui').DisableHealthBar(string.rep('x',129))")
                .is_err()
        );
        host.execute(
            "ui=require('frontiers_forge.ui');for i=1,32 do ui.DisableHealthBar(tostring(i)) end",
        )
        .unwrap();
        assert!(host.execute("ui.DisableHealthBar('overflow')").is_err());
        lease.update(HealthSnapshot::new(true, 1, 100), true);
        assert_eq!(registry.borrow().total_claims_count(), 32);
        drop(lease);
        assert!(
            !registry.borrow().is_hidden(),
            "Lua closure references must not prevent owner cleanup"
        );
    }

    #[test]
    fn forge_ui_adapter_all_methods_exist_and_contract_shape() {
        let registry = Rc::new(RefCell::new(HealthBarClaimsRegistry::new()));
        let hud_claims = Rc::new(RefCell::new(HudClaimsRegistry::new()));
        let lease = VisibilityLease::with_hud_claims(registry.clone(), hud_claims.clone()).unwrap();
        let host = host();
        install_managed_health_adapter(&host, &lease).unwrap();
        lease.update(HealthSnapshot::new(true, 100, 100), true);

        let script = r#"
            local UI = require("frontiers_forge.ui")
            assert(type(UI.DisableHealthBar) == "function")
            assert(type(UI.EnableHealthBar) == "function")
            assert(type(UI.DisablePowerBar) == "function")
            assert(type(UI.EnablePowerBar) == "function")
            assert(type(UI.DisableMainExpBar) == "function")
            assert(type(UI.EnableMainExpBar) == "function")
            assert(type(UI.DisableSecondaryExpBar) == "function")
            assert(type(UI.EnableSecondaryExpBar) == "function")
            assert(type(UI.DisableExperienceBars) == "function")
            assert(type(UI.EnableExperienceBars) == "function")
            assert(type(UI.DisableCompass) == "function")
            assert(type(UI.EnableCompass) == "function")
            assert(type(UI.DisableTargetNameplate) == "function")
            assert(type(UI.EnableTargetNameplate) == "function")
            assert(type(UI.DisableGroupMemberPanel) == "function")
            assert(type(UI.EnableGroupMemberPanel) == "function")
            assert(type(UI.DisableGroupCompassMarkers) == "function")
            assert(type(UI.EnableGroupCompassMarkers) == "function")
            assert(type(UI.DisableGroupDisplay) == "function")
            assert(type(UI.EnableGroupDisplay) == "function")
            assert(type(UI.DisablePetPanel) == "function")
            assert(type(UI.EnablePetPanel) == "function")
            assert(type(UI.DisableActiveEffectsDisplay) == "function")
            assert(type(UI.EnableActiveEffectsDisplay) == "function")
            assert(type(UI.DisableAbilityBar) == "function")
            assert(type(UI.EnableAbilityBar) == "function")
            assert(type(UI.DisableChatWindow) == "function")
            assert(type(UI.EnableChatWindow) == "function")
            assert(type(UI.DisableUI) == "function")
            assert(type(UI.EnableUI) == "function")
            assert(type(UI.GetHiddenBy) == "function")
            assert(type(UI.GetDispositionFaceTexId) == "function")
            assert(type(UI.GetClassIconTexId) == "function")
            assert(type(UI.GetClassIconTexture) == "function")
            assert(type(UI.DrawDispositionIcon) == "function")
            assert(type(UI.DrawClassIcon) == "function")
        "#;
        host.execute(script).unwrap();
    }

    #[test]
    fn forge_ui_adapter_single_and_compound_suppression_and_get_hidden_by() {
        let registry = Rc::new(RefCell::new(HealthBarClaimsRegistry::new()));
        let hud_claims = Rc::new(RefCell::new(HudClaimsRegistry::new()));
        let lease_a =
            VisibilityLease::with_hud_claims(registry.clone(), hud_claims.clone()).unwrap();
        let lease_b =
            VisibilityLease::with_hud_claims(registry.clone(), hud_claims.clone()).unwrap();
        let host_a = host();
        let host_b = host();
        install_managed_health_adapter(&host_a, &lease_a).unwrap();
        install_managed_health_adapter(&host_b, &lease_b).unwrap();

        lease_a.update(HealthSnapshot::new(true, 100, 100), true);
        lease_b.update(HealthSnapshot::new(true, 100, 100), true);

        // PowerBar
        host_a.execute("local UI = require('frontiers_forge.ui'); assert(UI.DisablePowerBar('mod_a') == true)").unwrap();
        assert!(hud_claims.borrow().is_hidden("power_bar"));
        let owners_1: Vec<String> = host_a
            .lua
            .load("return require('frontiers_forge.ui').GetHiddenBy('power_bar')")
            .eval()
            .unwrap();
        assert_eq!(owners_1, vec!["mod_a"]);

        host_b.execute("local UI = require('frontiers_forge.ui'); assert(UI.DisablePowerBar('mod_b') == true)").unwrap();
        let owners_2: Vec<String> = host_a
            .lua
            .load("return require('frontiers_forge.ui').GetHiddenBy('power_bar')")
            .eval()
            .unwrap();
        assert_eq!(owners_2, vec!["mod_a", "mod_b"]);

        // Compound Compass
        host_a.execute("local UI = require('frontiers_forge.ui'); assert(UI.DisableCompass('tape_compass') == true)").unwrap();
        assert!(hud_claims.borrow().is_hidden("compass_face"));
        assert!(hud_claims.borrow().is_hidden("compass_back"));

        // Compound AbilityBar
        host_a.execute("local UI = require('frontiers_forge.ui'); assert(UI.DisableAbilityBar('wereoxxs_bars') == true)").unwrap();
        assert!(hud_claims.borrow().is_hidden("hotbar_draw_compact"));
        assert!(hud_claims.borrow().is_hidden("hotbar_draw_expanded"));

        // Enable one owner on power bar
        host_a.execute("local UI = require('frontiers_forge.ui'); assert(UI.EnablePowerBar('mod_a') == true)").unwrap();
        assert!(
            hud_claims.borrow().is_hidden("power_bar"),
            "mod_b still holds power_bar"
        );
        let owners_3: Vec<String> = host_a
            .lua
            .load("return require('frontiers_forge.ui').GetHiddenBy('power_bar')")
            .eval()
            .unwrap();
        assert_eq!(owners_3, vec!["mod_b"]);

        // Drop lease_b: mod_b claims must vanish
        drop(lease_b);
        assert!(!hud_claims.borrow().is_hidden("power_bar"));
        let owners_4: Vec<String> = host_a
            .lua
            .load("return require('frontiers_forge.ui').GetHiddenBy('power_bar')")
            .eval()
            .unwrap();
        assert!(owners_4.is_empty());

        // Restore compass and ability bar
        host_a.execute("local UI = require('frontiers_forge.ui'); assert(UI.EnableCompass('tape_compass') == true)").unwrap();
        assert!(!hud_claims.borrow().is_hidden("compass_face"));
        assert!(!hud_claims.borrow().is_hidden("compass_back"));

        host_a.execute("local UI = require('frontiers_forge.ui'); assert(UI.EnableAbilityBar('wereoxxs_bars') == true)").unwrap();
        assert!(!hud_claims.borrow().is_hidden("hotbar_draw_compact"));
        assert!(!hud_claims.borrow().is_hidden("hotbar_draw_expanded"));
    }

    #[test]
    fn forge_ui_adapter_global_disable_ui_and_enable_ui() {
        let registry = Rc::new(RefCell::new(HealthBarClaimsRegistry::new()));
        let hud_claims = Rc::new(RefCell::new(HudClaimsRegistry::new()));
        let lease = VisibilityLease::with_hud_claims(registry.clone(), hud_claims.clone()).unwrap();
        let host = host();
        install_managed_health_adapter(&host, &lease).unwrap();
        lease.update(HealthSnapshot::new(true, 100, 100), true);

        host.execute(
            "local UI = require('frontiers_forge.ui'); assert(UI.DisableUI('all_mod') == true)",
        )
        .unwrap();
        for el in ALL_UI_ELEMENTS {
            assert!(
                hud_claims.borrow().is_hidden(el),
                "element {el} must be hidden by DisableUI"
            );
            let owners: Vec<String> = host
                .lua
                .load(&format!(
                    "return require('frontiers_forge.ui').GetHiddenBy('{el}')"
                ))
                .eval()
                .unwrap();
            assert_eq!(owners, vec!["all_mod"]);
        }
        assert!(
            registry.borrow().is_hidden(),
            "health bar must also be registered in HealthBarClaimsRegistry"
        );

        host.execute(
            "local UI = require('frontiers_forge.ui'); assert(UI.EnableUI('all_mod') == true)",
        )
        .unwrap();
        for el in ALL_UI_ELEMENTS {
            assert!(
                !hud_claims.borrow().is_hidden(el),
                "element {el} must be restored by EnableUI"
            );
        }
        assert!(!registry.borrow().is_hidden());
    }

    #[test]
    fn forge_ui_adapter_disposition_and_class_icon_lookups() {
        let registry = Rc::new(RefCell::new(HealthBarClaimsRegistry::new()));
        let lease = VisibilityLease::new(registry).unwrap();
        let host = host();
        install_managed_health_adapter(&host, &lease).unwrap();

        let script = r#"
            local UI = require("frontiers_forge.ui")
            -- Dispositions: <=1 hostile (0x73), 4..6 friendly (0x75), else neutral (0x74), nil -> nil
            assert(UI.GetDispositionFaceTexId(nil) == nil)
            assert(UI.GetDispositionFaceTexId(0) == 0x73)
            assert(UI.GetDispositionFaceTexId(1) == 0x73)
            assert(UI.GetDispositionFaceTexId(2) == 0x74)
            assert(UI.GetDispositionFaceTexId(3) == 0x74)
            assert(UI.GetDispositionFaceTexId(4) == 0x75)
            assert(UI.GetDispositionFaceTexId(5) == 0x75)
            assert(UI.GetDispositionFaceTexId(6) == 0x75)
            assert(UI.GetDispositionFaceTexId(7) == 0x74)
            assert(UI.GetDispositionFaceTexId("0") == 0x73)

            -- Classes: 0..14 pinned IDs
            assert(UI.GetClassIconTexId(0) == 0x17)   -- Warrior
            assert(UI.GetClassIconTexId(1) == 0x13)   -- Ranger
            assert(UI.GetClassIconTexId(2) == 0x12)   -- Paladin
            assert(UI.GetClassIconTexId(3) == 0x15)   -- Shadowknight
            assert(UI.GetClassIconTexId(4) == 0x10)   -- Monk
            assert(UI.GetClassIconTexId(5) == 0x0B)   -- Bard
            assert(UI.GetClassIconTexId(6) == 0x14)   -- Rogue
            assert(UI.GetClassIconTexId(7) == 0x0D)   -- Druid
            assert(UI.GetClassIconTexId(8) == 0x16)   -- Shaman
            assert(UI.GetClassIconTexId(9) == 0x0C)   -- Cleric
            assert(UI.GetClassIconTexId(10) == 0x0F)  -- Magician
            assert(UI.GetClassIconTexId(11) == 0x11)  -- Necromancer
            assert(UI.GetClassIconTexId(12) == 0x0E)  -- Enchanter
            assert(UI.GetClassIconTexId(13) == 0x18)  -- Wizard
            assert(UI.GetClassIconTexId(14) == 0xFB)  -- Alchemist
            assert(UI.GetClassIconTexId(15) == nil)
            assert(UI.GetClassIconTexId("13") == 0x18)
            assert(UI.GetClassIconTexId(nil) == nil)

            -- Textures and drawing stubs
            local tex, w, h = UI.GetClassIconTexture(0)
            assert(tex == nil and w == nil and h == nil)
            assert(UI.DrawDispositionIcon(0) == false)
            assert(UI.DrawClassIcon(0) == false)
        "#;
        host.execute(script).unwrap();
    }
    #[test]
    fn review_fix_m5_native_hidden_by_includes_forge_claims_from_managed_vms() {
        let health = Rc::new(RefCell::new(HealthBarClaimsRegistry::new()));
        let hud = Rc::new(RefCell::new(HudClaimsRegistry::new()));
        let forge = host();
        let native = Host::new().unwrap();
        let a = VisibilityLease::with_hud_claims(health.clone(), hud.clone()).unwrap();
        let b = VisibilityLease::with_hud_claims(health, hud).unwrap();
        install_managed_health_adapter(&forge, &a).unwrap();
        install_managed_health_adapter(&native, &b).unwrap();
        a.update(HealthSnapshot::new(true, 50, 100), true);
        b.update(HealthSnapshot::new(true, 50, 100), true);
        forge.execute("ui=require('frontiers_forge.ui');assert(ui.DisableUI('arbitrary label'));assert(ui.DisableHealthBar('another label'))").unwrap();
        native.execute("for _,element in ipairs({'health','compass','hotbar','all'}) do local ids=eqoa.hud.hidden_by(element);assert(#ids==1 and ids[1]=='visibility') end").unwrap();
        a.clear();
        native
            .execute("assert(#eqoa.hud.hidden_by('all')==0)")
            .unwrap();
    }
}

#[cfg(test)]
mod round4_tests {
    use super::*;
    #[test]
    fn round4_minimap_claim_uses_play_health_and_releases_without_hiding_compass() {
        let mut p = crate::play::Play::bundled_ui_fixture();
        p.map.mini.up = true;
        p.map.mini.frame_px = [474.0, 50.0, 586.0, 162.0];
        assert!(crate::fork_ext::minimap_contains(&p.map, [530.0, 106.0]));
        let h = super::super::host::Host::new().unwrap();
        let snapshot = p.forge_snapshot(None);
        h.snapshot.set(snapshot);
        let lease =
            VisibilityLease::new(Rc::new(RefCell::new(HealthBarClaimsRegistry::new()))).unwrap();
        lease.update(snapshot.health, true);
        install_managed_health_adapter(&h, &lease).unwrap();
        h.execute("all=assert(eqoa.hud.hide('all'));assert(#eqoa.hud.hidden_by('minimap')==0)")
            .unwrap();
        publish_claims(&lease.intent.borrow().hud_claims.borrow());
        assert!(
            !effective_visibility().minimap,
            "all keeps the minimap visible"
        );
        h.execute("assert(eqoa.hud.show(all))").unwrap();
        h.execute("claim=assert(eqoa.hud.hide('minimap'))").unwrap();
        publish_claims(&lease.intent.borrow().hud_claims.borrow());
        assert!(super::super::hud_layout::hud_element_visible("compass"));
        assert!(!super::super::hud_layout::hud_element_visible("minimap"));
        assert!(!crate::fork_ext::minimap_contains(&p.map, [530.0, 106.0]));
        h.execute("assert(eqoa.hud.show(claim));local x,e=eqoa.hud.hide('bogus');assert(x==nil and e.code=='invalid_argument')").unwrap();
        publish_claims(&lease.intent.borrow().hud_claims.borrow());
        assert!(super::super::hud_layout::hud_element_visible("minimap"));
        assert!(crate::fork_ext::minimap_contains(&p.map, [530.0, 106.0]));
    }
}

#[cfg(test)]
#[test]
fn round4_minimap_layout_tracks_upstream_drag_and_reset() {
    use crate::hudlayout::{self, Beyond, Piece};
    hudlayout::reset();
    let before = super::hud_layout::hud_layout_json((640, 448));
    assert_eq!(before["minimap"]["frame_x"], 474.0);
    hudlayout::frame_begin();
    hudlayout::note(Piece::Minimap, [474.0, 50.0, 586.0, 162.0], [0.0, 0.0]);
    hudlayout::frame_end();
    hudlayout::set_unlocked(true);
    let b = Beyond::of((640, 448));
    hudlayout::press([530.0, 106.0], b);
    hudlayout::drag_to([500.0, 126.0], b);
    assert!(hudlayout::release());
    let moved = super::hud_layout::hud_layout_json((640, 448));
    assert_eq!(
        moved["minimap"]["frame_x"].as_f64().unwrap(),
        before["minimap"]["frame_x"].as_f64().unwrap() - 30.0
    );
    assert_eq!(moved["minimap"]["frame_y"], 70.0);
    assert_eq!(
        moved["player"], before["player"],
        "moving minimap does not move player bars"
    );
    hudlayout::reset();
    hudlayout::set_unlocked(false);
    assert_eq!(
        super::hud_layout::hud_layout_json((640, 448))["minimap"],
        before["minimap"]
    );
}
