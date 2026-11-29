//! Les pièces de la scène d'une fiche hors ligne : le décor, « Lecture » au dégradé de marque et
//! « Retirer de l'appareil » (`OfflineStageActions` de la référence).
use gpui::{Div, SharedString, div, prelude::*, px, size};
use tentacle_gpui_kit::components::{Button, ButtonVariant};
use tentacle_gpui_kit::images::{ImageBox, Placeholder, image_id};
use tentacle_gpui_kit::{i18n, route, theme};

pub(super) fn backdrop(id: &str, url: Option<String>) -> Div {
    let p = theme::palette();
    let art = url.map(|url| {
        ImageBox::new(image_id(format!("offline-backdrop-{id}")), Some(url))
            .display_size(size(px(1440.0), px(560.0)))
            .placeholder(Placeholder::None)
            .eager()
    });
    div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(560.0))
        .overflow_hidden()
        .children(art)
        .child(div().absolute().inset_0().bg(gpui::linear_gradient(
            180.0,
            gpui::linear_color_stop(gpui::transparent_black(), 0.3),
            gpui::linear_color_stop(p.surface_0, 1.0),
        )))
}

pub(super) fn play(item_id: &str, resume: bool) -> Button {
    let target = format!("/watch/{item_id}");
    Button::new(
        SharedString::from(format!("offline-play-{item_id}")),
        i18n::tr(if resume { "common:resume" } else { "common:play" }),
    )
    .variant(ButtonVariant::Play)
    .icon(tentacle_gpui_kit::Icon::PlayFill)
    .on_click(move |_, _, cx| route::navigate(target.as_str(), cx))
}

/// « Retirer de l'appareil » : la confirmation du retrait, puis le catalogue.
pub(super) fn remove(item_id: &str, file_id: i64, title: String) -> Button {
    Button::new(
        SharedString::from(format!("offline-remove-{item_id}")),
        i18n::tr("downloads:detailRemove"),
    )
    .variant(ButtonVariant::OnMedia)
    .icon(tentacle_gpui_kit::Icon::Trash)
    .on_click(move |_, _, cx| {
        crate::pages::confirm::open_then(file_id, title.clone(), Some(super::ROUTE), cx);
    })
}
