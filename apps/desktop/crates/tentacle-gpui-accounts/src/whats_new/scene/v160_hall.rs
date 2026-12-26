//! 1.60 › « Regardez ensemble, dans votre salle » : l'écran allumé, les fauteuils et leurs visages, le chat à
//! côté. Quelqu'un arrive, on se parle, et le film part pour tout le monde. Noire en clair comme en sombre :
//! c'est une salle de cinéma (`social/wt/hall`, ses clartés).
use gpui::{
    AnyElement, BoxShadow, Div, IntoElement, ParentElement, Rgba, Styled, linear_color_stop, linear_gradient, point, px,
};
use tentacle_gpui_kit::theme::{SkinPalettes, oklch::oklch};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::art::{FILMS, Framing, LIGHTHOUSE, face, picture};
use super::faux::{WHITE, alpha, gesture, words};
use super::stage::{Motion, Stage};

/// Trois en place ; le quatrième arrive ; trois messages ; le film part.
pub static STEPS: &[u32] = &[900, 1000, 900, 1000, 1000, 2600];
/// Le pas où le film part.
pub const PLAYS: usize = 5;
const ARRIVES: usize = 1;

const SCREEN: (f32, f32, f32, f32) = (30.0, 20.0, 404.0, 172.0);
const SEAT: f32 = 92.0;
const FACE: f32 = 60.0;
const SEATS_AT: (f32, f32) = (30.0, 176.0);
const CHAT: (f32, f32, f32, f32) = (446.0, 20.0, 176.0, 320.0);

struct Inks {
    wall: Rgba,
    ink: Rgba,
    ink2: Rgba,
    seat: (Rgba, Rgba),
    free: Rgba,
    glow: Rgba,
}

impl Inks {
    fn of(stage: &Stage) -> Self {
        let skin = FILMS[LIGHTHOUSE].skin;
        let tone = |light: f32, chroma: f32| oklch(light, chroma, skin.hue, 1.0);
        let lit = stage.fade(|k| k >= PLAYS);
        Self {
            wall: tone(0.13, skin.chroma * 0.7),
            ink: tone(0.97, 0.01),
            ink2: tone(0.84, 0.03),
            seat: (tone(0.2, skin.chroma), tone(0.4 + 0.05 * lit, 0.13)),
            free: oklch(0.94, 0.03, skin.hue, 0.1),
            glow: oklch(0.62, 0.16, skin.hue, 0.34 + 0.2 * lit),
        }
    }
}

pub fn cinema_hall(stage: &Stage) -> Vec<AnyElement> {
    let inks = Inks::of(stage);
    let (x, y, w, h) = SCREEN;
    let rolling = stage.value(Motion::Film, |k| if k >= PLAYS { 1.0 } else { 0.0 });
    let framing = Framing {
        zoom: 1.0 + 0.12 * rolling,
        drift: 0.05 * rolling,
    };
    let light = BoxShadow {
        color: inks.glow.into(),
        offset: point(px(0.0), px(0.0)),
        blur_radius: stage.s(70.0),
        spread_radius: stage.s(8.0),
        inset: false,
    };
    let wall = stage
        .place(0.0, 0.0, 640.0, 360.0)
        .rounded(stage.s(stage.corner()))
        .bg(inks.wall);
    let mut out: Vec<AnyElement> = vec![
        wall.into_any_element(),
        picture(stage, LIGHTHOUSE, (x, y, w, h), 5.0, framing)
            .shadow(vec![light])
            .into_any_element(),
    ];
    let people = [
        (t!("watchTogether:you"), t!("watchTogether:host")),
        ("Lou".to_owned(), t!("watchTogether:seatReady")),
        ("Nina".to_owned(), t!("watchTogether:seatReady")),
        ("Sacha".to_owned(), t!("watchTogether:seatReady")),
    ];
    for (rank, (name, state)) in people.into_iter().enumerate() {
        out.push(seat(stage, rank, name, state, &inks).into_any_element());
    }
    out.push(chat(stage, &inks).into_any_element());
    out
}

