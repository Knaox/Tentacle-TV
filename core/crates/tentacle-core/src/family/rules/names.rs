//! Les NOMS d'un invité : celui que la Famille montre, et celui de son compte
//! Jellyfin. Règles du SERVEUR (c'est lui qui crée le compte).

use serde_json::Value;
use unicode_normalization::UnicodeNormalization;

use crate::family::limits::FAMILY_GUEST_NAME_MAX;
use crate::text::{is_js_whitespace, js_trim};

/// Caractères de contrôle (C0, DEL, C1) et marques invisibles ou de sens d'écriture.
fn is_invisible(character: char) -> bool {
    let code = u32::from(character);
    code < 0x20
        || (0x7f..=0x9f).contains(&code)
        || (0x200b..=0x200f).contains(&code)
        || (0x2028..=0x202e).contains(&code)
        || (0x2060..=0x206f).contains(&code)
        || code == 0xfeff
}

/// `replace(/\s+/g, " ")` : chaque suite de blancs de JavaScript devient une espace.
fn collapse_whitespace(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_blank = false;
    for character in text.chars() {
        if is_js_whitespace(character) {
            if !in_blank {
                out.push(' ');
            }
            in_blank = true;
        } else {
            out.push(character);
            in_blank = false;
        }
    }
    out
}

/// Le nom d'un invité tel que la Famille le montre : sans caractère de
/// contrôle, espaces resserrés, vingt caractères au plus ; rien s'il n'en
/// reste rien, ou si ce n'est pas un texte.
pub fn normalize_guest_name(raw: &Value) -> Option<String> {
    let visible: String = raw
        .as_str()?
        .nfc()
        .filter(|character| !is_invisible(*character))
        .collect();
    let cleaned = collapse_whitespace(&visible);
    let kept: String = js_trim(&cleaned).chars().take(FAMILY_GUEST_NAME_MAX).collect();
    let name = js_trim(&kept);
    (!name.is_empty()).then(|| name.to_owned())
}

/// Un nom de compte que TOUT Jellyfin accepte : accents pliés, puis ASCII
/// seulement — lettres, chiffres, espace, `-'._@+`.
fn jellyfin_ascii_name(value: &str) -> String {
    let ascii: String = value
        .nfd()
        .filter(|character| !('\u{0300}'..='\u{036f}').contains(character))
        .filter(|character| character.is_ascii_alphanumeric() || " -'._@+".contains(*character))
        .collect();
    js_trim(&collapse_whitespace(&ascii)).to_owned()
}

/// Les `max` premiers caractères (ASCII), sans blanc de bord ; rien : le repli.
fn clipped(name: &str, max: usize, fallback: &str) -> String {
    let clipped = js_trim(&name[..name.len().min(max)]);
    if clipped.is_empty() {
        fallback.to_owned()
    } else {
        clipped.to_owned()
    }
}

/// Le nom du compte Jellyfin d'un invité : unique et reconnaissable par un
/// administrateur (« Lea - invite de Damien »). `attempt` > 1 : un homonyme
/// existe déjà, un rang le départage. `french` : la langue du serveur.
pub fn guest_account_name(guest_name: &str, owner_name: &str, french: bool, attempt: i64) -> String {
    let guest = clipped(
        &jellyfin_ascii_name(guest_name),
        20,
        if french { "Invite" } else { "Guest" },
    );
    let owner = clipped(&jellyfin_ascii_name(owner_name), 30, "Tentacle");
    let label = if french { "invite de" } else { "guest of" };
    let base = format!("{guest} - {label} {owner}");
    if attempt > 1 { format!("{base} {attempt}") } else { base }
}
