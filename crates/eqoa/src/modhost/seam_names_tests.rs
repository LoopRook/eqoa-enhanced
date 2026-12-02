//! The host's lines in the game's own files name what they call for what it is (`modplay`, `modhost`, `held`), not
//! the fork. The lines that belong to the observer, the overlay, the held-back HUD parts and the map's layer are the
//! ones a pull request to the game's own repository carries; none of them may name the fork, its layers or the product.
//!
//! Two scans. Whole files that only a pull request owns (`hooks.rs`, `hideui.rs` and their tests, the overlay tests)
//! are read line by line, comments included. The game's own files are read on the lines that carry a hook word, so a
//! hook added later that names the fork fails here without anyone having to remember a list. A licence line (the
//! notice at the top of a file) and an attach line (`#[path = ...]`, which says where a file is) are not lines of a
//! pull request. Control: a planted line that uses any of the words is caught.

/// Planted lines in the controls below carry a `~` inside each name they plant (`f~ork`): `p` takes it out, so this file
/// does not itself name what it refuses.
fn p(s: &str) -> String {
    s.replace('~', "")
}

/// The words no line of a pull request may use, in any case, as whole words of an identifier or a sentence: an identifier
/// is read in its words (`snake_case` holds several), and `evaluate` holds none.
const FORBIDDEN: [&str; 6] = ["fork", "forge", "addon", "addons", "lua", "enhanced"];

/// The words that put a line in the observer, overlay, HUD-part or map-layer hooks.
const HOOK_WORDS: [&str; 12] =
    ["modplay::", "modhost::", "modhud::", "hideui::", ".observers", "Observer", "overlay", "crate::hooks::", "Part::", "hud_stale", "held::", "held ="];

/// Whether `line` uses one of the forbidden words.
fn names_the_fork(line: &str) -> bool {
    line.split(|c: char| !c.is_ascii_alphabetic()).any(|word| FORBIDDEN.iter().any(|f| word.eq_ignore_ascii_case(f)))
}

fn is_licence_or_attach(line: &str) -> bool {
    let t = line.trim_start();
    t.starts_with("// Code in this file published") || t.starts_with("#[path")
}

/// Every line of `source` that names the fork or its layers (the whole-file scan).
fn lines_naming_the_fork(source: &str) -> Vec<(usize, String)> {
    source
        .replace("\r\n", "\n")
        .lines()
        .enumerate()
        .filter(|(_, line)| !is_licence_or_attach(line) && names_the_fork(line))
        .map(|(i, l)| (i + 1, l.trim().to_string()))
        .collect()
}

/// The lines of `source` that carry a hook word and name the fork or its layers (the scan of the game's own files).
fn hook_lines_naming_the_fork(source: &str) -> Vec<(usize, String)> {
    lines_naming_the_fork(source).into_iter().filter(|(_, line)| HOOK_WORDS.iter().any(|w| line.contains(w))).collect()
}

#[test]
fn no_line_of_a_pull_requests_own_files_names_the_fork() {
    let files: [(&str, &str); 6] = [
        ("hooks.rs", include_str!("../hooks.rs")),
        ("hooks_test.rs", include_str!("../hooks_test.rs")),
        ("overlay_test.rs", include_str!("../overlay_test.rs")),
        ("hideui.rs", include_str!("../hideui.rs")),
        ("hideui_test.rs", include_str!("../hideui_test.rs")),
        ("map/overlay_test.rs", include_str!("../map/overlay_test.rs")),
    ];
    let mut found = Vec::new();
    for (name, source) in files {
        for (line, text) in lines_naming_the_fork(source) {
            found.push(format!("{name}:{line}: {text}"));
        }
    }
    assert!(found.is_empty(), "lines of a pull request's own files that name the fork:\n{}", found.join("\n"));
}

#[test]
fn no_hook_line_in_the_games_own_files_names_the_fork() {
    let files: [(&str, &str); 23] = [
        ("play.rs", include_str!("../play.rs")),
        ("viewer.rs", include_str!("../viewer.rs")),
        ("hud.rs", include_str!("../hud.rs")),
        ("hudlayout.rs", include_str!("../hudlayout.rs")),
        ("hudmenu.rs", include_str!("../hudmenu.rs")),
        ("statplay.rs", include_str!("../statplay.rs")),
        ("bankplay.rs", include_str!("../bankplay.rs")),
        ("npcw.rs", include_str!("../npcw.rs")),
        ("raidplay.rs", include_str!("../raidplay.rs")),
        ("map/mini.rs", include_str!("../map/mini.rs")),
        ("map/mod.rs", include_str!("../map/mod.rs")),
        ("main.rs", include_str!("../main.rs")),
        ("chat.rs", include_str!("../chat.rs")),
        ("options.rs", include_str!("../options.rs")),
        ("settings.rs", include_str!("../settings.rs")),
        ("bindpage.rs", include_str!("../bindpage.rs")),
        ("audio.rs", include_str!("../audio.rs")),
        ("mercplay.rs", include_str!("../mercplay.rs")),
        ("dyeplay.rs", include_str!("../dyeplay.rs")),
        ("fishplay.rs", include_str!("../fishplay.rs")),
        ("duelplay.rs", include_str!("../duelplay.rs")),
        ("support.rs", include_str!("../support.rs")),
        ("ui.rs", include_str!("../ui.rs")),
    ];
    let mut found = Vec::new();
    for (name, source) in files {
        for (line, text) in hook_lines_naming_the_fork(source) {
            found.push(format!("{name}:{line}: {text}"));
        }
    }
    assert!(found.is_empty(), "hook lines that name the fork:\n{}", found.join("\n"));
}

