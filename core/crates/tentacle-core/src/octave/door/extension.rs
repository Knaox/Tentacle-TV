//! L'extension de musique, par la porte (`octave.extension`) : qui elle est,
//! ses gestes, sa liste d'attente, ses vues, sa radio, sa recherche, ses
//! suggestions, ses ambiances — et les évènements
//! `music:*` du canal des comptes (`octave.musicEvent`). Sans extension de
//! musique, chaque appel répond « rien », jamais une erreur.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::octave::extension::manifest::music_section_label;
use crate::octave::extension::provider::read_extension;
use crate::octave::extension::{browse, gestures, moods, music_extension, requests};
use crate::octave::player::resolution::apply_resolution;
use crate::octave::player::shell::act;
use crate::octave::state::OctaveState;

/// Un appel à l'extension de musique de la session.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "call", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveExtensionCall")]
pub enum ExtensionCall {
    /// L'extension qui sert la musique hors bibliothèque (`{ pluginId, name, music }`), ou `null`.
    Provider,
    /// Le nom de sa section de recherche dans la langue de l'interface, sinon `fallback`.
    SectionLabel {
        lang: String,
        fallback: String,
    },
    /// Le cœur d'un titre hors bibliothèque → `ExternalActionOutcome`.
    Like {
        external_id: String,
        liked: bool,
    },
    /// L'ajout à une playlist → `ExternalActionOutcome`. `duplicate` : un doublon CONFIRMÉ.
    PlaylistAdd {
        external_id: String,
        playlist_id: String,
        #[ts(type = "number")]
        position: Value,
        #[serde(default)]
        duplicate: bool,
    },
    /// Les entrées en attente du compte → `PendingMusicResponse`.
    Pending,
    /// Retire une entrée en attente → `true`, ou `false` si elle est refusée ou introuvable.
    RemovePending {
        operation_id: String,
    },
    /// Les vues hors bibliothèque ; `null` si l'extension n'en sert pas.
    Album {
        id: String,
    },
    Artist {
        id: String,
    },
    Playlist {
        id: String,
    },
    /// Une page de la radio d'un titre → `ExternalMusicRadio`, ou `null`.
    Radio {
        external_id: String,
        #[serde(default)]
        cursor: Option<String>,
    },
    /// Un conseil d'anticipation (« results », « hover », « press », « next », « albums ») : silencieux.
    Prefetch {
        ids: Vec<String>,
        intent: String,
    },
    /// UNE page de sa recherche hors bibliothèque (`ExternalMusicSearchPage`) : la première, puis celles de son
    /// `cursor` tant qu'elle n'est pas `complete`. `kind` : une liste seule (« tracks », « albums »…), si elle la
    /// déclare. `null` : rien à demander (frappe trop courte, liste qu'elle ne rend pas seule).
    Search {
        q: String,
        #[serde(default = "default_search_limit")]
        limit: u32,
        #[serde(default)]
        cursor: Option<String>,
        #[serde(default)]
        kind: Option<String>,
    },
    /// Les pages d'une recherche mises bout à bout (règle pure : la bibliothèque gagne) → `MergedMusicResults`.
    SearchMerge {
        #[ts(type = "Array<unknown>")]
        pages: Vec<Value>,
        /// Les MBID d'enregistrement (de parution) que la bibliothèque a pour cette recherche.
        #[serde(default)]
        library_recordings: Vec<String>,
        #[serde(default)]
        library_releases: Vec<String>,
    },
    /// Ses suggestions pendant la frappe (`music.suggest`) → `MusicSuggestion[]`.
    Suggest {
        q: String,
        #[serde(default = "default_suggest_limit")]
        limit: u32,
    },
    /// Ses ambiances, dans la langue de l'interface → `ExternalMusicMood[]`.
    Moods {
        #[serde(default)]
        lang: String,
    },
    /// La playlist d'une ambiance → `ExternalMusicMoodMix`, ou `null`.
    Mood {
        id: String,
        #[serde(default)]
        lang: String,
    },
    /// Les requêtes déléguées (`client_fetch`) : l'hôte les allume quand il sait les exécuter, et dit s'il
    /// lit un flux direct. Toute extension qui les déclare, pas seulement celle de la musique → `{ enabled }`.
    ClientFetch {
        enabled: bool,
        #[serde(default)]
        direct_streams: bool,
    },
}

fn default_search_limit() -> u32 {
    20
}

fn default_suggest_limit() -> u32 {
    8
}

/// Allume ou éteint l'agent ; un hôte web (sans requête vers un hôte tiers) reste éteint.
fn client_fetch(context: &CoreContext, enabled: bool, direct_streams: bool) -> Value {
    #[cfg(not(target_arch = "wasm32"))]
    {
        crate::octave::client_fetch::agent::configure(context, enabled, direct_streams);
        json!({ "enabled": enabled })
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (context, enabled, direct_streams);
        json!({ "enabled": false })
    }
}

