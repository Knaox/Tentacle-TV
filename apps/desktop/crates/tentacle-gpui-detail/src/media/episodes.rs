//! LA LIGNE D'ÉPISODE — `EpisodeRow.tsx` : le numéro en chiffres à chasse fixe, la vignette 16:9 et
//! sa jauge, le titre et ses états en MOTS (la coche « vu », « Épisode actuel »), le résumé sur deux
//! lignes, la durée, la date, la qualité. La ligne entière lit ; au survol, la bascule « vu ».
use gpui::{Context, Div, SharedString, Stateful, div, prelude::*, px, size};
use tentacle_client::FicheCard;
use tentacle_gpui_kit::components::{ButtonSize, IconButton};
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme::{self, ThemeMode};
use tentacle_gpui_kit::{Icon, bench, i18n, icon, route, t};

use super::MediaPage;
use crate::text::{Face, tracked, tracked_lines};

/// La vignette : `sm:w-44`, 16:9, `rounded-card`.
pub const THUMB: (f32, f32) = (176.0, 99.0);
/// `max-w-[68ch]` à 13 px (mesuré sur la référence : 566,5).
const OVERVIEW_WIDTH: f32 = 566.5;

/// `.card-caption` : le tertiaire, le secondaire en clair.
fn caption() -> gpui::Rgba {
    let p = theme::palette();
    if theme::mode() == ThemeMode::Light {
        p.text_secondary
    } else {
        p.text_tertiary
    }
}

/// La date comme l'écrit `toLocaleDateString()` : jour/mois/année en français, mois/jour/année en anglais.
fn short_date(iso: &str) -> Option<String> {
    let mut parts = iso.get(..10)?.split('-');
    let (year, month, day): (u32, u32, u32) = (
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    );
    Some(match i18n::current_lang() {
        i18n::Lang::Fr => format!("{day:02}/{month:02}/{year}"),
        i18n::Lang::En => format!("{month}/{day}/{year}"),
    })
}

/// Une puce de qualité posée sur la PAGE : le remplissage neutre du thème (`[&_.lg-meta]:!bg-fill-soft`).
fn page_chip(label: &str) -> Div {
    let p = theme::palette();
    let face = Face::text(10.0, 10.0, theme::WEIGHT_SEMIBOLD, 0.8, p.text_secondary);
    div()
        .flex()
        .flex_none()
        .items_center()
        .h(px(18.0))
        .px(px(6.0))
        .rounded(theme::RADIUS_SM)
        .bg(p.fill_soft)
        .child(tracked(&label.to_uppercase(), face))
}