/// The control for both scans: each forbidden word, in any case and inside an identifier, is caught; a licence line, an
/// attach line and a neutral line are not.
#[test]
fn the_scans_catch_each_forbidden_word_and_leave_the_neutral_lines() {
    for word in ["f~ork_ext", "F~ork", "f~orge_health", "F~ORGE", "addon", "Addons", "Lua", "lua", "E~nhanced", "E~NHANCED"].map(p) {
        let planted = format!("        p.observers.push(crate::{word}::observer()); // held");
        assert!(names_the_fork(&planted), "{word} is caught");
        assert_eq!(hook_lines_naming_the_fork(&planted).len(), 1, "{word} on a hook line is caught");
        assert_eq!(lines_naming_the_fork(&format!("/// {word}\n")).len(), 1, "{word} in a comment is caught");
    }
    assert!(hook_lines_naming_the_fork(&p("// Code in this file published in EQOA E~nhanced 0.4.5 or earlier is MIT; observers")).is_empty(), "a licence line is left out");
    assert!(hook_lines_naming_the_fork("#[path = \"modhost/play.rs\"] mod modplay; // observers").is_empty(), "an attach line is left out");
    assert!(hook_lines_naming_the_fork("        p.observers.push(modplay::observer());").is_empty(), "a neutral hook line is not caught");
    assert!(lines_naming_the_fork("// the evaluation of valuables, a fortress, an effort").is_empty(), "words that only contain a forbidden one are not");
}

/// The added lines of a diff (`git diff -U0`) that name the fork or its layers, licence lines left out.
fn added_lines_naming_the_fork(diff: &str) -> Vec<String> {
    diff.lines()
        .filter(|l| l.starts_with('+') && !l.starts_with("+++"))
        .map(|l| &l[1..])
        .filter(|l| !is_licence_or_attach(l) && names_the_fork(l))
        .map(str::to_string)
        .collect()
}

/// Upstream's own diff for the two pull requests that exist (`master...upstream-pr/hud-parts-map-overlay`) names the
/// fork, its layers or the product nowhere in an added line: the same rule over the commits themselves, run where those
/// refs are. The filter itself is checked against a planted diff even where they are not.
#[test]
fn the_open_pull_requests_added_lines_do_not_name_the_fork() {
    let planted = "+++ b/crates/eqoa/src/x.rs\n+let a = 1;\n+// the Lua addon of the fork\n-forge_old\n+let b = fork_thing();\n";
    assert_eq!(added_lines_naming_the_fork(planted).len(), 2, "a planted added line is caught; a removed one and the file header are not");
    let run = |args: &[&str]| std::process::Command::new("git").args(["-c", "safe.directory=*"]).args(args).output();
    let have = |r: &str| run(&["rev-parse", "--verify", "--quiet", r]).is_ok_and(|o| o.status.success());
    if !have("master") || !have("upstream-pr/hud-parts-map-overlay") {
        // the refs are in the developers' repository, not in a source archive or a shallow checkout: nothing to read
        eprintln!("SKIP open pull requests' added lines: the refs master and upstream-pr/hud-parts-map-overlay are not here");
        return;
    }
    let diff = run(&["diff", "-U0", "master...upstream-pr/hud-parts-map-overlay", "--", "crates"]).unwrap();
    assert!(diff.status.success());
    let added = added_lines_naming_the_fork(&String::from_utf8_lossy(&diff.stdout));
    assert!(added.is_empty(), "added lines of the open pull requests name the fork: {added:?}");
}

/// The names the host's own files (everything under `modhost/`) may not carry: the fork, its layers, the product and the
/// older addon API it once imported. A line is read in words (an escape such as `\n` is no part of a word, and a word
/// breaks at an underscore, a digit and a lower-to-upper step: `snake_case` and `CamelCase` hold two words each);
/// a word that only contains one of these (`Ironforge`, `forger`, `forged`, `pitchfork`) is the game's own; a name that
/// starts with `fork` (`forkhud`: one word, no break to read) is the fork's.
const HOST_FORBIDDEN_WORDS: [&str; 6] = ["fork", "forge", "enhanced", "frontiersforge", "uiforge", "looprook"];

