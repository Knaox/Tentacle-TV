//! 1.60 › « Un lecteur qui s'efface » : les commandes s'en vont, il ne reste que le film ; la souris revient,
//! la barre n'est qu'un trait, et les épisodes montent du pied en grandes images.
use gpui::{AnyElement, Div, IntoElement, ParentElement, Styled};
use tentacle_gpui_kit::{Icon, t, theme};

use super::art::{BALLOONS, DUNES, Framing, SAIL, VOLCANO, WHEAT, picture};
use super::faux::{WHITE, alpha, cursor, headline, pill, round, veil, words};
use super::stage::{Motion, Stage};

/// Les commandes ; plus rien que le film ; la souris revient et vise les épisodes ; ils montent ; elle en vise un.
pub static STEPS: &[u32] = &[1100, 2600, 1000, 1500, 2200];
/// Le pas où le film est seul.
pub const PLAYS: usize = 1;
const SHELF: usize = 3;

const SIDE: f32 = 24.0;
const BAR: f32 = 316.0;
const CARD: (f32, f32) = (148.0, 83.0);
const EPISODES: [(usize, &str, i64); 5] = [
    (BALLOONS, "mueSettings:news.scene.episode1", 48),
    (DUNES, "mueSettings:news.scene.episode2", 21),
    (SAIL, "mueSettings:news.scene.episode3", 52),
    (WHEAT, "mueSettings:news.scene.episode4", 49),
    (VOLCANO, "mueSettings:news.scene.episode5", 55),
];
const PLAYING: usize = 1;

pub fn quiet_player(stage: &Stage) -> Vec<AnyElement> {
    let rolling = stage.value(Motion::Film, |k| if k >= PLAYS { 1.0 } else { 0.0 });
    let framing = Framing {
        zoom: 1.0 + 0.1 * rolling,
        drift: 0.03 * rolling,
    };
    let shown = stage.fade(|k| k != PLAYS);
    let shelf = stage.value(Motion::Spring, |k| if k >= SHELF { 1.0 } else { 0.0 });
    let night = |a: f32| theme::hex_alpha(0x0b0505, a);
    let corner = stage.s(stage.corner());
    let mut out: Vec<AnyElement> = vec![
        picture(stage, DUNES, (0.0, 0.0, 640.0, 360.0), stage.corner(), framing).into_any_element(),
        stage
            .place(0.0, 0.0, 640.0, 120.0)
            .rounded_t(corner)
            .bg(veil(0.0, night(0.0), night(0.5)))
            .opacity(shown)
            .into_any_element(),
        stage
            .place(0.0, 240.0, 640.0, 120.0)
            .rounded_b(corner)
            .bg(veil(0.0, night(0.72), night(0.0)))
            .opacity(shown)
            .into_any_element(),
        // La nuit sous le rayon : elle naît de rien, et rien n'est posé sur le haut du film.
        stage
            .place(0.0, 92.0, 640.0, 268.0)
            .rounded_b(corner)
            .bg(veil(0.0, night(0.96), night(0.0)))
            .opacity(shelf)
            .into_any_element(),
    ];
    out.push(top(stage).opacity(shown).into_any_element());
    out.push(foot(stage, rolling).opacity(shown).into_any_element());
    out.push(episodes(stage, shelf).into_any_element());
    let opener = (496.0, 344.0);
    out.push(cursor(
        stage,
        |k| match k {
            0 => (380.0, 214.0),
            1 => (380.0, 226.0),
            2 | 3 => opener,
            _ => (SIDE + 2.0 * (CARD.0 + 12.0) + 84.0, 236.0),
        },
        |k| k == SHELF,
        |k| k != PLAYS,
    ));
    out
}

fn top(stage: &Stage) -> Div {
    let white = theme::hex(WHITE);
    let episode = t!("mue:scene.episode", season = 1, episode = PLAYING + 1);
    stage
        .place(0.0, 0.0, 640.0, 80.0)
        .child(round(
            stage,
            SIDE,
            22.0,
            30.0,
            Icon::ArrowLeft,
            theme::scrim_media(0.42),
            white,
        ))
        .child(headline(
            stage,
            (SIDE + 42.0, 18.0, 400.0),
            25.0,
            white,
            t!("mueSettings:news.scene.dunes"),
        ))
        .child(words(
            stage,
            (SIDE + 42.0, 45.0, 300.0),
            11.0,
            theme::WEIGHT_MEDIUM,
            alpha(white, 0.8),
            episode,
        ))
}

