//! Les briques de LECTURE du contrat des vues — pendant exact de
//! `viewText.ts` : une extension est un tiers, rien de ce qu'elle sert n'est
//! cru. Les longueurs se comptent comme JavaScript (unités UTF-16).

use std::collections::BTreeMap;

use serde_json::Value;

use super::model::{ViewActionTone, ViewBadge, ViewProgress, ViewTone};
use super::model_nodes::ViewAlign;
use crate::extensions::text::{field, utf16_len, utf16_prefix};
use crate::text::{is_js_whitespace, js_trim};

/// Les icônes que l'app sait dessiner (`VIEW_ICONS`).
pub const VIEW_ICONS: &[&str] = &[
    "alert",
    "bell",
    "calendar",
    "check",
    "chevron-right",
    "clock",
    "copy",
    "edit",
    "external",
    "eye",
    "eye-off",
    "film",
    "filter",
    "folder",
    "heart",
    "info",
    "key",
    "link",
    "list",
    "lock",
    "music",
    "pause",
    "play",
    "plus",
    "refresh",
    "search",
    "server",
    "settings",
    "star",
    "trash",
    "tv",
    "user",
    "users",
    "x",
    // Ajouts additifs (24/11) : les onglets d'un hub (découvrir, catalogue).
    "compass",
    "layers",
    "inbox",
    // Ajout additif (vague 4G) : l'étincelle des animés.
    "sparkle",
    // Ajouts additifs (29/11) : l'administration des extensions (réglettes, grille, prise).
    "sliders",
    "grid",
    "plug",
];

/// `isRecord` : un objet, ni tableau ni `null`.
pub fn record(value: Option<&Value>) -> Option<&Value> {
    value.filter(|value| value.is_object())
}

/// Le champ `key` d'un objet (rien pour tout le reste).
pub fn get<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    field(value, key)
}

/// Un caractère de contrôle : C0, DEL, C1.
fn is_control(character: char) -> bool {
    let code = character as u32;
    code < 0x20 || code == 0x7f || (0x80..=0x9f).contains(&code)
}

/// `sliceUnits` : les `max` premières unités, sans couper un caractère hors du plan de base.
fn slice_units(text: &str, max: usize) -> String {
    utf16_prefix(text, max).to_owned()
}

/// Une ligne : blancs et contrôles → une espace, resserrés, bords rognés ; vide → rien.
pub fn read_line(value: Option<&Value>, max: usize) -> Option<String> {
    let text = value?.as_str()?;
    let mut out = String::new();
    let mut space = false;
    for character in text.chars() {
        if is_js_whitespace(character) || is_control(character) {
            space = true;
        } else {
            if space && !out.is_empty() {
                out.push(' ');
            }
            out.push(character);
            space = false;
        }
    }
    (!out.is_empty()).then(|| slice_units(&out, max))
}

/// Des paragraphes : les sauts de ligne restent, tout autre contrôle devient une espace.
pub fn read_paragraphs(value: Option<&Value>, max: usize) -> Option<String> {
    let text = value?.as_str()?.replace("\r\n", "\n").replace('\r', "\n");
    let out: String = text
        .chars()
        .map(|character| {
            if character != '\n' && is_control(character) {
                ' '
            } else {
                character
            }
        })
        .collect();
    let trimmed = js_trim(&out);
    (!trimmed.is_empty()).then(|| slice_units(trimmed, max))
}

/// `^[A-Za-z][A-Za-z0-9_]{0,39}$`.
pub fn is_key(text: &str) -> bool {
    let bytes = text.as_bytes();
    (1..=40).contains(&bytes.len())
        && bytes[0].is_ascii_alphabetic()
        && bytes.iter().all(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
}

pub fn read_key(value: Option<&Value>) -> Option<String> {
    value?.as_str().filter(|text| is_key(text)).map(str::to_owned)
}

/// `^[A-Za-z0-9_.:-]{1,80}$`.
pub fn read_id(value: Option<&Value>) -> Option<String> {
    let text = value?.as_str()?;
    let ok = (1..=80).contains(&text.len())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b':' | b'-'));
    ok.then(|| text.to_owned())
}

/// `^(movie|tv):[1-9][0-9]{0,9}$`.
pub fn is_title_key(text: &str) -> bool {
    let digits = text.strip_prefix("movie:").or_else(|| text.strip_prefix("tv:"));
    digits.is_some_and(|digits| {
        (1..=10).contains(&digits.len()) && digits.bytes().all(|byte| byte.is_ascii_digit()) && !digits.starts_with('0')
    })
}

pub fn read_title_key(value: Option<&Value>) -> Option<String> {
    value?.as_str().filter(|text| is_title_key(text)).map(str::to_owned)
}

