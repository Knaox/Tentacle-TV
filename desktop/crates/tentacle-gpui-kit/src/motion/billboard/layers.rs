//! Les CALQUES de la bannière sous son texte — `AmbilightLayer`, `HeroBackdrop`, `HeroScrims` :
//! le halo qui baigne le haut des rangées, le fond et son travelling, les voiles qui tiennent le
//! texte lisible. Tout ce qui est posé sur l'image est noir / blanc constant dans les deux schémas.
use crate::images::{self, ImageBox, Placeholder};
use crate::theme;
use gpui::{
    App, Div, Pixels, SharedString, Size, Window, div, linear_color_stop, linear_gradient, prelude::*, px, relative,
    size,
};

/// `--hero-frame-radius`.
pub const FRAME_RADIUS: Pixels = px(20.0);
/// `hero-zoom` : le fond grandit de 6 % le temps d'une diapositive.
const BACKDROP_ZOOM: f32 = 0.06;
/// `hero-halo-zoom` : le halo de 12 %.
const HALO_ZOOM: f32 = 0.12;

/// `--hero-ambilight-opacity` : 0,55 en sombre, 0,3 en clair (jetons de la référence).
pub(super) fn halo_opacity() -> f32 {
    match theme::mode() {
        theme::ThemeMode::Dark => 0.55,
        theme::ThemeMode::Light => 0.3,
    }
}

/// `--hero-ambilight-sat` : 1,7 en sombre, 1,25 en clair — faite au décodage, après le flou
/// (`ImageBox::saturate`) : sans elle, la couleur qui déborde est terne (D-39).
fn halo_saturation() -> f32 {
    match theme::mode() {
        theme::ThemeMode::Dark => 1.7,
        theme::ThemeMode::Light => 1.25,
    }
}

/// `--hero-ambilight-blur` : le flou du halo, dans le repère de la page.
const HALO_BLUR: Pixels = px(48.0);
/// `RENDER_DOWNSCALE` de `AmbilightLayer` : le halo se floute HUIT fois plus petit puis s'étire —
/// pleine taille, le flou au décodage (≈ 2 800 × 1 600 pixels, rayon 96) coûtait des secondes et
/// le halo ne paraissait jamais à temps.
const HALO_DOWNSCALE: f32 = 8.0;

/// La boîte du halo dans le repère du cadre (`HALO_BOX` : `-inset-x-[3%] top-2 -bottom-[18%]`), élargie de
/// trois rayons de chaque côté — la place de la lueur : (gauche, haut, taille).
fn halo_box(frame: Size<Pixels>) -> (Pixels, Pixels, Size<Pixels>) {
    let reach = HALO_BLUR * 3.0;
    (
        -frame.width * 0.03 - reach,
        px(8.0) - reach,
        size(
            frame.width * 1.06 + reach * 2.0,
            frame.height * 1.18 - px(8.0) + reach * 2.0,
        ),
    )
}

/// La taille de décodage du halo (`RENDER_DOWNSCALE`) : la même pour sa boîte et pour son attente.
fn halo_display(frame: Size<Pixels>) -> Size<Pixels> {
    let (_, _, boxed) = halo_box(frame);
    size(boxed.width / HALO_DOWNSCALE, boxed.height / HALO_DOWNSCALE)
}

/// Le halo d'un titre (`AmbilightLayer`) : son fond FLOUTÉ au décodage (`ImageBox::blur`, une fois, entrée
/// de cache à part), qui déborde de la boîte de la référence (`halo_box`). `travel` : l'avancée du
/// travelling (0 → 1).
///
/// Le zoom (`hero-halo-zoom`, 1 → 1,12) fait GRANDIR LA BOÎTE autour de son centre, l'image entière s'y
/// étire : l'échelle du compositeur de la référence, continue (la carte graphique échantillonne entre les
/// texels). Jamais une découpe de l'image (`ImageBox::zoom`, G-5) : (a) recoupée au bord de sa boîte, la
/// frange s'arrêtait net ; (b) les quatre découpes du zoom continu du fond (F-4), peintes l'une sur
/// l'autre, ADDITIONNAIENT la transparence de la frange — la lueur pulsait à chaque texel franchi.
pub fn halo(key: &str, url: Option<String>, frame: Size<Pixels>, travel: f32, opacity: f32) -> Div {
    let (left, top, boxed) = halo_box(frame);
    let zoom = 1.0 + HALO_ZOOM * travel;
    let grown = size(boxed.width * zoom, boxed.height * zoom);
    div()
        .absolute()
        .left(left - (grown.width - boxed.width) / 2.0)
        .top(top - (grown.height - boxed.height) / 2.0)
        .w(grown.width)
        .h(grown.height)
        // L'intensité du halo vit sur le CONTENEUR des halos (`stage.rs`), jamais ici.
        .opacity(opacity)
        .child(
            ImageBox::new(SharedString::from(format!("hero-halo-{key}")), url)
                .display_size(halo_display(frame))
                .blur(HALO_BLUR / HALO_DOWNSCALE)
                .saturate(halo_saturation())
                .placeholder(Placeholder::None)
                .eager(),
        )
}

/// Le halo de cette adresse est-il décodé (ou en échec) pour ce cadre ? `None` : pas encore — la
/// bannière l'attend avant de changer de diapositive (`backdrop.rs`).
pub(super) fn halo_decoded(url: &str, frame: Size<Pixels>, window: &Window, cx: &App) -> Option<bool> {
    images::decoded_filtered(
        url,
        halo_display(frame),
        Some(HALO_BLUR / HALO_DOWNSCALE),
        Some(halo_saturation()),
        window,
        cx,
    )
}

