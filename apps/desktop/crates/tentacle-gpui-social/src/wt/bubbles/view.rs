//! Le DESSIN des bulles (la capsule des aperçus du web, `wtc-capsule wtc-toast`) : l'avatar, le nom en
//! accent, puis le texte (deux lignes), l'emoji en grand avec son « ×n » qui pulse, ou le GIF qui joue.
//!
//! Le mouvement (GPUI n'a ni `transform` ni échelle) : un texte ou un emoji entre du bord droit en
//! glissant et en fondant (240 ms) ; un GIF monte en REBONDISSANT et sa vignette passe de 60 % à sa
//! taille avec un dépassement (`ease_spring`, 420 ms) ; une bulle qui part fond en glissant vers la
//! droite (220 ms). Mouvement réduit : les fondus seuls.
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, BoxShadow, Div, FontWeight, InteractiveElement, IntoElement,
    ParentElement, Rgba, SharedString, Styled, Window, div, img, prelude::FluentBuilder, px, size,
};
use tentacle_client::WtAvatarFace;
use tentacle_gpui_kit::images::{AnimatedStatus, animated};
use tentacle_gpui_kit::{Icon, device, icon, t, theme};

use super::place::Anchor;
use super::rules::{self, Body, Bubble};

/// L'écart entre deux bulles (`gap-1.5`).
const GAP: f32 = 6.0;
/// Le GIF : 96 de haut, sa largeur d'après ses proportions, 160 au plus (`h-24 max-w-[160px]`).
const GIF_H: f32 = 96.0;
const GIF_MAX_W: f32 = 160.0;
const ENTER: Duration = Duration::from_millis(240);
const ENTER_GIF: Duration = Duration::from_millis(420);
const LEAVE: Duration = Duration::from_millis(220);
const PULSE: Duration = Duration::from_millis(260);

/// Les couleurs de la peau du chat (l'encre des capsules sur la vidéo, les jetons ailleurs).
#[derive(Clone)]
pub struct Ink {
    pub capsule: Rgba,
    pub fg: Rgba,
    pub accent: Rgba,
    pub edge: Vec<BoxShadow>,
}

pub fn stack(bubbles: &[Bubble], anchor: Anchor, ink: Ink, now: f64, window: &mut Window, cx: &mut App) -> AnyElement {
    let heights: Vec<f32> = bubbles.iter().map(rules::estimated_height).collect();
    let first = rules::first_fitting(&heights, GAP, anchor.budget);
    let reduced = device::reduced_motion();
    // Une couche neuve sur la page : le repli d'emoji se pose à sa racine.
    let mut column = tentacle_gpui_kit::theme::emoji::with_fallback(
        div()
            .absolute()
            .right(px(anchor.right))
            .bottom(px(anchor.bottom))
            .flex()
            .flex_col()
            .items_end()
            .gap(px(GAP)),
    );
    for bubble in &bubbles[first..] {
        column = column.child(animate(bubble, row(bubble, &ink, reduced, window, cx), reduced, now));
    }
    column.into_any_element()
}

/// L'entrée, puis la sortie si elle s'en va.
fn animate(bubble: &Bubble, row: Div, reduced: bool, now: f64) -> AnyElement {
    let gif = matches!(bubble.body, Body::Gif { .. });
    let key = format!("{}@{}", bubble.id, bubble.born);
    let entered = row
        .relative()
        .with_animation(
            gpui::ElementId::Name(format!("wt-bubble-in-{key}").into()),
            if gif {
                Animation::new(ENTER_GIF).with_easing(theme::ease_spring())
            } else {
                Animation::new(ENTER).with_easing(theme::ease_out())
            },
            move |row, t| {
                let row = row.opacity(t.clamp(0.0, 1.0));
                match (reduced, gif) {
                    (true, _) => row,
                    // Il monte de 28 points et dépasse un peu sa place avant de s'y poser.
                    (false, true) => row.top(px(28.0 * (1.0 - t))),
                    (false, false) => row.left(px(24.0 * (1.0 - t))),
                }
            },
        )
        .into_any_element();
    let Some(since) = bubble.leaving else {
        return entered;
    };
    // Une sortie déjà entamée (un rendu en retard) reprend où elle en est.
    let done = ((now - since) / rules::EXIT_MS).clamp(0.0, 1.0) as f32;
    div()
        .relative()
        .child(entered)
        .with_animation(
            gpui::ElementId::Name(format!("wt-bubble-out-{key}").into()),
            Animation::new(LEAVE).with_easing(theme::ease_out()),
            move |out, t| {
                let t = done + (1.0 - done) * t;
                let out = out.opacity(1.0 - t);
                if reduced { out } else { out.left(px(24.0 * t)) }
            },
        )
        .into_any_element()
}