fn host_words(line: &str) -> Vec<String> {
    let mut plain = String::new();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' && chars.peek().is_some_and(|n| n.is_ascii_alphabetic()) {
            chars.next();
            plain.push(' ');
        } else {
            plain.push(c);
        }
    }
    let mut words = Vec::new();
    for token in plain.split(|c: char| !c.is_ascii_alphabetic()).filter(|t| !t.is_empty()) {
        words.push(token.to_ascii_lowercase());
        let (mut start, bytes) = (0, token.as_bytes());
        for i in 1..bytes.len() {
            if bytes[i - 1].is_ascii_lowercase() && bytes[i].is_ascii_uppercase() {
                words.push(token[start..i].to_ascii_lowercase());
                start = i;
            }
        }
        if start > 0 {
            words.push(token[start..].to_ascii_lowercase());
        }
    }
    words
}

fn host_line_names_the_build(line: &str) -> bool {
    host_words(line).iter().any(|w| HOST_FORBIDDEN_WORDS.contains(&w.as_str()) || w.starts_with("fork"))
}

/// The notice at the top of a file is the only line exempt: an attach line (`#[path = ...]`) under `modhost/` may not point
/// into the build's own folder either.
fn host_lines_naming_the_build(source: &str) -> Vec<(usize, String)> {
    source
        .replace("\r\n", "\n")
        .lines()
        .enumerate()
        .filter(|(_, line)| {
            let t = line.trim_start();
            !t.starts_with("// Code in this file published") && !t.starts_with("-- Code in this file published") && host_line_names_the_build(line)
        })
        .map(|(i, l)| (i + 1, l.trim().to_string()))
        .collect()
}

/// The comment part of a line: from the `//` (or Lua's `--`) outside a string to its end.
fn comment_of(line: &str) -> &str {
    let (mut in_str, bytes) = (false, line.as_bytes());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' if in_str => i += 1,
            b'"' => in_str = !in_str,
            b'/' if !in_str && bytes.get(i + 1) == Some(&b'/') => return &line[i..],
            b'-' if !in_str && bytes.get(i + 1) == Some(&b'-') => return &line[i..],
            _ => {}
        }
        i += 1;
    }
    ""
}

/// What the host's files may not say of the project that made them: the retired packs and the mod it keeps as an example
/// (anywhere in a line), and, in a comment, who decided what (`(owner`, `owner's`, `owner test`, `owner log`): the owner of a
/// claim or a file is a word of the code and stays.
fn host_line_names_the_project(line: &str) -> bool {
    let low = line.to_ascii_lowercase();
    if ["wereoxxs", "arpg", "avoids' modern", "avoid's modern", "stats box"].iter().any(|n| low.contains(n)) {
        return true;
    }
    // a retired UI pack named as a subject (`Avoids passes ...`); the verb is lower case
    if line.split(|c: char| !c.is_ascii_alphabetic()).any(|w| w == "Avoids") {
        return true;
    }
    if has_round_label(&low) {
        return true;
    }
    let comment = comment_of(&low);
    ["(owner", "owner's", "owner test", "owner log", "owner report", "owner decision", "owner audit", "owner request"].iter().any(|p| comment.contains(p))
        || comment_names_the_projects_history(comment)
}

/// Whether `low` (lowercase) carries a work round's label in any shape: `round a5`, `round 7h`, `round7c`, `round-4`, `fix round 4` (not `round7c_x`, a name in code),
/// `round7a_` in a name. The word alone (`a round of easing`, `rounded`, `ground`) and the folder `docs/round3-captures` are not.
fn has_round_label(low: &str) -> bool {
    let low = low.replace("docs/round3-captures", "");
    let b = low.as_bytes();
    low.match_indices("round").any(|(i, _)| {
        let after = &b[i + 5..];
        let mut k = 0;
        while after.get(k).is_some_and(|c| matches!(c, b' ' | b'-')) {
            k += 1;
        }
        if after.get(k).is_some_and(u8::is_ascii_lowercase) && after.get(k + 1).is_some_and(u8::is_ascii_digit) {
            k += 1;
        }
        if !(after.get(k).is_some_and(u8::is_ascii_digit) && (i == 0 || !b[i - 1].is_ascii_alphabetic())) {
            return false;
        }
        // a name in code (`round7c_x`: a test's name, which a comment may quote) is not a label
        let mut end = k;
        while after.get(end).is_some_and(|c| c.is_ascii_alphanumeric()) {
            end += 1;
        }
        k > 0 || after.get(end) != Some(&b'_')
    })
}

