// Copyright LoopRook. SPDX-License-Identifier: AGPL-3.0-or-later
//! Chat-history scrolling, published to addons as `eqoa.ChatHistory()`.
//!
//! Stock `VIWndGame` mode 33 (R2 held, or the keyboard's C) gives the chat
//! window the up and down keys; `VIWndChat` steps a line at once and repeats
//! after 0.45 s, then every 0.05 s while held. The stock window still consumes
//! those events when an addon draws its own chat (the build's HUD wrapper keeps
//! its state advancing under a null raster), so this module taps the same key
//! and repeat events and keeps a running count of scroll lines. Addons read
//! the count through `eqoa.ChatHistory()`, a name of this build's own (the host
//! knows none of it: `install` is this build's `extra_api`); the first call
//! after a frame returns the lines scrolled since the addon's previous call.

use std::cell::Cell;

/// Most lines one API call reports. A host that missed frames gets a bounded
/// jump instead of the whole backlog.
#[cfg_attr(not(desktop), allow(dead_code))]
pub(crate) const MAX_STEPS_PER_CALL: i32 = 8;

thread_local! {
    /// The scroll key the stock window is repeating (19, 20, 138 or 139).
    static HELD: Cell<i32> = const { Cell::new(0) };
    /// Seconds until the next repeat, as `WndChat::draw` keeps it.
    static REPEAT: Cell<f32> = const { Cell::new(0.0) };
    /// Signed lines scrolled since the addon runtime started. Monotonic, so a
    /// snapshot can be built more than once a frame without losing a step.
    static TOTAL: Cell<i32> = const { Cell::new(0) };
}

fn step(back: bool) {
    TOTAL.with(|t| t.set(t.get().saturating_add(if back { 1 } else { -1 })));
    #[cfg(desktop)]
    {
        let active = crate::modhost::api::core::CORE.with(|c| c.borrow().view.in_world)
            && !crate::hideui::shows(crate::hideui::Part::Chat);
        crate::modhost::api::core::defer(256, move |c| {
            c.emit(
                "chat.history_scroll",
                serde_json::json!({"active":active,"steps":if active{if back{1}else{-1}}else{0}}),
            );
        });
    }
}

/// Taps the stock chat's scroll key press or release (`WndChat::key_down` and
/// `key_up`). Called by `Play::chat_scroll_key`, which only runs in mode 33.
pub(crate) fn key(key: i32, down: bool) {
    if !down {
        // WndChat clears its held key on any release.
        HELD.with(|h| h.set(0));
        return;
    }
    // WndChat clears the held key before looking at the new one.
    HELD.with(|h| h.set(0));
    let back = match key {
        19 | 138 => true,
        20 | 139 => false,
        _ => return,
    };
    HELD.with(|h| h.set(key));
    REPEAT.with(|r| r.set(0.45));
    step(back);
}

/// Taps the stock chat's repeat clock (`WndChat::draw`): the first repeat
/// after 0.45 s, then every 0.05 s while the key is held. Called once a frame
/// by the build's chat draw wrapper with the frame's `dt` and the game's mode.
pub(crate) fn tick(dt: f32, mode: i32) {
    if mode != 33 || crate::hideui::shows(crate::hideui::Part::Chat) {
        release_held();
        return;
    }
    let held = HELD.with(|h| h.get());
    if !matches!(held, 19 | 20 | 138 | 139) {
        return;
    }
    let left = REPEAT.with(|r| r.get()) - dt;
    if left > 0.0 {
        REPEAT.with(|r| r.set(left));
        return;
    }
    REPEAT.with(|r| r.set(0.05));
    step(matches!(held, 19 | 138));
}

/// The running count, for a host to seed its baseline when it loads.
#[cfg_attr(not(desktop), allow(dead_code))]
pub(crate) fn total() -> i32 {
    TOTAL.with(|t| t.get())
}

/// Stops a held repeat: the mode left 33 (a dialog, zoning, death) or the chat came back to the game, and no key-up
/// is sure to follow. `Play` asks it once a frame through `tick`.
fn release_held() {
    HELD.with(|h| h.set(0));
    REPEAT.with(|r| r.set(0.0));
}

/// For tests: forget the held key and the count.
#[cfg(test)]
pub(crate) fn reset() {
    HELD.with(|h| h.set(0));
    REPEAT.with(|r| r.set(0.0));
    TOTAL.with(|t| t.set(0));
}

