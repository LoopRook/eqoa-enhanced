//! This build's own observer of the game, beside the mod host's: the report's state snapshot and the combat
//! telemetry. The host's observer (`HostObserver`) knows neither.
use super::Play;
use crate::walker::Walker;

/// The state a report would describe, noted for the frame just begun.
pub(super) fn note_frame(play: &Play, walker: Option<&Walker>) {
    crate::report::note_state(|| super::report_state::describe(play, walker));
}

pub(super) struct ForkObserver;

pub(super) fn observer() -> Box<dyn crate::hooks::Observer> {
    Box::new(ForkObserver)
}

impl crate::hooks::Observer for ForkObserver {
    fn frame(&self, play: &Play, walker: &Walker, _lib: &esf::Library, _game_frame: bool) {
        note_frame(play, Some(walker));
    }

    fn hit(&self, _play: &Play, _attacker: u32, _amount: i32, _defender: u32, _rgb: Option<[u8; 3]>, _tag: Option<net::session::NumberTag>) {
        // Unit tests never emit to a real companion. The browser has no native socket or SystemTime clock.
        #[cfg(all(not(target_arch = "wasm32"), not(test)))]
        {
            let event = super::snapshot(_play, _attacker, _amount, _defender);
            let ts = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0.0, |d| d.as_secs_f64());
            crate::fork_ext::telemetry::combat_event(&event.event(ts));
        }
    }
}