/// What a comment may not carry of how the project got here: a work round's label (`round a5`), a date of a decision or a
/// review, a path into the project's own planning folder or one of its seam notes. A comment says what the
/// code does and why; a date or a label is for the log.
fn comment_names_the_projects_history(comment: &str) -> bool {
    let b = comment.as_bytes();
    let round = has_round_label(comment) || comment.contains("fix round") || comment.contains("build round");
    let date = b.windows(10).any(|w| {
        w[..2] == *b"20" && w[2].is_ascii_digit() && w[3].is_ascii_digit() && w[4] == b'-' && w[5].is_ascii_digit() && w[6].is_ascii_digit() && w[7] == b'-' && w[8].is_ascii_digit() && w[9].is_ascii_digit()
    });
    round || date || names_a_review(comment) || comment.contains("docs/plans") || comment.contains("-seams.md")
}

/// Whether the comment `low` (lowercase) carries a label of a review or a work batch: `batch 8`, `batch 8 review h1`,
/// `integration review p2`, `the second review`, `review of <something>`, `review findings`, `review point 3`, `(review ...)`,
/// `review h1`. The plain word (`a review tool`, `previews`) is not one.
fn names_a_review(low: &str) -> bool {
    let b = low.as_bytes();
    let after = |i: usize| low.get(i..).unwrap_or("");
    low.match_indices("batch ").any(|(i, _)| b.get(i + 6).is_some_and(u8::is_ascii_digit))
        || low.match_indices("review").any(|(i, _)| {
            let before_ok = i == 0 || !b[i - 1].is_ascii_alphabetic();
            let rest = after(i + 6);
            let label = rest.starts_with(" of ")
                || rest.starts_with(" finding")
                || rest.starts_with(" point")
                || rest.starts_with(" round")
                || (rest.starts_with(' ') && matches!(rest.as_bytes().get(1), Some(b'h' | b'm' | b'l' | b'p')) && rest.as_bytes().get(2).is_some_and(u8::is_ascii_digit));
            let named_before = low[..i].ends_with("integration ") || low[..i].ends_with("second ") || low[..i].ends_with("first ") || low[..i].ends_with("third ") || low[..i].ends_with('(');
            before_ok && (label || named_before)
        })
}

fn host_lines_naming_the_project(source: &str) -> Vec<(usize, String)> {
    source
        .replace("\r\n", "\n")
        .lines()
        .enumerate()
        .filter(|(_, line)| {
            let t = line.trim_start();
            !t.starts_with("// Code in this file published") && !t.starts_with("-- Code in this file published") && host_line_names_the_project(line)
        })
        .map(|(i, l)| (i + 1, l.trim().to_string()))
        .collect()
}

fn host_sources(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("the host's folder is read") {
        let path = entry.expect("a directory entry").path();
        if path.is_dir() {
            host_sources(&path, out);
        } else if matches!(path.extension().and_then(|e| e.to_str()), Some("rs" | "lua")) && path.file_name().is_none_or(|n| n != "seam_names_tests.rs") {
            out.push(path);
        }
    }
}

/// No line of any file under `modhost/` names the fork, forge, enhanced, frontiersforge or looprook (a licence line and an
/// attach line aside): the host reads what the build supplies through its slots (`build_slots`) and its test module
/// (`crate::test_build`), and never by the build's names.
#[test]
fn no_line_under_modhost_names_the_build() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("modhost");
    let mut files = Vec::new();
    host_sources(&dir, &mut files);
    assert!(files.len() > 50, "the host's files are found ({} read)", files.len());
    let mut found = Vec::new();
    for path in &files {
        let source = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        for (line, text) in host_lines_naming_the_build(&source).into_iter().chain(host_lines_naming_the_project(&source)) {
            found.push(format!("{}:{line}: {text}", path.strip_prefix(&dir).unwrap().display()));
        }
    }
    assert!(found.is_empty(), "lines under modhost/ that name the build:\n{}", found.join("\n"));
}

/// The control for that scan: each name is caught in any case, inside an identifier, a comment, a string, after an escape and in
/// an attach line; a licence line, a neutral line and the game's own words that contain one (`Ironforge`,
/// `forger`, `forged`, `forget`, `pitchfork`, `perform`) are not. Control for the fused name: the line the host's HUD tests
/// had (`use crate::hud::forkhud::readouts;`) is caught.
#[test]
fn the_host_scan_catches_each_name_and_leaves_the_neutral_lines() {
    for word in ["f~ork_ext", "F~ork", "f~orge_snapshot", "F~ORGE", "F~orge", "E~nhanced", "E~NHANCED", "e~nhanced.opt", "F~rontiersForge", "f~rontiers_forge", "f~orkhud", "F~orkHud", "L~oopRook", "u~iforge_snd", "U~iForge", "F~orgeReason", "\nF~orge"].map(p) {
        for line in [format!("    let a = crate::{word}::x();"), format!("/// {word}"), format!("    \"{word}\"")] {
            assert!(host_line_names_the_build(&line), "{line} is caught");
            assert_eq!(host_lines_naming_the_build(&line).len(), 1, "{line} is reported");
        }
    }
    assert!(host_line_names_the_build("    use crate::hud::forkhud::readouts;"), "the old line of the HUD tests is caught");
    assert!(!host_line_names_the_build("    use crate::test_build::hud::readouts;"), "the line that replaced it is not");
    let attach = p("#[path = \"../f~ork_ext/x.rs\"]");
    assert_eq!(host_lines_naming_the_build(&attach).len(), 1, "an attach line into the build's folder is caught");
    assert!(host_lines_naming_the_build(&p("// Code in this file published in EQOA E~nhanced 0.4.5 or earlier is MIT")).is_empty(), "a licence line is left out");
    for neutral in ["Ironforge", "forger", "forged", "forget_switch_for_test();", "pitchfork", "perform the settings", "#[path = \"play/x.rs\"]"] {
        assert!(host_lines_naming_the_build(&format!("    {neutral}")).is_empty(), "{neutral} is not caught");
    }
}

