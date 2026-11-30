//! La VISIONNEUSE des bandes-annonces EN LIGNE de la fiche (`TrailerModal.tsx`, `TrailerViewer.tsx`) :
//! une modale de 880 px au plus — l'en-tête (le nom de la vidéo, la croix), la vidéo en 16:9 sur
//! fond noir, « Ouvrir sur YouTube » toujours là (le repli quand la vidéo ne se lit pas), et le
//! choix des vidéos quand il y en a plusieurs. La vidéo est RELAYÉE par le serveur
//! (`trailerStream` du moteur) et jouée par le lecteur d'APERÇU, peinte par GPUI dans le cadre
//! (une couche sous la page serait cachée par la fiche dessinée dessus) ; aucune vue web, donc
//! aucun lecteur officiel de YouTube : sans flux relayé, la modale le dit.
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

mod source;
mod view;

use gpui::{Action, App, AppContext};
use serde::Deserialize;
use tentacle_client::{FicheTrailers, RelayedPlayback, TrailerEntry, TrailerPlayback, TrailerTarget};
use tentacle_gpui_kit::components::modal;

/// `maxWidth={880}` de la référence.
const MODAL_WIDTH: f32 = 880.0;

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
    cx.on_action(|action: &OpenTrailer, cx| {
        let action = action.clone();
        modal::open(cx, MODAL_WIDTH, move |window, cx| {
            cx.new(|cx| view::TrailerViewer::new(action, window, cx)).into()
        });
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

/// Une vidéo proposée : son nom, son adresse publique, et de quoi la relayer.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Choice {
    pub key: String,
    pub name: String,
    pub url: String,
    pub relay: Option<RelayedPlayback>,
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
        // Une bande-annonce de la bibliothèque se lit au lecteur (`/watch/<id>`), pas ici.
        TrailerPlayback::Jellyfin { .. } => return None,
    };
    Some(Choice {
        key,
        name: entry.name.clone(),
        url,
        relay: Some(relay),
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
            });
        }
    }
    let target = match &trailers.target {
        Some(TrailerTarget::Relay { entry }) => of_entry(entry).map(|choice| choice.key),
        Some(TrailerTarget::Remote { trailer }) => Some(trailer.url.clone()),
        _ => None,
    };
    let key = wanted.map(str::to_owned).or(target);
    let index = key
        .and_then(|key| list.iter().position(|choice| choice.key == key || choice.url == key))
        .unwrap_or(0);
    (list, index)
}

#[cfg(test)]
mod tests;
