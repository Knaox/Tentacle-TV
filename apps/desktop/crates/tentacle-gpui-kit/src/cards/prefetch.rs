//! La FICHE préparée au SURVOL TENU d'une affiche (D-7, la part des cartes) — le cache de la
//! référence que la mini-carte réchauffe : quand le clic arrive, la page fiche trouve son modèle
//! déjà là et se montre dans l'image du clic. La fiche dit elle-même comment se préparer
//! (`arrival::prefetch_detail`, déclarée par elle) ; la carte n'en sait que le moment : le survol
//! TENU `arrival::DETAIL_PREFETCH_HOLD` (~150 ms, relevé sur CEF). Une affiche seulement (son clic
//! ouvre la fiche ; celui d'une vignette lance la lecture) ; un survol de passage ne demande rien.
//!
//! Et « garder hors ligne » du plateau : la feuille de la crate hors ligne, ouverte par son action
//! nommée (`offline::KeepOffline`), sans dépendre d'elle — comme « Retirer de cet appareil »
//! (`offline::RemoveFromDevice`, M-14).
use gpui::{App, Context};
use tentacle_client::MediaItem;

use super::card::{CardShape, TitleCard};
use crate::{arrival, images};

impl TitleCard {
    /// Son clic ouvre-t-il la fiche (une affiche), ou lance-t-il la lecture (une vignette) ?
    fn opens_details(&self) -> bool {
        self.outside.is_none() && (self.shape != CardShape::Landscape || self.detail_click)
    }

    /// Le LOGO du titre, à l'adresse qu'auront sa fiche et son lecteur : demandé avec la fiche, pas après elle — en
    /// connexion directe à un Jellyfin lointain, il arrivait trop tard et le nom restait écrit (24/12).
    fn fetch_logo(&self, cx: &App) {
        if let Some(logo) = &self.model.logo_url {
            images::fetch_ahead(logo.clone(), cx);
        }
    }

    /// À l'appui : le clic ouvrira la fiche, elle part tout de suite.
    pub(super) fn prefetch_on_press(&self, cx: &mut Context<Self>) {
        self.fetch_logo(cx);
        if self.opens_details() {
            arrival::prefetch_detail(cx, &self.model.item.id);
        }
    }

    /// Au survol : la fiche se prépare si le survol tient ; à sa fin, rien ne part.
    pub(super) fn prefetch_on_hold(&mut self, hovered: bool, cx: &mut Context<Self>) {
        if !hovered {
            self.prefetch = None;
            return;
        }
        self.prefetch = Some(cx.spawn(async move |card, cx| {
            cx.background_executor().timer(arrival::DETAIL_PREFETCH_HOLD).await;
            let _ = card.update(cx, |card, cx| {
                if card.hovered {
                    card.fetch_logo(cx);
                    if card.opens_details() {
                        arrival::prefetch_detail(cx, &card.model.item.id);
                    }
                }
            });
        }));
    }

    /// « Garder hors ligne » du plateau : la feuille du titre.
    pub(super) fn keep_offline(&self, cx: &mut App) {
        keep_offline(&self.model.item, cx);
    }
}

/// « Retirer de cet appareil » d'un film ou d'un épisode gardé (M-14) : la confirmation de la crate hors
/// ligne, par son action nommée, APRÈS le clic (comme `keep_offline`).
pub fn remove_from_device(item: &MediaItem, cx: &mut App) {
    let title = match (&item.series_name, item.r#type == "Episode") {
        (Some(series), true) => format!("{series} — {}", item.name),
        _ => item.name.clone(),
    };
    let data = serde_json::json!({ "target_id": item.id, "scope": "item", "title": title });
    if let Ok(action) = cx.build_action("offline::RemoveFromDevice", Some(data)) {
        cx.defer(move |cx| cx.dispatch_action(action.as_ref()));
    }
}

/// « Garder hors ligne » d'un titre (« Série — Épisode » pour un épisode) : la feuille de la crate
/// hors ligne, par son action nommée — une carte, la bannière de l'accueil.
pub fn keep_offline(item: &MediaItem, cx: &mut App) {
    let episode = item.r#type == "Episode";
    let title = match (&item.series_name, episode) {
        (Some(series), true) => format!("{series} — {}", item.name),
        _ => item.name.clone(),
    };
    let data = serde_json::json!({ "item_id": item.id, "title": title, "episode": episode });
    // APRÈS le clic : envoyée pendant, l'action remet la propagation en marche — le clic du
    // bouton remontait jusqu'à la carte, qui ouvrait sa fiche sous la feuille (vu au banc).
    if let Ok(action) = cx.build_action("offline::KeepOffline", Some(data)) {
        cx.defer(move |cx| cx.dispatch_action(action.as_ref()));
    }
}