/// The control for the project's names: each retired pack, the example mod and each attribution is caught (in a comment; a pack or
/// the mod also in a string), and the words of the code (`owner` of a claim, `owner_id`, `Owner::Row`, `owner's` is not used
/// in code) are not.
#[test]
fn the_host_scan_catches_the_projects_names_and_leaves_the_words_of_the_code() {
    for line in [
        "/// the W~ereoxxs UI chat",
        "    let name = \"wereoxxs chat\";",
        "// ARPG UI draws bars",
        "    let p = \"arpg_ui\";",
        "// the Stats Box mod",
        "    label: \"Toggle Stats Box\",",
        "/// found in play (owner, 2~026-11-20)",
        "// the owner's log shows it",
        "/// Owner test fix 1: the claim",
        "// owner log 2~026-11-24",
        "-- the owner's request",
        "/// R~ound A5: the character window's contract",
        "// r~ound 7H of the build",
        "// the fix r~ound 4 change",
        "    // ---- batch 8 review H1: the keys follow the bindings",
        "/// Integration review P2: one situation, one code",
        "/// M3 (second review of batch 8): a save is queued",
        "// ---- (review of aa4fe9ba) ----",
        "// ---- review findings on the by-id open ----",
        "// ---- the second review (N1 to N3) ----",
        "/// Review point 3: the tab menu holds Escape",
        "// P1 (integration review): a row's id",
        "// A~voids passes string.format(\"%d%%\", n)",
        "// a b~uild round 7c label",
        "// r~ound7c: what it does",
        "    eprintln!(\"SKIP r~ound7c single-item sell: no GPU adapter\");",
        "    eprintln!(\"SKIP r~ound7a texture service: no GPU adapter\");",
        "        // r~ound A1: destroy is supported",
        "/// found in play (2~026-11-27)",
        "// see docs/plans/eqoa-api/window-replacement-design.md",
        "// (see round-6b-seams.md for the accessors)",
    ].map(p) {
        assert!(host_line_names_the_project(&line), "{line} is caught");
        assert_eq!(host_lines_naming_the_project(&line).len(), 1, "{line} is reported");
    }
    for line in [
        "    let owner = claim.owner();",
        "    Some(Owner::Row(r)) => format!(\"row {}\", r),",
        "/// The owner of mod `vm`'s claim of Escape, if it has one.",
        "    retain(|(owner, _, _)| *owner != Some(vm));",
        "/// released by its owner or its instance",
        "    let message = \"the owner's stock\";",
        "// Code in this file published in EQOA E~nhanced 0.4.5 or earlier is MIT; owner's",
        "// a round of the camera's easing (the word round is the code's)",
        "    let date = \"2~026-11-24 10:00 PST\";",
        "/// Agr~ound A1 is not a label",
        "// a round of the camera's easing",
        "// a code review tool; it previews the batch and reviews nothing",
        "// the loop avoids a copy; Avoidance is the old word",
        "// a batch of draw calls; batch size is 8",
        "// the background draw list; rounded corners",
        "// the ground 7 tiles away",
        "    fn round7a_files_list_overlay_and_bounds() { // a test's own name is the code's",
    ].map(p) {
        assert!(host_lines_naming_the_project(&line).is_empty(), "{line} is not caught");
    }
}

/// The lines of `source` that are not test code: an item marked `#[cfg(test)]` (a module, a function, a `use`) and the
/// attributes before it are left out, to the end of its braces or its `;`.
fn non_test_lines(source: &str) -> Vec<(usize, String)> {
    let lines: Vec<&str> = source.lines().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let t = lines[i].trim_start();
        if t.starts_with("#[cfg(test)]") || t.starts_with("#[cfg(all(test") {
            let (mut j, mut depth, mut started) = (i + 1, 0i32, false);
            while j < lines.len() {
                let u = lines[j];
                if !started && u.trim_start().starts_with("#[") {
                    j += 1;
                    continue;
                }
                depth += u.matches('{').count() as i32 - u.matches('}').count() as i32;
                started |= u.contains('{');
                if (started && depth <= 0) || (!started && u.trim_end().ends_with(';')) {
                    break;
                }
                j += 1;
            }
            i = j + 1;
            continue;
        }
        out.push((i + 1, lines[i].to_string()));
        i += 1;
    }
    out
}

