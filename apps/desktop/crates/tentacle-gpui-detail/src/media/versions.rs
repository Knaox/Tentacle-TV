//! LES VERSIONS d'un film ou d'un épisode (`DetailVersionPicker.tsx`) : « Version » puis une pastille
//! par version (« 1080p », « Director's Cut »), sous la rangée d'actions ; la retenue est la pastille
//! pleine NEUTRE (ivoire sur l'image), les autres `btn-on-media`. « Lecture » lit celle-là
//! (`?version=`). Une seule version : rien. La liste et son ordre sont au moteur (`mediaVersions`).
use gpui::{Context, Div, SharedString, div, prelude::*, px};
use tentacle_client::FicheView;
use tentacle_gpui_kit::theme::{self, ThemeMode, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{bench, i18n};

use super::MediaPage;

/// L'adresse du lecteur, la version choisie avec (`?version=`, `VERSION_QUERY_PARAM`).
pub fn watch_path(target: &str, version: Option<&str>) -> String {
    match version {
        Some(version) => format!("/watch/{target}?version={version}"),
        None => format!("/watch/{target}"),
    }
}

pub fn picker(page: &MediaPage, view: &FicheView, cx: &mut Context<MediaPage>) -> Option<Div> {
    if view.versions.is_empty() {
        return None;
    }
    let p = theme::palette_of(ThemeMode::Dark);
    // Sans choix (ou un choix périmé), celle que Jellyfin lirait : sa première source.
    let chosen = page
        .actions
        .version
        .clone()
        .filter(|id| view.versions.iter().any(|version| &version.id == id))
        .or_else(|| view.default_version.clone());
    let pills = view.versions.iter().map(|version| {
        let active = chosen.as_deref() == Some(version.id.as_str());
        let id = version.id.clone();
        let name = SharedString::from(format!("detail.version.{}", version.id));
        let pill = div()
            .id(name.clone())
            .relative()
            .children(bench::probe(name))
            .h(px(32.0))
            .px(px(14.0))
            .flex()
            .items_center()
            .rounded(theme::RADIUS_PILL)
            .text_size(px(13.0))
            .font_weight(WEIGHT_SEMIBOLD)
            .cursor_pointer()
            .on_click(cx.listener(move |page, _, _, cx| {
                page.actions.version = Some(id.clone());
                cx.notify();
            }))
            .child(version.label.clone());
        if active {
            pill.bg(p.on_media_primary).text_color(theme::hex(0x0B0B0C))
        } else {
            pill.bg(gpui::Rgba {
                a: 0.14,
                ..p.on_media_primary
            })
            .hover(move |style| {
                style.bg(gpui::Rgba {
                    a: 0.22,
                    ..p.on_media_primary
                })
            })
            .text_color(p.on_media_primary)
        }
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
                    .text_color(p.on_media_secondary)
                    .child(i18n::tr("media:detailVersion")),
            )
            .children(pills),
    )
}
