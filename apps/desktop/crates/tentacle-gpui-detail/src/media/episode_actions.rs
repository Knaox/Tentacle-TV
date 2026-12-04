//! Ce que la LIGNE d'épisode offre de plus que la lecture (`EpisodeRow.tsx`) : au bout du titre, la
//! pastille « Sur cet appareil » d'un épisode gardé (en MOTS et en icône, jamais la couleur seule) ;
//! au survol, « Retirer de l'appareil » (J-6, l'épisode gardé seulement, confirmé) puis la bascule
//! « vu » — tenue par l'appareil hors ligne, rejouée au serveur au retour (J-5). Toujours à leur
//! place (visibilité), rien ne bouge.
use gpui::{Context, Div, SharedString, div, prelude::*, px};
use tentacle_client::FicheCard;
use tentacle_gpui_kit::components::{ButtonSize, IconButton, tip};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, i18n, icon};

use super::MediaPage;

/// `.chip.chip-success` : « Sur cet appareil », l'icône de la copie gardée devant.
pub fn device_chip() -> Div {
    let p = theme::palette();
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.0))
        .h(px(24.0))
        .px(px(8.0))
        .rounded(theme::RADIUS_SM)
        .bg(p.status_success_bg)
        .text_size(px(12.0))
        .line_height(px(12.0))
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .text_color(p.status_success_fg)
        .child(icon(Icon::DownloadSimpleFill, px(12.0), p.status_success_fg))
        .child(i18n::tr("cards:status.onDevice"))
}

/// La pastille d'un épisode EN ROUTE vers l'appareil (K-3) : neutre, le transfert en mots et en icône
/// (la flèche pleine du bouton de la fiche en cours), à la place exacte de « Sur cet appareil ».
pub fn in_flight_chip() -> Div {
    let p = theme::palette();
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.0))
        .h(px(24.0))
        .px(px(8.0))
        .rounded(theme::RADIUS_SM)
        .bg(p.fill_soft)
        .text_size(px(12.0))
        .line_height(px(12.0))
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .text_color(p.text_secondary)
        .child(icon(Icon::DownloadSimple, px(12.0), p.text_secondary))
        .child(i18n::tr("downloads:statusDownloading"))
}

/// Les actions de survol d'une ligne ; `kept` : le fichier gardé de l'épisode, s'il y en a un.
pub fn hover_actions(episode: &FicheCard, group: SharedString, kept: Option<i64>, cx: &mut Context<MediaPage>) -> Div {
    let played = episode.watched;
    let episode_id = episode.id.clone();
    let remove = kept.map(|file_id| {
        let (id, name) = (episode.id.clone(), episode.name.clone());
        div()
            .id(SharedString::from(format!("detail.episode-remove-tip.{}", episode.id)))
            .tooltip(tip(i18n::tr("offline:remove")))
            .child(
                IconButton::new(
                    SharedString::from(format!("detail.episode-remove.{}", episode.id)),
                    Icon::Trash,
                )
                .size(ButtonSize::Small)
                .on_click(cx.listener(move |page, _, _, cx| {
                    // Le clic du bouton n'est pas celui de la ligne : il ne lance pas la lecture.
                    cx.stop_propagation();
                    page.remove_from_device(vec![(id.clone(), file_id)], Some(name.clone()), cx);
                })),
            )
    });
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.0))
        .invisible()
        .group_hover(group, |style| style.visible())
        .children(remove)
        .child(
            // `title={watchedLabel}` (H-6) : ce que fera la bascule.
            div()
                .id(SharedString::from(format!("detail.episode-watched-tip.{}", episode.id)))
                .tooltip(tip(i18n::tr(if played {
                    "cards:markUnwatched"
                } else {
                    "cards:markWatched"
                })))
                .child(
                    IconButton::new(
                        SharedString::from(format!("detail.episode-watched.{}", episode.id)),
                        if played {
                            Icon::CheckCircleFill
                        } else {
                            Icon::CheckCircle
                        },
                    )
                    .size(ButtonSize::Small)
                    .on(played)
                    .on_click(cx.listener(move |page, _, _, cx| {
                        cx.stop_propagation();
                        page.set_played(episode_id.clone(), !played, cx);
                    })),
                ),
        )
}