/// The lines of non-test `source` that name one of `ids` (a mod's folder name).
fn non_test_lines_naming(source: &str, ids: &[String]) -> Vec<(usize, String)> {
    non_test_lines(&source.replace("\r\n", "\n"))
        .into_iter()
        .filter(|(_, line)| ids.iter().any(|id| line.contains(id.as_str())))
        .map(|(n, l)| (n, l.trim().to_string()))
        .collect()
}

/// The mods the build ships: the folders of `bundled-mods/`, read now.
fn bundled_mod_ids() -> Vec<String> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../bundled-mods");
    let mut ids: Vec<String> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .collect();
    ids.sort();
    ids
}

/// The host's code (not its tests) names none of the mods the build ships: the build tells the host about its mods
/// through the slots (`build_slots`), whose rows, keys and report are the build's data. A host test may use a mod as its
/// fixture; the host's own code may not know one.
#[test]
fn no_non_test_host_code_names_a_bundled_mod() {
    let ids = bundled_mod_ids();
    assert!(ids.len() >= 20 && ids.iter().any(|i| i.starts_with("eqoa_")), "the shipped mods' folders are read ({ids:?})");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("modhost");
    let mut files = Vec::new();
    host_sources(&dir, &mut files);
    let mut found = Vec::new();
    for path in files.iter().filter(|p| p.extension().is_some_and(|e| e == "rs")) {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let in_tests_folder = path.strip_prefix(&dir).is_ok_and(|r| r.components().any(|c| c.as_os_str() == "tests"));
        if in_tests_folder || name.contains("test") {
            continue;
        }
        let source = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        for (line, text) in non_test_lines_naming(&source, &ids) {
            found.push(format!("{}:{line}: {text}", path.strip_prefix(&dir).unwrap().display()));
        }
    }
    assert!(found.is_empty(), "non-test code under modhost/ names a bundled mod:\n{}", found.join("\n"));
}

