//! Le LABO du verre : `/dev/verre/:fond` — un dessous MAÎTRISÉ sous la barre du haut, sous les
//! surfaces qu'elle ouvre (Watch Together, cloche, compte, « Plus », palette) et sous un MENU du kit
//! posé en permanence (cases, coches, intertitre, filet, destruction : ce que montre « Plateformes »
//! d'une bibliothèque), pour juger leur lisibilité sur TOUT fond (D-30, I-8) : `blanc`, `noir`,
//! `gris`, `nuages` (clair en haut, sombre en bas), `moitie` (blanc à gauche, noir à droite : le menu
//! est à cheval), `affiches` (une rangée d'affiches claires et sombres, la capture de Damien),
//! `degrade` (blanc à gauche, noir à droite, en continu). Rien de l'app n'y mène : le banc l'ouvre
//! par `go`.
use gpui::{
    App, AppContext, Context, IntoElement, ParentElement, Render, Rgba, Styled, Window, div, linear_color_stop,
    linear_gradient, px, relative,
};
use tentacle_gpui_kit::components::{MenuItem, menu, menu_check, menu_label, menu_separator};
use tentacle_gpui_kit::{bench, route, theme};

fn rgb(r: u8, g: u8, b: u8) -> Rgba {
    Rgba {
        r: f32::from(r) / 255.0,
        g: f32::from(g) / 255.0,
        b: f32::from(b) / 255.0,
        a: 1.0,
    }
}

/// Les affiches de la capture (animés aux tons pastel, blancs, et quelques sombres).
const POSTERS: [(u8, u8, u8); 8] = [
    (250, 246, 240),
    (236, 232, 246),
    (255, 255, 255),
    (248, 214, 220),
    (30, 28, 44),
    (252, 250, 236),
    (226, 238, 250),
    (70, 52, 90),
];

struct GlassLab {
    ground: String,
}

/// Une ligne à case, comme `check_row` des menus de bibliothèque (encre secondaire au repos).
fn box_row(name: &'static str, label: &'static str, checked: bool) -> impl IntoElement {
    let p = theme::palette();
    div()
        .relative()
        .children(bench::probe(name))
        .w_full()
        .min_h(px(36.0))
        .px(px(10.0))
        .py(px(6.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        .text_size(px(14.0))
        .text_color(if checked { p.text_primary } else { p.text_secondary })
        .child(menu_check(checked))
        .child(label)
}

fn sample_menu() -> impl IntoElement {
    menu()
        .w(px(260.0))
        .child(menu_label("Plateformes"))
        .child(box_row("lab.menu.box-off", "Netflix", false))
        .child(box_row("lab.menu.box-on", "Crunchyroll", true))
        .child(box_row("lab.menu.box-off2", "Amazon Prime Video", false))
        .child(menu_separator())
        .child(MenuItem::new("lab.menu.item", "Trier par titre"))
        .child(MenuItem::new("lab.menu.checked", "Date d'ajout").checked(true))
        .child(MenuItem::new("lab.menu.danger", "Tout effacer").danger())
}

impl Render for GlassLab {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let (white, black) = (rgb(255, 255, 255), rgb(0, 0, 0));
        let base = div().size_full().relative();
        let page = match self.ground.as_str() {
            "noir" => base.bg(black),
            "gris" => base.bg(rgb(128, 128, 128)),
            // Les nuages de la capture de Damien : un ciel clair en haut, sombre en bas.
            "nuages" => base.bg(linear_gradient(
                180.0,
                linear_color_stop(rgb(214, 220, 222), 0.0),
                linear_color_stop(rgb(40, 44, 50), 1.0),
            )),
            "moitie" => base
                .bg(white)
                .child(div().absolute().top_0().bottom_0().right_0().w_1_2().bg(black)),
            "degrade" => base.bg(linear_gradient(
                90.0,
                linear_color_stop(white, 0.0),
                linear_color_stop(black, 1.0),
            )),
            "affiches" => base.bg(rgb(18, 14, 30)).child(
                div()
                    .absolute()
                    .top(px(120.0))
                    .left(px(24.0))
                    .right(px(24.0))
                    .flex()
                    .gap(px(16.0))
                    .children(
                        POSTERS
                            .iter()
                            .map(|&(r, g, b)| div().flex_1().h(px(420.0)).rounded(px(14.0)).bg(rgb(r, g, b))),
                    ),
            ),
            _ => base.bg(white),
        };
        page.child(
            div()
                .absolute()
                .top(px(200.0))
                .left(relative(0.5))
                .ml(px(-130.0))
                .child(sample_menu()),
        )
        .child(
            div()
                .absolute()
                .bottom(px(16.0))
                .left(px(16.0))
                .text_color(rgb(255, 0, 128))
                .child(format!("labo du verre — fond « {} »", self.ground)),
        )
    }
}

/// Pose la route du labo (une fois).
pub(crate) fn register(cx: &mut App) {
    route::register(cx, "/dev/verre/:fond", |_, params, _, cx| {
        let ground = params.get("fond").cloned().unwrap_or_default();
        cx.new(|_| GlassLab { ground }).into()
    });
}
