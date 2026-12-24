//! LE PORTRAIT d'un profil en pleine hauteur (« Qui regarde ? », le code PIN, le rideau d'arrivée).
//!
//! - Sa photo, haute comme la boîte et centrée — à la taille qu'il faut : le moteur en donne l'adresse
//!   pour un rond de 132 (160 ou 256 pixels), la même est redemandée en 1280 au plus.
//! - Trop petite pour cette hauteur, elle ne s'étire jamais en flou : elle se pose nette, en carré, sur
//!   les couleurs du profil.
//! - Sans photo : son initiale, à l'affiche, sur son dégradé.
use std::sync::Arc;

use gpui::{
    App, Background, Div, IntoElement, ParentElement, Pixels, RenderImage, Rgba, SharedString, Styled, Window, div,
    linear_color_stop, linear_gradient, px, size,
};
use tentacle_gpui_kit::images::{self, ImageBox, Placeholder};
use tentacle_gpui_kit::theme::{self, Skin, extract, oklch};

use super::letter;
use super::model::Tile;

/// La largeur demandée à Jellyfin (il n'agrandit jamais). Un portrait plus fin ne se verrait pas : une
/// colonne n'en montre qu'une bande.
const ASKED: u32 = 1280;
/// Agrandie de plus que ça, une photo se voit floue.
const STRETCH: f32 = 3.0;
/// Les portraits de la galerie font 512 : leur grain de risographie porte davantage (jugé au pixel près, à
/// 4,4 fois : la hauteur d'un MacBook Pro en plein écran).
const DRAWN: f32 = 500.0;
const STRETCH_DRAWN: f32 = 5.2;
/// La photo posée nette : jamais plus de tant de fois ses pixels, jamais plus large que la colonne.
const CARD_STRETCH: f32 = 1.5;
const CARD_ROOM: f32 = 0.78;

/// L'adresse de la photo, pour cette largeur. PUR.
fn asked(url: &str, width: u32) -> String {
    const PARAMETER: &str = "maxWidth=";
    let Some(at) = url.find(PARAMETER).map(|at| at + PARAMETER.len()) else {
        return url.to_owned();
    };
    let digits = url[at..].bytes().take_while(u8::is_ascii_digit).count();
    format!("{}{width}{}", &url[..at], &url[at + digits..])
}

/// La photo d'un profil en grand.
pub fn photo_of(tile: &Tile) -> Option<String> {
    tile.photo.as_deref().map(|url| asked(url, ASKED))
}

/// Le grand côté, en pixels, d'une photo gardée pour une boîte de cette forme (`cover` : recadrée à ses
/// proportions, jamais agrandie) — pour une photo carrée, son côté. PUR.
fn side_of(bytes: usize, width: f32, height: f32) -> f32 {
    let (long, short) = (width.max(height), width.min(height).max(1.0));
    (bytes as f32 / 4.0 * long / short).sqrt()
}

/// Une photo de ce côté remplit-elle nettement une boîte dont le grand côté fait `wanted` pixels ? PUR.
fn fills(side: f32, wanted: f32) -> bool {
    let stretch = if side >= DRAWN { STRETCH_DRAWN } else { STRETCH };
    side * stretch >= wanted
}

/// Les couleurs d'un profil : celles de sa photo si elles sont connues, sinon celles de sa pastille.
pub fn skin_of(tile: &Tile) -> Skin {
    if tile.signed_out {
        return Skin::GRAPHITE;
    }
    if let Some(skin) = photo_of(tile).and_then(|url| extract::known(&url)) {
        return skin;
    }
    let [ground, key] = tile.stops.map(oklch::lch);
    Skin::new(ground.hue, ground.chroma * 0.4, key.hue, key.chroma.max(0.12), 0.8).clamped()
}

/// Le fond d'un portrait, de haut en bas : les couleurs de sa photo (elles l'entourent sans jurer), sinon le dégradé de
/// sa pastille ; neutre s'il est déconnecté.
fn stops(tile: &Tile) -> [Rgba; 2] {
    let from_photo = photo_of(tile).and_then(|url| extract::known(&url));
    if tile.signed_out {
        // Une image : toujours l'habit sombre, l'initiale est blanche.
        let grey = theme::palette_of(theme::ThemeMode::Dark).surface_4;
        [grey, grey]
    } else if let Some(skin) = from_photo {
        let shade = |light: f32| oklch::oklch(light, (skin.chroma * 1.9).min(0.14), skin.hue, 1.0);
        [shade(0.46), shade(0.3)]
    } else {
        tile.stops
    }
}

pub(super) fn paper(tile: &Tile) -> Background {
    let [from, to] = stops(tile);
    linear_gradient(160.0, linear_color_stop(from, 0.0), linear_color_stop(to, 1.0))
}

fn ground(tile: &Tile) -> Div {
    div().absolute().inset_0().bg(paper(tile))
}

/// La photo qui remplit la fenêtre, telle que `portrait` la montre : pour la peindre en mouvement (`curtain`). `None` :
/// pas de photo, pas encore là, ou trop petite (posée en carré).
pub(super) fn full_picture(tile: &Tile, room: Room, window: &mut Window, cx: &mut App) -> Option<Arc<RenderImage>> {
    let picture = images::picture(&photo_of(tile)?, size(room.picture, room.height), window, cx)?;
    let pixels = picture.size(0).map(|side| side.0 as f32);
    let wanted = f32::from(room.picture.max(room.height)) * window.scale_factor();
    fills(pixels.width.max(pixels.height), wanted).then_some(picture)
}