/// Une ligne ; `selected` : en mode sélection, la case (cochée ou non) — le clic coche au lieu de lire.
pub fn row(episode: &FicheCard, current: bool, selected: Option<bool>, cx: &mut Context<MediaPage>) -> Stateful<Div> {
    let p = theme::palette();
    let id = SharedString::from(format!("detail.episode.{}", episode.id));
    let group = SharedString::from(format!("episode-{}", episode.id));
    let played = episode.watched;
    // La part vue, sur la vignette — jamais sous 1 %, jamais sur un épisode vu.
    let ratio =
        (!played && episode.progress_percent >= 1.0).then(|| (episode.progress_percent.min(100.0) / 100.0) as f32);
    let number = episode
        .index_number
        .map_or_else(|| "·".to_owned(), |number| format!("{number}"));
    let thumb = div()
        .relative()
        .flex_none()
        .w(px(THUMB.0))
        .h(px(THUMB.1))
        .rounded(theme::RADIUS_LG)
        .bg(p.surface_2)
        .child(
            ImageBox::new(
                SharedString::from(format!("episode-thumb-{}", episode.id)),
                episode.image_url.clone(),
            )
            .display_size(size(px(THUMB.0), px(THUMB.1)))
            .rounded(theme::RADIUS_LG),
        )
        .children(ratio.map(|ratio| {
            // `.gauge` : 4 de haut, sur son voile (`rgba(11, 11, 12, 0.62)`), au dégradé de jauge.
            div()
                .absolute()
                .left(px(8.0))
                .right(px(8.0))
                .bottom(px(8.0))
                .h(px(4.0))
                .rounded(px(2.0))
                .bg(theme::hex_alpha(0x0B0B0C, 0.62))
                .child(
                    div()
                        .h_full()
                        .w(gpui::relative(ratio))
                        .rounded(px(2.0))
                        .bg(theme::gauge_gradient()),
                )
        }));
    let title_line = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(10.0))
        .gap_y(px(4.0))
        .child(
            div()
                .min_w_0()
                // `text-[15px] leading-snug`.
                .text_size(px(15.0))
                .line_height(px(20.625))
                .font_weight(if current {
                    theme::WEIGHT_BOLD
                } else {
                    theme::WEIGHT_SEMIBOLD
                })
                .text_color(p.text_primary)
                .child(episode.name.clone()),
        )
        .when(played, |line| {
            line.child(icon(Icon::CheckCircleFill, px(16.0), p.accent))
        })
        .when(current, |line| {
            // `.chip.chip-accent`.
            line.child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .h(px(24.0))
                    .px(px(8.0))
                    .rounded(theme::RADIUS_SM)
                    .bg(p.accent_soft)
                    .text_size(px(12.0))
                    .line_height(px(12.0))
                    .font_weight(theme::WEIGHT_SEMIBOLD)
                    .text_color(p.accent)
                    .child(i18n::tr("common:currentEpisode")),
            )
        });
    let runtime = episode
        .runtime_minutes
        .filter(|minutes| *minutes > 0.0)
        .map(|minutes| t!("common:minutesShort", count = minutes));
    let date = episode.premiere_date.as_deref().and_then(short_date);
    let meta = div()
        .mt(px(6.0))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(8.0))
        .gap_y(px(4.0))
        .text_size(px(12.0))
        .line_height(px(16.0))
        .text_color(caption())
        .children(runtime)
        .children(date)
        .children(episode.chips.iter().map(|chip| page_chip(&chip.text)))
        .children(episode.languages.as_ref().map(|languages| page_chip(&languages.text)));
    let info = div()
        .flex_1()
        .min_w_0()
        .py(px(2.0))
        .child(title_line)
        .children(
            episode
                .overview
                .clone()
                .filter(|text| !text.is_empty())
                .map(|overview| {
                    // `mt-1 line-clamp-2 max-w-[68ch] text-[13px] leading-relaxed`, coupé aux mots comme le web.
                    let face = Face::text(13.0, 21.125, theme::WEIGHT_NORMAL, 0.0, caption());
                    tracked_lines(&overview, face, OVERVIEW_WIDTH, 2).mt(px(4.0))
                }),
        )
        .child(meta);
    // La bascule « vu », au survol de la ligne seulement — toujours à sa place, rien ne bouge.
    let toggle_id = SharedString::from(format!("detail.episode-watched.{}", episode.id));
    let episode_id = episode.id.clone();
    let actions = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.0))
        .invisible()
        .group_hover(group.clone(), |style| style.visible())
        .child(
            // `title={watchedLabel}` (H-6) : ce que fera la bascule.
            div()
                .id(SharedString::from(format!("detail.episode-watched-tip.{}", episode.id)))
                .tooltip(tentacle_gpui_kit::components::tip(i18n::tr(if played {
                    "cards:markUnwatched"
                } else {
                    "cards:markWatched"
                })))
                .child(
                    IconButton::new(
                        toggle_id,
                        if played {
                            Icon::CheckCircleFill
                        } else {
                            Icon::CheckCircle
                        },
                    )
                    .size(ButtonSize::Small)
                    .on(played)
                    .on_click(cx.listener(move |page, _, _, cx| {
                        // Le clic du bouton n'est pas celui de la ligne : il ne lance pas la lecture.
                        cx.stop_propagation();
                        page.set_played(episode_id.clone(), !played, cx);
                    })),
                ),
        );
    let target = format!("/watch/{}", episode.id);
    div()
        .id(id.clone())
        .group(group)
        .relative()
        .children(bench::probe(id))
        .flex()
        .items_center()
        .gap(px(16.0))
        // `rounded-tile p-2.5`.
        .rounded(px(16.0))
        .p(px(10.0))
        .cursor_pointer()
        .map(|row| {
            if current {
                row.bg(p.surface_2)
            } else {
                row.hover(|style| style.bg(p.surface_2))
            }
        })
        .child(
            div()
                .flex()
                .flex_none()
                .justify_center()
                .w(px(24.0))
                .child(match selected {
                    Some(on) => tentacle_gpui_kit::components::check(on).into_any_element(),
                    None => div()
                        .font_family(theme::FONT_DISPLAY)
                        .text_size(px(15.0))
                        .line_height(px(15.0))
                        .font_weight(theme::WEIGHT_SEMIBOLD)
                        .text_color(p.text_tertiary)
                        .child(number)
                        .into_any_element(),
                }),
        )
        .child(thumb)
        .child(info)
        // Hors ligne, la bascule « vu » se tait : elle écrit au serveur.
        .children((selected.is_none() && !super::state::offline(cx)).then_some(actions))
        .map(|row| match selected {
            // En sélection, le clic coche (`onToggleSelect`).
            Some(_) => {
                let id = episode.id.clone();
                row.on_click(cx.listener(move |page, _, _, cx| page.toggle_selected(&id, cx)))
            }
            // La ligne entière lit (`lecteur/CONTRAT.md` § 2).
            None => row.on_click(move |_, _, cx| route::navigate(target.as_str(), cx)),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_date_d_un_episode() {
        // La langue du banc est le français.
        assert_eq!(
            short_date("2009-03-08T00:00:00.0000000Z").as_deref(),
            Some("08/03/2009")
        );
        assert_eq!(short_date("pas une date"), None);
    }
}
