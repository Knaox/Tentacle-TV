//! UNE LIGNE D'ÉPISODE (`.ep`) : la grande vignette, le numéro à la couleur vive, le titre en D2, le
//! résumé, puis la durée, la date, ce qu'il reste, « Sur cet appareil ». La ligne entière lit ; à droite,
//! ses gestes (`episode_actions`).
use gpui::{Context, Div, SharedString, Stateful, Window, div, prelude::*, px, size};
use tentacle_client::FicheCard;
use tentacle_gpui_kit::components::{TitleSize, Tone, check, tag, title};
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme::{self, WEIGHT_650, WEIGHT_BOLD};
use tentacle_gpui_kit::{bench, comeback, i18n, route, t};

use super::MediaPage;
use super::facts::duration;
use super::geometry::Geometry;
use crate::text::{Face, tracked_lines};

/// Les cotes d'une ligne : elles ont toutes la même hauteur (`episode_list`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub thumb: (f32, f32),
    pub row: f32,
}

const PAD: f32 = 14.0;
const GAP: f32 = 26.0;
/// La place des gestes, à droite.
const GESTURES: f32 = 162.0;

impl Shape {
    pub fn of(geometry: &Geometry) -> Self {
        let width = if geometry.narrow() { 220.0 } else { 300.0 };
        let height = (width * 9.0 / 16.0_f32).round();
        Self {
            thumb: (width, height),
            row: height + 2.0 * PAD,
        }
    }

    /// Ce qui reste au texte.
    fn text(&self, geometry: &Geometry) -> f32 {
        (geometry.content() - self.thumb.0 - 2.0 * GAP - GESTURES).max(120.0)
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

/// Les minutes qui restent d'un épisode entamé.
fn left(episode: &FicheCard) -> Option<u32> {
    let minutes = episode.runtime_minutes.filter(|minutes| *minutes > 0.0)?;
    (!episode.watched && episode.progress_percent >= 1.0).then(|| {
        (minutes * (1.0 - episode.progress_percent.min(100.0) / 100.0))
            .ceil()
            .max(1.0) as u32
    })
}

/// Une ligne ; `selected` : en mode sélection, la case (cochée ou non) — le clic coche au lieu de lire ;
/// `kept` : le fichier gardé sur l'appareil ; `in_flight` : l'épisode est en route vers lui (K-3).
pub fn row(
    page: &MediaPage,
    episode: &FicheCard,
    (current, selected): (bool, Option<bool>),
    (kept, in_flight): (Option<i64>, bool),
    geometry: &Geometry,
    (window, cx): (&Window, &mut Context<MediaPage>),
) -> Stateful<Div> {
    let p = theme::palette();
    let id = SharedString::from(format!("detail.episode.{}", episode.id));
    let shape = Shape::of(geometry);
    let (width, height) = shape.thumb;
    let room = shape.text(geometry);
    let radius = px(13.0);
    let thumb = div()
        .relative()
        .flex_none()
        .w(px(width))
        .h(px(height))
        .rounded(radius)
        .bg(p.surface_2)
        .child(
            ImageBox::new(
                SharedString::from(format!("episode-thumb-{}", episode.id)),
                episode.image_url.clone(),
            )
            .display_size(size(px(width), px(height)))
            .rounded(radius),
        )
        .children(comeback::halo(&episode.id, radius, cx));
    let scale = theme::title(TitleSize::D2, window);
    let number = episode.index_number.map(|number| format!("{number}"));
    let number_width = number.as_ref().map_or(0.0, |number| 22.0 * number.len() as f32 + 14.0);
    let heading = div()
        .flex()
        .items_end()
        .gap(px(14.0))
        .children(number.map(|number| {
            div()
                .flex_none()
                // Le même dessin que le titre à côté.
                .font_family(theme::title_family(scale.size))
                .font_weight(WEIGHT_BOLD)
                .text_size(scale.size * 0.88)
                .line_height(scale.line_height)
                .text_color(p.accent)
                .child(number)
        }))
        .child(
            div()
                .min_w_0()
                .text_color(p.text_primary)
                .child(title(episode.name.clone(), TitleSize::D2).max_width(px((room - number_width).max(80.0)))),
        );
    let overview = (episode.overview.clone().filter(|text| !text.is_empty())).map(|overview| {
        let face = Face::text(15.0, 22.5, theme::WEIGHT_NORMAL, 0.0, p.text_secondary);
        tracked_lines(&overview, face, room.min(577.0), 2).mt(px(6.0))
    });
    let date = episode.premiere_date.as_deref().and_then(short_date);
    let remaining = left(episode).map(|minutes| {
        div()
            .font_weight(WEIGHT_650)
            .text_color(p.accent)
            .child(t!("mueDetail:episodeLeft", count = minutes))
    });
    let state = if kept.is_some() {
        Some(tag(i18n::tr("cards:status.onDevice"), Tone::Success))
    } else {
        in_flight.then(|| tag(i18n::tr("downloads:statusDownloading"), Tone::Neutral))
    };
    let meta = div()
        .mt(px(10.0))
        .h(px(22.0))
        .overflow_hidden()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(14.0))
        .text_size(px(15.0))
        .line_height(px(22.0))
        .text_color(p.text_tertiary)
        .children(episode.runtime_minutes.filter(|minutes| *minutes > 0.0).map(duration))
        .children(date)
        .children(current.then(|| tag(i18n::tr("common:currentEpisode"), Tone::Key)))
        .children(state)
        .children(remaining)
        .children(episode.chips.iter().map(|chip| tag(chip.text.clone(), Tone::Neutral)))
        .children((episode.languages.as_ref()).map(|languages| tag(languages.text.clone(), Tone::Neutral)));
    let gestures = (selected.is_none()).then(|| super::episode_actions::gestures(page, episode, (kept, in_flight), cx));
    let target = format!("/watch/{}", episode.id);
    div()
        .id(id.clone())
        .relative()
        .children(bench::probe(id))
        .h(px(shape.row))
        .w_full()
        .p(px(PAD))
        .flex()
        .items_center()
        .gap(px(GAP))
        .rounded(px(20.0))
        .cursor_pointer()
        .map(|row| match (selected, current) {
            (Some(true), _) => row.bg(p.accent_soft),
            (_, true) => row.bg(p.fill_faint).hover(|style| style.bg(p.fill_subtle)),
            _ => row.hover(|style| style.bg(p.fill_subtle)),
        })
        .children(selected.map(check))
        .child(thumb)
        .child(div().flex_1().min_w_0().child(heading).children(overview).child(meta))
        .children(gestures)
        .map(|row| match selected {
            // En sélection, le clic coche.
            Some(_) => {
                let id = episode.id.clone();
                row.on_click(cx.listener(move |page, _, _, cx| page.toggle_selected(&id, cx)))
            }
            None => row.on_click(move |_, _, cx| route::navigate(target.as_str(), cx)),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_date_of_an_episode() {
        // La langue du banc est le français.
        assert_eq!(
            short_date("2009-03-08T00:00:00.0000000Z").as_deref(),
            Some("08/03/2009")
        );
        assert_eq!(short_date("pas une date"), None);
    }
}
