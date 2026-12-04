//! LA LISTE des épisodes de la saison ouverte (`-mx-2.5 space-y-1`) et ses trois états : des lignes
//! d'attente à la FORME d'un épisode, le refus, la saison vide.
use gpui::{Context, Div, div, prelude::*, px};
use tentacle_gpui_kit::components::skeleton;
use tentacle_gpui_kit::engine::Loadable;
use tentacle_gpui_kit::{i18n, theme};

use super::MediaPage;
use super::episodes::{THUMB, row};

/// La liste de la saison ouverte (`-mx-2.5 space-y-1`), ses trois états.
pub fn list(page: &MediaPage, current: Option<&str>, cx: &mut Context<MediaPage>) -> Div {
    let p = theme::palette();
    let body = div().mx(px(-10.0)).flex().flex_col().gap(px(4.0));
    match page.seasons.episodes.state() {
        Loadable::Loading => body.children((0..3usize).map(|index| {
            // Des lignes à la FORME d'un épisode : sa vignette et ses trois lignes de texte.
            div()
                .flex()
                .items_center()
                .gap(px(16.0))
                .p(px(10.0))
                .child(div().w(px(24.0)))
                .child(skeleton(
                    ("episode-skeleton", index),
                    px(THUMB.0),
                    px(THUMB.1),
                    theme::RADIUS_LG,
                ))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(skeleton(
                            ("episode-skeleton-title", index),
                            px(180.0),
                            px(16.0),
                            theme::RADIUS_SM,
                        ))
                        .child(skeleton(
                            ("episode-skeleton-text", index),
                            px(420.0),
                            px(12.0),
                            theme::RADIUS_SM,
                        )),
                )
        })),
        Loadable::Failed(_) => body.child(
            div()
                .p(px(10.0))
                .text_size(px(14.0))
                .text_color(p.text_secondary)
                .child(i18n::tr("common:error")),
        ),
        Loadable::Ready(episodes) if episodes.is_empty() => body.child(
            div()
                .p(px(10.0))
                .text_size(px(14.0))
                .text_color(p.text_secondary)
                .child(i18n::tr("player:noEpisodes")),
        ),
        Loadable::Ready(episodes) => body.children(episodes.iter().map(|episode| {
            // En mode sélection, la ligne porte sa case (`isSelecting`, `isSelected`).
            let selected = page
                .seasons
                .selection
                .as_ref()
                .map(|selection| selection.contains(&episode.id));
            let kept = page.device_file(&episode.id, cx);
            let in_flight = page.device_in_flight(&episode.id, cx);
            row(
                episode,
                current == Some(episode.id.as_str()),
                selected,
                (kept, in_flight),
                cx,
            )
        })),
    }
}
