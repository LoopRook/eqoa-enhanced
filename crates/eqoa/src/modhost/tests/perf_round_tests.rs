// Performance round: what the mods cost in a real-shaped scene (included in manager tests).
impl Rm {
    /// The journal mod's saved file, as its data directory holds it: `{name: {id: {world, level, pos}}}`.
    fn write_journal(&self, journal: &serde_json::Value) {
        let found = crate::modhost::vm::discovery::discover(&self._root.0).addons.into_iter().find(|a| a.id == "eqoa_creature_journal").expect("the journal mod is installed");
        let data = Storage::new(Some(self._config.0.clone())).data_dir(&found).unwrap().unwrap();
        let path = data.join("files/data/journal.json");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, serde_json::to_vec(journal).unwrap()).unwrap();
    }
    /// The 200-odd creatures walk: every one moves a little each frame, and the session tells the API
    /// of an eighth of them each frame (`R4P_CHURN`), as the server's updates do (`entity.changed`).
    fn walk_creatures(&mut self, tick: usize) {
        // the player runs: the position moves every frame, so the snapshot cannot be reused
        self.walker.cam.walk.phys.position.x.0 += 0.15;
        let me = self.me;
        // a creature's update reaches the API every `churn`th frame: 8 is about four a second at 30 frames a second
        let churn: usize = std::env::var("R4P_CHURN").ok().and_then(|v| v.parse().ok()).unwrap_or(8);
        for i in 3..self.play.entities.slots.len() {
            let Some(e) = self.play.entities.slots[i].as_mut() else { continue };
            let a = i as f32 * 2.399_963 + tick as f32 * 0.01;
            let d = 20.0 + (i % 40) as f32 * 5.0;
            let at = [me[0] + a.cos() * d, me[1], me[2] + a.sin() * d];
            e.pos = at;
            e.actor_pos = at;
            if (tick + i) % churn == 0 {
                self.play.entity_slot_changed(i);
            }
        }
    }
    /// Runs `n` frames with the creatures walking, and gives the mean and p95 of a whole frame
    /// (CPU to submit, then the GPU's completion) and the mean CPU time to submit.
    fn timed_frames(&mut self, n: usize) -> (f64, f64, f64) {
        let mut whole = Vec::with_capacity(n);
        let mut cpu = 0.0;
        for tick in 0..n {
            self.walk_creatures(tick);
            let t = std::time::Instant::now();
            let tex = self.frame();
            cpu += t.elapsed().as_secs_f64() * 1e3;
            self.gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            whole.push(t.elapsed().as_secs_f64() * 1e3);
            drop(tex);
        }
        whole.sort_by(f64::total_cmp);
        (whole.iter().sum::<f64>() / n as f64, whole[(n * 95 / 100).min(n - 1)], cpu / n as f64)
    }
}

/// A journal in which "Test Rat" (the creature in the busy world) has `spawns` known spawns
/// scattered round the player, in the player's world.
fn perf_journal(world: i64, me: [f32; 3], spawns: usize) -> serde_json::Value {
    let rows: serde_json::Map<String, serde_json::Value> = (0..spawns)
        .map(|i| {
            let a = i as f64 * 2.399_963;
            let d = 15.0 + (i % 60) as f64 * 5.0;
            let at = serde_json::json!({"world": world, "level": 7, "pos": [me[0] as f64 + a.cos() * d, me[1], me[2] as f64 + a.sin() * d]});
            ((10000 + i).to_string(), at)
        })
        .collect();
    serde_json::json!({ "Test Rat": rows })
}