/// Une valeur d'une liste de textes connus.
pub fn read_enum<'a>(value: Option<&Value>, allowed: &[&'a str]) -> Option<&'a str> {
    let text = value?.as_str()?;
    allowed.iter().find(|candidate| **candidate == text).copied()
}

/// La place d'un outil dans sa rangée : `end` seulement s'il est dit, sinon le début.
pub fn read_align(value: Option<&Value>) -> ViewAlign {
    if value.and_then(Value::as_str) == Some("end") {
        ViewAlign::End
    } else {
        ViewAlign::Start
    }
}

pub fn read_icon(value: Option<&Value>) -> Option<String> {
    read_enum(value, VIEW_ICONS).map(str::to_owned)
}

pub fn read_tone(value: Option<&Value>) -> ViewTone {
    match read_enum(value, &["neutral", "info", "success", "warning", "danger", "brand"]) {
        Some("info") => ViewTone::Info,
        Some("brand") => ViewTone::Brand,
        Some("success") => ViewTone::Success,
        Some("warning") => ViewTone::Warning,
        Some("danger") => ViewTone::Danger,
        _ => ViewTone::Neutral,
    }
}

pub fn read_action_tone(value: Option<&Value>) -> ViewActionTone {
    match read_enum(value, &["primary", "secondary", "danger", "quiet"]) {
        Some("primary") => ViewActionTone::Primary,
        Some("danger") => ViewActionTone::Danger,
        Some("quiet") => ViewActionTone::Quiet,
        _ => ViewActionTone::Secondary,
    }
}

/// Un nombre fini (tout nombre de JSON l'est).
pub fn read_number(value: Option<&Value>) -> Option<f64> {
    value?.as_f64()
}

/// Un texte de JavaScript de `max` unités au plus (`typeof === "string" && length <= max`).
pub fn short_string(value: Option<&Value>, max: usize) -> Option<&str> {
    value?.as_str().filter(|text| utf16_len(text) <= max)
}

/// Une liste : chaque entrée lue, les illisibles écartées, au plus `max` gardées.
pub fn read_list<T>(value: Option<&Value>, max: usize, mut read: impl FnMut(&Value) -> Option<T>) -> Vec<T> {
    let mut out = Vec::new();
    let Some(Value::Array(items)) = value else { return out };
    for raw in items {
        if out.len() >= max {
            break;
        }
        if let Some(item) = read(raw) {
            out.push(item);
        }
    }
    out
}

pub fn read_lines(value: Option<&Value>, max: usize, length: usize) -> Vec<String> {
    read_list(value, max, |raw| read_line(Some(raw), length))
}

/// Une table clé → texte : clés lues, valeurs de 200 unités au plus (jamais coupées), 20 entrées.
pub fn read_string_map(value: Option<&Value>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let Some(Value::Object(map)) = value else { return out };
    for (key, text) in map {
        if out.len() >= 20 || !is_key(key) {
            continue;
        }
        if let Some(text) = short_string(Some(text), 200) {
            out.insert(key.clone(), text.to_owned());
        }
    }
    out
}

pub fn read_badge(value: &Value) -> Option<ViewBadge> {
    let badge = record(Some(value))?;
    let label = read_line(get(badge, "label"), 40)?;
    Some(ViewBadge {
        label,
        tone: read_tone(get(badge, "tone")),
        icon: read_icon(get(badge, "icon")),
    })
}

pub fn read_badges(value: Option<&Value>) -> Vec<ViewBadge> {
    read_list(value, 4, read_badge)
}

/// Une part de 0 à 1, bornée ; illisible : rien.
pub fn read_share(value: Option<&Value>) -> Option<f64> {
    read_number(value).map(|share| share.clamp(0.0, 1.0))
}

/// Une progression : 0 à 1 (bornée), ou `null` (indéterminée) ; `value` doit être posé ;
/// `etaSec` (0 à 10⁷) et `at` (entier ≥ 0) vont ensemble, sinon aucun.
pub fn read_progress(value: Option<&Value>) -> Option<ViewProgress> {
    let progress = record(value)?;
    let raw = get(progress, "value");
    let number = read_number(raw);
    if number.is_none() && !matches!(raw, Some(Value::Null)) {
        return None;
    }
    let eta = read_number(get(progress, "etaSec")).filter(|eta| (0.0..=1e7).contains(eta));
    let at = read_number(get(progress, "at")).filter(|at| at.fract() == 0.0 && *at >= 0.0);
    let timed = eta.is_some() && at.is_some();
    Some(ViewProgress {
        value: number.map(|number| number.clamp(0.0, 1.0)),
        label: read_line(get(progress, "label"), 80),
        tone: read_tone(get(progress, "tone")),
        eta_sec: if timed { eta } else { None },
        at: if timed { at } else { None },
    })
}
