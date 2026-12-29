//! DES RANGÉES PRÊTES À DESSINER — toute liste de musique qu'une page demande (`octave.musicRows`, `octave.extensionRows`)
//! a la forme du contrat (`MusicAlbumPage`, `MusicPlaylistDetail`, `ExternalMusicSearchPage`…), et porte en plus, décidé ici :
//!
//! - sur un TITRE, `playability` : `null`, il se lit ; sinon son état, sa raison et s'il est grisé (`dress`) ;
//! - sur un album, un artiste, une playlist, `menu` : un appui maintenu a quelque chose à offrir (`gestures/shelf.rs`) ;
//! - sur un titre, un album, un artiste, une playlist, `artwork` : sa pochette, prête (`cover`) ; `covers` pour la jaquette
//!   d'une playlist (une image, ou les quatre de sa mosaïque) ;
//! - sur une playlist, ce que ce compte y peut, qui l'a, et son total, attentes comprises (`lists/people.rs`) ;
//! - sur ce qui vient d'AILLEURS et que la bibliothèque a (`owned`) : dans une page, le titre et l'album de la bibliothèque
//!   prennent la place (`ownership` : « full » ou « partial » sur une carte d'album) ; dans une recherche, qui ne doit pas
//!   bouger sous les yeux, ils sont dits à côté (`owned`).
//!
//! Ces champs sont à l'écran, pas au titre : un titre qui revient au moteur (la file, une copie à garder) les perd
//! (`DRESSED`, `track.rs`).
//!
//! Ce que le serveur rend ici se garde, quelle que soit la vue qui l'a demandé. Hors ligne : la dernière réponse gardée sur l'appareil (`freshness::pages`), ses rangées rhabillées ; jamais vue, un refus
//! (`unreachable`).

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
use crate::freshness::pages;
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
    waiting::forget_all(context);
    last_home::forget(context);
    crate::octave::lists::page::forget(context);
    crate::octave::gestures::acquire::forget(context);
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

/// Un titre seul, prêt à dessiner : celui qu'un geste vient de poser dans une liste.
pub(in crate::octave) fn dressed_track(context: &CoreContext, track: &crate::octave::track::TrackRef) -> Value {
    let mut shown = Value::Object(track.0.clone());
    dress::dress(context, &mut shown);
    shown
}

/// Rhabille des rangées venues d'ailleurs que du réseau (une page reprise d'une app d'avant).
pub(crate) fn dress_again(context: &CoreContext, answer: &mut Value) {
    dress::dress(context, answer);
}

/// Sans réseau : ce que cette liste montrait la dernière fois.
fn last_seen(context: &CoreContext, of_type: &str, call: &impl serde::Serialize) -> Result<Value, Refusal> {
    let mut answer = pages::of_call(context, of_type, call).ok_or(OFFLINE)?;
    // Ce qui se lit a pu changer depuis, et une page reprise d'une app d'avant n'avait pas d'habits.
    dress_again(context, &mut answer);
    Ok(answer)
}

/// Le serveur ne répond plus, et rien ne l'a encore constaté (un lancement sans réseau) : la page déjà vue, plutôt qu'une panne.
fn unless_seen(
    context: &CoreContext,
    of_type: &str,
    call: &impl serde::Serialize,
    refusal: Refusal,
) -> Result<Value, Refusal> {
    match refusal.0 {
        "unreachable" | "timeout" | "transport" => last_seen(context, of_type, call).map_err(|_| refusal),
        _ => Err(refusal),
    }
}

/// Une liste de la bibliothèque, ses rangées prêtes.
pub async fn music_rows(context: &CoreContext, call: MusicCall) -> Result<Value, Refusal> {
    if !lists(&call) {
        return Err(NOT_A_LIST);
    }
    if crate::connectivity::offline_now(context) {
        return last_seen(context, "musicRows", &call);
    }
    let mut answer = match net::run(context, call.clone()).await {
        Ok(answer) => answer,
        Err(refusal) => return unless_seen(context, "musicRows", &call, refusal),
    };
    if matches!(call, MusicCall::Home | MusicCall::Playlists | MusicCall::Shelves) {
        waiting::known(context).await;
    }
    dress::dress(context, &mut answer);
    if matches!(call, MusicCall::Home) {
        last_home::remember(context, &answer);
    }
    pages::keep_call(context, "musicRows", &call, &answer);
    Ok(answer)
}

/// Une liste de l'extension de musique, ses rangées prêtes, ce que la bibliothèque a déjà reconnu. `null` : elle n'en sert
/// pas. Un refus : on ne sait pas (la liste des extensions, ou elle, n'a pas répondu).
pub async fn extension_rows(context: &CoreContext, call: ExtensionCall) -> Result<Value, Refusal> {
    let told = if crate::connectivity::offline_now(context) {
        Err(OFFLINE)
    } else {
        told_by_extension(context, &call).await
    };
    let mut answer = match told {
        Ok(answer) => answer,
        Err(refusal) => {
            let answer = unless_seen(context, "extensionRows", &call, refusal)?;
            if matches!(call, ExtensionCall::Pending) {
                waiting::remember(context, &answer);
            }
            return Ok(answer);
        }
    };
    match &call {
        ExtensionCall::Album { .. } => owned::in_album(context, &mut answer).await,
        ExtensionCall::Artist { .. } => owned::in_artist(context, &mut answer).await,
        ExtensionCall::Playlist { .. } | ExtensionCall::Mood { .. } => owned::in_tracks(context, &mut answer).await,
        ExtensionCall::Search { .. } => owned::beside_search(context, &mut answer).await,
        ExtensionCall::Pending => waiting::remember(context, &answer),
        _ => {}
    }
    dress::dress(context, &mut answer);
    pages::keep_call(context, "extensionRows", &call, &answer);
    Ok(answer)
}

async fn told_by_extension(context: &CoreContext, call: &ExtensionCall) -> Result<Value, Refusal> {
    let provider = read_extension(context).await?;
    raw(context, provider.as_ref(), call).await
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
