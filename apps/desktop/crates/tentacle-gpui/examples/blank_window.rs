//! Le PLANCHER mémoire du cadre : une fenêtre GPUI vide (un aplat, une ligne de texte) — ni moteur,
//! ni kit, ni lecteur. Ce que coûtent GPUI, wgpu et le pilote graphique seuls, à la taille de la
//! fenêtre de l'app (1440 × 900 points), avec son allocateur (mimalloc, sans pages énormes).
//!
//!   cargo build --profile fast -p tentacle-gpui --example blank_window
//!   python3 apps/desktop/bench/mem_linux.py <pid>
//!
//! Jamais livré : un témoin de mesure (`apps/desktop/bench/mem_linux.sh`).
use gpui::{
    App, AppContext, Bounds, Context, IntoElement, ParentElement, Render, Styled, Window, WindowBounds, WindowOptions,
    div, px, rgb, size,
};

#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

struct Blank;

impl Render for Blank {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(rgb(0x000b_0b10))
            .text_color(rgb(0x00ff_ffff))
            .child("plancher")
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1440.0), px(900.0)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };
        if let Err(error) = cx.open_window(options, |_, cx| cx.new(|_| Blank)) {
            eprintln!("fenêtre impossible : {error:#}");
            cx.quit();
        }
    });
}
