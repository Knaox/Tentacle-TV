//! Le LECTEUR des bandes-annonces EN LIGNE (M-11, vague 4M : « vraiment un vrai lecteur »). Le
//! bouton « Bande-annonce » d'une fiche du cœur ou d'une page d'extension ouvre la route
//! `/trailer` : toute la fenêtre, comme le lecteur, la vidéo jouée par le VRAI lecteur
//! (`video::Player`, sous la vue de GPUI) avec l'habillage du lecteur (`chrome/`) — barre de
//! progression qui se tire, ±10 s, son et sourdine, plein écran, raccourcis, fermeture. La vidéo
//! est RELAYÉE par le serveur (`trailerStream` du moteur) ; sans flux relayé, la scène le dit, avec
//! « Réessayer » et « Ouvrir sur YouTube ». Jamais un rapport de lecture (`stage.rs`). L'aperçu au
//! survol des cartes ne passe pas par ici (`preview/`).
//!
//! La fiche l'ouvre SANS dépendre de cette crate, par l'action nommée et ses données JSON :
//!
//! ```ignore
//! let data = serde_json::json!({ "item_id": id, "trailer_key": null, "lang": "fr" });
//! if let Ok(action) = cx.build_action("player::OpenTrailer", Some(data)) {
//!     cx.dispatch_action(action.as_ref());
//! }
//! ```
//!
//! Un titre ABSENT de la bibliothèque (une vue d'extension) : `{ "title": "movie:603", "lang": "fr" }`,
//! sans `item_id`.
//!
//! `trailer_key` : l'identifiant de la vidéo d'une entrée de `FicheTrailers.entries` (`ytId`,
//! `videoId`) ou l'adresse d'une vidéo de `remote` ; `null` : ce que lance le bouton
//! (`FicheTrailers.target`).

mod controls;
mod gestures;
mod keys;
mod render;
mod source;
mod stage;
mod waiting;

use gpui::{Action, App, AppContext, Global};
use serde::Deserialize;
use tentacle_client::{FicheTrailers, RelayedPlayback, TrailerEntry, TrailerPlayback, TrailerTarget};
use tentacle_gpui_kit::route::{self, Chrome};

/// L'adresse de la scène : seule dans la fenêtre, la coquille ne peint rien (`Chrome::Stage`).
const PATH: &str = "/trailer";

/// La bande-annonce demandée, en attente de sa scène.
struct Pending(OpenTrailer);

impl Global for Pending {}

/// Ouvrir la visionneuse des bandes-annonces d'un titre.
#[derive(Clone, PartialEq, Deserialize, schemars::JsonSchema, Action)]
#[action(namespace = player)]
pub struct OpenTrailer {
    /// L'élément Jellyfin ; vide pour un titre absent de la bibliothèque (`title`).
    #[serde(default)]
    pub item_id: String,
    /// Un titre ABSENT de la bibliothèque, par sa clé TMDB (`movie:603`, `tv:1399`) : sa
    /// bande-annonce vient de l'aperçu que le serveur sert pour ce titre (`source.rs`).
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub trailer_key: Option<String>,
    #[serde(default = "default_lang")]
    pub lang: String,
}

fn default_lang() -> String {
    "fr".to_owned()
}

pub(crate) fn init(cx: &mut App) {
    #[cfg(feature = "bench")]
    bench_open(cx);
    route::register_with(cx, PATH, Chrome::Stage, |_, _, window, cx| {
        let action = cx.try_global::<Pending>().map(|pending| pending.0.clone());
        let action = action.unwrap_or_else(|| OpenTrailer {
            item_id: String::new(),
            title: None,
            trailer_key: None,
            lang: default_lang(),
        });
        cx.new(|cx| stage::TrailerStage::new(action, window, cx)).into()
    });
    cx.on_action(|action: &OpenTrailer, cx| {
        cx.set_global(Pending(action.clone()));
        // Déjà sur la scène (une autre vidéo demandée) : elle se refait, sans empiler l'historique.
        if route::current(cx).path == PATH {
            route::replace(PATH, cx);
        } else {
            route::navigate(PATH, cx);
        }
    });
}

