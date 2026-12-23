//! Un message de l'ADMINISTRATION dans le fil (`AdminChatNote.tsx`, `chatAdmin.css`) — le « Message
//! au groupe » du tableau de bord des sessions : une note sur toute la largeur, ni une bulle à soi
//! ni celle d'un membre (même quand l'administrateur est dans la salle). Le libellé et l'heure à
//! l'accent, l'en-tête s'il y en a un, puis le texte. Écart : le bouclier en trait normal (CEF : gras).
use gpui::{Div, FontWeight, ParentElement, Styled, div, px};
use tentacle_client::WtChatMessage;
use tentacle_gpui_kit::{Icon, icon, t};

use super::Skin;
use super::words::clock;

pub(super) fn admin_note(message: &WtChatMessage, skin: &Skin) -> Div {
    div()
        .mt(px(12.0))
        .pt(px(8.0))
        .px(px(14.0))
        .pb(px(9.0))
        .rounded(px(14.0))
        .bg(skin.fill)
        .text_color(skin.fg)
        .child(
            div()
                .mb(px(3.0))
                .flex()
                .items_center()
                .gap(px(5.0))
                .text_size(px(12.5))
                .font_weight(FontWeight(650.0))
                .text_color(skin.accent)
                .child(icon(Icon::ShieldCheck, px(13.0), skin.accent))
                .child(t!("watchTogether:chatAdmin"))
                .child(div().ml_auto().child(clock(message.at))),
        )
        .children(message.header.clone().map(|header| {
            div()
                .text_size(px(15.0))
                .line_height(px(22.0))
                .font_weight(FontWeight(650.0))
                .child(header)
        }))
        .child(
            div()
                .text_size(px(15.0))
                .line_height(px(22.0))
                .child(message.text.clone()),
        )
}
