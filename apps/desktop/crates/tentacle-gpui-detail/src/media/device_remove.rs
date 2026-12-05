//! « RETIRER DE CET APPAREIL » sur la fiche (vague 4M, M-14) : à côté du vert « sur cet appareil »
//! d'un film ou d'un épisode, dans la capsule d'une série qui en garde des épisodes, et dans l'en-tête
//! d'une saison dont un épisode est gardé. Le geste vit dans la zone du hors ligne
//! (`offline::RemoveFromDevice`, action nommée : aucune dépendance entre zones) — confirmation, retrait,
//! et la fiche suit d'elle-même (`downloads://changed`). L'épisode d'une liste garde sa corbeille (J-6).
use gpui::{App, Div, Stateful, prelude::*};
use tentacle_client::{FicheCard, FicheView, OfflineStatus};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, tip};
use tentacle_gpui_kit::{Icon, i18n, t};

use super::MediaPage;
use super::actions::capsule_button;

/// L'action nommée de la zone du hors ligne, APRÈS le clic (la propagation est finie).
fn dispatch(target_id: &str, scope: &str, title: &str, cx: &mut App) {
    let data = serde_json::json!({ "target_id": target_id, "scope": scope, "title": title });
    if let Ok(action) = cx.build_action("offline::RemoveFromDevice", Some(data)) {
        cx.defer(move |cx| cx.dispatch_action(action.as_ref()));
    }
}

/// Ce que la confirmation nomme : « Série — Épisode », sinon le titre.
fn subject(view: &FicheView) -> String {
    match (&view.series_name, view.kind.as_str()) {
        (Some(series), "Episode") => format!("{series} — {}", view.name),
        _ => view.name.clone(),
    }
}

/// La corbeille de la capsule (44, comme sa voisine « sur cet appareil »).
fn capsule(id: &'static str, target_id: String, scope: &'static str, title: String) -> Stateful<Div> {
    capsule_button(id, Icon::Trash, false, 44.0)
        .tooltip(tip(i18n::tr("offline:remove")))
        .on_click(move |_, _, cx| dispatch(&target_id, scope, &title, cx))
}

/// Un film ou un épisode GARDÉ en entier : sa corbeille ; une série dont l'appareil garde des épisodes : la
/// sienne. Rien pendant un profil (le hors ligne est au compte de l'appareil).
fn remove_button(page: &MediaPage, view: &FicheView, cx: &App) -> Option<Stateful<Div>> {
    if !page.offline_shown(cx) {
        return None;
    }
    if view.kind == "Series" {
        let kept = page.seasons.device.files.get()?;
        return (!kept.complete.is_empty())
            .then(|| capsule("detail.series-remove", view.id.clone(), "series", view.name.clone()));
    }
    let entry = page.kept.entry.get().cloned().flatten()?;
    (entry.file.status == OfflineStatus::Complete)
        .then(|| capsule("detail.offline-remove", view.id.clone(), "item", subject(view)))
}

/// En ligne : « garder hors ligne », puis la corbeille si quelque chose est sur l'appareil.
pub fn with_keep(page: &MediaPage, view: &FicheView, cx: &App) -> Vec<Stateful<Div>> {
    super::keep::button(page, view)
        .into_iter()
        .chain(remove_button(page, view, cx))
        .collect()
}

/// Hors ligne : la pastille verte d'un titre gardé, et sa corbeille.
pub fn offline_with(page: &MediaPage, view: &FicheView, cx: &App) -> Vec<Stateful<Div>> {
    super::keep::offline_button(page, view, cx)
        .into_iter()
        .chain(remove_button(page, view, cx))
        .collect()
}

/// L'en-tête d'une saison dont l'appareil garde au moins un épisode : « Retirer de l'appareil » (toute la
/// saison, confirmée — la confirmation dit combien).
pub fn season(page: &MediaPage, view: &FicheView, season: Option<&FicheCard>, cx: &App) -> Option<Button> {
    let season = season?;
    let tentacle_gpui_kit::engine::Loadable::Ready(episodes) = page.seasons.episodes.state() else {
        return None;
    };
    if !episodes
        .iter()
        .any(|episode| page.device_file(&episode.id, cx).is_some())
    {
        return None;
    }
    let series = view.series_name.clone().unwrap_or_else(|| view.name.clone());
    // Comme « garder la saison » : la carte d'une saison n'a pas toujours son numéro, celui qui termine son nom.
    let number = season
        .index_number
        .or_else(|| season.name.rsplit(' ').next().and_then(|last| last.parse::<f64>().ok()));
    let title = match number {
        Some(number) => format!("{series} · {}", t!("downloads:seasonLabel", num = number)),
        None => format!("{series} · {}", season.name),
    };
    let season_id = season.id.clone();
    Some(
        Button::new("detail.season-remove", i18n::tr("offline:remove"))
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Small)
            .icon(Icon::Trash)
            .on_click(move |_, _, cx| dispatch(&season_id, "season", &title, cx)),
    )
}
