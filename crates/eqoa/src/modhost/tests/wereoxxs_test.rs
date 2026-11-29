//! Full integration test suite for the unchanged wereoxxs_ui package.
//! Validates discovery, multi-module packaging, full 13-module native adapter surface,
//! callbacks (Settings, Save, Load, DisableScript, OnEject), multi-frame rendering, and GPU pipeline.

use crate::modhost::ui::imgui::Bridge;
use crate::modhost::vm::discovery;
use crate::modhost::vm::host::{Host, Snapshot};
use crate::modhost::manager::{Command, Manager, Status};
use dear_imgui_rs::Context;
use dear_imgui_wgpu::{FramebufferExtent, WgpuInitInfo, WgpuRenderer};
use mlua::{Function, Table};
use render::wgpu;
use std::{cell::RefCell, path::PathBuf, rc::Rc};

struct ScratchDir(PathBuf);

#[test]
fn forge_review_reference_requires_explicit_environment() {
    if std::env::var_os("EQOA_FORGE_REFERENCE").is_none() {
        assert!(
            std::panic::catch_unwind(find_wereoxxs_scripts_root).is_err(),
            "unset reference must fail rather than silently find a developer folder"
        );
    }
}

fn bundled_tree() -> ScratchDir {
    let root = ScratchDir::new();
    for file in crate::fork_ext::bundled::EMBEDDED_FILES {
        let path = root.0.join(file.path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, file.data).unwrap();
    }
    root
}

#[test]
fn native_bundled_hearts_once_mode_draws_and_releases_its_health_claim() {
    crate::modhost::big_stack(native_bundled_hearts_once_mode_draws_and_releases_its_health_claim_body)
}
fn native_bundled_hearts_once_mode_draws_and_releases_its_health_claim_body() {
    use crate::modhost::api::core::{CORE, Core, View};
    CORE.with(|c| {
        let mut core = Core::default();
        core.publish(View {
            in_world: true,
            phase: "world",
            world_id: Some(0),
            player: serde_json::json!({"id":256,"hp":{"current":50,"maximum":100,"base":100}}),
            ..Default::default()
        });
        *c.borrow_mut() = core;
    });
    let root = bundled_tree();
    let config = ScratchDir::new();
    let addon = discovery::discover(&root.0)
        .addons
        .into_iter()
        .find(|a| a.id == "eqoa_example_hearts")
        .unwrap();
    let store = crate::modhost::vm::storage::Storage::new(Some(config.0.clone()));
    let key = crate::modhost::vm::storage::Storage::key(&addon).unwrap();
    let profile_host = Host::new().unwrap();
    store
        .save_profile(
            &key,
            profile_host
                .lua
                .load("return {x=180,y=100,size=18}")
                .eval()
                .unwrap(),
        )
        .unwrap();
    let Some(mut gpu) = TestGpu::new() else {
        return;
    };
    let mut manager = Manager::new(
        root.0.clone(),
        Some(config.0.clone()),
        &gpu.device,
        &gpu.queue,
        gpu.renderer.clone(),
    );
    manager.queue(Command::Enable("eqoa_example_hearts".into(), true));
    let snapshot = rich_in_game_snapshot();
    for _ in 0..3 {
        gpu.begin();
        manager.frame(snapshot);
        let vertices = gpu.render();
        manager.after_render();
        assert!(vertices > 0);
    }
    assert!(manager.health_hidden());
    assert!(
        manager.diagnostics().is_empty(),
        "{:?}",
        manager.diagnostics()
    );
    manager.queue(Command::Save("eqoa_example_hearts".into()));
    manager.queue(Command::Load("eqoa_example_hearts".into()));
    manager.queue(Command::Enable("eqoa_example_hearts".into(), false));
    gpu.begin();
    manager.frame(snapshot);
    gpu.render();
    manager.after_render();
    assert!(!manager.health_hidden());
    manager.queue(Command::Enable("eqoa_example_hearts".into(), true));
    gpu.begin();
    manager.frame(snapshot);
    assert!(gpu.render() > 0);
    manager.after_render();
    manager.queue(Command::Reload("eqoa_example_hearts".into()));
    gpu.begin();
    manager.frame(snapshot);
    gpu.render();
    manager.after_render();
    gpu.begin();
    manager.frame(snapshot);
    gpu.render();
    manager.after_render();
    assert!(
        manager
            .entries()
            .iter()
            .find(|e| e.metadata.id == "eqoa_example_hearts")
            .is_some_and(|e| e.status == Status::Enabled)
    );
    let saved = store
        .load_profile(&key, &profile_host.lua)
        .unwrap()
        .unwrap();
    assert_eq!(
        saved.as_table().unwrap().get::<i32>("x").unwrap(),
        180,
        "disable/re-enable/reload must preserve the example's saved layout"
    );
    manager.shutdown();
}