fn row(bubble: &Bubble, ink: &Ink, reduced: bool, window: &mut Window, cx: &mut App) -> Div {
    let name: String = if bubble.admin {
        t!("watchTogether:chatAdmin")
    } else if bubble.is_self {
        t!("watchTogether:you")
    } else {
        bubble.username.clone()
    };
    let body: AnyElement = match &bubble.body {
        Body::Text { text, header } => div()
            .flex()
            .flex_col()
            .when_some(header.clone(), |body, header| {
                body.child(text_line(header, ink).font_weight(FontWeight::SEMIBOLD))
            })
            .child(text_line(text.clone(), ink).line_clamp(2))
            .into_any_element(),
        Body::Emoji { emoji } => emoji_glyph(emoji.clone(), bubble, reduced),
        Body::Gif { url, w, h } => gif_glyph(bubble, url, (*w, *h), reduced, window, cx),
    };
    div()
        .flex()
        .items_start()
        .gap(px(8.0))
        .children(tentacle_gpui_kit::bench::probe(format!("wt-bubble.{}", bubble.id)))
        .child(avatar(bubble))
        .child(
            // Opaque : posée sur la vidéo, un flou se paierait à chaque image.
            div()
                .max_w(px(300.0))
                .min_w_0()
                .pt(px(6.0))
                .px(px(12.0))
                .pb(px(7.0))
                .rounded(px(18.0))
                .rounded_tl(px(6.0))
                .bg(ink.capsule)
                .shadow(ink.edge.clone())
                .child(
                    div()
                        .truncate()
                        .text_size(px(12.0))
                        .font_weight(FontWeight(650.0))
                        .text_color(ink.accent)
                        .child(name),
                )
                .child(body),
        )
}

fn text_line(text: String, ink: &Ink) -> Div {
    div()
        .text_size(px(14.0))
        .line_height(px(18.9))
        .text_color(ink.fg)
        .child(text)
}

/// L'avatar (24) : l'initiale sur la couleur du nom ; l'administration, son insigne.
fn avatar(bubble: &Bubble) -> Div {
    let round = div()
        .size(px(24.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL);
    if bubble.admin {
        return round.bg(theme::hex_alpha(0x18181B, 1.0)).child(icon(
            Icon::ShieldCheck,
            px(14.0),
            theme::hex_alpha(0xFFFFFF, 1.0),
        ));
    }
    let face = WtAvatarFace::of(&bubble.username);
    let color = u32::from_str_radix(face.color.trim_start_matches('#'), 16).unwrap_or(0x7C3AED);
    round
        .bg(theme::hex_alpha(color, 1.0))
        .text_size(px(10.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::hex_alpha(0xFFFFFF, 1.0))
        .child(face.initial)
}

/// L'emoji en grand ; au-delà d'un, son « ×n » — l'ensemble pulse (1,3 → 1) à chaque réaction de plus.
fn emoji_glyph(emoji: String, bubble: &Bubble, reduced: bool) -> AnyElement {
    let count = bubble.count;
    let glyph = div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .h(px(36.0))
        .child(div().text_size(px(28.0)).line_height(px(36.0)).child(emoji))
        .when(count > 1, |glyph| {
            glyph.child(
                div()
                    .px(px(6.0))
                    .rounded(theme::RADIUS_PILL)
                    .bg(theme::hex_alpha(0x18181B, 1.0))
                    .text_size(px(11.0))
                    .line_height(px(18.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme::hex_alpha(0xFFFFFF, 1.0))
                    .child(format!("×{count}")),
            )
        });
    if bubble.pulse == 0 || reduced {
        return glyph.into_any_element();
    }
    glyph
        .with_animation(
            gpui::ElementId::Name(format!("wt-bubble-pulse-{}@{}-{}", bubble.id, bubble.born, bubble.pulse).into()),
            Animation::new(PULSE).with_easing(theme::ease_out()),
            |glyph, t| glyph.text_size(px(28.0 * (1.3 - 0.3 * t))),
        )
        .into_any_element()
}

/// Le GIF qui JOUE ; tant qu'il charge, sa place (un fond neutre) — la bulle ne saute pas.
fn gif_glyph(
    bubble: &Bubble,
    url: &str,
    dims: (Option<f64>, Option<f64>),
    reduced: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let ratio = match dims {
        (Some(w), Some(h)) if w > 0.0 && h > 0.0 => (w / h) as f32,
        _ => 1.0,
    };
    let width = (GIF_H * ratio).min(GIF_MAX_W);
    let frame = div()
        .mt(px(4.0))
        .w(px(width))
        .h(px(GIF_H))
        .rounded(theme::RADIUS_LG)
        .bg(theme::hex_alpha(0xFFFFFF, 0.08));
    let shown = match animated(url, size(px(width), px(GIF_H)), window, cx) {
        AnimatedStatus::Ready(image) => frame.child(
            img(image)
                .id(SharedString::from(format!(
                    "wt-bubble-gif-{}@{}",
                    bubble.id, bubble.born
                )))
                .size_full()
                .rounded(theme::RADIUS_LG),
        ),
        AnimatedStatus::Loading | AnimatedStatus::Failed => frame,
    };
    // Le rebond de la vignette : de 60 % à sa taille, en la dépassant un peu (`ease_spring`).
    let shown = if reduced {
        shown.into_any_element()
    } else {
        shown
            .with_animation(
                gpui::ElementId::Name(format!("wt-bubble-pop-{}@{}", bubble.id, bubble.born).into()),
                Animation::new(ENTER_GIF).with_easing(theme::ease_spring()),
                move |frame, t| {
                    let scale = 0.6 + 0.4 * t;
                    frame.w(px(width * scale)).h(px(GIF_H * scale))
                },
            )
            .into_any_element()
    };
    let count = bubble.count;
    div()
        .relative()
        .child(shown)
        .when(count > 1, |glyph| {
            glyph.child(
                div()
                    .absolute()
                    .top(px(8.0))
                    .right(px(4.0))
                    .px(px(6.0))
                    .rounded(theme::RADIUS_PILL)
                    .bg(theme::hex_alpha(0x18181B, 1.0))
                    .text_size(px(11.0))
                    .line_height(px(18.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme::hex_alpha(0xFFFFFF, 1.0))
                    .child(format!("×{count}")),
            )
        })
        .into_any_element()
}
