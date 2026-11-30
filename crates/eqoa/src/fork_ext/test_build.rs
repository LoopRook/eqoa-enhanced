// Copyright LoopRook. SPDX-License-Identifier: AGPL-3.0-or-later
//! What the host's own tests reach of the build that is running them: the mods it ships, the examples beside them, the
//! test helpers and the slots it sets. The tests name them here (`crate::test_build`), not by the build's own folder.
pub(crate) use crate::fork_ext::{bundled, example_mods, host_slots, session_replay};
/// The HUD parts the host's tests ask about that the build adds around the game's own: what chat-history mode keeps on
/// screen, the number readouts and the report button's pick.
pub(crate) mod hud {
    pub(crate) use crate::hud::forkhud::{Readout, ability_bar_shown, chat_history_keeps_ability_bar, chat_history_keeps_right_hud, draw_chat_window, readouts, skip_pick};
}