/// The control: a mod's id on a line of the host's code is caught, whichever mod; the same id in a `#[cfg(test)]` module,
/// function or `use` is not; a word that only starts like one is not.
#[test]
fn the_bundled_mod_scan_catches_an_id_in_code_and_leaves_the_tests() {
    let (bag, mana) = (p("eqoa_b~ag_viewer"), p("eqoa_m~ana_bars"));
    let ids = vec![bag.clone(), mana.clone()];
    let code = format!("fn a() {{
    let id = \"{mana}\";
}}
");
    assert_eq!(non_test_lines_naming(&code, &ids).len(), 1, "an id in code is caught");
    assert_eq!(non_test_lines_naming(&format!("// the {bag}'s log
"), &ids).len(), 1, "an id in a comment is caught");
    let in_tests = format!("fn a() {{}}

#[cfg(test)]
mod tests {{
    fn t() {{ let _ = \"{bag}\"; }}
}}

fn b() {{}}
");
    assert!(non_test_lines_naming(&in_tests, &ids).is_empty(), "an id in a test module is left out");
    let after = format!("{in_tests}fn c() {{ let _ = \"{mana}\"; }}
");
    assert_eq!(non_test_lines_naming(&after, &ids).len(), 1, "code after the test module is still read");
    let test_fn = format!("#[cfg(test)]
#[allow(dead_code)]
fn t() {{
    let _ = \"{bag}\";
}}
fn real() {{}}
");
    assert!(non_test_lines_naming(&test_fn, &ids).is_empty(), "an id in a test function is left out");
    assert!(non_test_lines_naming(&format!("#[cfg(test)]
use crate::x::{bag};
fn real() {{}}
"), &ids).is_empty(), "a test `use` is left out");
    assert!(non_test_lines_naming("let eqoa_bag = 1; let eqoa_manager = 2;
", &ids).is_empty(), "a word that only starts like an id is not one");
}

/// What a file of the host's code may not say anywhere, its own test modules included: a retired mod of the build (its
/// id, its HUD piece and option name) and the build's scene-log switch. A real mod is only a fixture in a separate test
/// file (a file under `tests/` or one whose name holds `test`); a test inside a code file uses a neutral fixture.
const RETIRED_WORDS: [&str; 4] = ["eqoa_stats_box", "eqoa_best_gear", "stats_box", "SCENE_BAG"];

/// The lines of `source` that carry a retired word.
fn lines_with_retired_words(source: &str, words: &[String]) -> Vec<(usize, String)> {
    source
        .replace("
", "
")
        .lines()
        .enumerate()
        .filter(|(_, line)| words.iter().any(|w| line.contains(w.as_str())))
        .map(|(i, l)| (i + 1, l.trim().to_string()))
        .collect()
}

#[test]
fn no_host_code_file_names_a_retired_mod_even_in_its_own_tests() {
    let words: Vec<String> = RETIRED_WORDS.iter().map(|w| w.to_string()).collect();
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("modhost");
    let mut files = Vec::new();
    host_sources(&dir, &mut files);
    let mut found = Vec::new();
    for path in files.iter().filter(|p| p.extension().is_some_and(|e| e == "rs")) {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let in_tests_folder = path.strip_prefix(&dir).is_ok_and(|r| r.components().any(|c| c.as_os_str() == "tests"));
        if in_tests_folder || name.contains("test") {
            continue;
        }
        let source = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        for (line, text) in lines_with_retired_words(&source, &words) {
            found.push(format!("{}:{line}: {text}", path.strip_prefix(&dir).unwrap().display()));
        }
    }
    assert!(found.is_empty(), "host code files that name a retired mod:
{}", found.join("
"));
}

/// The control: each word is caught on a code line and in an in-file test module line; a neutral fixture is not.
#[test]
fn the_retired_mod_scan_catches_each_word_and_leaves_neutral_fixtures() {
    let words: Vec<String> = RETIRED_WORDS.iter().map(|w| w.to_string()).collect();
    for word in ["eqoa_s~tats_box", "eqoa_b~est_gear", "s~tats_box", "SCENE_B~AG"].map(p) {
        assert_eq!(lines_with_retired_words(&format!("fn a() {{ let _ = \"{word}\"; }}"), &words).len(), 1, "{word} in code");
        assert_eq!(lines_with_retired_words(&format!("#[cfg(test)]
mod tests {{
    register(\"{word}\");
}}"), &words).len(), 1, "{word} in an in-file test");
    }
    assert!(lines_with_retired_words("register(\"example_mod\", \"toggle\"); // EQOA_SCENE_LOG", &words).is_empty());
}

/// A work round's label in any shape, a name in code (`round7c_x`) and a string included: `round 7h`, `round7c`, `round-4`,
/// `Round A5`. The word alone (`a round of easing`, `rounded`, `ground`) and the folder `docs/round3-captures` are not one.
fn names_a_round(line: &str) -> bool {
    let low = line.to_ascii_lowercase().replace("docs/round3-captures", "");
    let b = low.as_bytes();
    low.match_indices("round").any(|(i, _)| {
        let after = &b[i + 5..];
        let mut k = 0;
        while after.get(k).is_some_and(|c| matches!(c, b' ' | b'-')) {
            k += 1;
        }
        if after.get(k).is_some_and(u8::is_ascii_lowercase) && after.get(k + 1).is_some_and(u8::is_ascii_digit) {
            k += 1;
        }
        after.get(k).is_some_and(u8::is_ascii_digit) && (i == 0 || !b[i - 1].is_ascii_alphabetic())
    })
}

/// The files under `modhost/` that load a real bundled mod (or test the build's own rows and keys for one): the only
/// files that may name a mod the build ships. Each is a test file; the rest of the host (code and tests) uses neutral
/// fixtures. A file leaves this list when its last real mod does (`the_real_mod_test_files_each_name_a_real_mod`).
const REAL_MOD_TEST_FILES: [&str; 48] = [
    "play/capture_tests.rs",
    "play/craft_tests.rs",
    "play/dialogs_tests.rs",
    "play/hud_pieces_tests.rs",
    "play/mail_auction_tests.rs",
    "play/map_mod_tests.rs",
    "play/start_chat_tests.rs",
    "tests/api_corrections_tests.rs",
    "tests/async_json_bundled_tests.rs",
    "tests/autoloot_logic_tests.rs",
    "tests/bag_corpse_tab_tests.rs",
    "tests/bag_helpers_tests.rs",
    "tests/bag_multi_tests.rs",
    "tests/bag_tooltip_corpse_tests.rs",
    "tests/bag_trade_tests.rs",
    "tests/bag_viewer_tests.rs",
    "tests/character_mod_tests.rs",
    "tests/chat_hud_scale_tests.rs",
    "tests/chat_ui_tests.rs",
    "tests/click_through_tests.rs",
    "tests/controls_build_key_tests.rs",
    "tests/crafting_api_tests.rs",
    "tests/dialog_mod_tests.rs",
    "tests/file_io_bundled_tests.rs",
    "tests/frames_mod_tests.rs",
    "tests/hide_under_map_tests.rs",
    "tests/hud_mod_picture_tests.rs",
    "tests/manager_profiles_tests.rs",
    "tests/map_mod_manager_tests.rs",
    "tests/map_search_bag_fix_tests.rs",
    "tests/minimap_manager_tests.rs",
    "tests/mod_keys_one_press_tests.rs",
    "tests/nameplates_mod_tests.rs",
    "tests/native_tests.rs",
    "tests/overlay_bundled_tests.rs",
    "tests/perf_mods_tests.rs",
    "tests/perf_scene_tests.rs",
    "tests/quest_journal_wrap_tests.rs",
    "tests/reclaim_tests.rs",
    "tests/retired_mod_hud_tests.rs",
    "tests/shipped_package_tests.rs",
    "tests/social_mod_tests.rs",
    "tests/start_menu_chat_tests.rs",
    "tests/trade_mod_tests.rs",
    "tests/window_mods_tests.rs",
    "tests/window_order_tests.rs",
    "tests/window_session_tests.rs",
    "tests/world_map_mod_tests.rs",
];

/// The lines of `source` that name one of `words` (a shipped mod's id or a retired word) or a work round.
fn lines_naming_a_mod_or_a_round(source: &str, words: &[String]) -> Vec<(usize, String)> {
    source
        .replace("\r\n", "\n")
        .lines()
        .enumerate()
        .filter(|(_, line)| names_a_round(line) || words.iter().any(|w| line.contains(w.as_str())))
        .map(|(i, l)| (i + 1, l.trim().to_string()))
        .collect()
}

fn mod_and_retired_words() -> Vec<String> {
    let mut words = bundled_mod_ids();
    words.extend(RETIRED_WORDS.iter().map(|w| w.to_string()));
    words
}

/// Every file under `modhost/` as (path below it with `/`, source), the seam test aside.
fn host_files_by_path() -> Vec<(String, String)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("modhost");
    let mut files = Vec::new();
    host_sources(&dir, &mut files);
    files
        .iter()
        .map(|path| {
            let rel = path.strip_prefix(&dir).unwrap().to_string_lossy().replace('\\', "/");
            (rel, std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())))
        })
        .collect()
}

/// No file under `modhost/` names a mod the build ships, a retired mod or a work round (in a comment, a string or an
/// identifier), except the test files on `REAL_MOD_TEST_FILES`, which load a real mod.
#[test]
fn only_a_real_mod_test_file_names_a_shipped_mod_or_a_round() {
    let words = mod_and_retired_words();
    let mut found = Vec::new();
    for (rel, source) in host_files_by_path() {
        if REAL_MOD_TEST_FILES.contains(&rel.as_str()) {
            continue;
        }
        for (line, text) in lines_naming_a_mod_or_a_round(&source, &words) {
            found.push(format!("{rel}:{line}: {text}"));
        }
    }
    assert!(found.is_empty(), "files under modhost/ that name a shipped mod or a round and are not on the list of real-mod test files:\n{}", found.join("\n"));
}

/// The list is kept honest: each file on it exists, is a test file and still names a shipped mod.
#[test]
fn the_real_mod_test_files_each_name_a_real_mod() {
    let words = mod_and_retired_words();
    let files = host_files_by_path();
    for name in REAL_MOD_TEST_FILES {
        let source = &files.iter().find(|(rel, _)| rel == name).unwrap_or_else(|| panic!("{name} is on the list and is not a file")).1;
        assert!(name.contains("test"), "{name}: only test files may load a real mod");
        assert!(words.iter().any(|w| source.contains(w.as_str())), "{name} names no shipped mod any more: take it off the list");
    }
}

/// The control: a round in a comment, a string, a test's name and a Lua global is caught, whichever shape; a shipped mod
/// is caught; the game's own words are not.
#[test]
fn the_mod_and_round_scan_catches_each_shape_and_leaves_the_words_of_the_code() {
    let words = vec![p("eqoa_b~ag_viewer"), p("eqoa_m~ana_bars"), p("s~tats_box")];
    for line in [
        "// r~ound 7h of the build",
        "fn r~ound7a_files_list() {}",
        "    r~ound7c_note(name, e)",
        "    \"R~ound A5\"",
        "    mod r~ound4_tests {",
        "    let a = \"eqoa_b~ag_viewer\";",
        "    get_toggle(id, \"s~tats_box\")",
        "// the eqoa_m~ana_bars row",
    ]
    .map(p)
    {
        assert_eq!(lines_naming_a_mod_or_a_round(&line, &words).len(), 1, "{line} is caught");
    }
    for line in [
        "// a round of the camera's easing",
        "    let rounded = x.round() as i32;",
        "    // the ground 7 tiles away; Around 5 of them",
        "    let d = \"docs/round3-captures\";",
        "    let id = \"example_mod\";",
        "    let eqoa_bag = 1;",
    ] {
        assert!(lines_naming_a_mod_or_a_round(line, &words).is_empty(), "{line} is not caught");
    }
}
