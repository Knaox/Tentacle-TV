//! L'ÉTAT d'un titre hors bibliothèque, lu sans rien croire : sa pastille, le
//! geste que l'extension offre, sa page, son résumé — et la réponse au geste
//! « demander ». Pendant de `readTitleState`, `readTitleStates` et
//! `readTitleRequestOutcome` (`pluginTitles.ts`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::text::{ExtBadge, bounded_text, field, object_like, read_badge, safe_href};

/// Un résumé reste un résumé.
const OVERVIEW_MAX: usize = 700;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtTitleRequestMode")]
pub enum TitleRequestMode {
    /// Sur place : un film qu'on demande d'un geste.
    Direct,
    /// La page de l'extension, à `href`, pour un choix.
    Open,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtTitleRequestOffer")]
pub struct TitleRequestOffer {
    pub mode: TitleRequestMode,
    /// Les mots de l'extension (« Demander », « Choisir les saisons »).
    pub label: String,
    pub href: Option<String>,
}

/// La page du titre chez l'extension — une de SES pages, jamais un autre site.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtTitlePageLink")]
pub struct TitlePageLink {
    pub label: String,
    pub href: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtTitleState")]
pub struct TitleState {
    pub badge: Option<ExtBadge>,
    pub request: Option<TitleRequestOffer>,
    /// Venue après : absente d'une extension qui ne la déclare pas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub page: Option<TitlePageLink>,
    /// Son résumé (venu après).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub overview: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "lowercase")]
#[ts(export, rename = "ExtTitleRequestOutcome")]
pub enum TitleRequestOutcome {
    Done {
        ok: bool,
        message: Option<String>,
        state: Option<TitleState>,
    },
    Open {
        href: String,
    },
}

fn read_offer(parent: &Value) -> Option<TitleRequestOffer> {
    let offer = object_like(field(parent, "request"))?;
    let mode = match field(offer, "mode")?.as_str()? {
        "direct" => TitleRequestMode::Direct,
        "open" => TitleRequestMode::Open,
        _ => return None,
    };
    let label = bounded_text(field(offer, "label"), 60)?;
    let href = safe_href(field(offer, "href"));
    // Une offre sans lien quand il en faut un n'en est pas une.
    (mode == TitleRequestMode::Direct || href.is_some()).then_some(TitleRequestOffer { mode, label, href })
}

fn read_page(parent: &Value) -> Option<TitlePageLink> {
    let page = object_like(field(parent, "page"))?;
    Some(TitlePageLink {
        label: bounded_text(field(page, "label"), 60)?,
        href: safe_href(field(page, "href"))?,
    })
}

/// Un état, validé champ par champ.
pub fn read_title_state(raw: Option<&Value>) -> Option<TitleState> {
    let raw = object_like(raw)?;
    Some(TitleState {
        badge: read_badge(raw),
        request: read_offer(raw),
        page: read_page(raw),
        overview: bounded_text(field(raw, "overview"), OVERVIEW_MAX),
    })
}

/// La réponse à une question sur des titres : seules les clés demandées comptent.
pub fn read_title_states(raw: Option<&Value>, keys: &[String]) -> BTreeMap<String, TitleState> {
    let mut out = BTreeMap::new();
    let Some(items) = object_like(raw)
        .and_then(|raw| field(raw, "items"))
        .filter(|items| items.is_object())
    else {
        return out;
    };
    for key in keys {
        if let Some(state) = read_title_state(field(items, key)) {
            out.insert(key.clone(), state);
        }
    }
    out
}

/// La réponse au geste « demander ». Illisible : rien, l'appelant le dit comme un échec.
pub fn read_title_request_outcome(raw: Option<&Value>) -> Option<TitleRequestOutcome> {
    let raw = object_like(raw)?;
    if let Some(href) = safe_href(field(raw, "href")) {
        return Some(TitleRequestOutcome::Open { href });
    }
    let ok = field(raw, "ok")?.as_bool()?;
    Some(TitleRequestOutcome::Done {
        ok,
        message: bounded_text(field(raw, "message"), 200),
        state: read_title_state(field(raw, "state")),
    })
}
