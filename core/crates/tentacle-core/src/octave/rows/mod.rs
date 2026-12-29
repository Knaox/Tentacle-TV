//! DES RANGÉES PRÊTES À DESSINER — toute liste de musique qu'une page demande (`octave.musicRows`, `octave.extensionRows`)
//! a la forme du contrat (`MusicAlbumPage`, `MusicPlaylistDetail`, `ExternalMusicSearchPage`…), et porte en plus, décidé ici :
//!
//! - sur un TITRE, `playability` : `null`, il se lit ; sinon son état, sa raison et s'il est grisé (`dress`) ;
//! - sur un titre, un album, un artiste, une playlist, `artwork` : sa pochette, prête (`cover`) ; `covers` pour la jaquette
//!   d'une playlist (une image, ou les quatre de sa mosaïque) ;
//! - sur ce qui vient d'AILLEURS et que la bibliothèque a (`owned`) : dans une page, le titre et l'album de la bibliothèque
//!   prennent la place (`ownership` : « full » ou « partial » sur une carte d'album) ; dans une recherche, qui ne doit pas
//!   bouger sous les yeux, ils sont dits à côté (`owned`).
//!
//! Ces champs sont à l'écran, pas au titre : un titre qui revient au moteur (la file, une copie à garder) les perd
//! (`DRESSED`, `track.rs`).
//!
//! Toujours le serveur : hors ligne, un refus (`unreachable`) — la page montre ce qu'elle a déjà, ou la copie gardée.

pub mod cover;
mod dress;
mod memory;
mod owned;
#[cfg(test)]
pub(in crate::octave) mod tests;
pub mod waiting;

use serde_json::Value;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::octave::door::ExtensionCall;
use crate::octave::entity::last_home;
use crate::octave::extension::{MusicProvider, moods, provider::read_extension};
use crate::octave::net::{self, MusicCall};

pub(crate) use dress::DRESSED;

/// La bibliothèque, ou ce que le compte attend, a changé : ce qui est montré d'ailleurs se reconnaît de nouveau.
pub(crate) fn library_moved(context: &CoreContext) {
    memory::library_moved(context);
    waiting::forget(context);
    last_home::forget(context);
}

/// L'état de la bibliothèque : il change quand elle change.
pub(crate) fn library_mark(context: &CoreContext) -> u64 {
    memory::library_mark(context)
}

/// Habille ce qui ne vient pas d'une liste du serveur (ce que l'appareil a noté) : lisible ou non, sa pochette.
pub(crate) fn dressed(context: &CoreContext, lists: &mut Value) {
    dress::dress(context, lists);
}

/// Une rangée sans ce qui n'était qu'à l'écran : ce qui part au serveur, ou se garde.
pub(crate) fn undressed(item: &Value) -> Value {
    let mut item = item.clone();
    if let Some(fields) = item.as_object_mut() {
        fields.retain(|name, _| !DRESSED.contains(&name.as_str()) && name != LIBRARY_ALBUM);
    }
    item
}

/// Une autre séance.
pub(crate) fn forget(context: &CoreContext) {
    memory::forget(context);
    waiting::forget(context);
    last_home::forget(context);
}

/// Ce qu'un album d'ailleurs dit de plus que ses rangées.
const LIBRARY_ALBUM: &str = "libraryAlbumId";

const OFFLINE: Refusal = Refusal("unreachable");
const NOT_A_LIST: Refusal = Refusal("octave_invalid_input");

/// Les appels qui rendent des rangées ; les autres se demandent par `octave.music`.
fn lists(call: &MusicCall) -> bool {
    use MusicCall::*;
    match call {
        Home
        | Search { .. }
        | Albums { .. }
        | Album { .. }
        | Artists { .. }
        | Artist { .. }
        | Liked { .. }
        | Playlists
        | Playlist { .. }
        | Shelves
        | ByMbid { .. } => true,
        Enrich { op, .. } => op == "get",
        _ => false,
    }
}

/// Une liste de la bibliothèque, ses rangées prêtes.
pub async fn music_rows(context: &CoreContext, call: MusicCall) -> Result<Value, Refusal> {
    if !lists(&call) {
        return Err(NOT_A_LIST);
    }
    if crate::connectivity::offline_now(context) {
        return Err(OFFLINE);
    }
    let home = matches!(call, MusicCall::Home);
    let mut answer = net::run(context, call).await?;
    dress::dress(context, &mut answer);
    if home {
        last_home::remember(context, &answer);
    }
    Ok(answer)
}

/// Une liste de l'extension de musique, ses rangées prêtes, ce que la bibliothèque a déjà reconnu. `null` : elle n'en sert
/// pas. Un refus : on ne sait pas (la liste des extensions, ou elle, n'a pas répondu).
pub async fn extension_rows(context: &CoreContext, call: ExtensionCall) -> Result<Value, Refusal> {
    if crate::connectivity::offline_now(context) {
        return Err(OFFLINE);
    }
    let provider = read_extension(context).await?;
    let mut answer = raw(context, provider.as_ref(), &call).await?;
    match &call {
        ExtensionCall::Album { .. } => owned::in_album(context, &mut answer).await,
        ExtensionCall::Artist { .. } => owned::in_artist(context, &mut answer).await,
        ExtensionCall::Playlist { .. } | ExtensionCall::Mood { .. } => owned::in_tracks(context, &mut answer).await,
        ExtensionCall::Search { .. } => owned::beside_search(context, &mut answer).await,
        ExtensionCall::Pending => waiting::remember(context, &answer),
        _ => {}
    }
    dress::dress(context, &mut answer);
    Ok(answer)
}

/// La réponse de l'extension : celle d'il y a un instant si seule la BIBLIOTHÈQUE a bougé depuis (rien à lui redemander).
async fn raw(context: &CoreContext, provider: Option<&MusicProvider>, call: &ExtensionCall) -> Result<Value, Refusal> {
    let kept = matches!(
        call,
        ExtensionCall::Album { .. }
            | ExtensionCall::Artist { .. }
            | ExtensionCall::Playlist { .. }
            | ExtensionCall::Mood { .. }
            | ExtensionCall::Search { .. }
    );
    if !kept
        && !matches!(
            call,
            ExtensionCall::Pending | ExtensionCall::Moods { .. } | ExtensionCall::Radio { .. }
        )
    {
        return Err(NOT_A_LIST);
    }
    let name = provider.filter(|_| kept).map(|provider| {
        format!(
            "{}|{}",
            provider.plugin_id,
            serde_json::to_string(call).unwrap_or_default()
        )
    });
    if let Some(known) = name.as_deref().and_then(|name| memory::again(context, name)) {
        return Ok(known);
    }
    let answer = match (call, provider) {
        // Une ambiance indisponible un moment n'est pas une ambiance introuvable.
        (ExtensionCall::Mood { id, lang }, Some(provider)) => moods::read_mix(context, provider, id, lang).await?,
        _ => crate::octave::door::extension_answer(context, call.clone()).await?,
    };
    if let Some(name) = name.filter(|_| !answer.is_null()) {
        memory::keep(context, name, &answer);
    }
    Ok(answer)
}
