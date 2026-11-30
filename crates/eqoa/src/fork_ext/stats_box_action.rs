// Copyright LoopRook. SPDX-License-Identifier: AGPL-3.0-or-later
//! `eqoa.actions.toggle_stats_box()`: the Stats Box example mod's own action, a name of this build's (the host
//! registers none of it). It is in the frozen record of this build (`docs/modding-enhanced`), not in the host's.
//! `install` is part of this build's `extra_api`.
use crate::modhost::api::{bind, describe, error, require_capability, session};
use crate::modhost::vm::host::Host;
use mlua::{MultiValue, Result};

/// The capability a manifest asks for to call it.
const CAPABILITY: &str = "eqoa.actions.toggle_stats_box";
/// The one mod that may call it; any other mod is told to use its own option.
const OWNER: &str = "eqoa_stats_box";

/// Whether `capability` is the name this module adds.
pub(crate) fn honours(capability: &str) -> bool {
    capability == CAPABILITY
}

pub(crate) fn install(host: &Host) -> Result<()> {
    let lua = &host.lua;
    bind(
        lua,
        "actions",
        "toggle_stats_box",
        lua.create_function(|lua, args: MultiValue| {
            if !args.is_empty() {
                return error(lua, CAPABILITY, "invalid_argument", "this function takes no arguments");
            }
            let addon = session(lua).borrow().addon.clone();
            if let Err((code, msg)) = require_capability(lua, CAPABILITY, CAPABILITY) {
                return error(lua, CAPABILITY, code, &msg);
            }
            if addon != OWNER {
                return error(
                    lua,
                    CAPABILITY,
                    "permission_denied",
                    "this compatibility action belongs to eqoa_stats_box; use eqoa.options.set for your own toggles",
                );
            }
            let cur = crate::modhost::ui::toggles::get_toggle(&addon, "stats_box").unwrap_or(false);
            let next = !cur;
            if let Err(message) = crate::modhost::ui::toggles::set_toggle_persisted(&addon, "stats_box", next) {
                return error(lua, CAPABILITY, "io_error", &message);
            }
            crate::say(stats_box_message(next));
            lua.pack_multi((next, mlua::Value::Nil))
        })?,
    )?;
    // The round it came with (3), as the host's own table gave it before the name moved here.
    describe(lua, CAPABILITY, "supported", Some(3), "");
    Ok(())
}

/// The local diagnostic wording.
pub(crate) fn stats_box_message(shown: bool) -> &'static str {
    if shown { "stats window shown" } else { "stats window hidden" }
}
