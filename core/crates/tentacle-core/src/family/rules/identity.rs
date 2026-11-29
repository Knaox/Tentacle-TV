//! Identifiants et couleurs d'un profil.

use serde_json::Value;

use crate::family::contract::FAMILY_PROFILE_COLORS;

/// Un identifiant Jellyfin, sans tirets, en minuscules (Jellyfin mêle les deux
/// formes) — `id.replace(/-/g, "").toLowerCase()`.
pub fn fold_user_id(id: &str) -> String {
    id.replace('-', "").to_lowercase()
}

/// Deux identifiants Jellyfin, avec ou sans tirets, en toute casse.
pub fn same_user_id(a: &str, b: &str) -> bool {
    fold_user_id(a) == fold_user_id(b)
}

/// Une couleur de profil connue ? Toute valeur qui n'est pas un texte : non.
pub fn is_profile_color(value: &Value) -> bool {
    value
        .as_str()
        .is_some_and(|color| FAMILY_PROFILE_COLORS.contains(&color))
}

/// La couleur d'un profil qui n'en a pas choisi : stable, tirée de son
/// identifiant. Le TypeScript itère par point de code et prend la PREMIÈRE
/// unité UTF-16 de chacun (`charCodeAt(0)`), en arithmétique non signée 32 bits.
pub fn default_profile_color(user_id: &str) -> &'static str {
    let mut hash: u32 = 0;
    for character in fold_user_id(user_id).chars() {
        let mut units = [0_u16; 2];
        let first = character.encode_utf16(&mut units)[0];
        hash = hash.wrapping_mul(31).wrapping_add(u32::from(first));
    }
    FAMILY_PROFILE_COLORS[hash as usize % FAMILY_PROFILE_COLORS.len()]
}
