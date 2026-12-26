//! LA CONFIRMATION, obligatoire dans les deux sens : on reconnaît l'appareil avant de lui ouvrir son compte. Un
//! code tapé ici (`rapid_view`) ou un code montré ici et lu ailleurs (`invite_view`) : la même carte.
use gpui::{Div, ParentElement, Pixels, Styled, div, prelude::*, px};
use tentacle_client::RapidRequest;
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::{icon, t, theme};

use super::mine::glyph;

/// Les mots propres à chaque sens.
pub(super) struct Words {
    /// La question, au-dessus du nom.
    pub above: String,
    /// Le nom de l'appareil, ou ce qu'il demande.
    pub title: String,
    /// À distance : à quoi faire attention.
    pub remote: String,
}

/// Une remarque, son signe devant.
pub(super) fn note(sign: Icon, text: String, ink: gpui::Rgba) -> Div {
    div()
        .flex()
        .items_start()
        .gap(px(10.0))
        .child(icon(sign, px(19.0), ink).mt(px(2.0)))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .text_size(px(15.0))
                .line_height(px(23.0))
                .text_color(ink)
                .child(text),
        )
}

/// Quel appareil demande, d'où, ce qu'il reçoit, les mises en garde ; `foot` : le refus s'il y en a un, les gestes.
pub(super) fn confirm(request: &RapidRequest, words: Words, width: Pixels, foot: Div) -> Div {
    let p = theme::palette();
    let kind = t!(&format!("quickConnect:kinds.{}", request.kind));
    let origin = t!(&format!("quickConnect:origin.{}", request.origin));
    let grants = t!(&format!("quickConnect:grants.{}", request.grants));
    let said = |text: String| {
        div()
            .text_size(px(16.0))
            .line_height(px(24.0))
            .text_color(p.text_secondary)
            .child(text)
    };
    let sign = div()
        .size(px(104.0))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(28.0))
        .bg(p.fill_soft)
        .child(icon(glyph(&request.kind), px(52.0), p.text_primary));
    let who = div().flex().items_center().gap(px(24.0)).child(sign).child(
        div()
            .min_w_0()
            .flex_1()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(said(words.above))
            .child(title(words.title, TitleSize::D2).max_width(width - px(220.0)).lines(2))
            .child(said(format!("{kind} · {origin} · {grants}"))),
    );
    div()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .p(px(26.0))
        .rounded(px(24.0))
        .bg(p.fill_subtle)
        .child(who)
        .when(request.key_verified, |card| {
            card.child(note(
                Icon::ShieldCheck,
                t!("quickConnect:keyVerified"),
                p.status_success_fg,
            ))
        })
        .when(request.administrator, |card| {
            card.child(note(
                Icon::Warning,
                t!("quickConnect:administratorNote"),
                p.status_warning_fg,
            ))
        })
        .when(request.origin == "remote", |card| {
            card.child(note(Icon::Warning, words.remote, p.status_warning_fg))
        })
        .child(foot)
}
