//! La RAISON d'un titre recommandé, en mots — portage de `reasonToText`
//! (`packages/api-client/src/reco/recoReasonText.ts`) : une raison du moteur
//! du serveur (`{ kind, key, label, seedTitle }`) → une clé i18n (espace
//! `reco`) et son paramètre. Le client met les mots ; le cœur choisit la phrase.
//! C'est l'outil de débogage visuel du goût : une phrase absurde, un profil absurde.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryReasonText")]
pub struct ReasonText {
    /// La clé i18n de la phrase (espace `reco`).
    pub key: String,
    /// Le nom du paramètre (`title`, `name`, `decade`) ; absent : la phrase n'en a pas.
    pub param_name: Option<String>,
    pub param_value: Option<String>,
    /// La clé i18n à essayer d'abord pour la valeur (`genreLabel_28` : les genres TMDB arrivent en
    /// anglais) ; absente ou sans traduction : `param_value`.
    pub param_key: Option<String>,
}

fn text(reason: &Value, name: &str) -> Option<String> {
    reason
        .get(name)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn phrase(key: &str, name: &str, value: Option<String>) -> Option<ReasonText> {
    Some(ReasonText {
        key: key.to_owned(),
        param_name: Some(name.to_owned()),
        param_value: Some(value?),
        param_key: None,
    })
}

/// Une raison → sa phrase ; `None` : trop faible pour une phrase (langue, durée, sans libellé).
pub fn reason_to_text(reason: &Value) -> Option<ReasonText> {
    let kind = reason.get("kind").and_then(Value::as_str);
    if kind == Some("seed") {
        return phrase("reasonSeed", "title", text(reason, "seedTitle"));
    }
    if kind == Some("exploration") {
        return Some(ReasonText {
            key: "reasonExploration".to_owned(),
            param_name: None,
            param_value: None,
            param_key: None,
        });
    }
    let key = reason.get("key").and_then(Value::as_str).unwrap_or("");
    let label = text(reason, "label");
    if key.starts_with("director:") {
        return phrase("reasonDirector", "name", label);
    }
    if key.starts_with("actor:") {
        return phrase("reasonActor", "name", label);
    }
    if key == "universe:anime" {
        return Some(ReasonText {
            key: "reasonAnime".to_owned(),
            param_name: None,
            param_value: None,
            param_key: None,
        });
    }
    if let Some(id) = key.strip_prefix("genre:") {
        // `t(genreLabel_<id>, { defaultValue: label })` : la traduction d'abord, le libellé sinon.
        return Some(ReasonText {
            key: "reasonGenre".to_owned(),
            param_name: Some("name".to_owned()),
            param_value: label,
            param_key: Some(format!("genreLabel_{id}")),
        });
    }
    if key.starts_with("genre-name:") {
        return phrase("reasonGenre", "name", label);
    }
    if key.starts_with("kw:") {
        return phrase("reasonTheme", "name", label);
    }
    if ["studio:", "studio-name:", "network:"]
        .iter()
        .any(|prefix| key.starts_with(prefix))
    {
        return phrase("reasonStudio", "name", label);
    }
    if let Some(decade) = key.strip_prefix("decade:") {
        let four_digits = decade.len() == 4 && decade.bytes().all(|b| b.is_ascii_digit());
        return phrase("reasonDecade", "decade", four_digits.then(|| decade.to_owned()));
    }
    None
}

/// La première raison qui se dit, parmi celles d'un titre (`recoItemReasonText`, partie
/// `reasons`) ; une graine qui répète le titre de la rangée (`seed`) est sautée.
pub fn reco_reason_text(reasons: Option<&Value>, seed: Option<&str>) -> Option<ReasonText> {
    reasons?.as_array()?.iter().find_map(|reason| {
        let repeats = seed.is_some()
            && reason.get("kind").and_then(Value::as_str) == Some("seed")
            && reason.get("seedTitle").and_then(Value::as_str) == seed;
        if repeats { None } else { reason_to_text(reason) }
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// (clé, nom du paramètre, valeur, clé de la valeur).
    type Said = (String, Option<String>, Option<String>, Option<String>);

    fn said(reason: Value) -> Option<Said> {
        reason_to_text(&reason).map(|t| (t.key, t.param_name, t.param_value, t.param_key))
    }

    #[test]
    fn each_reason_says_its_sentence_like_the_typescript() {
        let s = |v: &str| Some(v.to_owned());
        assert_eq!(
            said(json!({ "kind": "seed", "seedTitle": "Matrix" })),
            Some(("reasonSeed".into(), s("title"), s("Matrix"), None))
        );
        assert_eq!(said(json!({ "kind": "seed" })), None);
        assert_eq!(said(json!({ "kind": "exploration" })).unwrap().0, "reasonExploration");
        assert_eq!(
            said(json!({ "key": "director:1", "label": "Varda" })),
            Some(("reasonDirector".into(), s("name"), s("Varda"), None))
        );
        assert_eq!(said(json!({ "key": "actor:2" })), None, "sans libellé : rien");
        assert_eq!(said(json!({ "key": "universe:anime" })).unwrap().0, "reasonAnime");
        assert_eq!(
            said(json!({ "key": "genre:28", "label": "Action" })),
            Some(("reasonGenre".into(), s("name"), s("Action"), s("genreLabel_28")))
        );
        assert_eq!(
            said(json!({ "key": "genre-name:Drame", "label": "Drame" })).unwrap().0,
            "reasonGenre"
        );
        assert_eq!(
            said(json!({ "key": "kw:9", "label": "heist" })).unwrap().0,
            "reasonTheme"
        );
        assert_eq!(
            said(json!({ "key": "network:4", "label": "HBO" })).unwrap().0,
            "reasonStudio"
        );
        assert_eq!(said(json!({ "key": "decade:1990" })).unwrap().2, s("1990"));
        assert_eq!(said(json!({ "key": "decade:199x" })), None);
        assert_eq!(said(json!({ "key": "lang:en", "label": "English" })), None);
        assert_eq!(said(json!({ "key": "runtime:long" })), None);
    }

    #[test]
    fn the_first_reason_that_speaks_wins_and_a_repeated_seed_is_skipped() {
        let reasons = json!([
            { "key": "lang:en", "label": "English" },
            { "kind": "seed", "seedTitle": "Matrix" },
            { "key": "director:1", "label": "Varda" }
        ]);
        assert_eq!(reco_reason_text(Some(&reasons), None).unwrap().key, "reasonSeed");
        assert_eq!(
            reco_reason_text(Some(&reasons), Some("Matrix")).unwrap().key,
            "reasonDirector"
        );
        assert_eq!(reco_reason_text(None, None), None);
        assert_eq!(reco_reason_text(Some(&json!([])), None), None);
    }
}
