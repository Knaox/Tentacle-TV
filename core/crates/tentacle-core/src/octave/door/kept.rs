//! LA MUSIQUE GARDÉE DU TÉLÉPHONE, à la porte (`octave.kept`, `what` dit quoi). Les écrans apprennent ce qui change par trois
//! évènements : `octave.kept` (les titres), `octave.keptButton` (la collection ouverte), `octave.keptTransfers` (la file).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::offline_keep::{KeepCollection, OfflineKeepAsk, OfflineKeepTold, keep};
use super::offline_live;
use super::queue::QueueEnv;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::octave::offline::book::button::{KeptButton, KeptFollow};
use crate::octave::offline::book::device::KeptView;
use crate::octave::offline::book::marks::KeptNews;
use crate::octave::offline::book::search::KeptFound;
use crate::octave::offline::book::transfers::{KeptTransferGesture, KeptTransfers, aimed, unwatch, watch};
use crate::octave::offline::book::{self, KeptBook, device, search};
use crate::octave::offline::rules::{MusicOfflineSurface, can_keep_track};
use crate::octave::playability::playability_now;
use crate::octave::state::OctaveState;
use crate::octave::track::{Track, TrackRef};
use crate::offline::intents::engine::OfflineEngineIntent;
use crate::offline::intents::engine_handle;
use crate::offline::intents::music::OfflineMusicIntent;
use crate::offline::intents::music_handle;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "what", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, export_to = "octave/")]
pub enum KeptAsk {
    /// Tout ce qu'une rangée peut montrer ; ouvre le carnet, `octave.kept` dit la suite.
    Marks,
    /// Ce qui se propose à ce compte, sur cet appareil.
    Surface,
    /// « Sur cet appareil » ; `key` : une collection ouverte dessus.
    View {
        #[serde(default)]
        #[ts(optional)]
        key: Option<String>,
        lang: String,
    },
    /// Chercher sans réseau.
    Search {
        q: String,
    },
    /// Un titre : le garder, le retirer, ou rien à proposer.
    Track {
        #[ts(type = "Record<string, unknown>")]
        track: TrackRef,
    },
    /// La page d'une collection s'ouvre : où en est « Garder » ; `octave.keptButton` dit la suite, jusqu'à `unfollow`.
    Follow(KeptFollow),
    Unfollow {
        key: String,
    },
    /// Un écran montre la file des transferts ; `octave.keptTransfers` dit la suite, jusqu'à `unwatch`.
    Watch {
        lang: String,
    },
    Unwatch,
    /// « Garder hors ligne ». Sans collection, chaque titre est gardé pour lui-même. `missing` : seulement ceux qui manquent.
    Keep {
        #[ts(type = "Array<Record<string, unknown>>")]
        tracks: Vec<TrackRef>,
        #[serde(default)]
        #[ts(optional)]
        collection: Option<KeepCollection>,
        #[serde(default)]
        #[ts(optional, as = "Option<bool>")]
        missing: bool,
        free_bytes: i64,
    },
    /// « Retirer de cet appareil » : une collection (ce qu'elle seule retient), un titre, un transfert.
    Drop {
        #[serde(default)]
        #[ts(optional)]
        collection: Option<String>,
        #[serde(default)]
        #[ts(optional)]
        track: Option<String>,
        #[serde(default)]
        #[ts(optional)]
        file_id: Option<i64>,
    },
    /// Un geste sur la file ; `file_id` : une seule rangée. Rend combien de titres ont obéi.
    Transfer {
        gesture: KeptTransferGesture,
        #[serde(default)]
        #[ts(optional)]
        file_id: Option<i64>,
    },
}

/// La réponse a la forme de la question.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "what", content = "told", rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub enum KeptTold {
    Marks(KeptNews),
    Surface(MusicOfflineSurface),
    View(Box<KeptView>),
    Search(KeptFound),
    /// « keep », « remove » ou « none ».
    Track(#[serde(deserialize_with = "crate::wire::fixed")] crate::wire::FixedStr),
    Follow(KeptButton),
    Unfollow,
    Watch(Box<KeptTransfers>),
    Unwatch,
    Keep(OfflineKeepTold),
    Drop,
    Transfer(i64),
}

/// Le carnet lu, et au moins ce que l'appareil sait seul de la portée : une page n'attend pas le serveur pour se montrer.
async fn ready(context: &CoreContext) {
    book::ready(context).await;
    if !book::surface_known(context) {
        let here = offline_live::surface(context, false).await;
        if !book::surface_known(context) {
            book::take_surface(context, here);
        }
    }
}

/// Ce qui retient un titre gardé pour lui-même.
fn hold_key(key: &str) -> String {
    format!("track:{key}")
}

/// Un titre qu'on sait illisible n'est jamais tenté, ni compté parmi les refus.
fn silent(context: &CoreContext, track: &Track) -> bool {
    context.read_state(|octave: &OctaveState| playability_now(track, &octave.book).greyed)
}

async fn keep_all(
    context: &CoreContext,
    tracks: Vec<TrackRef>,
    collection: Option<KeepCollection>,
    missing: bool,
    free_bytes: i64,
) -> OfflineKeepTold {
    let surface = book::read(context, |book| book.surface.clone());
    let there = |track: &TrackRef| missing && book::read(context, |book| book.copy(track.key()).is_some());
    let collection = collection.or_else(|| {
        let track = tracks.first().filter(|_| tracks.len() == 1)?;
        Some(KeepCollection {
            key: hold_key(track.key()),
            kind: "track".to_owned(),
            title: track.text("title").unwrap_or_default().to_owned(),
            subtitle: None,
            track_keys: vec![track.key().to_owned()],
        })
    });
    let asked = tracks.iter().filter(|track| !silent(context, track) && !there(track));
    let told = keep(
        context,
        OfflineKeepAsk {
            tracks: asked.cloned().collect(),
            collection,
            free_bytes,
            surface: Some(surface),
            env: QueueEnv::default(),
        },
    )
    .await;
    book::settle(context).await;
    told
}