/// Le fond d'un titre, rogné au rayon du cadre, à cette opacité (le fondu enchaîné). L'opacité va à
/// la boîte d'image (`group_opacity`), jamais à un parent : zoomé, le fond se peint en quatre couches
/// (`images/glide.rs`) qui, chacune sous l'opacité d'un parent, s'additionnaient — le fond oscillait
/// pendant tout le fondu (G-5).
pub fn backdrop(key: &str, url: Option<String>, frame: Size<Pixels>, travel: f32, opacity: f32) -> Div {
    div().absolute().inset_0().child(
        ImageBox::new(SharedString::from(format!("hero-backdrop-{key}")), url)
            .display_size(frame)
            .placeholder(Placeholder::None)
            .rounded(FRAME_RADIUS)
            .eager()
            .group_opacity(opacity)
            .zoom(1.0 + BACKDROP_ZOOM * travel),
    )
}

fn black(alpha: f32, at: f32) -> gpui::LinearColorStop {
    linear_color_stop(theme::scrim_media(alpha), at)
}

/// Une bande d'un dégradé vertical : de `from` à `to` (opacités du noir), entre deux fractions
/// de la hauteur de sa boîte — un dégradé à N arrêts se pose en N − 1 bandes bout à bout.
fn band(top: f32, bottom: f32, from: f32, to: f32) -> Div {
    div()
        .absolute()
        .left_0()
        .right_0()
        .top(relative(top))
        .h(relative(bottom - top))
        .bg(linear_gradient(180.0, black(from, 0.0), black(to, 1.0)))
}

/// Les voiles de la bannière (`HeroScrims`), du dessous au dessus. Leurs arrêts sont ceux des
/// jetons de chaque schéma (`--hero-scrim-*` de `surfaces.css`) : en clair le bas ne rejoint pas
/// la page et le haut n'a pas de voile.
pub fn scrims() -> Vec<Div> {
    let dark = theme::mode() == theme::ThemeMode::Dark;
    // 1. Le voile de lecture, en biais (72°). Sombre : `.9 0%, .62 26%, .26 48%, .05 66%, 0 78%` ;
    //    clair : `.7 0%, .5 26%, .18 48%, 0 72%`. GPUI ne sait que deux arrêts : la droite la plus
    //    proche (écart d'opacité de 0,08 au plus).
    let (from, until) = if dark { (0.9, 0.7) } else { (0.7, 0.66) };
    let reading =
        div()
            .absolute()
            .inset_0()
            .rounded(FRAME_RADIUS)
            .bg(linear_gradient(72.0, black(from, 0.0), black(0.0, until)));
    // 2. Le bas (`h-[62%]`), en bandes verticales exactes.
    let bottom = div().absolute().left_0().right_0().bottom_0().h(relative(0.62));
    let bottom = if dark {
        // `0 0%, .2 34%, .5 62%, .8 85%, la page 100%`.
        let page = theme::palette().surface_0;
        bottom
            .child(band(0.0, 0.34, 0.0, 0.2))
            .child(band(0.34, 0.62, 0.2, 0.5))
            .child(band(0.62, 0.85, 0.5, 0.8))
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(relative(0.85))
                    .bottom_0()
                    .rounded_b(FRAME_RADIUS)
                    .bg(linear_gradient(180.0, black(0.8, 0.0), linear_color_stop(page, 1.0))),
            )
    } else {
        // `0 0%, .12 26%, .32 50%, .54 76%, .7 100%`.
        bottom
            .child(band(0.0, 0.26, 0.0, 0.12))
            .child(band(0.26, 0.5, 0.12, 0.32))
            .child(band(0.5, 0.76, 0.32, 0.54))
            .child(band(0.76, 1.0, 0.54, 0.7).rounded_b(FRAME_RADIUS))
    };
    if !dark {
        return vec![reading, bottom];
    }
    // 3. Le haut (`h-40`, sombre seulement) : .72 → .35 (45 %) → 0, sous la barre du haut.
    let top = div()
        .absolute()
        .left_0()
        .right_0()
        .top_0()
        .h(px(160.0))
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top_0()
                .h(relative(0.45))
                .rounded_t(FRAME_RADIUS)
                .bg(linear_gradient(180.0, black(0.72, 0.0), black(0.35, 1.0))),
        )
        .child(band(0.45, 1.0, 0.35, 0.0));
    vec![reading, bottom, top]
}

/// Le filet du cadre, par-dessus tout : `inset 0 0 0 1px rgba(255,255,255,.1)` et le reflet du
/// haut `inset 0 1px 0 rgba(255,255,255,.16)`.
pub fn frame_edge() -> Div {
    let inset = |y: f32, spread: f32, alpha: f32| gpui::BoxShadow {
        color: theme::hex_alpha(0xFFFFFF, alpha).into(),
        offset: gpui::point(px(0.0), px(y)),
        blur_radius: px(0.0),
        spread_radius: px(spread),
        inset: true,
    };
    // `--hero-frame-ring` : un filet de marque d'un point (violet à 22 % en sombre, à 14 % en clair).
    let ring = gpui::BoxShadow {
        color: match theme::mode() {
            theme::ThemeMode::Dark => theme::hex_alpha(0x8B5CF6, 0.22),
            theme::ThemeMode::Light => theme::hex_alpha(0x7C3AED, 0.14),
        }
        .into(),
        offset: gpui::point(px(0.0), px(0.0)),
        blur_radius: px(0.0),
        spread_radius: px(1.0),
        inset: true,
    };
    div()
        .absolute()
        .inset_0()
        .rounded(FRAME_RADIUS)
        .shadow(vec![ring, inset(0.0, 1.0, 0.1), inset(1.0, 0.0, 0.16)])
}
