// Code in this file published in EQOA Enhanced 0.4.5 or earlier is MIT (see NOTICE). LoopRook's additions first published in 0.4.6 or later are under the GNU Affero General Public License v3 or later (see LICENSE); upstream and third-party code stays under its own license.
//! `eqoa.ChatHistory()` and the bundled Wereoxxs chat scroller.
use super::host::{Host, Snapshot};
use std::fs;
use std::path::{Path, PathBuf};

fn chat_history(total: i32, active: bool) -> crate::fork_ext::chat_history::ChatHistorySnapshot {
    crate::fork_ext::chat_history::ChatHistorySnapshot { active, total }
}

/// The API reports the frame's active flag and the lines scrolled since the
/// addon's previous call. A stock (unclaimed) chat reports nothing; the
/// baseline still follows the count so a later claim does not invent a jump.
#[test]
fn forge_chat_history_api_reports_active_and_step_deltas() {
    crate::fork_ext::chat_history::reset();
    let host = Host::new().unwrap();
    let set = |total, active| {
        host.snapshot.set(Snapshot {
            chat_history: chat_history(total, active),
            ..Default::default()
        });
    };

    set(0, true);
    host.execute("local h=eqoa.ChatHistory(); assert(h.active==true); assert(h.steps==0)")
        .unwrap();
    set(2, true);
    host.execute("local h=eqoa.ChatHistory(); assert(h.active==true); assert(h.steps==2)")
        .unwrap();
    set(2, true);
    host.execute("local h=eqoa.ChatHistory(); assert(h.steps==0)")
        .unwrap();

    // Negative control: without an addon-owned chat the API stays inactive
    // and drops the steps it saw.
    set(9, false);
    host.execute("local h=eqoa.ChatHistory(); assert(h.active==false); assert(h.steps==0)")
        .unwrap();
    set(12, false);
    host.execute("local h=eqoa.ChatHistory(); assert(h.steps==0)")
        .unwrap();
    set(13, true);
    host.execute("local h=eqoa.ChatHistory(); assert(h.steps==1)")
        .unwrap();

    // A host that missed frames gets a bounded jump, not the whole backlog.
    // The next call sees none of the excess: it was dropped, not replayed.
    set(100, true);
    host.execute("local h=eqoa.ChatHistory(); assert(h.steps==8)")
        .unwrap();
    set(100, true);
    host.execute("local h=eqoa.ChatHistory(); assert(h.steps==0)")
        .unwrap();
    crate::fork_ext::chat_history::reset();
}

fn lua_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            lua_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "lua") {
            out.push(path);
        }
    }
}

/// Lua source without comments or strings, so only real `ImGui.Name(` calls
/// are seen.
fn lua_code(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut chars = source.char_indices().peekable();
    while let Some((_, c)) = chars.next() {
        if c == '"' || c == '\'' {
            out.push(c);
            while let Some((_, d)) = chars.next() {
                out.push(d);
                if d == '\\' {
                    if let Some((_, escaped)) = chars.next() {
                        out.push(escaped);
                    }
                } else if d == c {
                    break;
                }
            }
            continue;
        }
        if c == '-' && matches!(chars.peek(), Some((_, '-'))) {
            chars.next();
            if matches!(chars.peek(), Some((_, '['))) {
                chars.next();
                let mut level = 0;
                while matches!(chars.peek(), Some((_, '='))) {
                    level += 1;
                    chars.next();
                }
                if matches!(chars.peek(), Some((_, '['))) {
                    chars.next();
                    while let Some((_, d)) = chars.next() {
                        if d == ']' {
                            let mut close = 0;
                            while matches!(chars.peek(), Some((_, '='))) {
                                close += 1;
                                chars.next();
                            }
                            if close == level && matches!(chars.peek(), Some((_, ']'))) {
                                chars.next();
                                break;
                            }
                        }
                    }
                    out.push('\n');
                    continue;
                }
            }
            while let Some((_, d)) = chars.next() {
                if d == '\n' {
                    out.push('\n');
                    break;
                }
            }
            continue;
        }
        out.push(c);
    }
    out
}

fn imgui_calls(source: &str) -> Vec<String> {
    let code = lua_code(source);
    let mut names = Vec::new();
    let mut at = 0;
    while let Some(pos) = code[at..].find("ImGui.") {
        let start = at + pos + "ImGui.".len();
        let rest = &code[start..];
        let len = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .count();
        if len > 0 && rest[len..].trim_start().starts_with('(') {
            names.push(rest[..len].to_string());
        }
        at = start;
    }
    names.sort();
    names.dedup();
    names
}

