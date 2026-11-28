// Code in this file published in EQOA Enhanced 0.4.5 or earlier is MIT (see NOTICE). LoopRook's additions first published in 0.4.6 or later are under the GNU Affero General Public License v3 or later (see LICENSE); upstream and third-party code stays under its own license.
// Included in manager::tests (like manager_profiles_tests.rs): the real VM/GPU lifecycle seam.
//
// D1 of the FrontiersForge retirement (2026-11-28): a player who had Wereoxxs UI, ARPG UI or Avoids' Modern UI on has
// that mod's folder taken out at start (or keeps an edited copy that is no longer run). A HUD part a mod held is held
// per running mod, so a mod that is gone must leave the game's HUD whole, and its saved state stays on disk.

/// Every file under `dir`, with its size, sorted (what "left untouched on disk" is measured by).
fn retired_hud_tree(dir: &Path) -> Vec<(String, u64)> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<(String, u64)>) {
        let Ok(read) = fs::read_dir(dir) else { return };
        for entry in read.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(base, &path, out);
            } else {
                let rel = path.strip_prefix(base).unwrap().to_string_lossy().replace('\\', "/");
                out.push((rel, fs::metadata(&path).unwrap().len()));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}

/// A mod that holds a part of the game's HUD (the Hearts example takes the health bar) and then no longer exists holds
/// nothing: not when its folder is taken out during the session and the list is rescanned, and not at the next start
/// when the player's saved choice still says "on" for it. The game's health bar is back, nothing is drawn for the mod,
/// and what the mod saved (its enabled choice, its settings) stays on disk unchanged.
/// Control: with the folder there, the same enabled choice holds the bar.
#[test]
fn a_mod_that_no_longer_exists_holds_no_part_of_the_game_hud() {
    use super::super::native_core::{CORE, Core, View};
    let Some(mut gpu) = Gpu::new() else {
        return;
    };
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
    let root = Scratch::new();
    let config = Scratch::new();
    for file in crate::fork_ext::bundled::EMBEDDED_FILES
        .iter()
        .filter(|f| f.package == "eqoa_example_hearts")
    {
        let path = root.0.join(file.path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, file.data).unwrap();
    }
    let snapshot = super::super::wereoxxs_test::rich_in_game_snapshot();
    let frames = |gpu: &mut Gpu, manager: &mut Manager, n: usize| {
        for _ in 0..n {
            gpu.begin();
            manager.frame(snapshot);
            gpu.render();
            manager.after_render();
        }
    };

    // control: the mod is there and on: it holds the health bar
    let mut manager = gpu.manager(&root.0, Some(config.0.clone()));
    manager.queue(Command::Enable("eqoa_example_hearts".into(), true));
    frames(&mut gpu, &mut manager, 3);
    assert!(manager.health_hidden(), "control: the mod holds the game's health bar while it runs");
    manager.queue(Command::Save("eqoa_example_hearts".into()));
    frames(&mut gpu, &mut manager, 1);

    // its folder goes (as the retirement takes a pack out) and the list is rescanned: the hold is released
    fs::remove_dir_all(root.0.join("eqoa_example_hearts")).unwrap();
    manager.queue(Command::Rescan);
    frames(&mut gpu, &mut manager, 2);
    assert!(manager.entries().is_empty(), "the removed mod is no longer listed");
    assert!(!manager.health_hidden(), "a mod whose folder is gone holds no part of the game's HUD");
    manager.shutdown();
    let on_disk = retired_hud_tree(&config.0);
    assert!(!on_disk.is_empty(), "the mod's saved state is on disk");

    // the next start: the saved choice still says on, the folder is gone: nothing is held and nothing on disk changes
    let mut restarted = gpu.manager(&root.0, Some(config.0.clone()));
    frames(&mut gpu, &mut restarted, 3);
    assert!(restarted.entries().is_empty());
    assert!(!restarted.health_hidden(), "the game's health bar is not held by a mod that is gone");
    restarted.shutdown();
    assert_eq!(retired_hud_tree(&config.0), on_disk, "the player's saved state is left untouched");

    // control: put the folder back and start again: the same saved choice holds the bar again
    for file in crate::fork_ext::bundled::EMBEDDED_FILES
        .iter()
        .filter(|f| f.package == "eqoa_example_hearts")
    {
        let path = root.0.join(file.path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, file.data).unwrap();
    }
    let mut back = gpu.manager(&root.0, Some(config.0.clone()));
    frames(&mut gpu, &mut back, 3);
    assert!(back.health_hidden(), "control: with the folder back, the saved choice holds the bar again");
    back.shutdown();
}
