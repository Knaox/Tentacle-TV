//! La FORME d'un document de préférences : ce que le client LIT est ce que la
//! route du serveur rend, que le document vive chez lui ou chez Jellyfin.
//!
//! Avec un serveur, rien ne change : sa réponse passe telle quelle (c'est lui
//! qui valide et qui garde). En direct, le cœur fait ce que la route fait :
//! valider le corps d'une écriture, ranger le document, et rendre la réponse
//! dans la forme du serveur.
//!
//! Formes posées ici : « Vous regardez encore ? » (dont la RÈGLE est à la
//! lecture, `playback::still_watching` — ici seulement la validation du corps
//! de la route), la langue de l'interface, et l'enveloppe des réglages de
//! lecture (`{ stored, settings }`).
//! Un autre domaine pose la sienne avec `PrefShape` (l'accueil, la lecture, la
//! reco : leurs règles de validation sont les leurs).

use serde_json::{Value, json};

use super::prefs::{ACCOUNT_PREF_DOCUMENTS, Keeper, PrefDocument, keeper, read_pref_document, write_pref_document};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::home::prefs::{HomeLayoutInput, layout_from_document};
use crate::playback::still_watching::{StillWatchingSettingsResponse, normalize_still_watching_settings};
use crate::session::SessionMode;

/// Le corps d'une écriture n'a pas la forme que la route du serveur exige.
pub const REFUSAL_PREF_INVALID: &str = "accounts_pref_invalid";

/// Un document et sa forme en direct.
#[derive(Clone, Copy)]
pub struct PrefShape {
    pub document: PrefDocument,
    /// Ce que le client lit d'après le document rangé (rien : jamais écrit) —
    /// la forme de la réponse du `GET` du serveur.
    pub direct_read: fn(Option<&Value>) -> Value,
    /// Le corps d'un `PUT`, validé comme la route du serveur : le document à
    /// ranger, ou rien s'il est refusé.
    pub direct_write: fn(&Value) -> Option<Value>,
}

/// Lit un document dans la forme du serveur, dans les deux modes.
pub async fn read_shaped_pref(context: &CoreContext, shape: &PrefShape) -> Result<Value, Refusal> {
    let stored = read_pref_document(context, &shape.document).await?;
    Ok(match keeper(context)? {
        Keeper::Account => (shape.direct_read)(stored.as_ref()),
        Keeper::Server => stored.unwrap_or(Value::Null),
    })
}

/// Écrit un document ; rend la réponse dans la forme du serveur.
pub async fn write_shaped_pref(context: &CoreContext, shape: &PrefShape, body: &Value) -> Result<Value, Refusal> {
    if keeper(context)? == Keeper::Server {
        return write_pref_document(context, &shape.document, body).await;
    }
    let document = (shape.direct_write)(body).ok_or(Refusal(REFUSAL_PREF_INVALID))?;
    write_pref_document(context, &shape.document, &document).await?;
    Ok((shape.direct_read)(Some(&document)))
}

// ── « Vous regardez encore ? » — la règle est à la lecture (axe 3) ─────────

/// La réponse de `GET /api/preferences/still-watching`, d'après le document rangé.
fn still_watching_read(stored: Option<&Value>) -> Value {
    let response = StillWatchingSettingsResponse {
        stored: stored.is_some(),
        settings: normalize_still_watching_settings(stored.unwrap_or(&Value::Null)),
    };
    serde_json::to_value(response).unwrap_or(Value::Null)
}

/// Un entier strictement positif (`z.number().int().positive()`).
fn positive_int(value: Option<&Value>) -> bool {
    value
        .and_then(Value::as_f64)
        .is_some_and(|number| number.fract() == 0.0 && number > 0.0)
}

/// Le corps de la route : `enabled` booléen, deux durées entières positives.
fn still_watching_write(body: &Value) -> Option<Value> {
    let valid = body.get("enabled").is_some_and(Value::is_boolean)
        && positive_int(body.get("afterMs"))
        && positive_int(body.get("countdownMs"));
    valid
        .then(|| serde_json::to_value(normalize_still_watching_settings(body)).ok())
        .flatten()
}

pub const STILL_WATCHING: PrefShape = PrefShape {
    document: ACCOUNT_PREF_DOCUMENTS[3],
    direct_read: still_watching_read,
    direct_write: still_watching_write,
};

// ── La langue de l'interface (`GET|PUT /api/preferences/language`) ─────────

fn language_read(stored: Option<&Value>) -> Value {
    json!({ "language": stored.and_then(Value::as_str) })
}

/// `{ language }` : un texte de cinq caractères au plus (`z.string().max(5)`).
fn language_write(body: &Value) -> Option<Value> {
    let language = body.get("language")?.as_str()?;
    (language.encode_utf16().count() <= 5).then(|| Value::String(language.to_owned()))
}

pub const LANGUAGE: PrefShape = PrefShape {
    document: ACCOUNT_PREF_DOCUMENTS[5],
    direct_read: language_read,
    direct_write: language_write,
};

// ── Les réglages de lecture (`GET|PUT /api/preferences/playback`) ──────────

/// `{ stored, settings }`, comme la route : le magasin des réglages de lecture
/// (`playbackSettingsStore`) amorce le compte depuis l'appareil quand rien
/// n'est gardé (`stored: false`). La RÈGLE des réglages est à la lecture.
fn playback_read(stored: Option<&Value>) -> Value {
    match stored {
        Some(settings) => json!({ "stored": true, "settings": settings }),
        None => json!({ "stored": false }),
    }
}

/// Un objet de réglages ; leur validation champ par champ est à la lecture.
fn playback_write(body: &Value) -> Option<Value> {
    body.is_object().then(|| body.clone())
}

pub const PLAYBACK: PrefShape = PrefShape {
    document: ACCOUNT_PREF_DOCUMENTS[4],
    direct_read: playback_read,
    direct_write: playback_write,
};

// ── La mise en page de l'accueil (`GET|PUT /api/preferences/home-layout`) ──

/// `{ stored, layout, catalog }`, comme la route : sans elle, les réglages n'avaient en direct que les bibliothèques
/// (ni « Ma liste » ni « Prochains épisodes »), et l'ordre qu'on y donnait s'écrivait seul, illisible pour l'accueil.
fn home_layout_read(stored: Option<&Value>) -> Value {
    let layout = layout_from_document(stored.cloned(), SessionMode::Direct);
    json!({
        "stored": layout.stored,
        "layout": {
            "heroMode": layout.hero_mode,
            "heroFixedItemId": layout.hero_fixed_item_id,
            "rows": layout.rows,
            "cardDensity": layout.card_density,
        },
        "catalog": layout.catalog,
    })
}

/// La mise en page entière, et elle seule (`layoutSchema`).
fn home_layout_write(body: &Value) -> Option<Value> {
    let layout: HomeLayoutInput = serde_json::from_value(body.clone()).ok()?;
    serde_json::to_value(layout).ok()
}

pub const HOME_LAYOUT: PrefShape = PrefShape {
    document: ACCOUNT_PREF_DOCUMENTS[1],
    direct_read: home_layout_read,
    direct_write: home_layout_write,
};

/// La forme d'un document connu d'office, s'il en a une ici.
pub fn account_pref_shape(name: &str) -> Option<&'static PrefShape> {
    [&STILL_WATCHING, &LANGUAGE, &PLAYBACK, &HOME_LAYOUT]
        .into_iter()
        .find(|shape| shape.document.name == name)
}
