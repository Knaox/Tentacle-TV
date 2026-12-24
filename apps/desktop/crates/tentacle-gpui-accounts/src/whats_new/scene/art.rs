//! LES FILMS IMAGINAIRES des scènes : douze paysages dessinés pour elles (`tools/gen-whats-new-art.py`), et
//! quatre visages de notre galerie. Jamais l'affiche ni le nom d'un vrai film. Une image est large et son sujet
//! tient au milieu : la même sert d'affiche, coupée à 2:3, et de décor.
//!
//! Décodées à leur première scène, rendues à la dernière : rien n'en reste une fois l'écran quitté.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use gpui::{
    App, Bounds, Corners, Div, Image, ImageFormat, ParentElement, Pixels, RenderImage, Rgba, Styled, canvas, div,
    point, px, size,
};
use tentacle_gpui_kit::theme::{self, Skin};

use super::stage::Stage;

macro_rules! drawn {
    ($name:literal) => {
        include_bytes!(concat!("../../../assets/whats-new/", $name, ".webp"))
    };
}

pub struct Film {
    bytes: &'static [u8],
    pub skin: Skin,
    /// Ses couleurs dans l'ordre : son ruban, sa part du spectre.
    pub tints: [u32; 5],
    /// Où est le sujet, en largeur (0 à 1) : ce qu'une affiche garde au milieu.
    focus: f32,
}

const fn film(bytes: &'static [u8], skin: Skin, focus: f32, tints: [u32; 5]) -> Film {
    Film {
        bytes,
        skin,
        tints,
        focus,
    }
}

const MIDDLE: f32 = 0.5;

/// Dans l'ordre de l'arc-en-ciel.
#[rustfmt::skip]
pub const FILMS: [Film; 12] = [
    film(drawn!("volcano"), Skin::new(20.0, 0.078, 45.0, 0.17, 0.75), MIDDLE, [0x8a1420, 0xd8392e, 0xff7a3c, 0xffc46b, 0x5a0e18]),
    film(drawn!("dunes"), Skin::new(42.0, 0.07, 58.0, 0.16, 0.78), MIDDLE, [0xe0532a, 0xf9914a, 0xffc98a, 0xd2542a, 0x7c2417]),
    film(drawn!("sail"), Skin::new(62.0, 0.066, 74.0, 0.155, 0.81), MIDDLE, [0xb8480f, 0xf59a23, 0xffdf8d, 0xc25a12, 0x6f2608]),
    film(drawn!("wheat"), Skin::new(88.0, 0.06, 92.0, 0.16, 0.86), MIDDLE, [0xf3b61f, 0xffdc62, 0x82901a, 0xe2a91d, 0xc07c0c]),
    film(drawn!("bridge"), Skin::new(130.0, 0.07, 118.0, 0.17, 0.85), MIDDLE, [0x2c620d, 0x5a8f16, 0xc6e05a, 0x7a1d18, 0x3f7a14]),
    film(drawn!("clearing"), Skin::new(158.0, 0.066, 98.0, 0.15, 0.86), MIDDLE, [0x062417, 0x0f5a36, 0x3d9a55, 0xffe28c, 0x0c4428]),
    film(drawn!("whale"), Skin::new(203.0, 0.07, 178.0, 0.125, 0.86), 0.36, [0x4fd6cf, 0x0f8d95, 0xc9f3ea, 0x0a5062, 0x2ca4a7]),
    film(drawn!("aurora"), Skin::new(236.0, 0.075, 196.0, 0.13, 0.84), MIDDLE, [0x0a5b86, 0x2aa7d8, 0x7cf5e0, 0xe2562f, 0xcdeef7]),
    film(drawn!("lighthouse"), Skin::new(264.0, 0.09, 85.0, 0.14, 0.86), MIDDLE, [0x1a3f9e, 0x5c8ff0, 0xfff3c0, 0xe0392f, 0x142f7a]),
    film(drawn!("city"), Skin::new(292.0, 0.095, 340.0, 0.17, 0.77), MIDDLE, [0x4a1a9c, 0xb05ce8, 0xf3dcff, 0xff7ac8, 0x33117a]),
    film(drawn!("planet"), Skin::new(326.0, 0.088, 348.0, 0.16, 0.79), MIDDLE, [0x6b0f6e, 0xd8389c, 0xffc2ea, 0xffd9a8, 0x4a0a55]),
    film(drawn!("balloons"), Skin::new(4.0, 0.075, 18.0, 0.16, 0.76), MIDDLE, [0xe8447a, 0xff8aa4, 0xffd9cf, 0xb3174f, 0xffe9d6]),
];

