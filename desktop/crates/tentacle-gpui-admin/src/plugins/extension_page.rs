//! La page d'administration d'UNE extension (`/admin/plugins/<id>`), comme CEF : la pilule douce
//! « ← Plugins » (retour à la page des plugins), puis la vue que le pont des pages d'extension
//! fabrique (prise `extension.page`) — l'en-tête de l'extension est le sien. Sans vue pour ce
//! chemin, la page des plugins. Aucun nom d'extension ici : le chemin vient du manifeste.
use gpui::{AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use tentacle_gpui_kit::components::{Button, ButtonVariant};
use tentacle_gpui_kit::{Icon, outlet, route, t};

pub fn extension_page(nav: &str, window: &mut Window, cx: &mut App) -> AnyView {
    match outlet::build("extension.page", nav, window, cx) {
        Some(view) => cx.new(|_| ExtensionPage { view }).into(),
        None => super::page(window, cx),
    }
}

struct ExtensionPage {
    view: AnyView,
}

impl Render for ExtensionPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let back = Button::new("plugins-back", t!("adminPlugins:pageTitle"))
            .icon(Icon::ArrowLeft)
            .variant(ButtonVariant::Soft)
            .on_click(|_, _, cx| route::navigate("/admin/plugins", cx));
        div()
            .w_full()
            .child(div().mb(px(16.0)).flex().child(back))
            .child(self.view.clone())
    }
}
