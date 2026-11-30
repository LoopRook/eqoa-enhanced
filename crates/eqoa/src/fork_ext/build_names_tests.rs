// Copyright LoopRook. SPDX-License-Identifier: AGPL-3.0-or-later
//! The twin of the host's table and guard tests, for the names this build adds to the mods' API
//! (`eqoa.ChatHistory`, `eqoa.actions.toggle_stats_box`): their print (`eqoa mod-api --build-names`) is the committed file in
//! `docs/modding-enhanced`, and the build's frozen record (`eqoa-1-frozen-enhanced.json`) only grows. The host's own
//! record and table leave these names out (`docs/modding`). Like the host's, these run on Windows with a graphics adapter.
use crate::modhost::tools::{FROZEN_POLICY, build_names_print_for_test, frozen_violations};
use serde_json::Value as Json;
use std::path::PathBuf;

fn folder() -> PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/modding-enhanced")
}

fn read(file: &str) -> Json {
    let path = folder().join(file);
    serde_json::from_slice(&std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))).expect("JSON")
}

/// The print of the build's own names is the committed file, but for the generation's provenance. The control: a print
/// with a name more or less is not the file.
#[test]
#[cfg(windows)]
fn the_builds_own_names_match_the_committed_print() {
    const REGENERATE: &str = "Rebuild eqoa, then run: eqoa mod-api --build-names --format json --out docs/modding-enhanced/eqoa-1-surface-enhanced.json";
    super::host_slots::slots();
    let Some(mut current) = build_names_print_for_test() else {
        return;
    };
    let saved = read("eqoa-1-surface-enhanced.json");
    current["metadata"] = saved["metadata"].clone();
    assert_eq!(current, saved, "{REGENERATE}");
    let mut fewer = current.clone();
    fewer["capabilities"].as_array_mut().unwrap().pop();
    assert_ne!(fewer, saved, "control: a print with a name fewer is not the file");
}

/// The build's frozen record only grows (the same guard as the host's, over the build's own record). The control: a
/// recorded name the build does not have is reported.
#[test]
#[cfg(windows)]
fn the_builds_frozen_record_only_grows() {
    super::host_slots::slots();
    let Some(current) = build_names_print_for_test() else {
        return;
    };
    let record = read("eqoa-1-frozen-enhanced.json");
    let bad = frozen_violations(&record, &current);
    assert!(bad.is_empty(), "the build's own names changed:\n  {}\n{FROZEN_POLICY}", bad.join("\n  "));
    let mut planted = record.clone();
    planted["supported"].as_array_mut().unwrap().push("eqoa.nothing_here".into());
    assert_eq!(frozen_violations(&planted, &current), ["eqoa.nothing_here: supported -> removed"], "control");
}
