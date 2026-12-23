//! « Perdu en mer. » : une adresse que personne ne connaît, seule dans la fenêtre, sur les lumières du
//! thème — son corps est celui du kit (`components::not_found_body`).
use gpui::{App, IntoElement, Render, Window};
use tentacle_gpui_kit::components::not_found_body;
use tentacle_gpui_kit::paint::ambient::{self, Backdrop};
use tentacle_gpui_kit::{page, theme};

pub struct NotFound;

impl NotFound {
    pub fn new(cx: &mut App) -> Self {
        page::claim_bleed(cx);
        ambient::set_backdrop(Backdrop::Ours, cx);
        theme::film::show_skin(theme::live::theme(), cx);
        Self
    }
}

impl Render for NotFound {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        not_found_body(window, cx)
    }
}
