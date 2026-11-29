//! Le rapport brut de `/api/admin/server-update`, lu champ par champ comme `serverUpdateReader.ts` :
//! un serveur de toute version peut répondre, un champ manquant vaut « inconnu » et ne fait pas
//! tomber la carte. Pur, sans mots : la carte (`server_card.rs`) les pose.
use serde_json::Value;

/// Les erreurs de vérification connues (`serverCheckError_<code>`) — liste fermée.
const CHECK_ERRORS: [&str; 4] = ["unreachable", "rate-limited", "invalid", "off"];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Latest {
    pub version: String,
    /// La date ISO de publication, si GitHub l'a dite.
    pub published_at: Option<String>,
    /// Les notes complètes : seulement un lien vers les publications de GitHub.
    pub url: Option<String>,
    /// L'essentiel des nouveautés, dans la langue de l'interface, sinon l'autre.
    pub highlights: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerReport {
    pub latest: Option<Latest>,
    /// Le nombre de versions publiées depuis celle en service (0 : inconnu ou à jour).
    pub behind: u64,
    pub checked_at: Option<String>,
    /// Le code de l'erreur de la dernière vérification, s'il est connu.
    pub error: Option<&'static str>,
    /// L'app Windows : le Microsoft Store la met à jour.
    pub store: bool,
}

fn texts(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|line| !line.trim().is_empty())
        .map(str::to_owned)
        .collect()
}

fn latest(raw: &Value, french: bool) -> Option<Latest> {
    let version = raw.get("version").and_then(Value::as_str).filter(|v| !v.is_empty())?;
    let highlights = raw.get("highlights");
    let (first, second) = if french { ("fr", "en") } else { ("en", "fr") };
    let mine = texts(highlights.and_then(|h| h.get(first)));
    Some(Latest {
        version: version.to_owned(),
        published_at: raw.get("publishedAt").and_then(Value::as_str).map(str::to_owned),
        url: raw
            .get("url")
            .and_then(Value::as_str)
            .filter(|url| url.starts_with("https://github.com/"))
            .map(str::to_owned),
        highlights: if mine.is_empty() {
            texts(highlights.and_then(|h| h.get(second)))
        } else {
            mine
        },
    })
}

/// Le rapport, ou rien s'il ne dit même pas la version en service.
pub fn read(raw: &Value, french: bool) -> Option<ServerReport> {
    raw.get("current").and_then(Value::as_str).filter(|c| !c.is_empty())?;
    let behind = raw
        .get("behind")
        .and_then(Value::as_f64)
        .filter(|n| n.is_finite() && *n > 0.0)
        .map_or(0, |n| n.floor() as u64);
    Some(ServerReport {
        latest: raw.get("latest").and_then(|l| latest(l, french)),
        behind,
        checked_at: raw.get("checkedAt").and_then(Value::as_str).map(str::to_owned),
        error: raw
            .get("error")
            .and_then(Value::as_str)
            .and_then(|code| CHECK_ERRORS.into_iter().find(|known| *known == code)),
        store: raw.pointer("/install/channel").and_then(Value::as_str) == Some("microsoft-store"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_partial_report_stays_readable() {
        assert_eq!(read(&json!({}), true), None);
        let bare = read(&json!({ "current": "1.50.0" }), true).unwrap();
        assert_eq!(bare, ServerReport::default());
        let odd = json!({ "current": "1.50.0", "behind": -2, "error": "boom", "latest": { "version": "" } });
        assert_eq!(read(&odd, true).unwrap(), ServerReport::default());
    }

    #[test]
    fn the_latest_its_notes_and_its_language() {
        let raw = json!({
            "current": "1.49.0", "behind": 2.7, "checkedAt": "2026-11-24T06:40:00Z", "error": "rate-limited",
            "install": { "channel": "microsoft-store" },
            "latest": { "version": "1.51.0", "publishedAt": "2026-11-20T10:00:00Z",
                "url": "https://github.com/x/y/releases/tag/server-v1.51.0",
                "highlights": { "fr": ["", "Une"], "en": ["One", "Two"] } }
        });
        let report = read(&raw, true).unwrap();
        assert_eq!(report.behind, 2);
        assert_eq!(report.error, Some("rate-limited"));
        assert!(report.store);
        let latest = report.latest.unwrap();
        assert_eq!(latest.highlights, vec!["Une".to_owned()]);
        assert!(latest.url.is_some());
        // Rien en anglais ? L'autre langue. Un lien hors de GitHub n'est pas montré.
        let other = json!({ "current": "1", "latest": { "version": "2", "url": "https://ailleurs.example/",
            "highlights": { "fr": ["Une"] } } });
        let latest = read(&other, false).unwrap().latest.unwrap();
        assert_eq!(latest.highlights, vec!["Une".to_owned()]);
        assert_eq!(latest.url, None);
    }
}
