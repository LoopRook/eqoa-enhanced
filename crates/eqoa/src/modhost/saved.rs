//! What the mod host keeps in the player's saved settings, apart from the build's own keys.

/// A saved key that stands for one of the mods' toggles: `table` lists the keys a build knows (key, the mod's
/// package, the toggle's id). An `on` or `off` value becomes that toggle's saved value unless one is already
/// stored for it; anything else, or a key the table does not list, is left alone.
pub(crate) fn toggle_key(table: &[(&str, &str, &str)], key: &str, value: &str) {
    let on = match value {
        "on" => true,
        "off" => false,
        _ => return,
    };
    if let Some((_, addon, id)) = table.iter().find(|(k, _, _)| *k == key) {
        if crate::modhost::ui::toggles::load_persisted_toggle(addon, id).is_none() {
            crate::modhost::ui::toggles::set_toggle(addon, id, on);
        }
    }
}