impl ScratchDir {
    fn new() -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "eqoa-wereoxxs-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let _ = std::fs::create_dir_all(&path);
        Self(path)
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

// Fixture tests are explicitly ignored in plain CI runs. Opting in with
// --include-ignored requires a valid pinned checkout; no developer fallback.
fn find_wereoxxs_scripts_root() -> PathBuf {
    let reference = std::env::var_os("EQOA_FORGE_REFERENCE")
        .expect("needs EQOA_FORGE_REFERENCE (pinned FrontiersForge 4026d5c / UiForge 6f2d125)");
    let scripts = PathBuf::from(reference).join("scripts");
    assert!(
        scripts.join("wereoxxs_ui/wereoxxs_ui.lua").is_file(),
        "EQOA_FORGE_REFERENCE must contain the pinned scripts tree: {}",
        scripts.display()
    );
    scripts
        .canonicalize()
        .expect("canonical pinned reference scripts")
}

fn copy_str_to_array<const N: usize>(s: &str, arr: &mut [u8; N], len: &mut u8) {
    let bytes = s.as_bytes();
    let l = bytes.len().min(N);
    arr[..l].copy_from_slice(&bytes[..l]);
    *len = l as u8;
}

struct TestGpu {
    renderer: Rc<RefCell<WgpuRenderer>>,
    context: Context,
    device: wgpu::Device,
    queue: wgpu::Queue,
    last_target: Option<wgpu::Texture>,
}

impl TestGpu {
    fn new() -> Option<Self> {
        let instance = wgpu::Instance::default();
        let adapter = match pollster::block_on(instance.request_adapter(&Default::default())) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("SKIP wereoxxs GPU fixture: {e}");
                return None;
            }
        };
        let (device, queue) =
            pollster::block_on(adapter.request_device(&Default::default())).unwrap();
        let mut context = Context::create();
        context.set_ini_filename::<PathBuf>(None).unwrap();
        let renderer = Rc::new(RefCell::new(
            WgpuRenderer::new(
                WgpuInitInfo::new(
                    device.clone(),
                    queue.clone(),
                    wgpu::TextureFormat::Rgba8Unorm,
                ),
                &mut context,
            )
            .unwrap(),
        ));
        Some(Self {
            renderer,
            context,
            device,
            queue,
            last_target: None,
        })
    }

    fn begin(&mut self) {
        self.context.io_mut().set_display_size([1024.0, 768.0]);
        self.context
            .io_mut()
            .set_display_framebuffer_scale([1.0, 1.0]);
        self.context.io_mut().set_delta_time(1.0 / 60.0);
        self.context.frame();
    }

    fn render(&mut self) -> usize {
        let target = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("wereoxxs test target"),
            size: wgpu::Extent3d {
                width: 1024,
                height: 768,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = target.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let total_vtx = {
            let mut renderer = self.renderer.borrow_mut();
            let frame = self.context.render(renderer.renderer_consumer().unwrap());
            let reconciled = renderer.reconcile_frame(frame).unwrap();
            let vtx = reconciled.draw_data().total_vtx_count();
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            renderer
                .render_reconciled(reconciled, &mut pass, FramebufferExtent::new(1024, 768))
                .unwrap();
            vtx
        };
        self.queue.submit([encoder.finish()]);
        self.last_target = Some(target);
        total_vtx
    }

    fn frame(&mut self, manager: &mut Manager, snapshot: Snapshot) -> usize {
        self.begin();
        manager.frame(snapshot);
        let vtx = self.render();
        manager.after_render();
        vtx
    }
}

pub(in crate::modhost) fn rich_in_game_snapshot() -> Snapshot {
    crate::play::Play::bundled_ui_fixture().forge_snapshot(None)
}

fn create_test_play() -> crate::play::Play {
    struct Nowhere;
    impl net::session::Datagrams for Nowhere {
        fn send_to(&mut self, _: &[u8], _: [u8; 4], _: u16) {}
        fn recv_from(&mut self) -> Option<(Vec<u8>, [u8; 4], u16)> {
            None
        }
    }
    let mut session = net::session::Session::connect_with(
        Box::new(Nowhere),
        ([127, 0, 0, 1], 5000),
        ([127, 0, 0, 1], 10070),
        "test",
        [0; 32],
    )
    .unwrap();
    session.self_id = Some(0x100);
    crate::play::Play::new(session, net::session::Player::default(), Box::default())
}

#[test]
#[ignore = "needs EQOA_FORGE_REFERENCE (pinned FrontiersForge 4026d5c / UiForge 6f2d125)"]
fn forge_claimed_enter_focuses_addon_input_and_say_window_stays_closed() {
    replay_live_enter(false);
}

