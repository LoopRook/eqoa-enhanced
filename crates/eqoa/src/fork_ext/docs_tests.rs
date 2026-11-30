// Copyright LoopRook. SPDX-License-Identifier: AGPL-3.0-or-later
//! The pages in `docs/modding-enhanced` against the running build, the way the host's tests read `docs/modding`: every
//! `eqoa.` name a page gives is one the host's surface file or this build's own has, and a name that only refuses is
//! not written as if it worked. (The host's pages never link here; these pages link to them.)
use crate::modhost::docs_tests::{page_in, surface_in, unknown_names};
use std::path::Path;

#[test]
fn every_eqoa_name_in_the_builds_pages_exists_in_a_surface_file() {
    let shared = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/modding");
    let own = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/modding-enhanced");
    let mut surface = surface_in(&shared, "eqoa-1-surface.json");
    surface.extend(surface_in(&own, "eqoa-1-surface-enhanced.json"));
    let mut pages = Vec::new();
    for entry in std::fs::read_dir(&own).expect("docs/modding-enhanced") {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        if name.ends_with(".md") {
            pages.push((name.clone(), page_in(&own, &name)));
        }
    }
    assert!(pages.len() >= 3, "the build's pages are found ({} read)", pages.len());
    let unknown = unknown_names(&pages, &surface);
    assert!(unknown.is_empty(), "{} name(s) the build's pages give that no surface file has:\n{}", unknown.len(), unknown.join("\n"));
    // the control: the same pages against the host's file alone, without the build's own names, do not all pass
    let host_only = surface_in(&shared, "eqoa-1-surface.json");
    let named_here = pages.iter().any(|(_, text)| text.contains("eqoa.ChatHistory") || text.contains("toggle_stats_box"));
    assert!(!named_here || !unknown_names(&pages, &host_only).is_empty(), "control: a page names a build-only name the host's file lacks");
}