/// Ce dont un portrait a besoin pour se poser.
#[derive(Clone, Copy)]
pub struct Room {
    /// La largeur de l'image (elle ne change pas pendant que la colonne s'ouvre).
    pub picture: Pixels,
    pub height: Pixels,
    /// La colonne au plus étroit : l'initiale et la photo posée y tiennent entières.
    pub column: Pixels,
    /// Le profil choisi s'ouvre à toute la fenêtre : son initiale grandit avec lui.
    pub opens: Option<Opens>,
}

/// L'ouverture d'un portrait.
#[derive(Clone, Copy)]
pub struct Opens {
    /// De 0 à 1.
    pub part: f32,
    /// Sa colonne à cette image, dans la fenêtre.
    pub left: Pixels,
    pub width: Pixels,
    /// La largeur que l'initiale aura, une fois ouvert.
    pub full: Pixels,
}

/// Le portrait ; il remplit son parent (`relative`, `overflow_hidden`) et s'y centre. `key` distingue
/// deux portraits d'un même profil à l'écran.
pub fn portrait(tile: &Tile, room: Room, key: &'static str, window: &mut Window, cx: &mut App) -> Div {
    let base = div().absolute().inset_0().child(ground(tile));
    let Some(url) = photo_of(tile) else {
        return base.child(letter::shown(tile, room));
    };
    let boxed = size(room.picture, room.height);
    let bytes = images::keep(&url, boxed, false, window, cx);
    if bytes.is_none() && images::decoded(&url, boxed, false, window, cx) == Some(false) {
        return base.child(letter::shown(tile, room));
    }
    let id = |part: &str| SharedString::from(format!("portrait-{part}-{key}-{}", tile.id));
    let saturation = if tile.signed_out { 0.0 } else { 1.0 };
    let (width, height) = (f32::from(room.picture), f32::from(room.height));
    let pixels = bytes.map(|bytes| side_of(bytes, width, height));
    match pixels {
        Some(pixels) if !fills(pixels, width.max(height) * window.scale_factor()) => {
            let side = (px(pixels * CARD_STRETCH / window.scale_factor()))
                .min(room.column * CARD_ROOM)
                .min(room.height * 0.5);
            base.child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .pb(room.height * 0.1)
                    .child(
                        div()
                            .size(side)
                            .flex_none()
                            .rounded(px(24.0))
                            .overflow_hidden()
                            .shadow(theme::elev_3())
                            .child(
                                ImageBox::new(id("card"), Some(url))
                                    .display_size(size(side, side))
                                    .rounded(px(24.0))
                                    .saturate(saturation)
                                    .placeholder(Placeholder::None)
                                    .eager(),
                            ),
                    ),
            )
        }
        _ => base.child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left_0()
                .right_0()
                .flex()
                .justify_center()
                .child(
                    div().w(room.picture).h_full().flex_none().child(
                        ImageBox::new(id("full"), Some(url))
                            .display_size(boxed)
                            .saturate(saturation)
                            .placeholder(Placeholder::None)
                            .eager(),
                    ),
                ),
        ),
    }
}

/// Le voile du bas, sous le nom (`.who a::after`) : de rien au milieu à presque noir en bas.
pub fn foot_veil() -> impl IntoElement {
    let night = oklch::oklch(0.14, 0.04, 300.0, 0.9);
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .h_1_2()
        .bg(linear_gradient(
            0.0,
            linear_color_stop(night, 0.0),
            linear_color_stop(Rgba { a: 0.0, ..night }, 1.0),
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_photo_is_asked_at_the_size_it_shows() {
        let url = "http://s/Users/a/Images/Primary?maxWidth=256&quality=85&tag=x";
        assert_eq!(
            asked(url, 1280),
            "http://s/Users/a/Images/Primary?maxWidth=1280&quality=85&tag=x"
        );
        assert_eq!(asked("http://s/a?tag=x", 1280), "http://s/a?tag=x");
        assert_eq!(asked("http://s/a?maxWidth=160", 1280), "http://s/a?maxWidth=1280");
    }

    #[test]
    fn a_portrait_of_the_gallery_fills_the_window_and_a_small_photo_does_not() {
        // 512 × 512 recadré pour une colonne de 524 × 900, puis pour une moitié de 1003 × 900.
        let tall = (512.0 * 524.0 / 900.0) as usize * 512 * 4;
        let wide = (512.0 * 900.0 / 1003.0) as usize * 512 * 4;
        assert!((side_of(tall, 524.0, 900.0) - 512.0).abs() < 2.0);
        assert!((side_of(wide, 1003.0, 900.0) - 512.0).abs() < 2.0);
        assert!(fills(512.0, 1800.0) && fills(512.0, 2234.0));
        // Une photo de profil de 256 : posée nette, jamais étirée.
        assert!(!fills(256.0, 1800.0) && fills(700.0, 1800.0));
    }
}