/// Searches "Test Rat" in the map search mod and guides to it, as the player does.
fn perf_set_guide(rm: &mut Rm) {
    let l = lua(&rm.manager, "eqoa_map_search");
    l.load("local s=require('search');s.toggle();s.query='test rat';s.dirty=true").exec().unwrap();
    // the journal's file is read by a worker: give it wall-clock time, as the large-journal test does
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while std::time::Instant::now() < deadline {
        rm.walk_creatures(0);
        rm.frame();
        std::thread::sleep(std::time::Duration::from_millis(2));
        let ready: bool = l.load("local s=require('search');return not s.dirty and not s.build and #s.rows>0 and #s.journal>=300").eval().unwrap();
        if ready {
            break;
        }
    }
    let row: String = l.load("local s=require('search');return s.rows[1] and s.rows[1].name or ''").eval().unwrap();
    assert_eq!(row, "Test Rat", "the search found the creature");
    l.load("local s=require('search');s.choose(s.rows[1])").exec().unwrap();
    rm.frames(3);
}

/// Waits (wall clock) until the map search has read its catalogue and the journal.
fn perf_wait_for_loads(rm: &mut Rm) {
    rm.frames(3);
    let l = lua(&rm.manager, "eqoa_map_search");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while std::time::Instant::now() < deadline {
        rm.frame();
        std::thread::sleep(std::time::Duration::from_millis(2));
        if l.load("local s=require('search');return #s.jobs==0 and #s.catalog>1000 and #s.journal>=300").eval::<bool>().unwrap() {
            return;
        }
    }
    panic!("the catalogue and journal did not load");
}

/// A guide with 300+ known spawns costs little: the map search's own time plus the guide's native
/// update and drawing, with the guide set against the same scene without it, is under half a
/// millisecond a frame, and the guide's dots really are drawn on the minimap.
#[test]
fn round4_guide_costs_under_half_a_millisecond() {
    big_stack(round4_guide_costs_under_half_a_millisecond_body)
}
fn round4_guide_costs_under_half_a_millisecond_body() {
    crate::modhost::perf::force_for_test(false);
    let packages = |p: &str| matches!(p, "eqoa_creature_journal" | "eqoa_map_search" | "eqoa_round_minimap");
    let samples: usize = std::env::var("R4C_SAMPLES").ok().and_then(|v| v.parse().ok()).unwrap_or(300);
    let mut costs = Vec::new();
    for guided in [false, true] {
        let Some(mut rm) = Rm::with(packages, 200) else { return };
        let world = rm.play.player.world as i64;
        rm.write_journal(&perf_journal(world, rm.me, 420));
        perf_wait_for_loads(&mut rm);
        assert!(rm.manager.entries.iter().all(|e| e.status == Status::Enabled), "{:?}", rm.manager.diagnostics());
        if guided {
            perf_set_guide(&mut rm);
            assert_eq!(crate::modhost::api::guides::guide_count(), 1, "the guide is set");
            let dots = crate::modhost::api::guides::dots_for_any();
            assert!(dots >= 300, "a guide with 300+ known spawns: {dots}");
        } else {
            assert_eq!(crate::modhost::api::guides::guide_count(), 0);
        }
        rm.frames(20);
        crate::modhost::perf::force_for_test(true);
        let before = crate::modhost::api::guides::quads_drawn();
        let (mean, p95, cpu) = rm.timed_frames(samples);
        let drawn = crate::modhost::api::guides::quads_drawn() - before;
        if guided {
            assert!(drawn > 0, "the guide's dots and line reach the minimap's quads");
        } else {
            assert_eq!(drawn, 0, "no guide, nothing drawn");
        }
        let mod_ms = crate::modhost::perf::peek_addon_ms("eqoa_map_search");
        let native_ms = crate::modhost::perf::peek_section_ms("guide.draw") + crate::modhost::perf::peek_section_ms("guide.update");
        eprintln!("R4P guide={guided}: frames={samples} mean={mean:.3} ms (CPU {cpu:.3}) p95={p95:.3}; map search {mod_ms:.3} ms + guide native {native_ms:.3} ms; guide quads/frame {:.1}", drawn as f64 / samples as f64);
        for line in crate::modhost::perf::take_report() {
            eprintln!("R4P   {line}");
        }
        crate::modhost::perf::force_for_test(false);
        costs.push(mod_ms + native_ms);
        rm.manager.shutdown();
    }
    let cost = costs[1] - costs[0];
    eprintln!("R4P guide cost: {cost:.3} ms a frame");
    if !cfg!(debug_assertions) {
        assert!(cost < 0.5, "the guide costs {cost:.3} ms a frame");
    }
}

