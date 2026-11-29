//! Les briques de LECTURE du contrat des extensions — ce que le TypeScript
//! faisait avec `typeof`, `trim`, `slice`, des expressions régulières et
//! `URLSearchParams`, reproduit ici à l'identique.
//!
//! Une extension est un tiers : rien de ce qu'elle déclare ou répond n'est
//! cru. Un chemin est « sûr » ou n'existe pas, un lien désigne une page
//! INTERNE ou n'existe pas, un texte est rogné et borné.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::text::{encode_uri_component, js_trim};

/// Le ton d'une pastille — les quatre que le contrat connaît.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum ExtTone {
    Neutral,
    Info,
    Success,
    Warning,
}

/// Une pastille : les mots de l'extension, et leur ton.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ExtBadge {
    pub label: String,
    pub tone: ExtTone,
}

/// `value && typeof value === "object"` : un objet ou un tableau, jamais `null`.
pub fn object_like(value: Option<&Value>) -> Option<&Value> {
    value.filter(|value| value.is_object() || value.is_array())
}

/// `value[key]` : le champ d'un objet (un tableau n'a aucun de ces champs).
pub fn field<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    value.as_object()?.get(key)
}

/// La vérité d'une valeur, comme JavaScript la juge.
pub fn js_truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(flag)) => *flag,
        Some(Value::Number(number)) => number.as_f64().is_some_and(|n| n != 0.0 && !n.is_nan()),
        Some(Value::String(text)) => !text.is_empty(),
        Some(Value::Array(_) | Value::Object(_)) => true,
    }
}

/// `typeof value === "number"` (un nombre de JSON est toujours fini).
pub fn number(value: Option<&Value>) -> Option<f64> {
    value?.as_f64()
}

/// `Number.isInteger`.
pub fn is_integer(value: f64) -> bool {
    value.is_finite() && value.fract() == 0.0
}

/// `Number.isSafeInteger`.
pub fn is_safe_integer(value: f64) -> bool {
    is_integer(value) && value.abs() <= 9_007_199_254_740_991.0
}

/// Un chemin de route d'extension : `^\/[A-Za-z0-9_\-/]{1,100}$`, sans `//`.
pub fn safe_path(value: Option<&Value>) -> Option<&str> {
    let path = value?.as_str()?;
    let rest = path.strip_prefix('/')?;
    let allowed = |byte: u8| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'/');
    let ok = (1..=100).contains(&rest.len()) && rest.bytes().all(allowed) && !path.contains("//");
    ok.then_some(path)
}

/// La longueur d'un texte comme JavaScript la compte (unités UTF-16).
pub fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// `text.slice(0, max)` : les `max` premières unités UTF-16.
///
/// ⚠️ Seul écart assumé avec le TypeScript : une coupe qui tomberait AU MILIEU
/// d'un caractère hors du plan de base (un emoji) laisse en JavaScript une
/// demi-paire orpheline ; un texte Rust ne peut pas la porter — le caractère
/// entier est retiré.
pub fn utf16_prefix(text: &str, max: usize) -> &str {
    let mut units = 0;
    for (index, character) in text.char_indices() {
        units += character.len_utf16();
        if units > max {
            return &text[..index];
        }
    }
    text
}

/// Un texte non vide, rogné, borné à `max` unités ; sinon rien.
pub fn bounded_text(value: Option<&Value>, max: usize) -> Option<String> {
    let trimmed = js_trim(value?.as_str()?);
    (!trimmed.is_empty()).then(|| utf16_prefix(trimmed, max).to_owned())
}

/// Un lien INTERNE (une page de l'extension), jamais un autre site.
pub fn safe_href(value: Option<&Value>) -> Option<String> {
    let href = value?.as_str()?;
    (href.starts_with('/') && !href.starts_with("//") && utf16_len(href) <= 300).then(|| href.to_owned())
}

/// Une image : `http(s)://…` (casse indifférente), 500 unités au plus.
pub fn safe_image(value: Option<&Value>) -> Option<String> {
    let url = value?.as_str()?;
    let lower = url.get(..8).unwrap_or(url).to_ascii_lowercase();
    let http = lower.starts_with("http://") || lower.starts_with("https://");
    (http && utf16_len(url) <= 500).then(|| url.to_owned())
}

/// La pastille d'un objet (`badge: { label, tone }`) : un libellé, sinon rien ;
/// un ton inconnu vaut « neutral ».
pub fn read_badge(parent: &Value) -> Option<ExtBadge> {
    let badge = object_like(field(parent, "badge"))?;
    let label = bounded_text(field(badge, "label"), 40)?;
    let tone = field(badge, "tone")
        .and_then(|tone| serde_json::from_value::<ExtTone>(tone.clone()).ok())
        .unwrap_or(ExtTone::Neutral);
    Some(ExtBadge { label, tone })
}