pub(in crate::octave) async fn extension(context: &CoreContext, call: ExtensionCall) -> Result<Value, Refusal> {
    // « Qui est-elle ? » : une liste d'extensions qui n'a pas pu être lue n'est pas une absence.
    if matches!(call, ExtensionCall::Provider) {
        let provider = read_extension(context).await?;
        return Ok(provider.map_or(Value::Null, |provider| provider.to_json()));
    }
    if let ExtensionCall::ClientFetch {
        enabled,
        direct_streams,
    } = call
    {
        return Ok(client_fetch(context, enabled, direct_streams));
    }
    // Une règle pure : elle se demande avec ou sans extension.
    if let ExtensionCall::SearchMerge {
        pages,
        library_recordings,
        library_releases,
    } = &call
    {
        return Ok(browse::merge_pages(pages, library_recordings, library_releases));
    }
    let Some(provider) = music_extension(context).await else {
        // Aucune extension de musique : aucun résultat, aucun bouton, aucune erreur.
        return Ok(match call {
            ExtensionCall::Like { .. } | ExtensionCall::PlaylistAdd { .. } => {
                json!({ "ok": false, "reason": "unavailable", "message": null })
            }
            ExtensionCall::Pending => json!({ "items": [] }),
            ExtensionCall::Suggest { .. } | ExtensionCall::Moods { .. } => json!([]),
            ExtensionCall::RemovePending { .. } => json!(false),
            ExtensionCall::SectionLabel { fallback, .. } => json!(fallback),
            _ => Value::Null,
        });
    };
    Ok(match call {
        ExtensionCall::SectionLabel { lang, fallback } => json!(music_section_label(&provider, &lang, &fallback)),
        ExtensionCall::Like { external_id, liked } => {
            let body = json!({ "externalId": external_id, "liked": liked });
            gestures::action(context, &provider, "like", body).await
        }
        ExtensionCall::PlaylistAdd {
            external_id,
            playlist_id,
            position,
            duplicate,
        } => {
            let body = gestures::playlist_add_body(&external_id, &playlist_id, &position, duplicate);
            gestures::action(context, &provider, "playlistAdd", body).await
        }
        ExtensionCall::Pending => gestures::pending(context, &provider).await?,
        ExtensionCall::RemovePending { operation_id } => {
            json!(gestures::remove_pending(context, &provider, &operation_id).await)
        }
        ExtensionCall::Album { id } => gestures::view(context, &provider, "album", &id).await?,
        ExtensionCall::Artist { id } => gestures::view(context, &provider, "artist", &id).await?,
        ExtensionCall::Playlist { id } => gestures::view(context, &provider, "playlist", &id).await?,
        ExtensionCall::Radio { external_id, cursor } => {
            gestures::radio_page(context, &provider, &external_id, cursor.as_deref()).await
        }
        ExtensionCall::Prefetch { ids, intent } => {
            requests::prefetch(context, &provider, &ids, &intent).await;
            Value::Null
        }
        ExtensionCall::Search { q, limit, cursor, kind } => {
            browse::search_page(context, &provider, &q, limit, cursor.as_deref(), kind.as_deref())
                .await?
                .unwrap_or(Value::Null)
        }
        ExtensionCall::Suggest { q, limit } => browse::suggestions(context, &provider, &q, limit).await,
        ExtensionCall::Moods { lang } => moods::moods(context, &provider, &lang).await,
        ExtensionCall::Mood { id, lang } => moods::mood(context, &provider, &id, &lang).await,
        // Servis plus haut, avant toute extension de musique.
        ExtensionCall::Provider | ExtensionCall::ClientFetch { .. } | ExtensionCall::SearchMerge { .. } => Value::Null,
    })
}

/// Ce que le cœur a fait d'un évènement de musique.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveMusicEventTold")]
pub struct MusicEventTold {
    /// Le cœur avait quelque chose à en faire (les autres évènements ne regardent que l'interface).
    pub handled: bool,
}

/// Un évènement `music:*` : un titre résolu bascule dans la file et le moteur
/// (`music:resolved`), l'extension de musique se relit (`music:provider`).
pub fn music_event(context: &CoreContext, event: &Value) -> MusicEventTold {
    let handled = match event["type"].as_str() {
        Some("music:resolved") => {
            act(context, |octave, fx, _, _| apply_resolution(octave, fx, event));
            true
        }
        Some("music:provider") => {
            context.with_state(|octave: &mut OctaveState| octave.extension.forget_provider());
            true
        }
        _ => false,
    };
    MusicEventTold { handled }
}
