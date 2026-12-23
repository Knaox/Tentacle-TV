//! Les gestes d'une fiche hors ligne : « Lecture » au dégradé de marque et
//! « Retirer de l'appareil » (`OfflineStageActions` de la référence).
use gpui::SharedString;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::{i18n, route};

pub(super) fn play(item_id: &str, resume: bool) -> Button {
    let target = format!("/watch/{item_id}");
    Button::new(
        SharedString::from(format!("offline-play-{item_id}")),
        i18n::tr(if resume { "common:resume" } else { "mueDetail:play" }),
    )
    .variant(ButtonVariant::Play)
    .size(ButtonSize::Large)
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
    .size(ButtonSize::Large)
    .icon(tentacle_gpui_kit::Icon::Trash)
    .on_click(move |_, _, cx| {
        crate::pages::confirm::open_then(file_id, title.clone(), Some(super::ROUTE), cx);
    })
}