/// How long one entity record takes to build as a guarded Lua record (what `entities.list` and every
/// `entity.*` event pay per entity).
#[test]
fn round4_record_build_micro() {
    big_stack(round4_record_build_micro_body)
}
fn round4_record_build_micro_body() {
    let Some(mut rm) = Rm::with(|p| p == "eqoa_round_minimap", 20) else { return };
    rm.frames(8);
    let json = crate::modhost::api::core::CORE.with(|c| c.borrow().view.entities[6].clone());
    let l = lua(&rm.manager, "eqoa_round_minimap");
    let n = 4000;
    let t = std::time::Instant::now();
    for _ in 0..n {
        let v = crate::modhost::api::record(&l, "eqoa.entities.Entity", &json).unwrap();
        drop(v);
    }
    eprintln!("R4P record build: {:.2} us per entity record ({} fields)", t.elapsed().as_secs_f64() * 1e6 / n as f64, json.as_object().unwrap().len());
    // where it goes: the same leaves in a bare table, then the three-table guard around nothing
    let leaves: Vec<(&String, &serde_json::Value)> = json.as_object().unwrap().iter().filter(|(_, v)| !v.is_object()).collect();
    let t = std::time::Instant::now();
    for _ in 0..n {
        let b = l.create_table_with_capacity(0, leaves.len()).unwrap();
        for (k, v) in &leaves {
            match v {
                serde_json::Value::Bool(x) => b.raw_set(k.as_str(), *x).unwrap(),
                serde_json::Value::Number(x) => b.raw_set(k.as_str(), x.as_f64().unwrap()).unwrap(),
                serde_json::Value::String(x) => b.raw_set(k.as_str(), x.as_str()).unwrap(),
                _ => {}
            }
        }
        drop(b);
    }
    eprintln!("R4P   bare table with {} leaves: {:.2} us", leaves.len(), t.elapsed().as_secs_f64() * 1e6 / n as f64);
    let t = std::time::Instant::now();
    for _ in 0..n {
        let mut items: Vec<(&str, mlua::Value)> = Vec::with_capacity(leaves.len());
        for (k, v) in &leaves {
            match v {
                serde_json::Value::Bool(x) => items.push((k.as_str(), mlua::Value::Boolean(*x))),
                serde_json::Value::Number(x) => items.push((k.as_str(), mlua::Value::Number(x.as_f64().unwrap()))),
                serde_json::Value::String(x) => items.push((k.as_str(), mlua::Value::String(l.create_string(x).unwrap()))),
                _ => {}
            }
        }
        let b = l.create_table_from(items).unwrap();
        drop(b);
    }
    eprintln!("R4P   create_table_from with {} leaves: {:.2} us", leaves.len(), t.elapsed().as_secs_f64() * 1e6 / n as f64);
    let t = std::time::Instant::now();
    for _ in 0..n {
        let b = l.create_table().unwrap();
        let v = crate::modhost::api::guard(&l, b, "eqoa.entities.Entity", None).unwrap();
        drop(v);
    }
    eprintln!("R4P   one guard round an empty table: {:.2} us", t.elapsed().as_secs_f64() * 1e6 / n as f64);
    let t = std::time::Instant::now();
    for _ in 0..n {
        let b = l.create_table().unwrap();
        drop(b);
    }
    eprintln!("R4P   one create_table: {:.2} us", t.elapsed().as_secs_f64() * 1e6 / n as f64);
    rm.manager.shutdown();
}