/// The real bridge table, not a hand-made facade, must expose every ImGui
/// function the bundled Lua calls. A missing one disables the addon at runtime.
#[test]
fn bundled_lua_calls_only_imgui_symbols_the_real_bridge_exposes() {
    let host = Host::new().unwrap();
    let _bridge = super::bridge::Bridge::install(&host).unwrap();
    let imgui: mlua::Table = host.lua.globals().get("ImGui").unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../bundled-mods");
    let mut files = Vec::new();
    lua_files(&root, &mut files);
    files.sort();
    assert!(!files.is_empty(), "bundled-mods must contain Lua files");

    let mut missing = Vec::new();
    for file in &files {
        let text = fs::read_to_string(file).unwrap();
        for name in imgui_calls(&text) {
            if imgui
                .get::<Option<mlua::Value>>(name.as_str())
                .unwrap()
                .is_none()
            {
                missing.push(format!("{}: ImGui.{}", file.display(), name));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "bundled Lua calls ImGui symbols the bridge lacks:\n{}",
        missing.join("\n")
    );
}

#[derive(Default)]
struct BlitRecorder {
    blits: Vec<u32>,
}

impl vi::ui::Raster for BlitRecorder {
    fn blit(
        &mut self,
        id: u32,
        _flags: u32,
        _at: [i32; 2],
        _a: [i32; 2],
        _b: [i32; 2],
        _mode: i32,
        _alpha: f32,
    ) {
        self.blits.push(id);
    }
    fn stretch_blit(
        &mut self,
        id: u32,
        _flags: u32,
        _at: [i32; 2],
        _size: [i32; 2],
        _a: [i32; 2],
        _b: [i32; 2],
        _mode: i32,
        _alpha: f32,
    ) {
        self.blits.push(id);
    }
    fn fill_fan(&mut self, _color: [f32; 4], _corners: [[i32; 2]; 4]) {}
    fn blit_full(&mut self, id: u32, _flags: u32, _at: [i32; 2], _mode: i32, _alpha: f32) {
        self.blits.push(id);
    }
    fn draw_string(&mut self, _at: [i32; 2], _color: [f32; 4], _s: &[u16]) {}
    fn draw_centered_string(&mut self, _at: [i32; 2], _color: [f32; 4], _s: &[u16], _mode: u32) {}
    fn string_width(&self, _s: &[u16]) -> i32 {
        0
    }
    fn point_size(&self) -> i32 {
        12
    }
    fn viewport(&self) -> [i32; 4] {
        [0, 0, 639, 447]
    }
    fn set_viewport(&mut self, _v: [i32; 4]) {}
}

fn test_vui() -> vi::ui::Vui {
    let atlas = (0..252)
        .map(|_| vi::ui::UiTexEntry {
            uv1: [16, 16],
            ..Default::default()
        })
        .collect();
    vi::ui::Vui::new(Default::default(), Default::default(), atlas)
}

fn set_claims(elements: &[&str]) {
    use crate::fork_ext::addons::claims::InstanceToken;
    use crate::fork_ext::addons::visibility::{HudClaimsRegistry, publish_claims};
    let mut reg = HudClaimsRegistry::new();
    let token = InstanceToken::next().unwrap();
    for el in elements {
        reg.disable(el, token, "test");
    }
    publish_claims(&reg);
}

fn clear_claims() {
    crate::fork_ext::addons::visibility::publish_claims(
        &crate::fork_ext::addons::visibility::HudClaimsRegistry::new(),
    );
}

/// Upstream draws the HUD carousel in modes 0/30/38/43 only. Mode 33 (R2/C
/// held to read the chat history) keeps it too, whether or not an addon owns
/// the chat window: the native history box sits below the bar.
#[test]
#[cfg(not(target_arch = "wasm32"))]
fn forge_chat_history_keeps_ability_bar_in_mode_33_always() {
    use crate::hudmenu::HudMenus;

    let vui = test_vui();
    let mut menus = HudMenus::default();
    menus.build(
        &Default::default(),
        &Default::default(),
        &Default::default(),
        Default::default(),
    );
    menus.sel = 0;
    let play_condition = |mode: i32| {
        crate::hud::fork_hud::ability_bar_shown(matches!(mode, 0 | 30 | 38 | 43), mode)
    };
    let draw = |menus: &mut HudMenus| {
        let mut r = BlitRecorder::default();
        crate::hud::fork_hud::draw_hud_menus(menus, &vui, &mut r, 0, &|_, _| Vec::new());
        r.blits.len()
    };

    // Stock mode 33 is not in upstream's carousel mode list, so the fork adds
    // it for the native chat too.
    clear_claims();
    assert!(crate::hud::fork_hud::chat_history_keeps_ability_bar(33));
    assert!(play_condition(33), "stock mode 33 keeps the ability bar");
    assert!(
        draw(&mut menus) > 0,
        "the bar is drawable when nothing hides it"
    );

    // A claimed chat changes nothing here, and the bar's own claim still
    // hides it.
    set_claims(&["chat_window"]);
    assert!(crate::hud::fork_hud::chat_history_keeps_ability_bar(33));
    assert!(
        play_condition(33),
        "claimed chat keeps the ability bar in mode 33"
    );
    assert!(draw(&mut menus) > 0);
    set_claims(&["chat_window", "hotbar_draw_compact", "hotbar_draw_expanded"]);
    assert_eq!(
        draw(&mut menus),
        0,
        "a mod owning the bars still suppresses them"
    );

    // Negative controls: a menu (mode 1) still hides the bar, the other modes
    // are unchanged, and releasing the chat claim changes nothing.
    assert!(!crate::hud::fork_hud::chat_history_keeps_ability_bar(1));
    assert!(!play_condition(1), "a menu (mode 1) still hides the bar");
    assert!(!crate::hud::fork_hud::chat_history_keeps_ability_bar(0));
    assert!(!crate::hud::fork_hud::chat_history_keeps_ability_bar(30));
    clear_claims();
    assert!(
        play_condition(33),
        "releasing the chat claim keeps the bar up"
    );
}

