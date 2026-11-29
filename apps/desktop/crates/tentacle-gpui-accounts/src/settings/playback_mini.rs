//! Le SCHÉMA d'un mode de lecture sous son nom (`PlaybackModeMini.tsx`, REC-5) : une barre de
//! lecture, le passage (l'intro, le générique) et ce que le lecteur en fait — un bouton qui attend
//! (« Me proposer »), un saut (« Faire tout seul »), les deux (« Par défaut »). Un dessin immobile :
//! 30 de haut, la piste de 4 à 14 du haut, le bouton plein en petit (20, texte 10 / 700).
use gpui::{AnyElement, Div, IntoElement, ParentElement, Styled, div, px, relative};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, icon, t};

/// Un passage sur la piste : sa place et sa largeur (fractions), effacé quand le lecteur le saute.
fn passage(left: f32, width: f32, jumped: bool) -> Div {
    let p = theme::palette();
    div()
        .absolute()
        .top(px(14.0))
        .h(px(4.0))
        .left(relative(left))
        .w(relative(width))
        .rounded(theme::RADIUS_PILL)
        .bg(p.accent)
        .opacity(if jumped { 0.4 } else { 1.0 })
}

/// Le saut : un arc ouvert au-dessus du passage (`border-2 border-b-0`, coins hauts de 10).
fn jump(left: f32, width: f32) -> Div {
    div()
        .absolute()
        .top(px(4.0))
        .h(px(12.0))
        .left(relative(left))
        .w(relative(width))
        .border_t_2()
        .border_l_2()
        .border_r_2()
        .border_color(theme::palette().accent)
        .rounded_tl(px(10.0))
        .rounded_tr(px(10.0))
}

/// Le bouton du lecteur, en petit, à droite (`--cta-primary-*`).
fn button() -> Div {
    let p = theme::palette();
    div()
        .absolute()
        .top(px(5.0))
        .right(px(8.0))
        .h(px(20.0))
        .px(px(6.0))
        .rounded(theme::RADIUS_SM)
        .bg(p.cta_primary_bg)
        .text_size(px(10.0))
        .line_height(px(20.0))
        .font_weight(theme::WEIGHT_BOLD)
        .text_color(p.cta_primary_fg)
        .child(t!("player:skipIntro"))
}

/// Le schéma d'un mode (`default`, `manual`, `automatic`, `custom`).
pub fn playback_mini(mode: &str) -> AnyElement {
    let p = theme::palette();
    let track = div()
        .absolute()
        .left(px(8.0))
        .right(px(8.0))
        .top(px(14.0))
        .h(px(4.0))
        .rounded(theme::RADIUS_PILL)
        .bg(p.fill_strong);
    let marks: Vec<AnyElement> = match mode {
        "manual" => vec![
            passage(0.12, 0.26, false).into_any_element(),
            button().into_any_element(),
        ],
        "automatic" => vec![
            passage(0.12, 0.26, true).into_any_element(),
            jump(0.12, 0.26).into_any_element(),
            passage(0.62, 0.22, true).into_any_element(),
            jump(0.62, 0.22).into_any_element(),
        ],
        // L'intro se passe seule ; le générique de fin se propose.
        "default" => vec![
            passage(0.08, 0.20, true).into_any_element(),
            jump(0.08, 0.20).into_any_element(),
            passage(0.40, 0.18, false).into_any_element(),
            button().into_any_element(),
        ],
        _ => vec![
            passage(0.12, 0.20, false).into_any_element(),
            passage(0.52, 0.16, true).into_any_element(),
            div()
                .absolute()
                .right(px(8.0))
                .top(px(7.0))
                .child(icon(Icon::SlidersHorizontal, px(16.0), p.text_secondary))
                .into_any_element(),
        ],
    };
    div()
        .relative()
        .mt(px(8.0))
        .h(px(30.0))
        .w_full()
        .overflow_hidden()
        .rounded(theme::RADIUS_LG)
        .bg(p.fill_subtle)
        .child(track)
        .children(marks)
        .into_any_element()
}
