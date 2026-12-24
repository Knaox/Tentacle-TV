//! LA TÊTE D'UNE COLLECTION — album, artiste, playlist, ambiance, titres aimés : la pochette en grand, le titre
//! géant, la ligne de détails et les gestes (« Tout lire », « Aléatoire », puis ceux de la page). Elle est la
//! SCÈNE de sa page (`scene.rs`) : sombre en clair, aux couleurs de la pochette.
use gpui::{AnyElement, App, Div, Pixels, SharedString, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, IconButton, TitleSize, title};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::{comeback, t, theme};

use super::artwork::{Artwork, playlist_artwork};
use super::eyebrow;
use super::scene::{content_width, scene};
use crate::data::cover;
use crate::theme as oc;

pub struct Header {
    pub id: SharedString,
    pub kicker: String,
    pub title: String,
    pub artwork_url: Option<String>,
    /// Un artiste : son nom prend toute la place, sa photo reste à droite.
    pub artist: bool,
    /// La ligne de détails ; `None` pendant l'attente (sa place reste réservée).
    pub meta: Option<AnyElement>,
    pub can_play: bool,
    /// Un emblème à la place de la pochette (« Sur cet appareil »).
    pub emblem: Option<Icon>,
    /// Les jaquettes d'une playlist (sa mosaïque) : à la place de la pochette.
    pub mosaic: Vec<String>,
    /// La pochette qui donne ses couleurs à la page, si ce n'est pas celle qu'on montre (la jaquette d'une
    /// playlist peut être un collage : son premier titre).
    pub color_from: Option<String>,
    /// Une description (playlist) : deux lignes au plus.
    pub description: Option<String>,
    /// Les gestes après « Aléatoire » (« Garder »…), un par un : trop étroit, c'est le dernier qui passe dessous,
    /// pas tout le groupe.
    pub extra: Vec<AnyElement>,
}

pub fn collection_header(
    header: Header,
    on_play: impl Fn(&mut App) + 'static,
    on_shuffle: impl Fn(&mut App) + 'static,
    window: &Window,
    cx: &mut App,
) -> Div {
    collection_header_art(header, None, on_play, on_shuffle, window, cx)
}

/// Le côté de la grande pochette : celle d'un album, d'une playlist.
pub fn art_side(playlist: bool, window: &Window) -> Pixels {
    let width = f32::from(window.viewport_size().width);
    px(if playlist {
        (width * 0.26).min(300.0)
    } else {
        (width * 0.30).min(360.0)
    }
    .max(180.0))
}

/// La même tête, avec une image que la vue a faite elle-même (`custom` : celle d'une ambiance).
pub fn collection_header_art(
    header: Header,
    custom: Option<AnyElement>,
    on_play: impl Fn(&mut App) + 'static,
    on_shuffle: impl Fn(&mut App) + 'static,
    window: &Window,
    cx: &mut App,
) -> Div {
    comeback::name(header.title.clone(), cx);
    let lead = header.mosaic.first().or(header.artwork_url.as_ref()).cloned();
    if header.emblem.is_none() {
        cover::of_page(header.color_from.as_deref().or(lead.as_deref()), cx);
    }
    let whole = f32::from(window.viewport_size().width);
    let room = px(content_width(window, cx));
    let playlist = !header.mosaic.is_empty() || header.emblem.is_some() || custom.is_some();
    let side = art_side(playlist, window);
    if header.artist {
        // `clamp(90px, 17vw, 280px)` ; la photo, s'il y en a une, tient dans le coin.
        let photo = header
            .artwork_url
            .as_deref()
            .map(|_| px((whole * 0.17).clamp(150.0, 250.0)));
        let points = px((whole * 0.17).clamp(90.0, 280.0));
        let width = room - photo.map_or(px(0.0), |photo| photo + px(40.0));
        return scene(window, || {
            let art = photo.map(|side| {
                Artwork::new(SharedString::from(format!("{}-art", header.id)), lead.as_deref(), side)
                    .label(header.title.clone())
                    .round()
                    .artist()
                    .eager()
                    .render(cx)
            });
            div()
                .flex()
                .items_center()
                .gap(px(40.0))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(eyebrow(header.kicker))
                        .child(
                            div().mt(px(8.0)).child(
                                title(header.title.clone(), TitleSize::D0)
                                    .points(points)
                                    .max_width(width)
                                    .lines(2),
                            ),
                        )
                        .child(div().mt(px(26.0)).child(gestures(
                            header.can_play,
                            header.extra,
                            header.meta,
                            on_play,
                            on_shuffle,
                        ))),
                )
                .children(art)
        });
    }
    scene(window, || {
        let art = art(&header, custom, side, cx);
        let gap = px(if whole < 1100.0 { 28.0 } else { 40.0 });
        // `clamp(60px, 9.4vw, 160px)` pour un album, `clamp(56px, 8vw, 136px)` pour une playlist.
        let points = if playlist {
            (whole * 0.08).clamp(52.0, 136.0)
        } else {
            (whole * 0.094).clamp(56.0, 160.0)
        };
        let description = header.description.filter(|text| !text.is_empty()).map(|text| {
            div()
                .mt(px(10.0))
                .max_w(px(672.0))
                .line_clamp(2)
                .text_size(px(15.0))
                .line_height(px(22.0))
                .text_color(theme::palette().text_secondary)
                .child(text)
        });
        div().flex().items_end().gap(gap).child(art).child(
            div()
                .flex_1()
                .min_w_0()
                .child(eyebrow(header.kicker))
                .child(
                    div().mt(px(8.0)).child(
                        title(header.title.clone(), TitleSize::D0)
                            .points(px(points))
                            .max_width(room - side - gap)
                            .lines(3),
                    ),
                )
                .children(description)
                .child(details(header.meta).mt(px(14.0)).mb(px(20.0)))
                .child(gestures(header.can_play, header.extra, None, on_play, on_shuffle)),
        )
    })
}

