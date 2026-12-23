//! LES VERSIONS d'un film ou d'un épisode (`DetailVersionPicker.tsx`) : « Version » puis une pastille
//! par version (« 1080p », « Director's Cut »), sous la rangée d'actions ; la retenue est la pastille
//! pleine. « Lecture » lit celle-là
//! (`?version=`). Une seule version : rien. La liste et son ordre sont au moteur (`mediaVersions`).
use gpui::{Context, Div, SharedString, div, prelude::*, px};
use tentacle_client::FicheView;
use tentacle_gpui_kit::components::Chip;
use tentacle_gpui_kit::i18n;
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM};

use super::MediaPage;

/// L'adresse du lecteur, la version choisie avec (`?version=`, `VERSION_QUERY_PARAM`).
pub fn watch_path(target: &str, version: Option<&str>) -> String {
    match version {
        Some(version) => format!("/watch/{target}?version={version}"),
        None => format!("/watch/{target}"),
    }
}

/// La même, à un INSTANT du titre (`?start=<secondes>`) : un clic sur son ruban, un chapitre.
pub fn watch_path_at(target: &str, version: Option<&str>, seconds: f64) -> String {
    let path = watch_path(target, version);
    let joint = if version.is_some() { '&' } else { '?' };
    format!("{path}{joint}start={}", seconds.max(0.0).floor())
}

pub fn picker(page: &MediaPage, view: &FicheView, cx: &mut Context<MediaPage>) -> Option<Div> {
    if view.versions.is_empty() {
        return None;
    }
    let p = theme::palette();
    // Sans choix (ou un choix périmé), celle que Jellyfin lirait : sa première source.
    let chosen = (page.actions.version.clone())
        .filter(|id| view.versions.iter().any(|version| &version.id == id))
        .or_else(|| view.default_version.clone());
    let pills = view.versions.iter().map(|version| {
        let id = version.id.clone();
        Chip::new(
            SharedString::from(format!("detail.version.{}", version.id)),
            version.label.clone(),
        )
        .on(chosen.as_deref() == Some(version.id.as_str()))
        .on_click(cx.listener(move |page, _, _, cx| {
            page.actions.version = Some(id.clone());
            cx.notify();
        }))
    });
    Some(
        div()
            .mt(px(16.0))
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .child(
                div()
                    .mr(px(4.0))
                    .text_size(px(14.0))
                    .font_weight(WEIGHT_MEDIUM)
                    .text_color(p.text_secondary)
                    .child(i18n::tr("media:detailVersion")),
            )
            .children(pills),
    )
}
