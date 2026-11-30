// Copyright LoopRook. SPDX-License-Identifier: AGPL-3.0-or-later
//! The pages in `docs/modding-enhanced` against the running build, the way the host's tests read `docs/modding`: every
//! `eqoa.` name a page gives is one the host's surface file or this build's own has, a name that only refuses is not
//! written as if it worked, and every name the build adds is named in `NAMES.md`. (The host's pages never link here;
//! these pages link to them.)
use crate::modhost::docs_tests::{page_in, surface_in, unknown_names};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn folders() -> (PathBuf, PathBuf) {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    (docs.join("modding"), docs.join("modding-enhanced"))
}

fn own_pages(own: &Path) -> Vec<(String, String)> {
    let mut pages = Vec::new();
    for entry in std::fs::read_dir(own).expect("docs/modding-enhanced") {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        if name.ends_with(".md") {
            pages.push((name.clone(), page_in(own, &name)));
        }
    }
    pages
}

/// The supported names of `surface` that `names_page` does not give.
fn unnamed(surface: &BTreeMap<String, String>, names_page: &str) -> Vec<String> {
    surface.iter().filter(|(_, status)| status.as_str() == "supported").map(|(p, _)| p.clone()).filter(|p| !names_page.contains(p.as_str())).collect()
}

#[test]
fn every_eqoa_name_in_the_builds_pages_exists_in_a_surface_file() {
    let (shared, own) = folders();
    let host_only = surface_in(&shared, "eqoa-1-surface.json");
    let mut surface = host_only.clone();
    surface.extend(surface_in(&own, "eqoa-1-surface-enhanced.json"));
    let pages = own_pages(&own);
    assert!(pages.len() >= 3, "the build's pages are found ({} read)", pages.len());
    let unknown = unknown_names(&pages, &surface);
    assert!(unknown.is_empty(), "{} name(s) the build's pages give that no surface file has:\n{}", unknown.len(), unknown.join("\n"));
    // the control: against the host's file alone the same pages are not clean, because they name the build's own names
    let without = unknown_names(&pages, &host_only);
    assert!(!without.is_empty(), "control: the pages name build-only names the host's file lacks");
}

/// Every name the build adds is documented in `NAMES.md`. The control: a page that leaves one out is reported.
#[test]
fn every_name_the_build_adds_is_named_in_names_md() {
    let (_, own) = folders();
    let added = surface_in(&own, "eqoa-1-surface-enhanced.json");
    assert!(!added.is_empty(), "the build's own names are read ({})", added.len());
    let names = page_in(&own, "NAMES.md");
    assert!(unnamed(&added, &names).is_empty(), "names the build adds that NAMES.md does not give: {:?}", unnamed(&added, &names));
    let partial = names.replace("eqoa.actions.toggle_stats_box", "eqoa.actions.nothing");
    assert_eq!(unnamed(&added, &partial), ["eqoa.actions.toggle_stats_box"], "control: a page without one is caught");
}
