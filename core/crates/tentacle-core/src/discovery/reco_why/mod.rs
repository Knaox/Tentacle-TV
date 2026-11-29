//! LES RAISONS STRUCTURÉES (`why`) en PHRASES — portage de `recoWhyText.ts` (api-client) : le serveur
//! ne donne que des faits (« similaire à », « du réalisateur de », un thème, une maison, une origine…),
//! le moteur les met en phrases À CLÉS (espace i18n `reco`, clés `why*`), que l'écran traduit ; une
//! phrase peut en contenir une autre (« {texte}, comme {titre} »). Rien ne se dit plutôt qu'une phrase
//! creuse. `elision` pose l'élision du français APRÈS la traduction.
pub mod elision;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

/// Une phrase à traduire : sa clé, ses paramètres, et le texte de repli d'une clé absente.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "RecoPhrase")]
pub struct Phrase {
    pub key: String,
    pub params: Vec<PhraseParam>,
    pub fallback: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "RecoPhraseParam")]
pub struct PhraseParam {
    pub name: String,
    pub value: PhraseValue,
}

/// La valeur d'un paramètre : un texte tel quel, une phrase à traduire d'abord, ou un code de pays
/// ou de langue que l'écran nomme dans sa langue (`Intl.DisplayNames`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
#[ts(export, rename = "RecoPhraseValue")]
pub enum PhraseValue {
    Text(String),
    Phrase(Box<Phrase>),
    Region(String),
    Language(String),
}

impl Phrase {
    pub fn key(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            params: Vec::new(),
            fallback: None,
        }
    }

    pub fn with(mut self, name: &str, value: PhraseValue) -> Self {
        self.params.push(PhraseParam {
            name: name.to_owned(),
            value,
        });
        self
    }

    pub fn text(self, name: &str, text: impl Into<String>) -> Self {
        self.with(name, PhraseValue::Text(text.into()))
    }
}

fn str_at<'a>(value: &'a Value, pointer: &str) -> Option<&'a str> {
    value
        .pointer(pointer)
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
}

/// « A », « A et B », « A, B et C » — trois titres au plus.
fn list(items: &[&str]) -> PhraseValue {
    match items {
        [] => PhraseValue::Text(String::new()),
        [one] => PhraseValue::Text((*one).to_owned()),
        [a, b] => PhraseValue::Phrase(Box::new(Phrase::key("whyList2").text("a", *a).text("b", *b))),
        [a, b, c, ..] => PhraseValue::Phrase(Box::new(
            Phrase::key("whyList3").text("a", *a).text("b", *b).text("c", *c),
        )),
    }
}

/// `toFixed(1)`.
fn rating(why: &Value) -> String {
    format!("{:.1}", why.get("rating").and_then(Value::as_f64).unwrap_or(0.0))
}

