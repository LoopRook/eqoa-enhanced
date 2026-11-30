// Code in this file published in EQOA Enhanced 0.4.5 or earlier is MIT (see NOTICE). LoopRook's additions first published in 0.4.6 or later are under the GNU Affero General Public License v3 or later (see LICENSE); upstream and third-party code stays under its own license.
// Upstream portions up to 1e23e80 remain MIT (NOTICE).
//! The fork's part of the HUD: the numbers beside the bars, and what chat-history mode keeps on screen.
use super::HudState;
use render::ui::Vertical;

/// Whether chat-history mode (33) keeps the stock HUD carousel on screen.
/// Stock hides it; the fork keeps it while R2 (or the keyboard's C) reads the
/// history, whether or not an addon owns the chat window. The native history
/// box sits below the bar's menus, so they do not overlap.
pub(crate) fn chat_history_keeps_ability_bar(mode: i32) -> bool {
    mode == 33
}

/// Whether chat-history mode (33) keeps the HUD's right side (minimap, quest
/// tracker, Stats Box) on screen. Stock hides it; the fork keeps it with the
/// stock chat and with an addon-claimed chat alike.
pub(crate) fn chat_history_keeps_right_hud(mode: i32) -> bool {
    mode == 33
}

/// Taps a chat-history key for addons before the stock window consumes it.
pub(crate) fn chat_history_key(key: i32, down: bool) {
    crate::fork_ext::chat_history::key(key, down);
}

/// Steps the addons' history keys on the game's clock: once for each draw of the chat window, held back or not.
pub(crate) fn chat_tick(dt: f32, mode: i32) {
    crate::fork_ext::chat_history::tick(dt, mode);
}

/// What the chat window's draw does in play: the history clock stepped, then the window drawn (or held back).
#[cfg(test)]
pub(crate) fn draw_chat_window(wnd: &mut crate::chat::WndChat, vui: &vi::ui::Vui, r: &mut dyn crate::ui::Layout, now: u32, dt: f32) {
    chat_tick(dt, 33);
    crate::hud::modhud::draw_chat_window(wnd, vui, r, now, dt);
}

/// Whether the stock HUD carousel draws in this mode. `stock_modes` is the
/// stock mode list; chat-history mode 33 is added regardless of who owns the
/// chat window.
pub(crate) fn ability_bar_shown(stock_modes: bool, mode: i32) -> bool {
    stock_modes || chat_history_keeps_ability_bar(mode)
}

#[cfg_attr(not(test), allow(dead_code))]
#[derive(Debug)]
pub(crate) struct Readout {
    pub(crate) text: String,
    pub(crate) center: [i32; 2],
    pub(crate) scale: f32,
    pub(crate) color: [f32; 4],
    pub(crate) vertical: Vertical,
}
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn readouts(s: &HudState, need: u32, flags: [bool; 3]) -> Vec<Readout> {
    let [target_hp_percent, xp_details, hud_numbers] = flags;
    let mut out = Vec::with_capacity(4);
    if hud_numbers {
        if crate::hideui::shows(crate::hideui::Part::Health) {
            let pct = ((s.self_hp as f32 / 255.0) * 100.0).round() as i32;
            out.push(Readout {
                text: format!("{pct}%"),
                center: [99, 35],
                scale: 0.6,
                color: [1.0; 4],
                vertical: Vertical::Top,
            });
        }
        if crate::hideui::shows(crate::hideui::Part::Power) && s.max_power > 0 {
            out.push(Readout {
                text: format!("{}/{}", s.power, s.max_power),
                center: [99, 45],
                scale: 0.6,
                color: [0.4, 0.7, 1.0, 1.0],
                vertical: Vertical::Top,
            });
        }
    }
    if xp_details && need > 0 && crate::hideui::shows(crate::hideui::Part::Exp) {
        let pct = (s.exp as f32 / need as f32 * 100.0).clamp(0.0, 100.0);
        out.push(Readout {
            text: format!("{}/{} ({:.1}%)", s.exp, need, pct),
            center: [99, 55],
            scale: 0.6,
            color: [1.0, 0.85, 0.35, 1.0],
            vertical: Vertical::Top,
        });
    }
    if target_hp_percent && s.target_name.is_some() && crate::hideui::shows(crate::hideui::Part::Target) {
        let pct = ((s.target_hp as f32 / 255.0) * 100.0).round() as i32;
        let color = if pct > 50 {
            [0.4, 1.0, 0.4, 1.0]
        } else if pct > 20 {
            [1.0, 0.9, 0.3, 1.0]
        } else {
            [1.0, 0.3, 0.3, 1.0]
        };
        out.push(Readout {
            text: format!("{pct}%"),
            center: [super::TARGET_AT[0] + 40, super::TARGET_AT[1] + 49],
            scale: 0.65,
            color,
            vertical: Vertical::Bottom,
        });
    }
    out
}

#[cfg(test)]
pub(crate) fn skip_pick(what: super::Pick) -> bool { !super::pick_shows(what) }

#[cfg(test)]
mod tests {
    use super::*;

    /// The history keys' repeat is on the game's clock: a key held down advances only while `chat_tick` is stepped,
    /// and its control, the same key with no step, does not.
    #[test]
    fn the_history_repeat_advances_only_when_the_clock_is_stepped() {
        crate::fork_ext::chat_history::reset();
        chat_history_key(19, true);
        let held = crate::fork_ext::chat_history::total();
        assert_eq!(held, crate::fork_ext::chat_history::total(), "control: with no step the count stays");
        crate::hideui::hold(crate::hideui::Parts::NONE.with(crate::hideui::Part::Chat));
        chat_tick(0.5, 33);
        crate::hideui::hold(crate::hideui::Parts::NONE);
        assert!(crate::fork_ext::chat_history::total() >= 2 && crate::fork_ext::chat_history::total() > held, "stepped, it repeats");
        crate::fork_ext::chat_history::reset();
    }

    #[test]
    fn number_readouts_keep_text_positions_and_independent_switches() {
        let s = HudState {
            self_hp: 128,
            power: 123,
            max_power: 456,
            exp: 50,
            target_name: Some("Rat".into()),
            target_hp: 128,
            ..Default::default()
        };
        let all = readouts(&s, 100, [true; 3]);
        assert_eq!(
            all.iter().map(|r| r.text.as_str()).collect::<Vec<_>>(),
            ["50%", "123/456", "50/100 (50.0%)", "50%"]
        );
        assert_eq!(all[0].center, [99, 35]);
        assert_eq!(
            all[3].center,
            [
                super::super::TARGET_AT[0] + 40,
                super::super::TARGET_AT[1] + 49
            ]
        );
        assert_eq!(all[3].color, [1.0, 0.9, 0.3, 1.0]);
        assert_eq!(all[3].scale, 0.65);
        assert!(
            readouts(&s, 100, [false; 3]).is_empty(),
            "disabled preferences draw no labels"
        );
        let no_values = HudState {
            max_power: 0,
            target_name: None,
            ..s.clone()
        };
        assert_eq!(
            readouts(&no_values, 0, [true; 3]).len(),
            1,
            "unknown power/xp/target has no invented value"
        );
        let target_only = readouts(&s, 100, [true, false, false]);
        assert_eq!(target_only.len(), 1);
        assert_eq!(target_only[0].text, "50%");
    }

}
