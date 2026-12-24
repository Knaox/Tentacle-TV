//! Ce que l'écran dit PENDANT qu'un profil s'ouvre : rien si c'est instantané ; passé 150 ms,
//! un petit anneau de chargement sur le profil choisi (F-9 — « on a l'impression que c'est
//! figé ») ; passé 500 ms, « Ouverture de Léa… » (`OPENING_HINT_DELAY_MS`).
use std::time::Duration;

use gpui::{Context, IntoElement, Window, px};
use tentacle_gpui_kit::components::spinner;
use tentacle_gpui_kit::theme::{self, extract};

use super::model::Tile;
use super::screen::WhoIsWatching;

/// L'anneau ne paraît jamais pour une ouverture instantanée.
const RING_DELAY: Duration = Duration::from_millis(150);
/// « Ouverture de Léa… » : seulement si le serveur tarde.
const HINT_DELAY: Duration = Duration::from_millis(500);

impl WhoIsWatching {
    /// Les couleurs du portrait, si l'on ne les a pas encore : le code PIN et l'arrivée les prennent.
    pub(super) fn read_skin(&self, tile: &Tile, cx: &mut Context<Self>) {
        let Some(url) = super::portrait::photo_of(tile) else {
            return;
        };
        let read = extract::of(&url, cx);
        cx.spawn(async move |view, cx| {
            if read.await.is_some() {
                let _ = view.update(cx, |_, cx| cx.notify());
            }
        })
        .detach();
    }

    /// Le profil demandé d'avance (un visage du menu du compte), la liste arrivée : son code, ou son
    /// ouverture — comme un clic sur sa colonne.
    pub(super) fn pick_wanted(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tiles) = self.listing.get().map(|listing| &listing.tiles) else {
            return;
        };
        let Some(id) = self.wanted.take() else { return };
        if let Some(index) = tiles.iter().position(|tile| tile.id == id) {
            // Après ce rendu : choisir change l'écran.
            cx.defer_in(window, move |view, _, cx| view.pick(index, cx));
        }
    }

    /// Arme les deux délais de l'ouverture de `id` ; ils ne font rien si elle a déjà abouti.
    pub(super) fn arm_opening_hints(&mut self, id: String, cx: &mut Context<Self>) {
        self.slow_opening = false;
        self.spinning = false;
        cx.spawn(async move |view, cx| {
            let still = |view: &WhoIsWatching| !view.opened && view.entering.as_deref() == Some(id.as_str());
            cx.background_executor().timer(RING_DELAY).await;
            let _ = view.update(cx, |view, cx| {
                if still(view) {
                    view.spinning = true;
                    cx.notify();
                }
            });
            cx.background_executor().timer(HINT_DELAY - RING_DELAY).await;
            let _ = view.update(cx, |view, cx| {
                if still(view) {
                    view.slow_opening = true;
                    cx.notify();
                }
            });
        })
        .detach();
    }
}

/// L'anneau de chargement sous le nom du profil choisi, à la place de son cadenas : un arc qui tourne —
/// une transformation seule, rien qui se repeigne.
pub(super) fn opening_ring() -> impl IntoElement {
    spinner("profile-opening", px(18.0), theme::hex(0xFFFFFF))
}
