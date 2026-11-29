//! Le corps de la page INTROUVABLE (`pages/NotFound.tsx`) : la mascotte de 160, « 404 », le
//! titre, la phrase, « Retour à l'accueil », et la flèche de retour à (48, 24) de son coin — qui
//! remplit son parent. La coquille le pose seul dans la fenêtre (une adresse que personne ne
//! connaît) ; une page le pose SOUS la barre (une bibliothèque de musique dans Tentacle).
//!
//! Écart : la mascotte de la référence PLEURE et se balance (`CryingTentacle`) ; ici le poulpe de
//! la marque, immobile.
use gpui::{App, Div, div, prelude::*, px};

use crate::components::{Button, ButtonSize, ButtonVariant, back_button, eyebrow};
use crate::icons::mascot;
use crate::{i18n, route, theme};

/// Le corps de « Page introuvable », qui remplit son parent (sans fond : l'appelant le pose).
pub fn not_found_body(cx: &mut App) -> Div {
    let p = theme::palette();
    // `BackButton fallback="/"` : l'historique s'il y en a un, sinon l'accueil.
    let back = back_button("not-found-back", false).on_click(|_, _, cx| {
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
    let home = Button::new("not-found-home", i18n::tr("common:backHome"))
        .variant(ButtonVariant::Solid)
        .size(ButtonSize::Large)
        .on_click(|_, _, cx| route::navigate("/", cx));
    div()
        .size_full()
        .relative()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .px(px(24.0))
        .text_center()
        .child(div().absolute().left(px(48.0)).top(px(24.0)).child(back))
        .child(div().mb(px(24.0)).child(mascot(px(160.0), cx)))
        .child(eyebrow("404").mb(px(12.0)))
        .child(title)
        .child(sentence)
        .child(home)
}
