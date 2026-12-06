//! La tête d'une collection — `components/CollectionHeader.tsx` : grande pochette (224 px, rayon
//! `--oc-radius-art-lg`, ombre `--oc-shadow-art-lg`), surtitre, titre à la taille de sa LONGUEUR,
//! une ligne de détails, puis « Tout lire » (pilule au dégradé du logo) et « Aléatoire » (pilule
//! neutre). Sous une rangée « Retour », la tête resserre sa marge du haut.

use gpui::{AnyElement, App, Div, SharedString, Stateful, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{bench, components, route, t};

use super::artwork::Artwork;
use super::{display, eyebrow};
use crate::paths;
use crate::theme as oc;

/// La taille du titre selon sa longueur (`titleSizeClass`, fenêtre `md` et plus) : 60, 48, 36, 30.
pub fn title_size(title: &str) -> f32 {
    match title.chars().count() {
        0..=16 => 60.0,
        17..=32 => 48.0,
        33..=64 => 36.0,
        _ => 30.0,
    }
}

/// La rangée « Retour » d'une sous-vue (`OctaveSubview` : `px-8 pt-4`) — Retour, sinon l'accueil d'Octave.
pub fn back_row() -> Div {
    div()
        .relative()
        .px_8()
        .pt_4()
        .child(components::back_button("octave-back-row", false).on_click(|_, _, cx| {
            if !route::back(cx) {
                route::replace(paths::HOME, cx);
            }
        }))
}

/// Une pilule de la tête : `h-12`, « Tout lire » au dégradé, « Aléatoire » sur `--fill-soft`.
fn pill(id: &'static str, primary: bool, enabled: bool, glyph: Icon, label: String) -> Stateful<Div> {
    let p = theme::palette();
    let pill = div()
        .id(id)
        .children(bench::probe(id))
        .flex()
        .h_12()
        .items_center()
        .rounded_full()
        .font_weight(WEIGHT_SEMIBOLD);
    let pill = if primary {
        pill.gap(px(10.0))
            .pl_5()
            .pr_7()
            .text_base()
            .bg(theme::cta_brand_gradient())
            .text_color(p.cta_brand_fg)
            .shadow(oc::shadow_play())
            .child(icon(glyph, px(20.0), p.cta_brand_fg))
    } else {
        pill.gap_2()
            .px_5()
            .text_sm()
            .bg(p.fill_soft)
            .text_color(p.text_primary)
            .hover(move |style| style.bg(p.fill_strong))
            .child(icon(glyph, px(16.0), p.text_primary))
    };
    let pill = pill.child(label);
    if enabled {
        pill.cursor_pointer()
    } else {
        pill.opacity(0.4)
    }
}

pub struct Header {
    pub id: SharedString,
    pub kicker: String,
    pub title: String,
    pub artwork_url: Option<String>,
    pub round: bool,
    /// La ligne de détails ; `None` pendant l'attente (sa place reste réservée).
    pub meta: Option<AnyElement>,
    pub can_play: bool,
    /// Un emblème à la place de la pochette (titres likés : le cœur sur `--oc-accent-soft`).
    pub emblem: Option<Icon>,
    /// Sous une rangée « Retour » (`OctaveSubview`) : la tête resserre sa marge du haut (16, sinon 32).
    pub sub: bool,
    /// Les jaquettes d'une playlist (sa mosaïque, `PlaylistArtwork`) : à la place de la pochette.
    pub mosaic: Vec<String>,
    /// Une description (playlist) : deux lignes au plus.
    pub description: Option<String>,
    /// Les gestes après « Aléatoire » (`extra` : « Garder »…).
    pub extra: Option<AnyElement>,
}

pub fn collection_header(
    header: Header,
    on_play: impl Fn(&mut App) + 'static,
    on_shuffle: impl Fn(&mut App) + 'static,
    cx: &mut App,
) -> Div {
    collection_header_art(header, None, on_play, on_shuffle, cx)
}

/// La même tête, avec une image que la vue a faite elle-même (`custom` : celle d'une ambiance), 224 de côté.
pub fn collection_header_art(
    header: Header,
    custom: Option<AnyElement>,
    on_play: impl Fn(&mut App) + 'static,
    on_shuffle: impl Fn(&mut App) + 'static,
    cx: &mut App,
) -> Div {
    let mut art = Artwork::new(
        SharedString::from(format!("{}-art", header.id)),
        header.artwork_url.as_deref(),
        px(224.0),
    )
    .label(header.title.clone())
    .radius(oc::RADIUS_ART_LG)
    .eager();
    if header.round {
        art = art.round().artist();
    }
    let p = theme::palette();
    let can_play = header.can_play;
    let art = match header.emblem {
        _ if custom.is_some() => div().flex_none().children(custom),
        Some(glyph) => {
            let oc = oc::palette();
            div()
                .flex()
                .size(px(224.0))
                .items_center()
                .justify_center()
                .bg(oc.accent_soft)
                .rounded(oc::RADIUS_ART_LG)
                .child(icon(glyph, px(80.0), oc.accent))
        }
        None if !header.mosaic.is_empty() => super::artwork::playlist_artwork(
            &header.id,
            &header.mosaic,
            px(224.0),
            px(224.0),
            oc::RADIUS_ART_LG,
            &header.title,
            cx,
        ),
        None => art.render(cx),
    };
    // Le lavis de la pochette (`useArtworkTint`) : sa première jaquette pour une playlist, rien sous un emblème.
    let tint_source = if header.emblem.is_some() {
        None
    } else {
        header.mosaic.first().cloned().or(header.artwork_url.clone())
    };
    let tint = crate::data::tint::of(tint_source.as_deref(), cx);
    let description = header.description.filter(|text| !text.is_empty()).map(|text| {
        div()
            .mt_2()
            .max_w(px(672.0))
            .line_clamp(2)
            .text_sm()
            .line_height(gpui::relative(1.625))
            .text_color(p.text_tertiary)
            .child(text)
    });
    div()
        .relative()
        .px_8()
        .pb_6()
        .children(tint.map(|tint| wash(&header.id, tint, header.sub)))
        .when(header.sub, |head| head.pt_4())
        .when(!header.sub, |head| head.pt_8())
        .child(
            div()
                .flex()
                .items_end()
                .gap_6()
                .child(
                    div()
                        .flex_none()
                        .rounded(if header.round {
                            theme::RADIUS_PILL
                        } else {
                            oc::RADIUS_ART_LG
                        })
                        // GPUI peint l'ombre SOUS l'élément (le CSS la coupe à sa boîte) : l'encre dessous la cache.
                        .bg(oc::palette().ink)
                        .shadow(oc::shadow_art_lg())
                        .child(art),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(eyebrow(header.kicker))
                        .child(display(header.title.clone(), title_size(&header.title)).mt_2())
                        .children(description)
                        .child(
                            div()
                                .mt_3()
                                .min_h_5()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_x(px(6.0))
                                .gap_y_1()
                                .text_sm()
                                .text_color(p.text_secondary)
                                .children(header.meta),
                        ),
                ),
        )
        .child(
            div()
                .mt_6()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_3()
                .child(
                    pill(
                        "octave-play-all",
                        true,
                        can_play,
                        Icon::PlayFill,
                        t!("music:common.playAll"),
                    )
                    .when(can_play, |pill| pill.on_click(move |_, _, cx| on_play(cx))),
                )
                .child(
                    pill(
                        "octave-shuffle-all",
                        false,
                        can_play,
                        Icon::Shuffle,
                        t!("music:common.shuffle"),
                    )
                    .when(can_play, |pill| pill.on_click(move |_, _, cx| on_shuffle(cx))),
                )
                .children(header.extra),
        )
}

/// `.octave-hero[data-tinted]::before` : un lavis de la teinte, du haut (0,3 ; clair 0,22) à rien (46 % :
/// 0,13 / 0,09 ; 78 % : 0,04 / 0,03), sous la tête — et sous la rangée « Retour » (56 points) d'une sous-vue ;
/// il paraît en fondu (420 ms). GPUI n'a que deux arrêts par dégradé : trois bandes.
fn wash(id: &SharedString, tint: gpui::Rgba, sub: bool) -> impl IntoElement {
    use gpui::{Animation, AnimationExt, linear_color_stop, linear_gradient, relative};
    let light = theme::mode() == theme::ThemeMode::Light;
    let (top, mid, low) = if light { (0.22, 0.09, 0.03) } else { (0.3, 0.13, 0.04) };
    let at = |alpha: f32| gpui::Rgba { a: alpha, ..tint };
    let band = |from: f32, to: f32, start: f32, end: f32| {
        div()
            .absolute()
            .left_0()
            .right_0()
            .top(relative(start))
            .h(relative(end - start))
            .bg(linear_gradient(
                180.0,
                linear_color_stop(at(from), 0.0),
                linear_color_stop(at(to), 1.0),
            ))
    };
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .top(px(if sub { -56.0 } else { 0.0 }))
        .child(band(top, mid, 0.0, 0.46))
        .child(band(mid, low, 0.46, 0.78))
        .child(band(low, 0.0, 0.78, 1.0))
        .with_animation(
            SharedString::from(format!("{id}-tint")),
            Animation::new(std::time::Duration::from_millis(420)).with_easing(theme::ease_css()),
            |wash, delta| wash.opacity(delta),
        )
}
