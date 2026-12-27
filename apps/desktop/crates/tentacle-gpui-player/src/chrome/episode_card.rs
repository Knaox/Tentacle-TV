//! UN ÉPISODE du rayon : une grande image, son numéro et son titre, ce qu'il en reste.
//!
//! D'un coup d'œil : celui qu'on regarde est cerclé de blanc et avance avec le film ; un épisode vu s'éteint sous sa
//! coche ; les autres sont en pleine lumière. Le pointeur posé dessus, son résumé paraît sur l'image — jamais avant :
//! il peut en dire trop.

use std::sync::Arc;

use gpui::{App, Div, ElementId, ParentElement, SharedString, Stateful, Styled, Window, div, prelude::*, px};
use tentacle_client::PlaybackEpisodesRow;
use tentacle_gpui_kit::motion::HoverTrack;
use tentacle_gpui_kit::theme::{self, WEIGHT_650, WEIGHT_SEMIBOLD, hex_alpha};
use tentacle_gpui_kit::{bench, cards, motion, t};

use super::episode_picture::{RADIUS, picture};
use super::shelf::{META_LINE, Shelf, TITLE_LINE, WORDS_GAP};
use super::tokens::{HOVER, fg, fg_2, fg_3, tabular_nums};

/// L'anneau de l'épisode en cours : son trait, l'air entre lui et l'image.
const RING: f32 = 2.0;
const RING_GAP: f32 = 3.0;

/// Ce que la carte montre en plus de l'épisode.
#[derive(Default)]
pub struct Extra {
    /// L'image en grand ; celle du moteur (240 de large) en attendant.
    pub picture: Option<String>,
    /// L'épisode en cours : la part lue, telle que le lecteur la connaît.
    pub live: Option<f32>,
    /// Le résumé, et ce qu'on en voit (0 à 1).
    pub summary: Option<SharedString>,
    pub told: f32,
}

/// « S04E06 » → « 6 ». PUR.
pub fn number(code: &str) -> Option<u32> {
    code.rsplit_once('E')?.1.parse().ok()
}

/// Les minutes d'une durée du moteur (« 45min », « 1h 05min »). PUR.
pub fn minutes(label: &str) -> Option<u32> {
    let whole = label.strip_suffix("min")?;
    match whole.split_once('h') {
        Some((hours, minutes)) => Some(hours.trim().parse::<u32>().ok()? * 60 + minutes.trim().parse::<u32>().ok()?),
        None => whole.trim().parse().ok(),
    }
}

/// La part vue, de 0 à 1 ; `None` : pas commencé, ou vu.
pub fn part(episode: &PlaybackEpisodesRow, live: Option<f32>) -> Option<f32> {
    let part = live.or(episode.progress_percent.map(|percent| percent as f32 / 100.0))?;
    (part > 0.0).then(|| part.min(1.0))
}

/// La ligne sous le titre : ce qui reste d'un épisode commencé, sinon sa durée.
fn meta(episode: &PlaybackEpisodesRow, live: Option<f32>) -> Option<SharedString> {
    let runtime = episode.runtime.as_deref()?;
    let left = part(episode, live)
        .zip(minutes(runtime))
        .map(|(part, minutes)| (minutes as f32 * (1.0 - part)).ceil() as u32);
    Some(match left {
        Some(left) if left > 0 => t!("player:chrome.episodes.left", count = left).into(),
        _ => cards::spaced(runtime).into(),
    })
}

/// « 6. Le Phare ».
pub fn numbered(episode: &PlaybackEpisodesRow) -> String {
    match number(&episode.code) {
        Some(number) => format!("{number}. {}", episode.title),
        None => episode.title.clone(),
    }
}

/// Un titre trop long pour sa ligne : il se lit en entier sur l'image, quand on s'y arrête. (15 points : environ 7,6
/// par signe.)
pub fn overflows(title: &str, shelf: Shelf) -> bool {
    title.chars().count() as f32 * 7.6 > shelf.card
}