fn details(meta: Option<AnyElement>) -> Div {
    div()
        .min_h(px(24.0))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(6.0))
        .gap_y_1()
        .text_size(px(17.0))
        .line_height(px(24.0))
        .text_color(theme::palette().text_secondary)
        .children(meta)
}

fn art(header: &Header, custom: Option<AnyElement>, side: Pixels, cx: &mut App) -> Div {
    let frame = div()
        .flex_none()
        .size(side)
        .rounded(oc::RADIUS_ART_LG)
        .shadow(oc::shadow_art_lg());
    if let Some(custom) = custom {
        return frame.child(custom);
    }
    if let Some(glyph) = header.emblem {
        let oc = oc::palette();
        return frame
            .flex()
            .items_center()
            .justify_center()
            .bg(oc.accent_soft)
            .shadow(Vec::new())
            .child(icon(glyph, side * 0.36, oc.accent));
    }
    if !header.mosaic.is_empty() {
        let (id, urls) = (header.id.as_ref(), &header.mosaic);
        return frame.child(playlist_artwork(
            id,
            urls,
            side,
            side,
            oc::RADIUS_ART_LG,
            &header.title,
            cx,
        ));
    }
    let id = SharedString::from(format!("{}-art", header.id));
    let art = Artwork::new(id, header.artwork_url.as_deref(), side)
        .label(header.title.clone())
        .radius(oc::RADIUS_ART_LG)
        .eager();
    frame.child(art.render(cx))
}

/// « Tout lire », « Aléatoire », les gestes de la page ; `aside` : ce qui se lit au bout (un artiste).
fn gestures(
    can_play: bool,
    extra: Vec<AnyElement>,
    aside: Option<AnyElement>,
    on_play: impl Fn(&mut App) + 'static,
    on_shuffle: impl Fn(&mut App) + 'static,
) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(10.0))
        .child(
            Button::new("octave-play-all", t!("mueOctave:listen"))
                .variant(ButtonVariant::Play)
                .size(ButtonSize::Large)
                .icon(Icon::PlayFill)
                .disabled(!can_play)
                .on_click(move |_, _, cx| on_play(cx)),
        )
        .child(
            round("octave-shuffle-all", Icon::Shuffle, t!("music:common.shuffle"))
                .disabled(!can_play)
                .on_click(move |_, _, cx| on_shuffle(cx)),
        )
        .children(extra)
        .children(aside.map(|aside| details(Some(aside)).ml(px(6.0)).text_size(px(15.0))))
}

/// Un geste rond d'une tête (`.btn.r.big`).
pub fn round(id: impl Into<gpui::ElementId>, glyph: Icon, label: String) -> IconButton {
    IconButton::new(id, glyph)
        .variant(ButtonVariant::Soft)
        .size(ButtonSize::Large)
        .title(label)
}
