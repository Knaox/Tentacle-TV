//! La BANNIÈRE d'une page de catalogue — `LibraryHero`, `BannerArt`, `BannerHeading` du web : le
//! fond d'un titre en pleine largeur (il glisse sous la barre du haut et déborde de 200 points
//! sous la bannière, derrière la barre d'outils), ses voiles, puis le surtitre, le titre de la
//! page et sa ligne de nombres.
use gpui::{Div, Pixels, SharedString, Window, div, linear_color_stop, linear_gradient, prelude::*, px, relative};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::theme::{self, FONT_DISPLAY, WEIGHT_BOLD, WEIGHT_SEMIBOLD};

/// La hauteur de la bannière : `md:h-[48vh]`, 300 au moins.
pub fn banner_height(window: &Window) -> Pixels {
    (window.viewport_size().height * 0.48).max(px(300.0))
}

/// Ce que la bannière écrit.
pub struct BannerText {
    /// Le surtitre (« Bibliothèques »).
    pub kicker: String,
    pub title: String,
    /// La ligne de nombres : le premier en avant, les suivants après un point.
    pub facts: Vec<String>,
}

fn black(alpha: f32, at: f32) -> gpui::LinearColorStop {
    linear_color_stop(theme::scrim_media(alpha), at)
}

fn band(top: f32, bottom: f32, from: f32, to: f32) -> Div {
    div()
        .absolute()
        .left_0()
        .right_0()
        .top(relative(top))
        .h(relative(bottom - top))
        .bg(linear_gradient(180.0, black(from, 0.0), black(to, 1.0)))
}

/// Une bande d'un fondu vers la PAGE (le bas de la bannière en clair) : de `from` à `to`
/// (opacités de la couleur de la page), entre deux fractions de la hauteur de sa boîte.
fn page_band(top: f32, bottom: f32, from: f32, to: f32) -> Div {
    let page = theme::palette().surface_0;
    let stop = |alpha: f32, at: f32| linear_color_stop(gpui::Rgba { a: alpha, ..page }, at);
    div()
        .absolute()
        .left_0()
        .right_0()
        .top(relative(top))
        .h(relative(bottom - top))
        .bg(linear_gradient(180.0, stop(from, 0.0), stop(to, 1.0)))
}

/// Le fond et ses voiles (`BannerArt`) : `height` + 200 de haut, coupé. Les arrêts des voiles
/// sont ceux de chaque schéma (`--hero-scrim-*`) ; en clair, le bas se fond en plus dans la page.
fn art(key: &str, image: Option<String>, height: Pixels) -> Div {
    let p = theme::palette_of(theme::ThemeMode::Dark);
    let dark = theme::mode() == theme::ThemeMode::Dark;
    // Sans image (une liste vide) : les lumières du fond, pas des voiles noirs sur rien.
    if dark && image.is_none() {
        return div();
    }
    // Le voile de lecture en biais (72°) : la droite la plus proche de ses arrêts.
    let (from, until) = if dark { (0.9, 0.7) } else { (0.7, 0.66) };
    let bottom = div().absolute().left_0().right_0().bottom_0().h(relative(0.62));
    let bottom = if dark {
        // `0 0%, .2 34%, .5 62%, .8 85%, la page 100%`.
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
                    .bg(linear_gradient(
                        180.0,
                        black(0.8, 0.0),
                        linear_color_stop(theme::palette().surface_0, 1.0),
                    )),
            )
    } else {
        // `0 0%, .12 26%, .32 50%, .54 76%, .7 100%`.
        bottom
            .child(band(0.0, 0.26, 0.0, 0.12))
            .child(band(0.26, 0.5, 0.12, 0.32))
            .child(band(0.5, 0.76, 0.32, 0.54))
            .child(band(0.76, 1.0, 0.54, 0.7))
    };
    // Le haut (`h-40`), sous la barre du haut : sombre `.72, .35 (45 %), 0` ; clair `.38, .14 (50 %), 0`.
    let (start, middle, at) = if dark { (0.72, 0.35, 0.45) } else { (0.38, 0.14, 0.5) };
    let top = div()
        .absolute()
        .left_0()
        .right_0()
        .top_0()
        .h(px(160.0))
        .child(band(0.0, at, start, middle))
        .child(band(at, 1.0, middle, 0.0));
    // En clair seulement : les 240 derniers points se fondent dans la page (`0, .55 (22 %),
    // .92 (52 %), 1`) — le fond s'arrête à la barre d'outils, la page reprend dessous.
    let into_page = (!dark).then(|| {
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .h(px(240.0))
            .child(page_band(0.0, 0.22, 0.0, 0.55))
            .child(page_band(0.22, 0.52, 0.55, 0.92))
            .child(page_band(0.52, 1.0, 0.92, 1.0))
    });
    div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(height + px(200.0))
        .overflow_hidden()
        // Sous l'image, la page sombre — en clair aussi (`[[data-theme=light]_&]:bg-[#131315]`).
        .bg(p.surface_0)
        .child(
            ImageBox::new(SharedString::from(format!("banner-art-{key}")), image)
                .placeholder(Placeholder::None)
                .eager(),
        )
        .child(
            div()
                .absolute()
                .inset_0()
                .bg(linear_gradient(72.0, black(from, 0.0), black(0.0, until))),
        )
        .child(bottom)
        .child(top)
        .children(into_page)
}