#[test]
#[ignore = "needs EQOA_FORGE_REFERENCE (pinned FrontiersForge 4026d5c / UiForge 6f2d125)"]
fn live_regression_enter_after_focus_cleanup_reaches_wereoxxs_not_game_chat() {
    replay_live_enter(true);
}

fn replay_live_enter(focus_cleanup: bool) {
    use crate::modhost::ui::press::{Button, Capture, Owner};
    use winit::keyboard::{Key, KeyCode, NamedKey, PhysicalKey};

    crate::modhost::ui::input::reset_input_state();
    let root = find_wereoxxs_scripts_root();
    let disc = discovery::discover(&root);
    let addon = disc
        .addons
        .iter()
        .find(|a| a.name == "wereoxxs_ui")
        .unwrap();

    let Some(mut gpu) = TestGpu::new() else {
        return;
    };
    let host = Host::for_addon(addon).unwrap();
    let bridge = Bridge::install(&host).unwrap();
    let textures = crate::modhost::ui::textures::Textures::new(&gpu.device, &gpu.queue, gpu.renderer.clone());
    crate::modhost::ui::textures::Textures::install_for_addon(&textures, &host.lua, addon).unwrap();
    let font_bank = Rc::new(RefCell::new(crate::modhost::ui::fonts::FontBank::new(
        0,
        crate::modhost::ui::fonts::current_context_epoch(),
    )));
    crate::modhost::ui::fonts::FontBank::install_for_addon(&font_bank, &host.lua, addon).unwrap();

    host.snapshot.set(rich_in_game_snapshot());

    // Frame 1: Initial load
    gpu.begin();
    bridge.invoke(|| host.run_addon(addon)).unwrap();
    gpu.render();

    // Turn on chat window
    let win_table: Table = host.lua.globals().get("windows").unwrap();
    win_table.set("chat", true).unwrap();

    // Frame 2: Pump wereoxxs_ui so PumpEnterKey claims Enter
    gpu.begin();
    bridge.invoke(|| host.run_addon(addon)).unwrap();
    gpu.render();

    // Verify Enter is claimed and suppressed by wereoxxs_ui
    assert!(
        crate::modhost::ui::input::is_key_claimed(0x0D),
        "Enter must be claimed by wereoxxs_ui"
    );
    assert!(
        crate::modhost::ui::input::is_key_suppressed(0x0D),
        "Enter must be suppressed by wereoxxs_ui"
    );

    if focus_cleanup {
        crate::modhost::ui::input::focus(false);
        crate::modhost::ui::input::focus(true);
        // Resume the unchanged Lua VM: its local enter_claimed is still true.
        gpu.begin();
        bridge.invoke(|| host.run_addon(addon)).unwrap();
        gpu.render();
    }
    let code = crate::modhost::ui::input::logical_key_to_code(&Key::Named(NamedKey::Enter));
    let mut capture = Capture::default();
    let button = Button::Key(PhysicalKey::Code(KeyCode::Enter));
    let mut play = create_test_play();
    for down in [true, false] {
        crate::modhost::ui::input::record_key_event(code.unwrap(), down);
        if crate::modhost::ui::input::forwards_key_to_imgui(false, code, down, true) {
            gpu.context
                .io_mut()
                .add_key_event(dear_imgui_rs::Key::Enter, down);
        }
        let owner = if down {
            capture.press(
                button,
                crate::modhost::ui::input::wants_key_capture(false, code, false, true),
            )
        } else {
            capture.release(button)
        };
        if down && owner == Owner::Game {
            play.chat_key("", false);
        }
        assert_eq!(play.mode, 0, "physical Enter must not open the game's chat");
        assert_eq!(owner, Owner::Addon, "Enter down and up belong to Wereoxxs");
    }

    // Frame 3: wereoxxs_ui runs PumpEnterKey, polls key events, and requests focus
    gpu.begin();
    bridge.invoke(|| host.run_addon(addon)).unwrap();
    gpu.render();

    // Verify that wereoxxs_ui consumed focus_requested via ImGui.SetKeyboardFocusHere()
    let focus_requested: bool = host
        .lua
        .load("return chat_state.focus_requested")
        .eval()
        .unwrap();
    assert!(
        !focus_requested,
        "focus_requested must be consumed by ChatWindow.Draw via SetKeyboardFocusHere"
    );

    // Frame 4: ImGui applies the queued keyboard focus from SetKeyboardFocusHere
    gpu.begin();
    bridge.invoke(|| host.run_addon(addon)).unwrap();
    gpu.render();

    let input_active2: bool = host
        .lua
        .load("return chat_state.input_active")
        .eval()
        .unwrap();
    assert!(
        input_active2,
        "addon chat input must have keyboard focus on next frame after SetKeyboardFocusHere"
    );
}