pub const VOLCANO: usize = 0;
pub const DUNES: usize = 1;
pub const SAIL: usize = 2;
pub const WHEAT: usize = 3;
pub const CLEARING: usize = 5;
pub const WHALE: usize = 6;
pub const LIGHTHOUSE: usize = 8;
pub const PLANET: usize = 10;
pub const BALLOONS: usize = 11;

const FACES: [&[u8]; 4] = [
    drawn!("face-goupil"),
    drawn!("face-paillette"),
    drawn!("face-bambou"),
    drawn!("face-orbite"),
];

thread_local! {
    /// Les écrans qui montrent des scènes, et les images décodées qu'ils partagent.
    static HOSTS: Cell<usize> = const { Cell::new(0) };
    static DECODED: RefCell<HashMap<u64, Arc<RenderImage>>> = RefCell::new(HashMap::new());
}

fn pictures() -> &'static [Arc<Image>] {
    static ALL: OnceLock<Vec<Arc<Image>>> = OnceLock::new();
    ALL.get_or_init(|| {
        let films = FILMS.iter().map(|film| film.bytes);
        films
            .chain(FACES)
            .map(|bytes| Arc::new(Image::from_bytes(ImageFormat::Webp, bytes.to_vec())))
            .collect()
    })
}

pub fn hold() {
    HOSTS.set(HOSTS.get() + 1);
}

/// Un écran s'en va ; le dernier rend les images.
pub fn release(cx: &mut App) {
    HOSTS.set(HOSTS.get().saturating_sub(1));
    if HOSTS.get() > 0 {
        return;
    }
    for (_, decoded) in DECODED.with_borrow_mut(std::mem::take) {
        cx.drop_image(decoded, None);
    }
    for picture in pictures() {
        picture.clone().remove_asset(cx);
    }
}

/// Comment une image remplit sa boîte : agrandie de `zoom`, son sujet poussé de `drift` (parts de sa largeur).
#[derive(Clone, Copy)]
pub struct Framing {
    pub zoom: f32,
    pub drift: f32,
}

impl Framing {
    pub const REST: Self = Self { zoom: 1.0, drift: 0.0 };
}

/// La place de l'image entière pour que `area` en soit couverte, `focus` au plus près du milieu. PUR.
fn cover(area: Bounds<Pixels>, ratio: f32, focus: f32, framing: Framing) -> Bounds<Pixels> {
    let (w, h) = (f32::from(area.size.width), f32::from(area.size.height));
    let height = (w / ratio).max(h) * framing.zoom;
    let width = height * ratio;
    let left = (w / 2.0 - width * (focus + framing.drift)).clamp(w - width, 0.0);
    let origin = point(area.left() + px(left), area.top() + px((h - height) / 2.0));
    Bounds::new(origin, size(px(width), px(height)))
}

fn painted(which: usize, focus: f32, corners: Corners<Pixels>, framing: Framing) -> impl gpui::IntoElement {
    let picture = pictures()[which].clone();
    canvas(
        move |_, window, cx| {
            let id = picture.id();
            let decoded = picture.use_render_image(window, cx)?;
            DECODED.with_borrow_mut(|all| all.entry(id).or_insert_with(|| decoded.clone()).clone());
            Some(decoded)
        },
        move |area, decoded: Option<Arc<RenderImage>>, window, _| {
            let Some(decoded) = decoded else { return };
            let full = decoded.size(0);
            let ratio = i32::from(full.width) as f32 / i32::from(full.height).max(1) as f32;
            let whole = cover(area, ratio, focus, framing);
            let _ = window.paint_image(area, whole, corners, decoded, 0, false);
        },
    )
    .absolute()
    .size_full()
}

