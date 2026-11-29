//! La page INTROUVABLE (`pages/NotFound.tsx`) : seule dans la fenêtre (pas de barre du haut), sur
//! le fond de la page — son corps est celui du kit (`components::not_found_body`).
use gpui::{Context, IntoElement, Render, Window, prelude::*};
use tentacle_gpui_kit::components::not_found_body;
use tentacle_gpui_kit::theme;

pub struct NotFound;

impl Render for NotFound {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        not_found_body(cx).bg(theme::palette().surface_0)
    }
}
