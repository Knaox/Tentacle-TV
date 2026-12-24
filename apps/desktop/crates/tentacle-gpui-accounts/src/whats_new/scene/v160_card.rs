//! 1.60 › « Une affiche s'ouvre sous la souris » : une rangée. Le pointeur se pose, la carte se déroule, ses
//! voisines s'écartent avec leur légende ; puis la bande-annonce joue dedans, sans que rien d'autre ne bouge.
use gpui::{AnyElement, Div, IntoElement, ParentElement, Styled};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::art::{CLEARING, FILMS, Framing, LIGHTHOUSE, PLANET, SAIL, WHALE, picture, picture_cut, ribbon};
use super::faux::{WHITE, alpha, cursor, gesture, headline, line, pill, round, words};
use super::stage::{Motion, Stage, palette_of};

/// Au repos ; le pointeur arrive ; la carte s'ouvre ; la vidéo joue ; il va au bouton.
pub static STEPS: &[u32] = &[900, 650, 1300, 2600, 1700];
/// Le pas où la vidéo joue.
pub const PLAYS: usize = 3;

const ROW: [usize; 5] = [WHALE, PLANET, SAIL, CLEARING, LIGHTHOUSE];
const OPENS: usize = 1;
const LEFT: f32 = 26.0;
const TOP: f32 = 84.0;
const CARD: (f32, f32) = (134.0, 201.0);
const GAP: f32 = 14.0;
const OPEN: f32 = 357.0;
const PAD: f32 = 16.0;

pub fn opening_card(stage: &Stage) -> Vec<AnyElement> {
    let p = palette_of(FILMS[PLANET].skin);
    let ground = stage
        .place(0.0, 0.0, 640.0, 360.0)
        .rounded(stage.s(stage.corner()))
        .bg(p.surface_0);
    let mut out: Vec<AnyElement> = vec![ground.into_any_element()];
    out.push(headline(stage, (LEFT, 34.0, 300.0), 27.0, p.text_primary, t!("reco:rowDiscover")).into_any_element());
    let open = stage.value(Motion::Spring, |k| if k >= 2 { 1.0 } else { 0.0 });
    let (w, h) = CARD;
    let grown = (OPEN - w) * open;
    for (rank, &film) in ROW.iter().enumerate() {
        let push = if rank > OPENS { grown } else { 0.0 };
        let x = LEFT + rank as f32 * (w + GAP) + push;
        let width = if rank == OPENS { w + grown } else { w };
        if x > 640.0 {
            continue;
        }
        out.push(line(stage, x, TOP + h + 14.0, 78.0, p.fill_strong).into_any_element());
        out.push(line(stage, x, TOP + h + 27.0, 40.0, p.fill_soft).into_any_element());
        if rank == OPENS {
            out.push(opened(stage, x, width, open).into_any_element());
        } else {
            out.push(picture(stage, film, (x, TOP, w, h), 11.0, Framing::REST).into_any_element());
        }
    }
    let card = LEFT + w + GAP;
    out.push(cursor(
        stage,
        |k| match k {
            0 => (330.0, 336.0),
            1 | 2 => (card + 78.0, TOP + 118.0),
            3 => (card + 84.0, TOP + 124.0),
            _ => (card + w + PAD + 34.0, TOP + h - 28.0),
        },
        |_| false,
        |k| k > 0,
    ));
    out
}

/// La carte : son affiche, le volet qui se déroule à sa droite, puis la vidéo sur le tout.
fn opened(stage: &Stage, x: f32, width: f32, open: f32) -> Div {
    let film = &FILMS[PLANET];
    let p = palette_of(film.skin);
    let (w, h) = CARD;
    let plays = stage.fade(|k| k >= PLAYS);
    // Le bord de l'affiche qui touche le volet se redresse quand il se déroule.
    let fold = 11.0 * (1.0 - open).clamp(0.0, 1.0);
    let told = ((open - 0.45) / 0.55).clamp(0.0, 1.0);
    // Sur la vidéo, l'encre est blanche ; sur le volet, celle du film.
    let ink = if plays > 0.5 { theme::hex(WHITE) } else { p.text_primary };
    let rolling = stage.value(Motion::Film, |k| if k >= PLAYS { 1.0 } else { 0.0 });
    let still = Framing {
        zoom: 1.12 + 0.12 * rolling,
        drift: 0.05 + 0.02 * rolling,
    };
    let (left, room) = (w + PAD, OPEN - w - PAD * 2.0);
    let facts = format!("2026 · {}", t!("mueDiscover:hours", hours = 1, minutes = "52"));
    let flap = stage
        .place(0.0, 0.0, OPEN, h)
        .opacity(told)
        .child(headline(
            stage,
            (left, 16.0, room),
            26.0,
            ink,
            t!("mueSettings:news.scene.planet"),
        ))
        .child(
            words(
                stage,
                (left, 48.0, room),
                10.5,
                theme::WEIGHT_MEDIUM,
                alpha(ink, 0.8),
                facts,
            )
            .opacity(1.0 - plays),
        )
        .child(
            stage
                .place(0.0, 0.0, OPEN, h)
                .opacity(1.0 - plays)
                .child(line(stage, left, 76.0, room - 12.0, alpha(ink, 0.3)))
                .child(line(stage, left, 90.0, room - 40.0, alpha(ink, 0.3)))
                .child(line(stage, left, 104.0, room - 78.0, alpha(ink, 0.3)))
                .child(ribbon(stage, PLANET, (left, 130.0, room, 4.0), 1.0)),
        )
        .child(pill(
            stage,
            (left, h - 45.0, 29.0),
            Some(Icon::PlayFill),
            t!("mueDetail:play"),
            gesture(film.skin),
            theme::hex(WHITE),
        ))
        .children(
            [Icon::BookmarkSimple, Icon::Heart]
                .into_iter()
                .enumerate()
                .map(|(rank, glyph)| {
                    let fill = if plays > 0.5 {
                        theme::scrim_media(0.42)
                    } else {
                        p.fill_medium
                    };
                    round(
                        stage,
                        left + 82.0 + rank as f32 * 35.0,
                        h - 45.0,
                        29.0,
                        glyph,
                        fill,
                        ink,
                    )
                }),
        );
    stage
        .place(x, TOP, width, h)
        .rounded(stage.s(11.0))
        .overflow_hidden()
        .bg(if theme::reads_light() {
            p.surface_dropdown
        } else {
            p.surface_2
        })
        .shadow(theme::box_shadow(theme::shadows().elev_2))
        .child(picture_cut(
            stage,
            PLANET,
            (0.0, 0.0, w, h),
            [11.0, fold, fold, 11.0],
            Framing::REST,
        ))
        .child(picture(stage, PLANET, (0.0, 0.0, width, h), 11.0, still).opacity(plays))
        .child(flap)
        .child(
            stage
                .place(width - 32.0, 10.0, 22.0, 22.0)
                .opacity(plays)
                .rounded(stage.s(11.0))
                .bg(theme::scrim_media(0.42))
                .flex()
                .items_center()
                .justify_center()
                .child(icon(Icon::SpeakerHigh, stage.s(11.0), theme::hex(WHITE))),
        )
}
