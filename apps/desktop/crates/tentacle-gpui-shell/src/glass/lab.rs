//! Le LABO du verre : `/dev/verre/:fond` — un dessous MAÎTRISÉ sous la barre du haut et sous les
//! surfaces qu'elle ouvre (Watch Together, cloche, compte, « Plus », palette), pour juger leur
//! lisibilité sur TOUT fond (D-30) : `blanc`, `noir`, `gris`, `nuages` (clair en haut, sombre en bas),
//! `moitie` (blanc à gauche, noir à droite). Rien de l'app n'y mène : le banc l'ouvre par `go`.
use gpui::{
    App, AppContext, Context, IntoElement, ParentElement, Render, Rgba, Styled, Window, div, linear_color_stop,
    linear_gradient, px,
};
use tentacle_gpui_kit::route;

fn rgb(r: u8, g: u8, b: u8) -> Rgba {
    Rgba {
        r: f32::from(r) / 255.0,
        g: f32::from(g) / 255.0,
        b: f32::from(b) / 255.0,
        a: 1.0,
    }
}

struct GlassLab {
    ground: String,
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
            _ => base.bg(white),
        };
        page.child(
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
