//! LA PAGE D'UN ALBUM, D'UN ARTISTE, D'UN MIX, D'UNE PLAYLIST OU D'UNE AMBIANCE D'AILLEURS — `octave.entityView` : une
//! demande, une vue composée. L'écran n'y range ni n'y compte plus rien : les titres disque par disque, la durée, la date
//! en toutes lettres, les notes, ce que la bibliothèque a déjà, les parutions par type, les dix titres phares.
//!
//! - `album.rs` : ce qui se tire d'un album (`albumModel.ts`, `albumNotes.ts`) ;
//! - `compose.rs` : la vue, PURE, tirée de la réponse du contrat ;
//! - `mix.rs` : ce qu'un mix dit de lui ;
//! - `last_home.rs` : le dernier accueil lu, où vivent les mix ;
//! - `visits.rs` : les pages consultées, notées sur l'appareil ;
//! - `warm.rs` : les albums d'ailleurs vus défiler, préparés d'avance.
//!
//! Les rangées viennent de `rows` : le serveur, ou hors ligne la dernière fois qu'elles ont été vues.

mod album;
mod compose;
pub(crate) mod last_home;
mod mix;
#[cfg(test)]
mod tests;
pub(crate) mod visits;
mod warm;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::octave::door::ExtensionCall;
use crate::octave::extension::provider::read_extension;
use crate::octave::js;
use crate::octave::keys::{ExternalRef, ParsedTrackKey, parse_track_key};
use crate::octave::net::MusicCall;
use crate::octave::rows;

pub use album::NotePart;
pub(in crate::octave) use compose::length_of;
pub(crate) use compose::target_of;
pub use compose::{DiscStart, EntityLength, EntityView, ReleaseShelf};
pub use mix::EntityMix;
pub use visits::visited;
pub use warm::albums_shown;

/// Ce qu'une page montre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveEntityKind")]
pub enum EntityKind {
    Album,
    Artist,
    /// La playlist d'une extension (celles de la bibliothèque se lisent, se trient et se modifient ailleurs).
    Playlist,
    Mood,
    /// Un mix de l'accueil.
    HomeMix,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveEntityAsk")]
pub struct EntityAsk {
    pub kind: EntityKind,
    /// Ce que porte l'adresse : un identifiant de la bibliothèque, ou `ext:<extension>:<id>`.
    pub id: String,
    /// La langue de l'interface (une date, l'ambiance).
    #[serde(default)]
    pub lang: String,
}

/// `ext:<extension>:<id>` : hors bibliothèque.
fn outside(id: &str) -> Option<ExternalRef> {
    match parse_track_key(id)? {
        ParsedTrackKey::External { r#ref } => Some(r#ref),
        ParsedTrackKey::Library { .. } => None,
    }
}

/// La réponse du contrat ; `null` : personne ne la sert.
async fn item_of(context: &CoreContext, ask: &EntityAsk) -> Result<Value, Refusal> {
    let external = match outside(&ask.id) {
        Some(external) => external,
        None => {
            let id = ask.id.clone();
            return match ask.kind {
                // Une clé d'extension mal formée n'est pas un identifiant de la bibliothèque.
                EntityKind::Album | EntityKind::Artist | EntityKind::Playlist if id.starts_with("ext:") => {
                    Ok(Value::Null)
                }
                EntityKind::Album => rows::music_rows(context, MusicCall::Album { id }).await,
                EntityKind::Artist => rows::music_rows(context, MusicCall::Artist { id }).await,
                EntityKind::Playlist => Ok(Value::Null),
                EntityKind::Mood => {
                    let lang = js::utf16_prefix(&ask.lang, 2).to_owned();
                    rows::extension_rows(context, ExtensionCall::Mood { id, lang }).await
                }
                EntityKind::HomeMix => last_home::mix(context, &id).await,
            };
        }
    };
    let ExternalRef { plugin_id, id } = external;
    // Servie par l'extension qui l'a donnée, et par elle seule : une autre ne saurait pas de quoi on parle.
    // Sans réseau on ne sait pas laquelle est là : la page déjà vue s'ouvre quand même (`rows`).
    if let Ok(provider) = read_extension(context).await
        && !provider.is_some_and(|provider| provider.owns(Some(&plugin_id)))
    {
        return Ok(Value::Null);
    }
    let call = match ask.kind {
        EntityKind::Album => ExtensionCall::Album { id },
        EntityKind::Artist => ExtensionCall::Artist { id },
        EntityKind::Playlist => ExtensionCall::Playlist { id },
        EntityKind::Mood | EntityKind::HomeMix => return Ok(Value::Null),
    };
    let item = rows::extension_rows(context, call).await?;
    if ask.kind == EntityKind::Album && !item.is_null() {
        warm::answered(context, &ask.id);
    }
    Ok(item)
}

/// La page ; `null` : introuvable.
pub async fn entity_view(context: &CoreContext, ask: EntityAsk) -> Result<Option<Box<EntityView>>, Refusal> {
    let item = item_of(context, &ask).await?;
    Ok(item.is_object().then(|| Box::new(compose::compose(&ask, item))))
}