/// The seven mods' costs in a scene shaped like the real game: 200 creatures walking with the session's
/// updates reaching the API, the stock minimap's art, the native HUD layer drawn through a `Ui` to the
/// GPU, the ImGui pass, to the GPU's completion. Printed per mod (`addons:`, `core:`, `addon-api:`).
#[test]
fn round4_seven_mods_in_a_real_shaped_scene() {
    big_stack(round4_seven_mods_in_a_real_shaped_scene_body)
}
fn round4_seven_mods_in_a_real_shaped_scene_body() {
    use crate::modhost::perf as addon_perf;
    use crate::modhost::ui::hud_layer;
    let real = crate::map::extension::use_real_ui(true);
    eprintln!("R4P art: {}", if real { "the disc's atlas and strings (surfaces and font are stand-ins)" } else { "stand-ins (no disc)" });
    // the bundled HUD and map mods (the Stats Box was the seventh until it left the bundle on 2026-11-27)
    const SEVEN: [&str; 6] = ["eqoa_target_of_target", "eqoa_mana_bars", "eqoa_hud_numbers", "eqoa_creature_journal", "eqoa_map_search", "eqoa_round_minimap"];
    let samples: usize = std::env::var("R4C_SAMPLES").ok().and_then(|v| v.parse().ok()).unwrap_or(200);
    let mut rows: Vec<(String, Vec<&str>)> = vec![("no mods".into(), vec![])];
    for m in SEVEN {
        rows.push((m.into(), vec![m]));
    }
    rows.push(("all six".into(), SEVEN.to_vec()));
    let mut means = Vec::new();
    for (label, mods) in rows {
        addon_perf::force_for_test(false);
        let Some(rm) = Rm::with(|p| mods.contains(&p) || (p == "eqoa_creature_journal" && mods.contains(&"eqoa_map_search")), 200) else {
            crate::map::extension::use_real_ui(false);
            return;
        };
        let mut rm = rm.with_hud();
        let world = rm.play.player.world as i64;
        if mods.contains(&"eqoa_creature_journal") || mods.contains(&"eqoa_map_search") {
            rm.write_journal(&perf_journal(world, rm.me, 420));
        }
        rm.frames(6);
        if mods.contains(&"eqoa_target_of_target") {
            lua(&rm.manager, "eqoa_target_of_target").load("eqoa.options.set('target_of_target', true)").exec().unwrap();
        }
        if mods.contains(&"eqoa_map_search") {
            perf_wait_for_loads(&mut rm);
        }
        rm.frames(30);
        assert!(rm.manager.entries.iter().all(|e| e.status == Status::Enabled), "{label}: {:?}", rm.manager.diagnostics());
        assert!(rm.state_len_dots() >= 200, "200 dots for the native minimap");
        addon_perf::force_for_test(true);
        let before: Vec<usize> = mods.iter().map(|m| hud_layer::drawn_commands(m)).collect();
        let (mean, p95, cpu) = rm.timed_frames(samples);
        let drawn: Vec<(String, usize)> = mods.iter().zip(&before).map(|(m, b)| (m.to_string(), hud_layer::drawn_commands(m) - b)).collect();
        let hud: String = drawn.iter().filter(|(_, n)| *n > 0).map(|(m, n)| format!("{m} {:.1}", *n as f64 / samples as f64)).collect::<Vec<_>>().join(", ");
        eprintln!("R4P [{label}] frames={samples} mean={mean:.3} ms (CPU {cpu:.3}) p95={p95:.3}; HUD commands/frame: {hud}");
        for line in addon_perf::take_report() {
            eprintln!("R4P     {line}");
        }
        addon_perf::force_for_test(false);
        means.push((label, mean));
        rm.manager.shutdown();
    }
    let base = means[0].1;
    for (label, mean) in &means {
        eprintln!("R4P over no mods: {label}: {:+.3} ms", mean - base);
    }
    crate::map::extension::use_real_ui(false);
}

/// What one read of the host's snapshot costs: the cell hands out a copy of the whole struct.
#[test]
fn round4_snapshot_read_cost_micro() {
    big_stack(round4_snapshot_read_cost_micro_body)
}
fn round4_snapshot_read_cost_micro_body() {
    let cell = std::rc::Rc::new(std::cell::Cell::new(Snapshot::default()));
    let n = 20_000;
    let t = std::time::Instant::now();
    let mut acc = 0u64;
    for _ in 0..n {
        let snap = cell.get();
        acc += snap.ui_mode as u64;
    }
    eprintln!("R4P Snapshot is {} bytes; Cell::get + one field: {:.2} us ({acc})", std::mem::size_of::<Snapshot>(), t.elapsed().as_secs_f64() * 1e6 / n as f64);
}

