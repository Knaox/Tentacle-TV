//! L'APERÇU d'« Intros, résumés et génériques » : le pied du lecteur, sur l'image d'un titre de la bibliothèque. Sa barre
//! fine, ses deux passages coupés dedans, et au-dessus de chacun ce que les choix du dessous y font — rien, un bouton,
//! un saut. Le lecteur est sombre dans les deux thèmes : son aperçu aussi.
use gpui::{
    AnyElement, Div, IntoElement, ParentElement, Styled, div, linear_color_stop, linear_gradient, prelude::*, px,
    relative,
};
use tentacle_client::WhatsNewScenePoster;
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::theme::{self, hex, hex_alpha};
use tentacle_gpui_kit::{Icon, icon, t};

const HEIGHT: f32 = 132.0;
const RADIUS: f32 = 14.0;
/// La barre : son épaisseur, sa place au pied, ses marges.
const LINE: f32 = 4.0;
const FOOT: f32 = 20.0;
const SIDE: f32 = 20.0;
/// La coupure entre deux morceaux de la barre.
const CUT: f32 = 1.5;

/// Un passage : son début, sa largeur (parts du film), ce qui s'écrit au-dessus.
struct Passage<'a> {
    left: f32,
    width: f32,
    label: String,
    action: &'a str,
}

/// Un morceau de la barre, de `from` à `to` (parts du film).
fn piece(from: f32, to: f32, alpha: f32) -> Div {
    let (first, last) = (from <= 0.0, to >= 1.0);
    let round = |outer: bool| px(if outer { LINE / 2.0 } else { 1.0 });
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .left(relative(from))
        .w(relative(to - from))
        .when(!first, |piece| piece.pl(px(CUT)))
        .when(!last, |piece| piece.pr(px(CUT)))
        .child(
            div()
                .size_full()
                .rounded_l(round(first))
                .rounded_r(round(last))
                .bg(hex_alpha(0xFFFFFF, alpha)),
        )
}

/// Ce que le lecteur fait du passage : une pastille au-dessus de lui — pleine quand il s'en charge seul.
fn told(passage: &Passage<'_>) -> Option<Div> {
    let alone = match passage.action {
        "auto" => true,
        "button" => false,
        _ => return None,
    };
    let (ground, ink) = if alone {
        (hex(0xFFFFFF), hex(0x131315))
    } else {
        (hex_alpha(0x141416, 0.82), hex(0xFFFFFF))
    };
    // Le générique touche la fin : sa pastille se cale au bout, elle ne déborde pas.
    let ends = passage.left + passage.width > 0.99;
    let place = div().absolute().bottom(px(FOOT + LINE + 12.0));
    let place = if ends {
        place.right(px(SIDE))
    } else {
        place.left(px(SIDE)).ml(relative(passage.left))
    };
    Some(
        place.child(
            div()
                .h(px(28.0))
                .px(px(12.0))
                .flex()
                .items_center()
                .gap(px(6.0))
                .rounded(theme::RADIUS_PILL)
                .bg(ground)
                .text_size(px(13.0))
                .line_height(px(18.0))
                .font_weight(theme::WEIGHT_650)
                .text_color(ink)
                .child(passage.label.clone())
                .children(alone.then(|| icon(Icon::SkipForwardFill, px(13.0), ink))),
        ),
    )
}

/// Le pied du lecteur sur l'image de ce titre ; sans titre, sur du graphite.
pub fn playback_preview(sample: Option<&WhatsNewScenePoster>, intro: &str, credits: &str) -> AnyElement {
    let picture = sample.and_then(|poster| Some((poster.id.clone(), poster.backdrop_url.clone()?)));
    let passages = [
        Passage {
            left: 0.03,
            width: 0.12,
            label: t!("mueSettings:playback.intro"),
            action: intro,
        },
        Passage {
            left: 0.84,
            width: 0.16,
            label: t!("mueSettings:playback.credits"),
            action: credits,
        },
    ];
    // Un passage que le lecteur saute seul s'éteint : on ne le verra pas.
    let light = |passage: &Passage<'_>| if passage.action == "auto" { 0.28 } else { 0.92 };
    let line = div()
        .absolute()
        .left(px(SIDE))
        .right(px(SIDE))
        .bottom(px(FOOT))
        .h(px(LINE))
        .child(piece(0.0, passages[0].left, 0.92))
        .child(piece(0.15, passages[1].left, 0.92))
        .children(
            passages
                .iter()
                .map(|passage| piece(passage.left, passage.left + passage.width, light(passage))),
        );
    div()
        .relative()
        .mt(px(8.0))
        .mb(px(6.0))
        .h(px(HEIGHT))
        .rounded(px(RADIUS))
        .bg(hex(0x1B1B1D))
        .children(picture.map(|(id, url)| {
            div().absolute().inset_0().child(
                ImageBox::new(format!("settings-player-{id}"), Some(url))
                    .rounded(px(RADIUS))
                    .placeholder(Placeholder::None),
            )
        }))
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(px(HEIGHT * 0.8))
                .rounded_b(px(RADIUS))
                .bg(linear_gradient(
                    180.0,
                    linear_color_stop(hex_alpha(0x060607, 0.0), 0.0),
                    linear_color_stop(hex_alpha(0x060607, 0.86), 1.0),
                )),
        )
        .child(line)
        .children(passages.iter().filter_map(told))
        .into_any_element()
}