/// For tests: the count, set to a value (the API reports the difference from the last call).
#[cfg(all(test, desktop))]
pub(crate) fn set_total_for_test(n: i32) {
    TOTAL.with(|t| t.set(n));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A mod has hidden the game's chat window (what `eqoa.hud.hide` publishes).
    fn claim_chat() {
        crate::hideui::hold(crate::hideui::Parts::NONE.with(crate::hideui::Part::Chat));
    }

    fn unclaim_chat() {
        crate::hideui::hold(crate::hideui::Parts::NONE);
    }

    /// A key steps at once, repeats while held, and stops on release; down is
    /// the opposite sign. The negative control is a non-scroll key.
    #[test]
    fn chat_history_steps_once_then_repeats_while_held() {
        reset();
        claim_chat();
        key(19, true);
        assert_eq!(total(), 1, "up steps back at once");
        tick(0.40, 33);
        assert_eq!(total(), 1, "no repeat before 0.45 s");
        tick(0.05, 33);
        assert_eq!(total(), 2, "first repeat after 0.45 s");
        tick(0.05, 33);
        assert_eq!(total(), 3, "then every 0.05 s");
        key(19, false);
        tick(1.0, 33);
        assert_eq!(total(), 3, "release stops the repeat");

        key(20, true);
        assert_eq!(total(), 2, "down steps forward");
        key(20, false);

        key(146, true);
        tick(1.0, 33);
        assert_eq!(total(), 2, "a non-scroll key neither steps nor repeats");
        reset();
        unclaim_chat();
    }

    /// Leaving mode 33 without a key-up (a dialog, zoning, death) clears the
    /// held repeat. The control holds the same key while active and repeats.
    #[test]
    fn chat_history_stops_repeating_when_the_mode_leaves() {
        reset();
        claim_chat();
        key(19, true);
        assert_eq!(total(), 1, "up steps at once");
        tick(1.0, 0);
        assert_eq!(total(), 1, "no repeat after the mode leaves 33");

        key(19, true);
        assert_eq!(total(), 2, "control: a held key steps at once while active");
        tick(1.0, 33);
        assert_eq!(total(), 3, "control: and keeps repeating while active");
        key(19, false);
        reset();
        unclaim_chat();
    }

    /// With the game's own chat (no mod has hidden it) a held key does not repeat: the count is for a mod that draws
    /// its own. The control: the same hold with the chat claimed repeats.
    #[test]
    fn chat_history_does_not_repeat_for_the_games_own_chat() {
        reset();
        key(19, true);
        tick(1.0, 33);
        assert_eq!(total(), 1, "the game's own chat: no repeat");
        key(19, false);
        claim_chat();
        key(19, true);
        tick(1.0, 33);
        assert_eq!(total(), 3, "control: a claimed chat repeats");
        key(19, false);
        reset();
        unclaim_chat();
    }
}

/// Most lines one `eqoa.ChatHistory()` call reports is `MAX_STEPS_PER_CALL`; this installs the call (the build's
/// `extra_api`, run after the whole API is in place): the chat-history scroll for a mod that draws its own chat window,
/// described as a permanent alias since the first release. `eqoa` is absent under other clients, so a mod guards it.
#[cfg(desktop)]
pub(crate) fn install(host: &crate::modhost::vm::host::Host) -> mlua::Result<()> {
    use std::cell::Cell;
    use std::rc::Rc;
    let lua = &host.lua;
    let eqoa = match lua.globals().get::<Option<mlua::Table>>("eqoa")? {
        Some(t) => t,
        None => lua.create_table()?,
    };
    let state = host.snapshot.clone();
    // Seed from the count at load so the first call reports no invented jump.
    let last = Rc::new(Cell::new(total()));
    eqoa.set(
        "ChatHistory",
        lua.create_function(move |lua, ()| {
            let active = active_in(&state.get());
            let now = total();
            let steps = if active {
                let steps = now.saturating_sub(last.get());
                last.set(now);
                steps.clamp(-MAX_STEPS_PER_CALL, MAX_STEPS_PER_CALL)
            } else {
                // The game's own chat (or no chat mode): keep the baseline current and report nothing, so a later
                // claim starts from here.
                last.set(now);
                0
            };
            let out = lua.create_table()?;
            out.set("active", active)?;
            out.set("steps", steps)?;
            Ok(out)
        })?,
    )?;
    lua.globals().set("eqoa", eqoa)?;
    crate::modhost::api::describe(lua, "eqoa.ChatHistory", "supported", Some(2), "permanent compatibility alias");
    Ok(())
}

/// Whether a mod's own chat window is scrolling the history this frame: in the game, in chat-history mode (33), with
/// the game's chat window hidden by a mod.
#[cfg(desktop)]
pub(crate) fn active_in(snapshot: &crate::modhost::vm::host::Snapshot) -> bool {
    snapshot.in_game && snapshot.ui_mode == 33 && !crate::hideui::shows(crate::hideui::Part::Chat)
}
