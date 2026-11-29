// Code in this file published in EQOA Enhanced 0.4.5 or earlier is MIT (see NOTICE). LoopRook's additions first published in 0.4.6 or later are under the GNU Affero General Public License v3 or later (see LICENSE); upstream and third-party code stays under its own license.
//! The host's lines in the game's own files name what they call for what it is (`modplay`, `modhost`, `held`), not
//! the fork. The lines that belong to the observer, the overlay, the held-back HUD parts and the map's layer are the
//! ones a pull request to the game's own repository carries; none of them may name the fork.
//!
//! The scan is by words on a line (the check, the files, the words), so a hook added later that names the fork fails
//! here without anyone having to remember this list. Control: a planted line that does name it is caught.

/// The words that put a line in the observer, overlay, HUD-part or map-layer hooks.
const HOOK_WORDS: [&str; 10] =
    ["modplay::", "modhost::", "hideui::", ".observers", "Observer", "overlay", "crate::hooks::", "Part::", "hud_stale", "held::"];

/// The lines of `source` that carry a hook word and name the fork (`fork`, any case). An attach line (`#[path = ...]`)
/// says where a file is, which is not a hook: it is left out.
fn hook_lines_naming_the_fork(source: &str) -> Vec<(usize, String)> {
    source
        .replace("\r\n", "\n")
        .lines()
        .enumerate()
        .filter(|(_, line)| {
            let low = line.to_ascii_lowercase();
            low.contains("fork") && !line.trim_start().starts_with("#[path") && !line.contains("#[path =")
                && HOOK_WORDS.iter().any(|w| line.contains(w))
        })
        .map(|(i, l)| (i + 1, l.trim().to_string()))
        .collect()
}

#[test]
fn no_hook_line_in_the_games_own_files_names_the_fork() {
    let files: [(&str, &str); 14] = [
        ("play.rs", include_str!("../play.rs")),
        ("viewer.rs", include_str!("../viewer.rs")),
        ("hud.rs", include_str!("../hud.rs")),
        ("hudlayout.rs", include_str!("../hudlayout.rs")),
        ("hudmenu.rs", include_str!("../hudmenu.rs")),
        ("hideui.rs", include_str!("../hideui.rs")),
        ("hooks.rs", include_str!("../hooks.rs")),
        ("statplay.rs", include_str!("../statplay.rs")),
        ("bankplay.rs", include_str!("../bankplay.rs")),
        ("npcw.rs", include_str!("../npcw.rs")),
        ("raidplay.rs", include_str!("../raidplay.rs")),
        ("map/mini.rs", include_str!("../map/mini.rs")),
        ("map/mod.rs", include_str!("../map/mod.rs")),
        ("main.rs", include_str!("../main.rs")),
    ];
    let mut found = Vec::new();
    for (name, source) in files {
        for (line, text) in hook_lines_naming_the_fork(source) {
            found.push(format!("{name}:{line}: {text}"));
        }
    }
    assert!(found.is_empty(), "hook lines that name the fork:\n{}", found.join("\n"));

    // control: the words and the scan do catch a hook line that names it, and an attach line is not one
    let planted = "        p.observers.push(crate::fork_ext::play::observer());\n    let held = hideui::hold(parts); // fork\n";
    assert_eq!(hook_lines_naming_the_fork(planted).len(), 2, "the planted lines are caught");
    assert!(hook_lines_naming_the_fork("#[path = \"fork_ext/play.rs\"] mod modplay; // observers").is_empty(), "an attach line is left out");
    assert!(hook_lines_naming_the_fork("        p.observers.push(modplay::observer());").is_empty(), "a neutral hook line is not caught");
}

/// Upstream's own diff for the two pull requests that exist (`master...upstream-pr/hud-parts-map-overlay`) names the
/// fork nowhere in an added line: the same rule over the commits themselves, run where those refs are.
#[test]
fn the_open_pull_requests_added_lines_do_not_name_the_fork() {
    let run = |args: &[&str]| std::process::Command::new("git").args(["-c", "safe.directory=*"]).args(args).output();
    let have = |r: &str| run(&["rev-parse", "--verify", "--quiet", r]).is_ok_and(|o| o.status.success());
    if !have("master") || !have("upstream-pr/hud-parts-map-overlay") {
        // the refs are in the developers' repository, not in a source archive or a shallow checkout: nothing to read
        eprintln!("SKIP open pull requests' added lines: the refs master and upstream-pr/hud-parts-map-overlay are not here");
        return;
    }
    let diff = run(&["diff", "-U0", "master...upstream-pr/hud-parts-map-overlay", "--", "crates"]).unwrap();
    assert!(diff.status.success());
    let text = String::from_utf8_lossy(&diff.stdout);
    let added: Vec<&str> = text
        .lines()
        .filter(|l| l.starts_with('+') && !l.starts_with("+++"))
        .filter(|l| l.to_ascii_lowercase().contains("fork"))
        .collect();
    assert!(added.is_empty(), "added lines of the open pull requests name the fork: {added:?}");
}