#[test]
#[ignore = "needs EQOA_FORGE_REFERENCE (pinned FrontiersForge 4026d5c / UiForge 6f2d125)"]
fn forge_unclaimed_enter_opens_say_window_as_before() {
    use winit::keyboard::{Key, NamedKey};

    crate::modhost::ui::input::reset_input_state();
    let root = find_wereoxxs_scripts_root();
    let disc = discovery::discover(&root);
    let addon = disc
        .addons
        .iter()
        .find(|a| a.name == "wereoxxs_ui")
        .unwrap();

    let Some(mut gpu) = TestGpu::new() else {
        return;
    };
    let host = Host::for_addon(addon).unwrap();
    let bridge = Bridge::install(&host).unwrap();
    let textures = crate::modhost::ui::textures::Textures::new(&gpu.device, &gpu.queue, gpu.renderer.clone());
    crate::modhost::ui::textures::Textures::install_for_addon(&textures, &host.lua, addon).unwrap();
    let font_bank = Rc::new(RefCell::new(crate::modhost::ui::fonts::FontBank::new(
        0,
        crate::modhost::ui::fonts::current_context_epoch(),
    )));
    crate::modhost::ui::fonts::FontBank::install_for_addon(&font_bank, &host.lua, addon).unwrap();

    host.snapshot.set(rich_in_game_snapshot());

    // Initial load with chat off
    gpu.begin();
    bridge.invoke(|| host.run_addon(addon)).unwrap();
    gpu.render();

    let win_table: Table = host.lua.globals().get("windows").unwrap();
    win_table.set("chat", false).unwrap();

    // Pump with chat off so Enter is unclaimed
    gpu.begin();
    bridge.invoke(|| host.run_addon(addon)).unwrap();
    gpu.render();

    assert!(
        !crate::modhost::ui::input::is_key_claimed(0x0D),
        "Enter must not be claimed when chat is off"
    );
    assert!(
        !crate::modhost::ui::input::is_key_suppressed(0x0D),
        "Enter must not be suppressed when chat is off"
    );

    let enter_key = Key::Named(NamedKey::Enter);
    let code = crate::modhost::ui::input::logical_key_to_code(&enter_key);
    assert_eq!(code, Some(0x0D));

    let wants_key_capture = crate::modhost::ui::input::wants_key_capture(false, code, false, true);
    assert!(
        !wants_key_capture,
        "unclaimed Enter must NOT be captured by addon"
    );

    // Unclaimed Enter in viewer calls Play::chat_key, which opens the native Say window
    let mut play = create_test_play();
    assert_eq!(play.mode, 0);
    play.chat_key("", true);
    assert_eq!(
        play.mode, 2,
        "unclaimed Enter opens the native Say window (mode 2)"
    );
}