/// `new URLSearchParams(pairs).toString()` : la forme des formulaires.
pub fn form_query(pairs: &[(&str, &str)]) -> String {
    fn encode(text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        for byte in text.bytes() {
            match byte {
                b' ' => out.push('+'),
                byte if byte.is_ascii_alphanumeric() || matches!(byte, b'*' | b'-' | b'.' | b'_') => {
                    out.push(char::from(byte))
                }
                byte => out.push_str(&format!("%{byte:02X}")),
            }
        }
        out
    }
    pairs
        .iter()
        .map(|(key, value)| format!("{}={}", encode(key), encode(value)))
        .collect::<Vec<_>>()
        .join("&")
}

/// La racine d'une route d'extension : `/api/plugins/<id><chemin>`.
pub fn plugin_route(plugin_id: &str, path: &str) -> String {
    format!("/api/plugins/{}{path}", encode_uri_component(plugin_id))
}

/// L'adresse d'une question à une extension : sa route, puis `?<requête>`.
pub fn plugin_url(plugin_id: &str, path: &str, pairs: &[(&str, &str)]) -> String {
    format!("{}?{}", plugin_route(plugin_id, path), form_query(pairs))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_path_is_safe_or_does_not_exist() {
        assert_eq!(safe_path(Some(&json!("/titles/state"))), Some("/titles/state"));
        assert_eq!(safe_path(Some(&json!("/a-b_c/9"))), Some("/a-b_c/9"));
        for bad in [
            json!("titles"),
            json!("/"),
            json!("/a//b"),
            json!("/a?b"),
            json!("/a b"),
            json!("/é"),
            json!(3),
            json!(null),
            json!(format!("/{}", "a".repeat(101))),
        ] {
            assert_eq!(safe_path(Some(&bad)), None, "{bad}");
        }
        assert!(safe_path(Some(&json!(format!("/{}", "a".repeat(100))))).is_some());
        assert_eq!(safe_path(None), None);
    }

    #[test]
    fn a_text_is_trimmed_and_cut_in_utf16_units() {
        assert_eq!(
            bounded_text(Some(&json!("  Demandé \u{00a0}")), 40).as_deref(),
            Some("Demandé")
        );
        assert_eq!(bounded_text(Some(&json!("   ")), 40), None);
        assert_eq!(bounded_text(Some(&json!(5)), 40), None);
        assert_eq!(bounded_text(None, 40), None);
        // « é » tient en une unité, un emoji en deux : la coupe ne le fend pas.
        assert_eq!(utf16_prefix("éé😀a", 3), "éé");
        assert_eq!(utf16_prefix("éé😀a", 4), "éé😀");
        assert_eq!(utf16_prefix("abc", 10), "abc");
        assert_eq!(utf16_len("é😀"), 3);
    }

    #[test]
    fn links_stay_inside_and_images_are_web_addresses() {
        assert_eq!(
            safe_href(Some(&json!("/seer/movie/603"))).as_deref(),
            Some("/seer/movie/603")
        );
        for bad in [
            json!("//evil.test/x"),
            json!("https://evil.test"),
            json!(""),
            json!(7),
            json!(format!("/{}", "a".repeat(300))),
        ] {
            assert_eq!(safe_href(Some(&bad)), None, "{bad}");
        }
        assert!(safe_image(Some(&json!("HTTPS://image.test/a.jpg"))).is_some());
        assert!(safe_image(Some(&json!("http://é"))).is_some());
        assert_eq!(safe_image(Some(&json!("ftp://image.test/a.jpg"))), None);
        assert_eq!(safe_image(Some(&json!("data:image/png;base64,AAAA"))), None);
    }

    #[test]
    fn truth_follows_javascript() {
        for falsy in [json!(null), json!(false), json!(0), json!(0.0), json!("")] {
            assert!(!js_truthy(Some(&falsy)), "{falsy}");
        }
        for truthy in [json!(true), json!(-1), json!("0"), json!([]), json!({})] {
            assert!(js_truthy(Some(&truthy)), "{truthy}");
        }
        assert!(!js_truthy(None));
        assert!(is_safe_integer(603.0) && !is_safe_integer(603.5) && !is_safe_integer(1e16));
    }

    #[test]
    fn addresses_are_encoded_the_way_javascript_does() {
        // Relevé sous node : URLSearchParams et encodeURIComponent sur ces mêmes textes.
        assert_eq!(
            form_query(&[("keys", "movie:603,tv:1399"), ("lang", "fr")]),
            "keys=movie%3A603%2Ctv%3A1399&lang=fr"
        );
        assert_eq!(
            form_query(&[("q", "l'été en *pente* douce ~ é"), ("limit", "8")]),
            "q=l%27%C3%A9t%C3%A9+en+*pente*+douce+%7E+%C3%A9&limit=8"
        );
        assert_eq!(
            plugin_url("mon plugin", "/search", &[("q", "a")]),
            "/api/plugins/mon%20plugin/search?q=a"
        );
        assert_eq!(
            plugin_route("guet", "/titles/request"),
            "/api/plugins/guet/titles/request"
        );
    }
}
