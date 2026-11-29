//! One-time native-to-mod journal copy. The legacy file is always read-only.
use crate::modhost::vm::storage::Storage;
use std::{
    fs,
    io::Write,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};
pub(crate) fn migrate(config: &Path) -> Result<(), String> {
    #[cfg(unix)]
    crate::modhost::vm::rooted::register_root(config);
    let root = config.join("addons");
    let marker = root.join("journal-migration-v1");
    crate::modhost::vm::file_io::no_links(&marker)?;
    if marker.exists() {
        return Ok(());
    }
    let _marker_guard = crate::modhost::vm::sandbox::lock_parents(&marker, true)?;
    let key = Storage::key_for_addon_id("eqoa_creature_journal");
    let private = root.join(format!("{key}-files"));
    let target = private.join("files/data/journal.json");
    crate::modhost::vm::file_io::no_links(&target)?;
    let source = config.join("journal.json");
    crate::modhost::vm::file_io::no_links(&source)?;
    if !target.exists() && source.is_file() {
        let bytes = crate::modhost::vm::sandbox::read_bounded(&source, crate::modhost::vm::async_json::READ_CAP)?;
        let _guard = crate::modhost::vm::sandbox::lock_parents(&target, true)?;
        crate::modhost::vm::sandbox::check_quota(&private, &target, bytes.len())?;
        // Publish a fully synced copy without replacing an existing journal.
        // A same-directory hard link is atomic and fails if another startup won.
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let temp = target.with_file_name(format!(
            ".journal-migrate-{}-{}.tmp",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let mut file = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&temp)
            .map_err(|e| e.to_string())?;
        let written = file.write_all(&bytes).and_then(|()| file.sync_all());
        drop(file);
        let result = written.and_then(|()| match fs::hard_link(&temp, &target) {
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
            r => r,
        });
        let _ = fs::remove_file(&temp);
        result.map_err(|e| e.to_string())?;
    }
    crate::modhost::vm::storage::atomic_replace(&marker, b"1\n").map_err(|e| e.to_string())
}