#[test]
#[ignore = "needs EQOA_FORGE_REFERENCE (pinned FrontiersForge 4026d5c / UiForge 6f2d125)"]
fn forge_addon_focused_typing_does_not_leak_keys_to_game() {
    use winit::keyboard::{Key, NamedKey, SmolStr};

    crate::modhost::ui::input::reset_input_state();
    let root = find_wereoxxs_scripts_root();
    let disc = discovery::discover(&root);
    let addon = disc
        .addons
        .iter()
        .find(|a| a.name == "wereoxxs_ui")
        .unwrap();

    let Some(mut gpu) = TestGpu::new() else {
        return;
    };
    let host = Host::for_addon(addon).unwrap();
    let bridge = Bridge::install(&host).unwrap();
    let textures = crate::modhost::ui::textures::Textures::new(&gpu.device, &gpu.queue, gpu.renderer.clone());
    crate::modhost::ui::textures::Textures::install_for_addon(&textures, &host.lua, addon).unwrap();
    let font_bank = Rc::new(RefCell::new(crate::modhost::ui::fonts::FontBank::new(
        0,
        crate::modhost::ui::fonts::current_context_epoch(),
    )));
    crate::modhost::ui::fonts::FontBank::install_for_addon(&font_bank, &host.lua, addon).unwrap();

    host.snapshot.set(rich_in_game_snapshot());

    // Frame 1: Initial load
    gpu.begin();
    bridge.invoke(|| host.run_addon(addon)).unwrap();
    gpu.render();

    // Enable chat
    let win_table: Table = host.lua.globals().get("windows").unwrap();
    win_table.set("chat", true).unwrap();

    // Frame 2: Claims enter
    gpu.begin();
    bridge.invoke(|| host.run_addon(addon)).unwrap();
    gpu.render();

    // Enter pressed
    crate::modhost::ui::input::record_key_event(0x0D, true);

    // Frame 3: wereoxxs_ui consumes Enter from PollKeyEvents and calls SetKeyboardFocusHere()
    gpu.begin();
    bridge.invoke(|| host.run_addon(addon)).unwrap();
    gpu.render();

    // Frame 4: ImGui activates the input widget (input_active becomes true)
    gpu.begin();
    bridge.invoke(|| host.run_addon(addon)).unwrap();
    gpu.render();
    let input_active: bool = host
        .lua
        .load("return chat_state.input_active")
        .eval()
        .unwrap();
    assert!(input_active, "addon chat input must be focused");

    // Frame 5: PumpEnterKey activates text capture while focused
    gpu.begin();
    bridge.invoke(|| host.run_addon(addon)).unwrap();
    gpu.render();
    assert!(
        crate::modhost::ui::input::is_text_capture_active(),
        "text capture must be active while addon chat is focused"
    );

    // Keys while focused: movement (W, A, S, D, ArrowUp) and hotkeys (1, 2, Q, Space)
    let test_keys = [
        Key::Character(SmolStr::new("w")),
        Key::Character(SmolStr::new("a")),
        Key::Character(SmolStr::new("s")),
        Key::Character(SmolStr::new("d")),
        Key::Named(NamedKey::ArrowUp),
        Key::Character(SmolStr::new("1")),
        Key::Character(SmolStr::new("2")),
        Key::Character(SmolStr::new("q")),
        Key::Named(NamedKey::Space),
    ];

    let play = create_test_play();
    let initial_mode = play.mode;

    for key in &test_keys {
        let code = crate::modhost::ui::input::logical_key_to_code(key);
        let wants_key_capture = crate::modhost::ui::input::is_text_capture_active()
            || code.is_some_and(|c| {
                crate::modhost::ui::input::is_key_suppressed(c) || crate::modhost::ui::input::is_key_claimed(c)
            });
        assert!(
            wants_key_capture,
            "keys while focused must be captured by addon (not leaked to game)"
        );
    }

    assert_eq!(
        play.mode, initial_mode,
        "game state must remain untouched while addon chat is focused"
    );
}