/// Un fauteuil ; le dernier est libre, puis Sacha s'y assoit.
fn seat(stage: &Stage, rank: usize, name: String, state: String, inks: &Inks) -> Div {
    let here = if rank == 3 {
        stage.arrive(ARRIVES, 250.0, Motion::Spring)
    } else {
        1.0
    };
    let x = SEATS_AT.0 + rank as f32 * (SEAT + 12.0);
    let back = FACE - 13.0;
    let cloth = linear_gradient(
        0.0,
        linear_color_stop(inks.seat.0, 0.0),
        linear_color_stop(inks.seat.1, 1.0),
    );
    let side = (SEAT - FACE) / 2.0;
    let lit = stage.fade(|k| k >= PLAYS);
    let label = |y: f32, size: f32, weight, color, text: String| {
        words(stage, (4.0, y, SEAT - 8.0), size, weight, color, text).text_center()
    };
    let empty = stage
        .place(0.0, 0.0, SEAT, 170.0)
        .opacity(1.0 - here)
        .child(
            stage
                .place(side, 0.0, FACE, FACE)
                .rounded(stage.s(FACE / 2.0))
                .bg(alpha(inks.free, 1.6))
                .flex()
                .items_center()
                .justify_center()
                .child(icon(Icon::PlusBold, stage.s(20.0), inks.ink)),
        )
        .child(label(
            back + 22.0,
            11.5,
            theme::WEIGHT_650,
            inks.ink,
            t!("watchTogether:invite"),
        ))
        .child(label(
            back + 39.0,
            9.5,
            theme::WEIGHT_MEDIUM,
            inks.ink2,
            t!("watchTogether:seatFree"),
        ));
    let taken = stage
        .place(0.0, 0.0, SEAT, 170.0)
        .opacity(here)
        .child(
            face(stage, rank, side, 14.0 * (1.0 - here), FACE)
                .rounded(stage.s(FACE / 2.0))
                // L'anneau de la lecture : il s'allume quand le film part.
                .shadow(vec![BoxShadow {
                    color: alpha(theme::hex(0x4ade80), lit).into(),
                    offset: point(px(0.0), px(0.0)),
                    blur_radius: px(0.0),
                    spread_radius: stage.s(2.5),
                    inset: false,
                }]),
        )
        .child(label(back + 22.0, 11.5, theme::WEIGHT_650, inks.ink, name))
        .child(label(back + 39.0, 9.5, theme::WEIGHT_MEDIUM, inks.ink2, state));
    let dossier = |fill: gpui::Background, shown: f32| {
        stage
            .place(0.0, back, SEAT, 104.0)
            .rounded_t(stage.s(20.0))
            .rounded_b(stage.s(10.0))
            .bg(fill)
            .opacity(shown)
    };
    stage
        .place(x, SEATS_AT.1, SEAT, 170.0)
        .child(dossier(inks.free.into(), 1.0 - here))
        .child(dossier(cloth, here))
        .child(empty)
        .child(taken)
}

/// Le chat : des bulles qui montent, les miennes au dégradé des gestes.
fn chat(stage: &Stage, inks: &Inks) -> Div {
    let (x, y, w, h) = CHAT;
    let skin = FILMS[LIGHTHOUSE].skin;
    let p = skin.stage().dark();
    let said = [
        (2, 1, t!("watchTogether:chatHello"), 58.0),
        (3, 2, t!("watchTogether:chatPopcorn"), 118.0),
        (4, 0, t!("watchTogether:chatReady"), 178.0),
    ];
    let here = if stage.step() >= ARRIVES { 4 } else { 3 };
    let count = t!("watchTogether:chatInGroup", count = here);
    let bubbles = said.into_iter().map(|(from, who, text, top)| {
        let here = stage.arrive(from, 0.0, Motion::Spring);
        let mine = who == 0;
        let fill = if mine { gesture(skin) } else { p.fill_medium.into() };
        let bubble = stage
            .place(0.0, 0.0, 0.0, 30.0)
            .w_auto()
            .px(stage.s(9.0))
            .flex()
            .items_center()
            .rounded(stage.s(14.0))
            .bg(fill)
            .text_size(stage.s(9.8))
            .text_color(theme::hex(WHITE))
            .whitespace_nowrap()
            .child(text);
        let row = stage.place(0.0, top + 12.0 * (1.0 - here), w, 34.0).opacity(here);
        if mine {
            row.child(bubble.left_auto().right(stage.s(12.0)))
        } else {
            row.child(face(stage, who, 11.0, 5.0, 22.0))
                .child(bubble.left(stage.s(39.0)))
        }
    });
    stage
        .place(x, y, w, h)
        .rounded(stage.s(16.0))
        .bg(p.surface_1)
        .border_1()
        .border_color(p.border_subtle)
        .child(words(
            stage,
            (14.0, 13.0, w - 28.0),
            12.5,
            theme::WEIGHT_650,
            inks.ink,
            t!("watchTogether:chatTitle"),
        ))
        .child(words(
            stage,
            (14.0, 31.0, w - 28.0),
            9.5,
            theme::WEIGHT_MEDIUM,
            p.text_tertiary,
            count,
        ))
        .children(bubbles)
        .child(
            stage
                .place(11.0, h - 43.0, w - 22.0, 32.0)
                .rounded(stage.s(16.0))
                .bg(p.fill_soft)
                .child(words(
                    stage,
                    (13.0, 8.5, w - 70.0),
                    10.5,
                    theme::WEIGHT_MEDIUM,
                    p.text_tertiary,
                    t!("watchTogether:chatPlaceholder"),
                ))
                .child(
                    stage
                        .place(w - 22.0 - 28.0, 4.0, 24.0, 24.0)
                        .rounded(stage.s(12.0))
                        .bg(gesture(skin))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon(Icon::PaperPlaneRightFill, stage.s(11.0), theme::hex(WHITE))),
                ),
        )
}
