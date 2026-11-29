// Code in this file published in EQOA Enhanced 0.4.5 or earlier is MIT (see NOTICE). LoopRook's additions first published in 0.4.6 or later are under the GNU Affero General Public License v3 or later (see LICENSE); upstream and third-party code stays under its own license.
//! The host's services table: the functions the host installs into a mod's Lua state for its own use (texture, font and
//! sound loading, the callbacks `eqoa.settings` and the manager call, the log, the mod's two paths). It is a registry
//! table of the Lua state, not a global: a mod's Lua cannot see it, and `eqoa.textures`, `eqoa.fonts`, `eqoa.sound` and
//! `eqoa.settings` fetch their functions back from it by the keys below. (It was the global `UiForge` of the
//! FrontiersForge compatibility layer until that layer left, 2026-11-29.)
use mlua::{Lua, Result, Table};

const REGISTRY_KEY: &str = "eqoa_services";

pub(crate) const LOG: &str = "log";
pub(crate) const CALLBACK_TYPE: &str = "callback_type";
pub(crate) const REGISTER_CALLBACK: &str = "register_callback";
pub(crate) const LOAD_FONT: &str = "load_font";
pub(crate) const LOAD_TEXTURE: &str = "load_texture";
pub(crate) const RELEASE_TEXTURE: &str = "release_texture";
pub(crate) const CREATE_TEXTURE_FROM_MEMORY: &str = "create_texture_from_memory";
pub(crate) const GRAPHICS: &str = "graphics";
pub(crate) const CREATE_TEXTURE_FROM_FILE: &str = "create_texture_from_file";
pub(crate) const LOAD_SOUND: &str = "load_sound";
pub(crate) const PLAY_SOUND: &str = "play_sound";
pub(crate) const STOP_SOUND: &str = "stop_sound";
pub(crate) const IS_SOUND_PLAYING: &str = "is_sound_playing";
pub(crate) const SET_SOUND_VOLUME: &str = "set_sound_volume";
pub(crate) const RELEASE_SOUND: &str = "release_sound";
pub(crate) const SCRIPTS_PATH: &str = "scripts_path";
pub(crate) const RESOURCES_PATH: &str = "resources_path";

/// Makes the table for `lua` and keeps it in the state's registry.
pub(crate) fn create(lua: &Lua) -> Result<Table> {
    let table = lua.create_table()?;
    lua.set_named_registry_value(REGISTRY_KEY, table.clone())?;
    Ok(table)
}

/// The state's services table.
pub(crate) fn get(lua: &Lua) -> Result<Table> {
    lua.named_registry_value(REGISTRY_KEY)
}

#[cfg(test)]
thread_local! {
    /// Whether a test state also gets the old global name `UiForge` (a forwarding view of the table under the old
    /// key names), so the host tests written in terms of it keep running. `no_global_services_table...` turns it off.
    pub(crate) static TEST_GLOBAL: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// Test states only: the old global `UiForge`, forwarding to the services table.
#[cfg(test)]
pub(crate) fn legacy_test_global(lua: &Lua) -> Result<()> {
    if !TEST_GLOBAL.with(std::cell::Cell::get) {
        return Ok(());
    }
    let chunk = r#"
        local s = ...
        local names = {Log='log', CallbackType='callback_type', RegisterCallback='register_callback',
            LoadFont='load_font', LoadTexture='load_texture', ReleaseTexture='release_texture',
            CreateTextureFromMemory='create_texture_from_memory', LoadSound='load_sound', PlaySound='play_sound',
            StopSound='stop_sound', IsSoundPlaying='is_sound_playing', SetSoundVolume='set_sound_volume',
            ReleaseSound='release_sound'}
        UiForge = setmetatable({}, {__index = function(_, k)
            if k == 'IGraphicsApi' then
                return setmetatable({}, {__index = function(_, j)
                    if j == 'CreateTextureFromFile' then return s.graphics.create_texture_from_file end
                end})
            end
            return s[names[k] or k]
        end})
    "#;
    lua.load(chunk).call::<()>(get(lua)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fork_ext::addons::{discovery::discover, host::Host};

    fn mod_host(name: &str) -> Host {
        let root = std::env::temp_dir().join(format!("eqoa_services_{name}_{}", std::process::id()));
        let dir = root.join("fixture");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("main.lua"), "-- fixture").unwrap();
        std::fs::write(
            dir.join("mod.json"),
            r#"{"schemaVersion":1,"runtime":"lua","api":"eqoa/1","id":"fixture","entry":"main.lua"}"#,
        )
        .unwrap();
        Host::for_addon(&discover(&root).addons[0]).unwrap()
    }

    /// A mod's Lua state has no global `UiForge` (nor any global that carries the services' functions): the table is
    /// a registry table the host reads back from. Control: the test-only forwarding global, when asked for, is found by
    /// the same probe, and the services table is there in the registry either way, with its neutral keys.
    #[test]
    fn no_global_services_table_in_a_mods_lua_state() {
        const PROBE: &str = r#"
            local found = {}
            for k, v in pairs(_G) do
                if k == 'UiForge' then found[#found + 1] = k end
                if type(v) == 'table' and rawget(v, 'load_texture') ~= nil then found[#found + 1] = tostring(k) end
            end
            return table.concat(found, ',')
        "#;
        TEST_GLOBAL.with(|c| c.set(false));
        let host = mod_host("none");
        let found: String = host.lua.load(PROBE).eval().unwrap();
        assert_eq!(found, "", "no global UiForge, and no global holding the services");
        let services = get(&host.lua).unwrap();
        for key in [LOG, CALLBACK_TYPE, REGISTER_CALLBACK, SCRIPTS_PATH, RESOURCES_PATH] {
            assert!(!services.get::<mlua::Value>(key).unwrap().is_nil(), "{key} is in the registry table");
        }
        assert!(services.get::<mlua::Value>("RegisterCallback").unwrap().is_nil(), "no Forge-style key");
        TEST_GLOBAL.with(|c| c.set(true));
        let host = mod_host("control");
        let found: String = host.lua.load(PROBE).eval().unwrap();
        assert!(found.contains("UiForge"), "control: the probe finds the test-only global: {found:?}");
    }
}