/// Le surtitre, le titre et la ligne de nombres (`bottom-[18%]`).
fn heading(text: BannerText) -> Div {
    let p = theme::palette_of(theme::ThemeMode::Dark);
    let mut facts = div()
        .mt(px(12.0))
        // Sa place est tenue avant qu'on sache les nombres : le titre ne monte pas quand ils arrivent.
        .min_h(px(20.0))
        .flex()
        .flex_wrap()
        .items_baseline()
        .gap_x(px(10.0))
        .gap_y(px(4.0))
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(p.on_media_secondary);
    for (index, fact) in text.facts.into_iter().enumerate() {
        facts = facts.child(if index == 0 {
            div()
                .text_size(px(15.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.on_media_primary)
                .child(fact)
        } else {
            div()
                .flex()
                .items_baseline()
                .gap(px(10.0))
                .child(div().text_color(p.on_media_muted).child("·"))
                .child(fact)
        });
    }
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom(relative(0.18))
        .px(px(56.0))
        .child(
            div()
                .mb(px(10.0))
                .text_size(px(12.0))
                .line_height(px(16.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.on_media_secondary)
                .child(tentacle_gpui_kit::components::spaced(text.kicker.to_uppercase(), 0.06)),
        )
        .child(
            div()
                .font_family(FONT_DISPLAY)
                .font_weight(WEIGHT_BOLD)
                .text_size(px(56.0))
                .line_height(px(56.0))
                .text_color(p.on_media_primary)
                .truncate()
                .child(text.title),
        )
        .child(facts)
}

/// La bannière : elle tient `banner_height`, son fond déborde dessous ; la lueur (`glow.rs`) se pose
/// entre le fond et le texte, qu'elle ne touche jamais.
pub fn catalog_banner(
    key: &str,
    image: Option<String>,
    text: BannerText,
    glow: Option<gpui::AnyElement>,
    window: &Window,
) -> Div {
    let height = banner_height(window);
    div()
        .relative()
        .w_full()
        .h(height)
        .child(art(key, image, height))
        .children(glow)
        .child(heading(text))
}

/// La hauteur de la bannière d'une COLLECTION (Ma liste, Mes favoris) — `CollectionHero` du web :
/// `md:h-[36vh]`, 220 au moins, plus basse que celle d'une bibliothèque.
pub fn collection_banner_height(window: &Window) -> Pixels {
    (window.viewport_size().height * 0.36).max(px(220.0))
}

/// La bannière d'une collection : celle du catalogue, à la hauteur de `CollectionHero`.
pub fn collection_banner(key: &str, image: Option<String>, text: BannerText, window: &Window) -> Div {
    let height = collection_banner_height(window);
    div()
        .relative()
        .w_full()
        .h(height)
        .child(art(key, image, height))
        .child(heading(text))
}