/// The replacement for the Wereoxxs recorded-session budgets: native HUD mods in the busy 200-creature zone add only a
/// small, bounded cost to a drawn frame. Four of the bundled HUD mods against no mod, the same scene, the same frames;
/// the mean frame time over no mods stays under a generous bound for a debug build (it is the regression the legacy
/// budgets caught, a mod that costs a frame each, not a measurement: `round4_seven_mods_in_a_real_shaped_scene` prints those).
/// Control: the bound is checked against the measured no-mod frames of the same run, so a slow machine moves both.
#[test]
fn native_hud_mods_busy_zone_frame_cost_stays_in_budget() {
    big_stack(native_hud_mods_busy_zone_frame_cost_stays_in_budget_body)
}
fn native_hud_mods_busy_zone_frame_cost_stays_in_budget_body() {
    const MODS: [&str; 4] = ["eqoa_chat", "eqoa_frames", "eqoa_hud_numbers", "eqoa_mana_bars"];
    const SAMPLES: usize = 120;
    const COMMANDS_PER_FRAME_BOUND: f64 = 60.0;
    let mut means = Vec::new();
    let mut command_rates = Vec::new();
    for mods in [&[][..], &MODS[..]] {
        let Some(rm) = Rm::with(|p| mods.contains(&p), 200) else {
            eprintln!("SKIP native_hud_mods_busy_zone_frame_cost_stays_in_budget: no GPU available");
            return;
        };
        let mut rm = rm.with_hud();
        for m in mods {
            rm.manager.queue(Command::Enable(m.to_string(), true));
        }
        rm.frames(40);
        if !mods.is_empty() {
            let enabled = rm.manager.entries.iter().filter(|e| e.status == Status::Enabled).count();
            assert_eq!(enabled, rm.manager.entries.len(), "every mod runs: {:?}", rm.manager.diagnostics());
            assert_eq!(enabled, mods.len(), "the four mods are the ones loaded");
        }
        crate::modhost::perf::force_for_test(true);
        let before: Vec<usize> = MODS.iter().map(|m| crate::modhost::ui::hud_layer::drawn_commands(m)).collect();
        let (mean, p95, cpu) = rm.timed_frames(SAMPLES);
        let commands: usize = MODS.iter().zip(&before).map(|(m, b)| crate::modhost::ui::hud_layer::drawn_commands(m) - b).sum();
        crate::modhost::perf::force_for_test(false);
        let per_frame = commands as f64 / SAMPLES as f64;
        eprintln!("R4P native HUD mods {:?}: mean={mean:.3} ms (CPU {cpu:.3}) p95={p95:.3}; HUD commands/frame {per_frame:.1}", mods.len());
        command_rates.push(per_frame);
        means.push(cpu);
        rm.manager.shutdown();
    }
    // The CPU time to submit a frame is what the mods cost (the whole frame also waits for the GPU, which on a software
    // renderer is several times slower and noisy: 36 ms against 108 ms on a runner with 2.0 against 8.1 ms of CPU), and
    // the bound is wide: it catches a mod that costs a frame each, not a few milliseconds. The draw commands the mods
    // issue per frame are the exact part of the budget.
    let over = means[1] - means[0];
    assert!(over < 30.0, "four native HUD mods add {over:.3} ms of CPU to a drawn frame in the busy zone (bound 30 ms)");
    assert!(command_rates[0] == 0.0, "control: with the four mods off, their HUD layers draw no commands ({})", command_rates[0]);
    assert!(command_rates[1] > 0.0, "control: the four enabled mods do draw HUD commands ({})", command_rates[1]);
    assert!(command_rates[1] < COMMANDS_PER_FRAME_BOUND, "the four mods issue {} HUD commands a frame (bound {COMMANDS_PER_FRAME_BOUND})", command_rates[1]);
}