/// Bancs : `TENTACLE_BENCH_TRAILER` (le JSON de l'action) ouvre la visionneuse 4 s après le
/// lancement, comme le ferait la fiche.
#[cfg(feature = "bench")]
fn bench_open(cx: &mut App) {
    let Ok(raw) = std::env::var("TENTACLE_BENCH_TRAILER") else {
        return;
    };
    let Ok(action) = serde_json::from_str::<OpenTrailer>(&raw) else {
        return;
    };
    cx.spawn(async move |cx| {
        cx.background_executor().timer(std::time::Duration::from_secs(4)).await;
        cx.update(|cx| cx.dispatch_action(&action));
    })
    .detach();
}

/// Une vidéo proposée : son nom, son adresse publique, et de quoi la relayer — ou, pour une
/// bande-annonce de la BIBLIOTHÈQUE, son élément Jellyfin (lu ici aussi, sans rapport de lecture).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Choice {
    pub key: String,
    pub name: String,
    pub url: String,
    pub relay: Option<RelayedPlayback>,
    pub local: Option<String>,
}

impl Choice {
    fn local(item_id: &str, name: &str) -> Self {
        Self {
            key: item_id.to_owned(),
            name: name.to_owned(),
            url: String::new(),
            relay: None,
            local: Some(item_id.to_owned()),
        }
    }
}

fn of_entry(entry: &TrailerEntry) -> Option<Choice> {
    let (key, url, relay) = match &entry.playback {
        TrailerPlayback::Youtube { yt_id } => (
            yt_id.clone(),
            format!("https://www.youtube.com/watch?v={yt_id}"),
            RelayedPlayback::Youtube { yt_id: yt_id.clone() },
        ),
        TrailerPlayback::Dailymotion { video_id } => (
            video_id.clone(),
            format!("https://www.dailymotion.com/video/{video_id}"),
            RelayedPlayback::Dailymotion {
                video_id: video_id.clone(),
            },
        ),
        // Une bande-annonce de la bibliothèque se lit ici aussi (M-11 : jamais un rapport de lecture).
        TrailerPlayback::Jellyfin { item_id } => return Some(Choice::local(item_id, &entry.name)),
    };
    Some(Choice {
        key,
        name: entry.name.clone(),
        url,
        relay: Some(relay),
        local: None,
    })
}

/// Les vidéos de la modale, dans l'ordre du catalogue (puis celles de `remote` qu'il n'a pas),
/// et celle à montrer d'abord (la clé demandée, sinon la cible du bouton, sinon la première).
pub(crate) fn choices(trailers: &FicheTrailers, wanted: Option<&str>) -> (Vec<Choice>, usize) {
    let mut list: Vec<Choice> = trailers.entries.iter().filter_map(of_entry).collect();
    for remote in &trailers.remote {
        if !list.iter().any(|choice| choice.url == remote.url) {
            list.push(Choice {
                key: remote.url.clone(),
                name: remote.name.clone(),
                url: remote.url.clone(),
                relay: None,
                local: None,
            });
        }
    }
    let target = match &trailers.target {
        Some(TrailerTarget::Relay { entry }) => of_entry(entry).map(|choice| choice.key),
        Some(TrailerTarget::Remote { trailer }) => Some(trailer.url.clone()),
        Some(TrailerTarget::Local { item_id }) => {
            // La cible locale du bouton, même absente du catalogue : en tête.
            if !list.iter().any(|choice| choice.local.as_deref() == Some(item_id)) {
                list.insert(0, Choice::local(item_id, ""));
            }
            Some(item_id.clone())
        }
        None => None,
    };
    let key = wanted.map(str::to_owned).or(target);
    let index = key
        .and_then(|key| list.iter().position(|choice| choice.key == key || choice.url == key))
        .unwrap_or(0);
    (list, index)
}

#[cfg(test)]
mod tests;
