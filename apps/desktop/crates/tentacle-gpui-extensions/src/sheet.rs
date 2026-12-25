//! Les FEUILLES : une vue d'extension ouverte par-dessus tout, dans la modale du kit (voile, feuille
//! centrée, Échap et le voile la ferment, focus rendu). Elles s'empilent : celle du dessus se montre,
//! la fermer rend celle d'avant. Chaque feuille est une pile à elle (`ViewStack`) : un geste `view`
//! en page s'y empile, avec son Retour.
//!
//! Une autre zone ouvre une feuille sans dépendre de cette crate, par l'action nommée
//! `extensions::OpenSheet { plugin_id, path, params }` — l'extension et la route viennent toujours
//! d'une réponse du moteur (un contrat déclaré), jamais d'une constante.
use std::cell::Cell;
use std::collections::BTreeMap;

use gpui::{Action, App, AppContext, Pixels, WeakEntity, Window, px};
use serde::Deserialize;
use tentacle_client::ViewWidth;
use tentacle_gpui_kit::components::modal;
use tentacle_gpui_kit::{route, theme};

use crate::ask::ViewAddress;
use crate::cache;
use crate::pane::Pane;
use crate::seed::Seed;
use crate::stack::ViewStack;

/// La largeur d'une feuille (la fiche d'un titre, une liste de saisons) : `max-w-5xl` de la référence.
const SHEET_WIDTH: f32 = 1024.0;

/// La largeur d'une feuille selon ce que sa vue demande (`width` du document) : `sm` 448 (« Choisir les
/// saisons »), `lg` 768 (une personne), sinon la fiche, 1 024 (`Sheet.tsx` / `TitleSheet` de la référence).
pub fn sheet_width(width: Option<ViewWidth>) -> f32 {
    match width {
        Some(ViewWidth::Narrow) => 448.0,
        Some(ViewWidth::Medium) => 768.0,
        Some(ViewWidth::Wide) | None => SHEET_WIDTH,
    }
}

thread_local! {
    /// Les feuilles d'extension ouvertes (pour toutes les fermer avant de naviguer).
    static OPEN: Cell<usize> = const { Cell::new(0) };
}

/// Ouvrir une vue d'extension en feuille.
#[derive(Clone, PartialEq, Deserialize, schemars::JsonSchema, Action)]
#[action(namespace = extensions)]
pub struct OpenSheet {
    pub plugin_id: String,
    pub path: String,
    #[serde(default)]
    pub params: BTreeMap<String, String>,
}

/// La hauteur qu'une feuille peut prendre, où elle défile en elle-même : celle du cadre de la page, 40 de marge en haut
/// et en bas (`modal::open_in_page`) ; ailleurs, la fenêtre (64 de marge).
pub(crate) fn sheet_room(window: &Window, cx: &App) -> Pixels {
    let height = window.viewport_size().height;
    let room = if route::chrome(cx) == route::Chrome::Shell {
        height - theme::TOPNAV_HEIGHT - px(80.0)
    } else {
        height - px(64.0)
    };
    room.max(px(240.0))
}

pub(crate) fn init(cx: &mut App) {
    cx.on_action(|action: &OpenSheet, cx| {
        let address = ViewAddress {
            plugin_id: action.plugin_id.clone(),
            path: action.path.clone(),
            state: action.params.clone(),
        };
        open(address, None, None, cx);
    });
}

/// Ouvre la feuille ; `opener` : le volet dont un geste l'ouvre (relu quand elle se ferme sur un
/// geste abouti) ; `seed` : ce qu'il sait déjà de ce qu'elle montrera. La feuille naît à la largeur de la dernière vue
/// de cette route.
pub fn open(address: ViewAddress, opener: Option<WeakEntity<Pane>>, seed: Option<Seed>, cx: &mut App) {
    let known = cache::shape(cx, &address).and_then(|shape| shape.width);
    modal::open_in_page(cx, sheet_width(known), move |_, cx| {
        let stack = cx.new(|cx| {
            OPEN.set(OPEN.get() + 1);
            cx.on_release(|_, _| OPEN.set(OPEN.get().saturating_sub(1))).detach();
            ViewStack::sheet(address, opener, seed, cx)
        });
        stack.into()
    });
}

/// Ferme toutes les feuilles d'extension (avant une navigation : la page d'arrivée se voit).
pub fn close_all(cx: &mut App) {
    for _ in 0..OPEN.get() {
        if modal::is_open(cx) {
            modal::close(cx);
        }
    }
}