/// `recoWhyText` : une raison → une phrase (ou le titre d'une RANGÉE), `None` quand elle ne dit rien.
pub fn why_phrase(why: &Value, row: bool) -> Option<Phrase> {
    let via = str_at(why, "/via/title");
    let with_via = |phrase: Phrase| match via {
        Some(via) => Phrase::key("whyWithVia")
            .with("text", PhraseValue::Phrase(Box::new(phrase)))
            .text("via", via),
        None => phrase,
    };
    let pick = |row_key: &str, key: &str| if row { row_key.to_owned() } else { key.to_owned() };
    Some(match why.get("kind")?.as_str()? {
        "similarTo" => {
            let titles: Vec<&str> = why
                .get("titles")?
                .as_array()?
                .iter()
                .filter_map(|title| str_at(title, "/title"))
                .take(3)
                .collect();
            if titles.is_empty() {
                return None;
            }
            let key = match why.get("signal").and_then(Value::as_str) {
                Some("loved") => "whySimilarLoved",
                Some("watched") => "whySimilarWatched",
                _ => "whySimilar",
            };
            Phrase::key(key).with("titles", list(&titles))
        }
        "person" => {
            let name = str_at(why, "/person/name")?;
            let role = why.get("role")?.as_str()?;
            match via {
                // « Du réalisateur de Prisoners » : le titre aimé dit mieux qu'un nom.
                Some(via) if role != "actor" => Phrase::key(format!("whyPersonVia_{role}"))
                    .text("via", via)
                    .text("name", name),
                _ => Phrase::key(format!("{}_{role}", pick("whyRowPerson", "whyPerson"))).text("name", name),
            }
        }
        "theme" => match str_at(why, "/theme/tag") {
            Some(tag) => with_via(Phrase::key(format!("whyThemeTag_{tag}"))),
            None => with_via(Phrase::key("whyTheme").text("name", str_at(why, "/theme/label")?)),
        },
        "company" => {
            let name = str_at(why, "/company/name")?;
            let key = if str_at(why, "/company/kind") == Some("network") {
                "whyNetwork"
            } else {
                "whyStudio"
            };
            with_via(Phrase::key(if row { format!("{key}Row") } else { key.to_owned() }).text("name", name))
        }
        "collection" => Phrase::key("whyCollection").text("name", str_at(why, "/collection/name")?),
        "origin" => with_via(match str_at(why, "/country") {
            Some(country) => Phrase::key(pick("whyOriginCountryRow", "whyOriginCountry"))
                .with("country", PhraseValue::Region(country.to_owned())),
            None => Phrase::key("whyOriginLanguage")
                .with("language", PhraseValue::Language(str_at(why, "/language")?.to_owned())),
        }),
        "genre" => {
            let id = why.pointer("/genre/id").and_then(Value::as_i64)?;
            let mut name = Phrase::key(format!("genreLabel_{id}"));
            name.fallback = str_at(why, "/genre/name").map(str::to_owned);
            if row {
                name
            } else {
                Phrase::key("reasonGenre").with("name", PhraseValue::Phrase(Box::new(name)))
            }
        }
        "hiddenGem" if row => Phrase::key("whyRowHiddenGem"),
        "hiddenGem" => Phrase::key("whyHiddenGem").text("rating", rating(why)),
        "acclaimed" if row => Phrase::key("whyRowAcclaimed"),
        "acclaimed" => Phrase::key("whyAcclaimed").text("rating", rating(why)),
        "recent" if row => Phrase::key("whyRowRecent"),
        "recent" => Phrase::key("whyRecent").text("year", why.get("year")?.as_i64()?.to_string()),
        "kindredViewers" => Phrase::key(pick("whyRowKindred", "whyKindred")),
        "exploration" => Phrase::key(pick("rowExploration", "whyExploration")),
        _ => return None,
    })
}

/// `sameRecoWhy` : deux raisons disent-elles la même chose (même graine, même personne…) ?
pub fn same_why(a: &Value, b: &Value) -> bool {
    let kind = a.get("kind");
    if kind != b.get("kind") {
        return false;
    }
    let pointer = match kind.and_then(Value::as_str) {
        Some("similarTo") => "/titles/0/key",
        Some("person") => "/person/id",
        Some("theme") => "/theme/key",
        Some("company") => "/company/id",
        Some("collection") => "/collection/id",
        Some("genre") => "/genre/id",
        Some("origin") => return a.get("language") == b.get("language") && a.get("country") == b.get("country"),
        _ => return true,
    };
    a.pointer(pointer) == b.pointer(pointer)
}

/// LA raison STRUCTURÉE d'un titre (`recoItemReasonText`, sa première moitié) : la première qui se
/// dit, en sautant celle qui répète le thème de la rangée ; `None` : l'écran retombe sur les raisons
/// historiques (`reco_reason`).
pub fn item_why_phrase(item: &Value, row_why: Option<&Value>) -> Option<Phrase> {
    item.get("why")?.as_array()?.iter().find_map(|why| {
        if row_why.is_some_and(|row_why| same_why(why, row_why)) {
            return None;
        }
        why_phrase(why, false)
    })
}

/// Le titre d'une rangée à THÈME (`recoRowTitleText`, sa première moitié) ; `None` : la table des clés.
pub fn row_heading(row: &Value) -> Option<Phrase> {
    why_phrase(row.get("why")?, true)
}