/// La carte, sans ses gestes ; rend aussi l'écoute de son survol, à appeler de celle qu'on pose.
pub fn episode_card(
    episode: &PlaybackEpisodesRow,
    extra: Extra,
    shelf: Shelf,
    window: &mut Window,
    cx: &mut App,
) -> (Stateful<Div>, HoverTrack) {
    let id = ElementId::Name(format!("player-episode-{}", episode.item_id).into());
    let key = ElementId::NamedChild(Arc::new(id.clone()), "hover".into());
    let (level, track) = motion::hover(key, (HOVER, HOVER), theme::ease_css(), window, cx);
    let seen = episode.watched && !episode.playing;
    let title = numbered(episode);
    let quiet = if seen { fg_3() } else { fg() };
    let outside = -(RING + RING_GAP);
    let ring = episode.playing.then(|| {
        div()
            .absolute()
            .top(px(outside))
            .left(px(outside))
            .w(px(shelf.card - 2.0 * outside))
            .h(px(shelf.picture() - 2.0 * outside))
            .rounded(px(RADIUS - outside))
            .border(px(RING))
            .border_color(fg())
    });
    let card = div()
        .id(id)
        .relative()
        .flex_none()
        .w(px(shelf.card))
        .h(px(shelf.card_height()))
        .cursor_pointer()
        .children(bench::probe(format!("episode.{}", episode.code)))
        .children(ring)
        .child(picture(episode, &extra, shelf, level))
        .child(
            div()
                .mt(px(WORDS_GAP))
                .text_size(px(15.0))
                .line_height(px(TITLE_LINE))
                .font_weight(if episode.playing { WEIGHT_650 } else { WEIGHT_SEMIBOLD })
                .text_color(motion::mix_rgba(quiet, fg(), level))
                .truncate()
                .child(SharedString::from(title)),
        )
        .children(meta(episode, extra.live).map(|meta| {
            div()
                .text_size(px(13.0))
                .line_height(px(META_LINE))
                .font_features(tabular_nums())
                .text_color(if episode.playing { fg_2() } else { fg_3() })
                .child(meta)
        }));
    (card, track)
}

/// La place d'une carte qu'on attend encore.
pub fn ghost(shelf: Shelf) -> Div {
    let bar = |width: f32| {
        div()
            .h(px(10.0))
            .w(px(width))
            .rounded(px(5.0))
            .bg(hex_alpha(0xFFFFFF, 0.1))
    };
    div()
        .flex_none()
        .w(px(shelf.card))
        .h(px(shelf.card_height()))
        .child(
            div()
                .h(px(shelf.picture()))
                .rounded(px(RADIUS))
                .bg(hex_alpha(0xFFFFFF, 0.08)),
        )
        .child(bar(shelf.card * 0.62).mt(px(WORDS_GAP + 5.0)))
        .child(bar(56.0).mt(px(12.0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(runtime: Option<&str>, percent: Option<f64>) -> PlaybackEpisodesRow {
        PlaybackEpisodesRow {
            item_id: "a".into(),
            code: "S04E06".into(),
            title: "Le Phare".into(),
            runtime: runtime.map(str::to_owned),
            image_url: None,
            progress_percent: percent,
            watched: false,
            playing: false,
            number: None,
            remaining_minutes: None,
            overview: None,
        }
    }

    #[test]
    fn the_number_and_the_length_are_read_from_the_engine() {
        assert_eq!(number("S04E06"), Some(6));
        assert_eq!(number("S01E112"), Some(112));
        assert_eq!(number("E3"), Some(3));
        assert_eq!(number(""), None);
        assert_eq!(minutes("45min"), Some(45));
        assert_eq!(minutes("1h 05min"), Some(65));
        assert_eq!(minutes("2 h 08"), None);
    }

    #[test]
    fn a_started_episode_says_what_is_left() {
        assert_eq!(part(&row(Some("40min"), Some(25.0)), None), Some(0.25));
        // Celui qu'on regarde : ce que le lecteur sait, pas ce que le serveur a retenu.
        assert_eq!(part(&row(Some("40min"), Some(25.0)), Some(0.5)), Some(0.5));
        assert_eq!(part(&row(Some("40min"), None), None), None);
        assert_eq!(meta(&row(None, Some(25.0)), None), None);
        assert_eq!(meta(&row(Some("40min"), None), None).as_deref(), Some("40 min"));
    }
}