async fn drop_files(context: &CoreContext, file_ids: Vec<i64>, collection_key: Option<String>) -> Result<(), Refusal> {
    let intent = OfflineMusicIntent::MusicRemove {
        file_ids,
        collection_key,
    };
    let done = music_handle::handle(context, intent).await;
    book::settle(context).await;
    done.map(|_| ())
}

async fn transfer(context: &CoreContext, gesture: KeptTransferGesture, file_id: Option<i64>) -> i64 {
    let aimed = match file_id {
        Some(file_id) => vec![file_id],
        None => book::read(context, |book| aimed(book, gesture)),
    };
    let mut done = 0;
    for file_id in aimed {
        let intent = match gesture {
            KeptTransferGesture::Pause => OfflineEngineIntent::Pause { file_id },
            KeptTransferGesture::Resume | KeptTransferGesture::Retry => OfflineEngineIntent::Resume { file_id },
        };
        // Un fichier fini ou retiré entre-temps se plaint : le suivant n'en dépend pas.
        done += i64::from(engine_handle::handle(context, intent).await.is_ok());
    }
    book::settle(context).await;
    done
}

/// « Garder », « Retirer », ou rien : ce qui est là se retire toujours, même sans le droit d'en garder d'autres.
fn track_gesture(context: &CoreContext, track: &Track) -> crate::wire::FixedStr {
    let octave_book = context.read_state(|octave: &OctaveState| octave.book.clone());
    book::read(context, |book: &KeptBook| {
        if book.copy(track.key()).is_some_and(|copy| copy.status != "canceled") {
            "remove"
        } else if book.surface.visible && can_keep_track(track, &book.surface, &octave_book) {
            "keep"
        } else {
            "none"
        }
    })
}

pub async fn kept(context: &CoreContext, ask: KeptAsk) -> Result<KeptTold, Refusal> {
    Ok(match ask {
        KeptAsk::Marks => KeptTold::Marks(book::open(context).await),
        KeptAsk::Surface => {
            let surface = offline_live::surface(context, true).await;
            KeptTold::Surface(book::take_surface(context, surface))
        }
        KeptAsk::View { key, lang } => {
            ready(context).await;
            KeptTold::View(Box::new(device::view(context, key.as_deref(), &lang)))
        }
        KeptAsk::Search { q } => {
            ready(context).await;
            KeptTold::Search(search::search(context, &q))
        }
        KeptAsk::Track { track } => {
            ready(context).await;
            KeptTold::Track(track_gesture(context, &track))
        }
        KeptAsk::Follow(page) => {
            ready(context).await;
            KeptTold::Follow(context.with_state(|book: &mut KeptBook| book.follow(page)))
        }
        KeptAsk::Unfollow { key } => {
            context.with_state(|book: &mut KeptBook| book.unfollow(&key));
            KeptTold::Unfollow
        }
        KeptAsk::Watch { lang } => {
            ready(context).await;
            KeptTold::Watch(Box::new(watch(context, &lang)))
        }
        KeptAsk::Unwatch => {
            unwatch(context);
            KeptTold::Unwatch
        }
        KeptAsk::Keep {
            tracks,
            collection,
            missing,
            free_bytes,
        } => KeptTold::Keep(keep_all(context, tracks, collection, missing, free_bytes).await),
        KeptAsk::Drop {
            collection,
            track,
            file_id,
        } => {
            let own = |key: &String| book::read(context, |book| book.own_files(key));
            let mut files: Vec<i64> = collection.as_ref().map(own).unwrap_or_default();
            let copy = |key: &String| book::read(context, |book| book.copy(key).map(|copy| copy.file_id));
            files.extend(track.as_ref().and_then(copy));
            files.extend(file_id);
            let held = collection.or_else(|| track.map(|key| hold_key(&key)));
            drop_files(context, files, held).await?;
            KeptTold::Drop
        }
        KeptAsk::Transfer { gesture, file_id } => KeptTold::Transfer(transfer(context, gesture, file_id).await),
    })
}

/// Ce qui n'est pas gardé ne se lit pas sans réseau : la file à lancer n'a que les titres gardés, et part du titre touché, ou
/// du premier gardé qui le suit. En ligne, ou sans carnet ouvert (le bureau trie lui-même), la liste telle quelle.
pub(super) fn playable_from(context: &CoreContext, tracks: Vec<TrackRef>, index: i64) -> (Vec<TrackRef>, i64) {
    if !crate::connectivity::offline_now(context) {
        return (tracks, index);
    }
    book::read(context, |book| {
        if !book.is_open() {
            return (tracks.clone(), index);
        }
        let mut start = None;
        let mut kept: Vec<TrackRef> = Vec::new();
        for (at, track) in tracks.iter().enumerate() {
            if book.complete(track.key()) {
                if start.is_none() && at as i64 >= index {
                    start = Some(kept.len() as i64);
                }
                kept.push(track.clone());
            }
        }
        (kept, start.unwrap_or(0))
    })
}
