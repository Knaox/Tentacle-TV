//! LA SCÈNE du haut d'une page d'Octave : la pochette en grand, son titre géant, ses gestes. En sombre, c'est
//! la page elle-même ; en CLAIR elle reste sombre, aux couleurs vives de la pochette, d'un bord à l'autre de la
//! fenêtre (la colonne flotte dessus), et passe à la page par son rivage (`paint::shore`).
use gpui::{
    AnyElement, App, Bounds, Div, IntoElement, Pixels, Window, canvas, div, linear_color_stop, linear_gradient,
    prelude::*, px, relative,
};
use tentacle_gpui_kit::page;
use tentacle_gpui_kit::paint::shore;
use tentacle_gpui_kit::theme::{self, Scope, ThemeMode, in_scope, scoped};

/// Le pied d'une scène, sous son contenu.
const FOOT: Pixels = px(38.0);

/// La scène ; `content` se construit dans SES couleurs. À poser en premier, à la largeur de la page.
pub fn scene<E: IntoElement>(window: &Window, content: impl FnOnce() -> E) -> Div {
    div()
        .relative()
        .w_full()
        .flex_none()
        .child(scene_sized(px(0.0), content))
        // Le passage à la page claire, sous elle : lui aussi d'un bord à l'autre de la fenêtre.
        .children(shore::across(window))
}

/// Une scène haute d'au moins `height` (l'écoute : toute la fenêtre).
pub fn scene_sized<E: IntoElement>(height: Pixels, content: impl FnOnce() -> E) -> Div {
    let whole = height > px(0.0);
    let inside = |content: AnyElement| {
        div()
            .relative()
            .w_full()
            .min_h(height)
            .pt(page::TOP)
            .pl(page::PAD_LEFT)
            .pr(page::PAD_RIGHT)
            .child(content)
    };
    let frame = div().relative().w_full().flex_none().child(measure());
    if theme::mode() == ThemeMode::Dark {
        return frame.child(inside(content().into_any_element()));
    }
    // Une scène de toute la page a son aplat sous elle, avec la mer (`shell::sea_view`).
    frame
        .children((!whole).then(ground))
        .children((!whole).then(foot))
        .child(scoped(Scope::Dark, || {
            inside(content().into_any_element())
                .pb(FOOT)
                .text_color(theme::palette().text_primary)
        }))
}

/// Construit un morceau de la scène (ses gestes, sa ligne de détails) AVANT elle, à ses couleurs.
pub fn on_stage<R>(build: impl FnOnce() -> R) -> R {
    if theme::mode() == ThemeMode::Dark {
        return build();
    }
    in_scope(Scope::Dark, build)
}

/// L'aplat de la pochette en sombre et sa lumière, qui vient d'en haut à droite.
pub fn ground() -> impl IntoElement {
    scoped(Scope::Dark, || {
        let p = theme::palette();
        let lit = |a: f32| gpui::Rgba { a, ..p.surface_2 };
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(-page::bleed())
            .right(-page::bleed_right())
            .bg(p.surface_0)
            .child(div().absolute().inset_0().bg(linear_gradient(
                225.0,
                linear_color_stop(lit(0.95), 0.0),
                linear_color_stop(lit(0.0), 0.6),
            )))
    })
}

/// Le pied de la scène revient à l'aplat : son passage à la page claire (`paint::shore`) part de là, sans trait.
fn foot() -> impl IntoElement {
    scoped(Scope::Dark, || {
        let flat = |a: f32| gpui::Rgba {
            a,
            ..theme::palette().surface_0
        };
        div()
            .absolute()
            .left(-page::bleed())
            .right(-page::bleed_right())
            .bottom_0()
            .h(relative(0.6))
            .bg(linear_gradient(
                0.0,
                linear_color_stop(flat(1.0), 0.04),
                linear_color_stop(flat(0.0), 1.0),
            ))
    })
}

/// Dit à la coquille la hauteur de la scène : la colonne et le retour, posés dessus, en prennent la couleur.
fn measure() -> impl IntoElement {
    canvas(
        |bounds: Bounds<Pixels>, _: &mut Window, cx: &mut App| page::scene_height(bounds.size.height, cx),
        |_, (), _, _| {},
    )
    .absolute()
    .size_full()
}

/// La largeur du CONTENU de la page : la file ouverte la pousse, si la fenêtre le permet.
pub fn content_width(window: &Window, cx: &App) -> f32 {
    let page = page::width(window) - crate::shell::pushed(window, cx);
    f32::from(page - page::PAD_LEFT - page::PAD_RIGHT).max(0.0)
}

/// Le contenu d'une page sous sa scène, aux marges de la page (`.page`, `.sec`).
pub fn below() -> Div {
    div()
        .relative()
        .w_full()
        .flex()
        .flex_col()
        .pl(page::PAD_LEFT)
        .pr(page::PAD_RIGHT)
}

/// Ce qui suit une scène : une liste, des rangées.
pub fn after() -> Div {
    below().pt(px(34.0))
}

/// Une page sans scène : son titre commence sous le retour.
pub fn plain() -> Div {
    below().pt(page::TOP)
}

/// Le haut d'une page sans scène : son grand titre, une ligne dessous, ses gestes à droite (`head`).
pub fn head(name: String, said: Option<AnyElement>, right: Option<AnyElement>, window: &Window, cx: &App) -> Div {
    let width = content_width(window, cx);
    let points = px((f32::from(window.viewport_size().width) * 0.07).clamp(46.0, 104.0));
    let narrow = width < 760.0;
    let room = px(if narrow || right.is_none() { width } else { width * 0.62 });
    div()
        .w_full()
        .flex()
        .when(narrow, |head| head.flex_col().items_start())
        .when(!narrow, |head| head.items_end().justify_between())
        .gap(px(18.0))
        .child(
            div()
                .min_w_0()
                .child(super::display(name, room).points(points))
                .children(said.map(|said| {
                    div()
                        .mt(px(10.0))
                        .text_size(px(16.0))
                        .line_height(px(22.0))
                        .text_color(theme::palette().text_secondary)
                        .child(said)
                })),
        )
        .children(right.map(|right| div().flex_none().child(right)))
}