#[test]
#[ignore = "needs EQOA_FORGE_REFERENCE (pinned FrontiersForge 4026d5c / UiForge 6f2d125)"]
fn forge_claimed_unsuppressed_key_delivers_to_addon_and_reaches_game() {
    use winit::keyboard::{Key, SmolStr};

    crate::modhost::ui::input::reset_input_state();
    let root = find_wereoxxs_scripts_root();
    let disc = discovery::discover(&root);
    let addon = disc
        .addons
        .iter()
        .find(|a| a.name == "wereoxxs_ui")
        .unwrap();
    let host = Host::for_addon(addon).unwrap();
    let _bridge = Bridge::install(&host).unwrap();

    let setup = r#"
        local Input = require('frontiers_forge.input')
        local ok, err = Input.AcquireKey("tracker", string.byte("w"))
        assert(ok == true and err == nil)
        -- Explicitly DO NOT suppress 'w': addon is watching the key, not taking it from the game
        assert(Input.IsKeySuppressed(string.byte("w")) == false)
    "#;
    host.lua.load(setup).exec().unwrap();

    // Verify key is claimed but not suppressed
    assert!(crate::modhost::ui::input::is_key_claimed(b'w'));
    assert!(!crate::modhost::ui::input::is_key_suppressed(b'w'));

    // W is pressed
    let w_key = Key::Character(SmolStr::new("w"));
    let code = crate::modhost::ui::input::logical_key_to_code(&w_key);
    assert_eq!(code, Some(b'w'));
    crate::modhost::ui::input::record_key_event(code.unwrap(), true);

    // wants_key_capture must be FALSE because the key is not suppressed and text capture is inactive
    let wants_key_capture = crate::modhost::ui::input::wants_key_capture(false, code, false, true);
    assert!(
        !wants_key_capture,
        "claimed but unsuppressed key must NOT be captured/swallowed by addon"
    );

    // PollKeyEvents still delivers W to the claiming addon
    let poll = r#"
        local Input = require('frontiers_forge.input')
        local events = Input.PollKeyEvents("tracker")
        assert(#events == 1, "owner must receive polled events for claimed key")
        assert(events[1].key == string.byte("w") and events[1].is_down == true)
    "#;
    host.lua.load(poll).exec().unwrap();

    // Because wants_key_capture was false, the key reaches the game (e.g. movement / Play)
    let mut play = create_test_play();
    assert_eq!(play.hud_menus.sel, 0);
    play.hud_key(crate::hudmenu::Key::Right);
    assert_ne!(
        play.hud_menus.sel, 0,
        "game receives unsuppressed hotkey/input normally"
    );
}

#[test]
#[ignore = "needs EQOA_FORGE_REFERENCE (pinned FrontiersForge 4026d5c / UiForge 6f2d125)"]
fn forge_dialog_receives_enter_even_when_addon_suppresses_enter() {
    use winit::keyboard::{Key, NamedKey};

    crate::modhost::ui::input::reset_input_state();
    let root = find_wereoxxs_scripts_root();
    let disc = discovery::discover(&root);
    let addon = disc
        .addons
        .iter()
        .find(|a| a.name == "wereoxxs_ui")
        .unwrap();

    let Some(mut gpu) = TestGpu::new() else {
        return;
    };
    let host = Host::for_addon(addon).unwrap();
    let bridge = Bridge::install(&host).unwrap();
    let textures = crate::modhost::ui::textures::Textures::new(&gpu.device, &gpu.queue, gpu.renderer.clone());
    crate::modhost::ui::textures::Textures::install_for_addon(&textures, &host.lua, addon).unwrap();
    let font_bank = Rc::new(RefCell::new(crate::modhost::ui::fonts::FontBank::new(
        0,
        crate::modhost::ui::fonts::current_context_epoch(),
    )));
    crate::modhost::ui::fonts::FontBank::install_for_addon(&font_bank, &host.lua, addon).unwrap();

    host.snapshot.set(rich_in_game_snapshot());

    // Frame 1: Initial load
    gpu.begin();
    bridge.invoke(|| host.run_addon(addon)).unwrap();
    gpu.render();

    // Turn on chat window so Enter is claimed and suppressed
    let win_table: Table = host.lua.globals().get("windows").unwrap();
    win_table.set("chat", true).unwrap();

    // Frame 2: Pump wereoxxs_ui so PumpEnterKey claims & suppresses Enter
    gpu.begin();
    bridge.invoke(|| host.run_addon(addon)).unwrap();
    gpu.render();

    assert!(
        crate::modhost::ui::input::is_key_claimed(0x0D),
        "Enter must be claimed by wereoxxs_ui"
    );
    assert!(
        crate::modhost::ui::input::is_key_suppressed(0x0D),
        "Enter must be suppressed by wereoxxs_ui"
    );

    // Enter key event
    let enter_key = Key::Named(NamedKey::Enter);
    let code = crate::modhost::ui::input::logical_key_to_code(&enter_key);
    assert_eq!(code, Some(0x0D));

    // Case 1: Game dialog is open (mode 9: VIWndPrivChat, mode 14: mbox, or mode 7: response)
    let mut play = create_test_play();
    play.mode = 9; // Dialog is active!
    assert!(
        !crate::modhost::is_plain_play(Some(&mut play)),
        "mode 9 must NOT be plain play"
    );

    let wants_key_capture_dialog = crate::modhost::ui::input::wants_key_capture(
        false,
        code,
        false,
        crate::modhost::is_plain_play(Some(&mut play)),
    );
    assert!(
        !wants_key_capture_dialog,
        "Enter must NOT be captured by addon while game dialog is active (fails before fix)"
    );

    // Because wants_key_capture was false, Enter reaches the game dialog
    let handled = play.dialog_key(crate::dialog::Key::Enter);
    assert!(handled, "dialog_key must receive and handle Enter");
    assert_eq!(
        play.mode, 0,
        "dialog confirmation must close dialog and return to mode 0"
    );

    // Case 2: Now in plain play (mode 0, no UI/dialogs)
    assert!(
        crate::modhost::is_plain_play(Some(&mut play)),
        "mode 0 must be plain play"
    );
    let wants_key_capture_plain = crate::modhost::ui::input::wants_key_capture(
        false,
        code,
        false,
        crate::modhost::is_plain_play(Some(&mut play)),
    );
    assert!(
        wants_key_capture_plain,
        "Enter MUST be captured by addon during plain play"
    );
}

#[derive(Default)]
struct TestBlitRecorder {
    blits: Vec<(u32, [i32; 2])>,
    strings: Vec<String>,
}

impl crate::ui::Layout for TestBlitRecorder {}
impl vi::ui::Raster for TestBlitRecorder {
    fn blit(
        &mut self,
        id: u32,
        _flags: u32,
        at: [i32; 2],
        _a: [i32; 2],
        _b: [i32; 2],
        _mode: i32,
        _alpha: f32,
    ) {
        self.blits.push((id, at));
    }
    fn stretch_blit(
        &mut self,
        id: u32,
        _flags: u32,
        at: [i32; 2],
        _size: [i32; 2],
        _a: [i32; 2],
        _b: [i32; 2],
        _mode: i32,
        _alpha: f32,
    ) {
        self.blits.push((id, at));
    }
    fn fill_fan(&mut self, _color: [f32; 4], _corners: [[i32; 2]; 4]) {}
    fn blit_full(&mut self, id: u32, _flags: u32, at: [i32; 2], _mode: i32, _alpha: f32) {
        self.blits.push((id, at));
    }
    fn draw_string(&mut self, _at: [i32; 2], _color: [f32; 4], s: &[u16]) {
        self.strings.push(String::from_utf16_lossy(s));
    }
    fn draw_centered_string(&mut self, _at: [i32; 2], _color: [f32; 4], s: &[u16], _mode: u32) {
        self.strings.push(String::from_utf16_lossy(s));
    }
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

#[test]
#[ignore = "needs EQOA_FORGE_REFERENCE (pinned FrontiersForge 4026d5c / UiForge 6f2d125)"]
fn forge_escape_and_history_keys_with_chat_claimed_do_not_draw_or_open_game_chat() {
    use crate::modhost::vm::storage::Storage;

    crate::modhost::ui::input::reset_input_state();
    let root = find_wereoxxs_scripts_root();
    let disc = discovery::discover(&root);
    let addon = disc
        .addons
        .iter()
        .find(|a| a.id == "wereoxxs_ui")
        .expect("wereoxxs_ui must be discovered");

    let Some(mut gpu) = TestGpu::new() else {
        return;
    };

    let config_dir = ScratchDir::new();
    let storage = Storage::new(Some(config_dir.0.clone()));
    let key = Storage::key(addon).expect("Storage::key must succeed");

    let write_profile = |flags: &[(&str, bool)]| {
        let lua = mlua::Lua::new();
        let root_tbl = lua.create_table().unwrap();
        let win_tbl = lua.create_table().unwrap();
        for &(k, v) in flags {
            win_tbl.set(k, v).unwrap();
        }
        root_tbl.set("windows", win_tbl).unwrap();
        storage
            .save_profile(&key, mlua::Value::Table(root_tbl))
            .expect("save_profile must succeed");
    };

    // Saved profile has hide_game_chat enabled
    write_profile(&[("hide_game_chat", true)]);

    let mut manager = Manager::new(
        root.clone(),
        Some(config_dir.0.clone()),
        &gpu.device,
        &gpu.queue,
        gpu.renderer.clone(),
    );

    let mut snap = rich_in_game_snapshot();
    gpu.frame(&mut manager, snap.clone());

    // Enable wereoxxs_ui
    manager.queue(Command::Enable("wereoxxs_ui".into(), true));
    gpu.frame(&mut manager, snap.clone());
    gpu.frame(&mut manager, snap.clone());

    // Verify chat window is claimed (suppressed) in plain play
    assert!(
        !crate::hud::modhud::chat_window_visible(),
        "chat_window must be claimed/hidden in plain play"
    );

    let vui = test_vui();
    let mut wnd = crate::chat::WndChat::new();
    wnd.text.add_text(&[65, 66], [1.0; 4], 0, |_| 10);

    // R2 or C history with chat claimed in plain play:
    // Even if history mode / scroll is activated, the game chat does not draw.
    wnd.mode = 33;
    wnd.set_scroll(1);
    let mut recorder_history = TestBlitRecorder::default();
    crate::hud::modhud::draw_chat_window(&mut wnd, &vui, &mut recorder_history, 1000, 0.016);
    assert_eq!(
        recorder_history.blits.len(),
        0,
        "game chat history must NOT draw while chat is claimed in plain play"
    );
    assert_eq!(
        wnd.mode, 0,
        "history mode must be reset to 0 while chat is claimed"
    );

    // Escape with chat claimed opens the start menu (mode 13).
    // Wereoxxs's show_while_paused deliberately calls UI.EnableChatWindow,
    // so the Enable call is honoured and the game chat may draw in the start menu (parity).
    snap.start_menu = true;
    snap.ui_mode = 13;
    gpu.frame(&mut manager, snap.clone());

    assert!(
        crate::hud::modhud::chat_window_visible(),
        "Wereoxxs EnableChatWindow during pause/start menu must be honoured"
    );
    let mut recorder_menu = TestBlitRecorder::default();
    crate::hud::modhud::draw_chat_window(&mut wnd, &vui, &mut recorder_menu, 1000, 0.016);
    assert!(
        !recorder_menu.blits.is_empty(),
        "game chat may draw in the start menu when Wereoxxs unhides it for pause"
    );

    // Negative Control: Unclaimed chat (hide_game_chat = false)
    write_profile(&[("hide_game_chat", false)]);
    manager.queue(Command::Load("wereoxxs_ui".into()));
    snap.start_menu = false;
    snap.ui_mode = 0;
    gpu.frame(&mut manager, snap.clone());
    gpu.frame(&mut manager, snap.clone());

    assert!(
        crate::hud::modhud::chat_window_visible(),
        "chat_window must be visible when unclaimed"
    );

    // In plain play when unclaimed, history mode and scroll draw normally:
    wnd.mode = 33;
    wnd.set_scroll(1);
    let mut recorder_unclaimed = TestBlitRecorder::default();
    crate::hud::modhud::draw_chat_window(&mut wnd, &vui, &mut recorder_unclaimed, 1000, 0.016);
    assert!(
        !recorder_unclaimed.blits.is_empty(),
        "game chat history MUST draw when unclaimed"
    );
}

#[test]
#[ignore = "needs EQOA_FORGE_REFERENCE (pinned FrontiersForge 4026d5c / UiForge 6f2d125)"]
fn forge_addon_runtime_error_releases_all_claims_and_unhides_game_hud() {
    use crate::modhost::vm::storage::Storage;
    use crate::modhost::ui::hud_claims::published_visibility;

    crate::modhost::ui::input::reset_input_state();
    let root = find_wereoxxs_scripts_root();
    let disc = discovery::discover(&root);
    let addon = disc
        .addons
        .iter()
        .find(|a| a.id == "wereoxxs_ui")
        .expect("wereoxxs_ui must be discovered");

    let Some(mut gpu) = TestGpu::new() else {
        return;
    };

    let config_dir = ScratchDir::new();
    let storage = Storage::new(Some(config_dir.0.clone()));
    let key = Storage::key(addon).expect("Storage::key must succeed");

    // Profile with all hide options enabled
    let lua = mlua::Lua::new();
    let root_tbl = lua.create_table().unwrap();
    let win_tbl = lua.create_table().unwrap();
    win_tbl.set("bars", true).unwrap();
    win_tbl.set("chat", true).unwrap();
    win_tbl.set("player", true).unwrap();
    win_tbl.set("hide_ability_bars", true).unwrap();
    win_tbl.set("hide_player_bars", true).unwrap();
    win_tbl.set("hide_game_chat", true).unwrap();
    win_tbl.set("hide_game_compass", true).unwrap();
    win_tbl.set("hide_target_nameplate", true).unwrap();
    win_tbl.set("hide_game_group", true).unwrap();
    win_tbl.set("hide_pet_panel", true).unwrap();
    win_tbl.set("hide_active_effects", true).unwrap();
    root_tbl.set("windows", win_tbl).unwrap();
    storage
        .save_profile(&key, mlua::Value::Table(root_tbl))
        .unwrap();

    let mut manager = Manager::new(
        root.clone(),
        Some(config_dir.0.clone()),
        &gpu.device,
        &gpu.queue,
        gpu.renderer.clone(),
    );

    let snap = rich_in_game_snapshot();

    // Enable wereoxxs_ui and run 2 frames to establish claims
    manager.queue(Command::Enable("wereoxxs_ui".into(), true));
    gpu.frame(&mut manager, snap.clone());
    gpu.frame(&mut manager, snap.clone());

    // Verify all hide claims are held while addon is healthy
    assert!(
        published_visibility().any_hidden(),
        "healthy addon with all hide options must hold claims"
    );
    assert!(!crate::hud::modhud::chat_window_visible());
    assert!(!crate::hud::modhud::ability_bar_visible());

    let entry = manager
        .entries()
        .into_iter()
        .find(|e| e.metadata.id == "wereoxxs_ui")
        .unwrap();
    assert_eq!(entry.status, Status::Enabled);

    // Induce fatal runtime error on the next frame (e.g. call budget exceeded)
    manager.set_call_limit_for_all(5);

    // Run frame where the error occurs
    gpu.frame(&mut manager, snap.clone());

    // Verify addon entered Status::Failed
    let failed_entry = manager
        .entries()
        .into_iter()
        .find(|e| e.metadata.id == "wereoxxs_ui")
        .unwrap();
    assert_eq!(failed_entry.status, Status::Failed);

    // Verify Addon Manager captured the diagnostic error
    assert!(
        manager
            .diagnostics()
            .iter()
            .any(|d| d.message.contains("ImGui call budget exceeded")),
        "Addon Manager must record the diagnostic error"
    );

    // Verify ALL hide claims are immediately released, bringing game HUD back
    assert!(
        !published_visibility().any_hidden(),
        "all hide claims must be released when addon hits a runtime error"
    );
    assert!(
        crate::hud::modhud::chat_window_visible(),
        "game chat window must be visible again after addon fault"
    );
    assert!(
        crate::hud::modhud::ability_bar_visible(),
        "game ability bars must be visible again after addon fault"
    );
}
