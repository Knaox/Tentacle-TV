//! La page INTROUVABLE rendue PAR UNE PAGE de la zone, sous la barre du haut — `if (libraries &&
//! !library) return <NotFound />` de `pages/Library.tsx` : une bibliothèque que Tentacle ne montre
//! pas (musique, listes de lecture, collections — D-15) ou qui n'existe plus. Même dessin que la
//! page introuvable de la coquille (`NotFound.tsx`), mais DANS l'habillage : la référence
//! (`parcourir/bibliotheque-musique`) garde la barre, la flèche de retour à 24 sous elle, le bloc
//! centré dans un écran entier (`min-h-screen`) — la page dépasse donc la fenêtre de la barre.
//!
//! En attendant le composant commun (`besoins/socle.md` : `components::not_found_body`).
use gpui::{AnyElement, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, back_button, eyebrow};
use tentacle_gpui_kit::icons::mascot;
use tentacle_gpui_kit::{bench, i18n, route, theme};

/// Le corps de la page introuvable, à poser dans le cadre d'une page qui défile.
pub fn not_found_body(window: &Window, cx: &mut gpui::App) -> AnyElement {
    let p = theme::palette();
    // `BackButton fallback="/"` : l'historique s'il y en a un, sinon l'accueil.
    let back = back_button("library-not-found-back", false).on_click(|_, _, cx| {
        if !route::back(cx) {
            route::replace("/", cx);
        }
    });
    let title = div()
        .mb(px(12.0))
        .font_family(theme::FONT_DISPLAY)
        .text_size(px(40.0))
        .line_height(px(44.0))
        .font_weight(theme::WEIGHT_BOLD)
        .text_color(p.text_primary)
        .child(i18n::tr("common:notFoundTitle"));
    let sentence = div()
        .mb(px(32.0))
        .max_w(px(448.0))
        .text_size(px(14.0))
        .line_height(px(22.75))
        .text_color(p.text_secondary)
        .child(i18n::tr("common:notFoundDescription"));
    let home = Button::new("library-not-found-home", i18n::tr("common:backHome"))
        .variant(ButtonVariant::Solid)
        .size(ButtonSize::Large)
        .on_click(|_, _, cx| route::navigate("/", cx));
    div()
        .pt(theme::TOPNAV_HEIGHT)
        .child(
            div()
                .relative()
                .min_h(window.viewport_size().height - theme::BAND_HEIGHT)
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .px(px(24.0))
                .text_center()
                .children(bench::probe("library.notFound"))
                .child(div().absolute().left(px(48.0)).top(px(24.0)).child(back))
                .child(div().mb(px(24.0)).child(mascot(px(160.0), cx)))
                .child(eyebrow("404").mb(px(12.0)))
                .child(title)
                .child(sentence)
                .child(home),
        )
        .into_any_element()
}
