//! Les adresses à traiter comme LOCALES (`AdminBandwidthIps.tsx`) : l'aide, les pastilles à croix,
//! et — le « + » de la ligne « Réseau local » ouvert — le champ d'ajout (« Ajouter », « Annuler »,
//! « Adresse IP ou plage invalide. »). Le brouillon est celui du formulaire : « Enregistrer » envoie tout.
use gpui::{
    Context, Div, FontWeight, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_gpui_kit::components::{Button, ButtonVariant, Field};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::BandwidthCard;

pub(super) fn ips(card: &BandwidthCard, cx: &mut Context<BandwidthCard>) -> Option<Div> {
    if !card.adding && card.ips.is_empty() {
        return None;
    }
    let p = theme::palette();
    let mut chips = div().flex().flex_wrap().gap(px(8.0));
    for (index, ip) in card.ips.iter().enumerate() {
        let gone = ip.clone();
        chips = chips.child(
            div()
                .h(px(28.0))
                .pl(px(10.0))
                .pr(px(4.0))
                .flex()
                .items_center()
                .gap(px(4.0))
                .rounded(theme::RADIUS_PILL)
                .bg(p.fill_soft)
                .text_size(px(12.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_primary)
                .child(div().font_family("Menlo").child(ip.clone()))
                .child(
                    div()
                        .id(("bandwidth-ip-remove", index))
                        .size(px(20.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(theme::RADIUS_PILL)
                        .cursor_pointer()
                        .hover(|style| style.bg(theme::palette().fill_subtle))
                        .tooltip(tentacle_gpui_kit::components::tip(t!(
                            "admin:bandwidthIpRemove",
                            ip = ip.clone()
                        )))
                        .child(icon(Icon::XBold, px(12.0), p.text_tertiary))
                        .on_click(cx.listener(move |card, _, _, cx| {
                            card.ips.retain(|known| *known != gone);
                            cx.notify();
                        })),
                ),
        );
    }
    Some(
        div()
            .ml(px(12.0))
            .pl(px(12.0))
            .border_l_2()
            .border_color(p.border_subtle)
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(p.text_tertiary)
                    .child(t!("admin:bandwidthIpsHelp")),
            )
            .when(!card.ips.is_empty(), |list| list.child(chips))
            .when(card.adding, |list| {
                list.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .w(px(288.0))
                                .child(Field::new(&card.ip_draft).invalid(card.ip_invalid)),
                        )
                        .child(
                            Button::new("bandwidth-ip-add", t!("admin:bandwidthIpAdd"))
                                .variant(ButtonVariant::Soft)
                                .on_click(cx.listener(|card, _, window, cx| card.add_ip(window, cx))),
                        )
                        .child(
                            Button::new("bandwidth-ip-cancel", t!("common:cancel"))
                                .variant(ButtonVariant::Ghost)
                                .on_click(cx.listener(|card, _, _, cx| {
                                    card.adding = false;
                                    card.ip_invalid = false;
                                    cx.notify();
                                })),
                        )
                        .when(card.ip_invalid, |line| {
                            line.child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(p.status_error_fg)
                                    .child(t!("admin:bandwidthIpInvalid")),
                            )
                        }),
                )
            }),
    )
}