/// Gauche, haut, largeur, hauteur, en points du canevas.
pub type Area = (f32, f32, f32, f32);

/// L'image du film `which` dans une boîte (gauche, haut, largeur, hauteur) du canevas.
pub fn picture(stage: &Stage, which: usize, area: Area, radius: f32, framing: Framing) -> Div {
    picture_cut(stage, which, area, [radius; 4], framing)
}

/// La même, coin par coin : en haut à gauche, en haut à droite, en bas à droite, en bas à gauche.
pub fn picture_cut(stage: &Stage, which: usize, (x, y, w, h): Area, radii: [f32; 4], framing: Framing) -> Div {
    let film = &FILMS[which];
    let [top_left, top_right, bottom_right, bottom_left] = radii.map(|radius| stage.s(radius));
    let corners = Corners {
        top_left,
        top_right,
        bottom_right,
        bottom_left,
    };
    stage
        .place(x, y, w, h)
        .rounded_tl(top_left)
        .rounded_tr(top_right)
        .rounded_br(bottom_right)
        .rounded_bl(bottom_left)
        .bg(theme::hex(film.tints[0]))
        .child(painted(which, film.focus, corners, framing))
}

/// Un visage rond, de `side` points.
pub fn face(stage: &Stage, which: usize, x: f32, y: f32, side: f32) -> Div {
    stage.place(x, y, side, side).child(painted(
        FILMS.len() + which,
        MIDDLE,
        Corners::all(stage.s(side / 2.0)),
        Framing::REST,
    ))
}

/// Les couleurs d'un film bout à bout : son ruban. `seen` : la part vue, en plein ; le reste en veilleuse.
pub fn ribbon(stage: &Stage, which: usize, (x, y, w, h): Area, seen: f32) -> Div {
    const CUTS: usize = 40;
    let tints = &FILMS[which].tints;
    let cut = move |index: usize| -> Rgba {
        // Un ordre qui a l'air d'un film : de longs plans, des éclats.
        let pick = (index * 7 + index / 3 * 5) % 11;
        let color = theme::hex(tints[[1, 0, 1, 1, 2, 2, 0, 1, 3, 1, 2][pick]]);
        let dim = index as f32 / CUTS as f32 >= seen;
        Rgba {
            a: if dim { 0.26 } else { 1.0 },
            ..color
        }
    };
    let row = div().flex().size_full().rounded(stage.s(h / 2.0)).overflow_hidden();
    let row = row.children((0..CUTS).map(|index| div().flex_1().h_full().bg(cut(index))));
    let mark = (seen < 1.0).then(|| {
        div()
            .absolute()
            .left(stage.s(w * seen - 1.0))
            .top(stage.s(-2.5))
            .w(stage.s(2.0))
            .h(stage.s(h + 5.0))
            .rounded(stage.s(1.0))
            .bg(theme::hex(0xffffff))
    });
    stage.place(x, y, w, h).child(row).children(mark)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_always_fills_its_box_and_keeps_its_subject() {
        let area = Bounds::new(point(px(10.0), px(20.0)), size(px(100.0), px(150.0)));
        for (focus, drift, zoom) in [(0.5, 0.0, 1.0), (0.36, 0.0, 1.0), (0.0, 0.0, 1.0), (1.0, 0.4, 1.3)] {
            let whole = cover(area, 16.0 / 9.0, focus, Framing { zoom, drift });
            assert!(whole.left() <= area.left() && whole.right() >= area.right() - px(0.01));
            assert!(whole.top() <= area.top() && whole.bottom() >= area.bottom() - px(0.01));
        }
    }

    #[test]
    fn the_films_run_along_the_rainbow() {
        // Du rouge au rose, sans revenir en arrière (la dernière teinte repasse par zéro).
        let hues: Vec<f32> = FILMS.iter().map(|film| film.skin.hue).collect();
        assert!(hues[..11].windows(2).all(|pair| pair[0] < pair[1]), "{hues:?}");
    }
}
