//! « GARDER HORS LIGNE » : la feuille d'un film ou d'un épisode. Une autre zone (la fiche, le
//! plateau d'une carte) l'ouvre SANS dépendre de cette crate, par l'action nommée
//! `offline::KeepOffline` et ses données en JSON :
//!
//! ```ignore
//! let data = serde_json::json!({ "item_id": id, "title": nom, "episode": false });
//! if let Ok(action) = cx.build_action("offline::KeepOffline", Some(data)) {
//!     cx.dispatch_action(action.as_ref());
//! }
//! ```
mod ask;
mod checklist;
mod frame;
pub(crate) mod parts;
mod scope;
mod season;
mod sheet;

use gpui::{Action, App, AppContext};
use serde::Deserialize;
use tentacle_client::{
    DeviceItemState, OfflineAnswer, OfflineEngineAnswer, OfflineEngineIntent, OfflineIntent, keep_offered,
};
use tentacle_gpui_kit::components::modal;

/// `max-w-[520px]` de la feuille (`OfflineSheetFrame width="md"`).
const SHEET_WIDTH: f32 = 520.0;

/// Ouvrir la feuille « garder hors ligne » d'un titre.
#[derive(Clone, PartialEq, Deserialize, schemars::JsonSchema, Action)]
#[action(namespace = offline)]
pub struct KeepOffline {
    pub item_id: String,
    /// Le sujet de la feuille (« Metropolis », « Série — Épisode »).
    pub title: String,
    #[serde(default)]
    pub episode: bool,
    /// Une SAISON entière (`mode="season"`) : le moteur en prend tous les épisodes.
    #[serde(default)]
    pub season: bool,
    /// Une SÉRIE entière (`mode="series"`) : ses saisons à cocher.
    #[serde(default)]
    pub series: bool,
    /// La série de la saison : de quoi lister ses épisodes à cocher.
    #[serde(default)]
    pub series_id: Option<String>,
    /// Un épisode : sa saison, son numéro, le nom de sa série — le choix du périmètre (`ScopeChoice`).
    #[serde(default)]
    pub season_id: Option<String>,
    #[serde(default)]
    pub season_number: Option<f64>,
    #[serde(default)]
    pub series_name: Option<String>,
    /// Une SAISON : les épisodes choisis sur la fiche (« Garder la sélection hors ligne ») ; seuls
    /// eux partent cochés.
    #[serde(default)]
    pub picked: Option<Vec<String>>,
}

pub(crate) fn init(cx: &mut App) {
    cx.on_action(|action: &KeepOffline, cx| open(action.clone(), cx));
}

/// Un film ou un épisode déjà pris en charge (sur l'appareil, en route, en échec : `keep_offered` du
/// moteur, K-3) ne se garde pas une seconde fois : son geste mène aux transferts, comme le bouton de la
/// fiche et celui des cartes de la référence. Une saison, une série : la feuille, dont les cases le disent.
fn open(action: KeepOffline, cx: &mut App) {
    if action.season || action.series || !tentacle_gpui_kit::engine::is_installed(cx) {
        return open_sheet(action, cx);
    }
    let client = tentacle_gpui_kit::engine::client(cx);
    cx.spawn(async move |cx| {
        let intent = OfflineEngineIntent::StateForItem {
            item_id: action.item_id.clone(),
        };
        let state = match client.ask(OfflineIntent::Engine(Box::new(intent))).await {
            Ok(OfflineAnswer::Engine(answer)) => match *answer {
                OfflineEngineAnswer::StateForItem(entry) => {
                    entry.and_then(|entry| DeviceItemState::of_status(entry.file.status))
                }
                _ => None,
            },
            _ => None,
        };
        cx.update(|cx| {
            if keep_offered(state) {
                open_sheet(action, cx);
            } else {
                tentacle_gpui_kit::route::navigate("/downloads", cx);
            }
        });
    })
    .detach();
}

fn open_sheet(action: KeepOffline, cx: &mut App) {
    modal::open(cx, SHEET_WIDTH, move |_, cx| {
        cx.new(|cx| {
            sheet::KeepSheet::new(
                action.item_id,
                action.title,
                (action.episode, action.season, action.series, action.series_id),
                (action.season_id, action.series_name, action.season_number),
                action.picked,
                cx,
            )
        })
        .into()
    });
}