/// La barre, un trait blanc de rien du tout, et les commandes.
fn foot(stage: &Stage, rolling: f32) -> Div {
    let white = theme::hex(WHITE);
    let width = 640.0 - SIDE * 2.0;
    let track = |from: f32, to: f32, a: f32| {
        stage
            .place(SIDE + width * from, BAR, width * (to - from), 3.0)
            .rounded(stage.s(1.5))
            .bg(alpha(white, a))
    };
    let seen = 0.42 + 0.02 * rolling;
    let left = [Icon::PauseFill, Icon::SeekBackGlyph, Icon::SeekForwardGlyph];
    let right = [Icon::Queue, Icon::Subtitles, Icon::SpeakerHigh, Icon::CornersOut];
    let y = 328.0;
    stage
        .place(0.0, 0.0, 640.0, 360.0)
        // Les chapitres : de vraies coupures dans le trait.
        .child(track(0.0, 0.265, 1.0))
        .child(track(0.27, seen, 1.0))
        .child(track(seen, 0.605, 0.34))
        .child(track(0.61, 1.0, 0.34))
        .children(left.into_iter().enumerate().map(|(rank, glyph)| {
            round(
                stage,
                SIDE + rank as f32 * 30.0,
                y,
                24.0,
                glyph,
                theme::scrim_media(0.42),
                white,
            )
        }))
        .child(words(
            stage,
            (SIDE + 98.0, y + 4.0, 120.0),
            11.0,
            theme::WEIGHT_SEMIBOLD,
            white,
            "20:12 / 48:30",
        ))
        .children(right.into_iter().enumerate().map(|(rank, glyph)| {
            let x = 640.0 - SIDE - 24.0 - (3 - rank) as f32 * 30.0;
            let on = rank == 0 && stage.step() >= SHELF;
            let (fill, ink) = if on {
                (white, theme::hex(0x141416))
            } else {
                (theme::scrim_media(0.42), white)
            };
            round(stage, x, y, 24.0, glyph, fill, ink)
        }))
}

/// Le rayon : la ligne des saisons, puis de grandes images, l'une après l'autre.
fn episodes(stage: &Stage, shelf: f32) -> Div {
    let white = theme::hex(WHITE);
    let (w, h) = CARD;
    let aimed = stage.fade(|k| k > SHELF);
    let seasons = (1..=3).map(|season| {
        let on = season == 1;
        let x = SIDE + (season - 1) as f32 * 66.0;
        words(
            stage,
            (x, 160.0, 64.0),
            11.0,
            theme::WEIGHT_650,
            alpha(white, if on { 1.0 } else { 0.6 }),
            t!("whatsNew:sceneSeason", number = season),
        )
    });
    let underline = stage.place(SIDE, 178.0, 42.0, 2.0).rounded(stage.s(1.0)).bg(white);
    let cards = EPISODES.iter().enumerate().map(|(rank, &(film, name, minutes))| {
        let here = stage.arrive(SHELF, 60.0 + rank as f32 * 55.0, Motion::Spring);
        let x = rank as f32 * (w + 12.0);
        let playing = rank == PLAYING;
        let lift = if rank == 2 { aimed } else { 0.0 };
        let zoom = Framing {
            zoom: 1.0 + 0.06 * lift,
            drift: 0.0,
        };
        let meta = if playing {
            t!("player:chrome.episodes.left", count = minutes)
        } else {
            t!("mueDiscover:minutes", count = minutes)
        };
        let label = format!("{}. {}", rank + 1, t!(name));
        let ring = stage
            .place(-4.0, -4.0, w + 8.0, h + 8.0)
            .rounded(stage.s(12.0))
            .border(stage.s(2.0))
            .border_color(alpha(white, if playing { 1.0 } else { 0.0 }));
        let live = playing.then(|| {
            stage
                .place(8.0, h - 9.0, w - 16.0, 3.0)
                .rounded(stage.s(1.5))
                .bg(alpha(white, 0.3))
                .child(
                    stage
                        .place(0.0, 0.0, (w - 16.0) * 0.56, 3.0)
                        .rounded(stage.s(1.5))
                        .bg(white),
                )
        });
        let tag = playing.then(|| {
            let label = t!("common:inProgress");
            pill(
                stage,
                (7.0, 7.0, 18.0),
                Some(Icon::PlayFill),
                label,
                white.into(),
                theme::hex(0x141416),
            )
        });
        stage
            .place(SIDE + x, 194.0 + 26.0 * (1.0 - here), w, h + 34.0)
            .opacity(here)
            .child(ring)
            .child(picture(stage, film, (0.0, 0.0, w, h), 8.0, zoom))
            .children(live)
            .children(tag)
            .child(words(stage, (0.0, h + 7.0, w), 11.0, theme::WEIGHT_650, white, label))
            .child(words(
                stage,
                (0.0, h + 21.0, w),
                9.5,
                theme::WEIGHT_MEDIUM,
                alpha(white, 0.66),
                meta,
            ))
    });
    stage
        .place(0.0, 0.0, 640.0, 360.0)
        .child(
            stage
                .place(0.0, 10.0 * (1.0 - shelf), 640.0, 200.0)
                .opacity(shelf.clamp(0.0, 1.0))
                .children(seasons)
                .child(underline),
        )
        .children(cards)
}
