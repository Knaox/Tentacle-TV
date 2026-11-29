//! LE LIEN ACTIF d'un partage de statistiques (`StatsShareLinkPanel.tsx`, `ShareLinkField.tsx`) : le
//! champ et son « Copier » (coche et « Copié ! » deux secondes), la page publique à voir de ses
//! yeux, puis la révocation, à part et confirmée (elle coupe le lien pour tous et ne se défait pas).
//! L'adresse : celle du serveur + `/share/<jeton>` (`shareListUrl`).
use gpui::{ClipboardItem, Context, Div, div, prelude::*, px};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, session, t};

use super::share::ShareStats;

fn url_of(token: &str, cx: &Context<ShareStats>) -> String {
    let server = session::view(cx).map(|view| view.server_url).unwrap_or_default();
    format!("{}/share/{token}", server.trim_end_matches('/'))
}

pub fn panel(share: &ShareStats, token: &str, cx: &mut Context<ShareStats>) -> Div {
    let p = theme::palette();
    let url = url_of(token, cx);
    let copied = share.copied();
    let (confirming, revoking) = share.confirming();
    let copy_url = url.clone();
    let open_url = url.clone();
    let field = div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .py(px(6.0))
        .pl(px(12.0))
        .pr(px(6.0))
        .rounded(theme::RADIUS_LG)
        .border_1()
        .border_color(p.border_subtle)
        .bg(p.fill_subtle)
        .child(
            div()
                .min_w_0()
                .flex_1()
                .truncate()
                .text_size(px(14.0))
                .text_color(p.text_secondary)
                .child(url),
        )
        .child(
            Button::new(
                "stats-share-copy",
                if copied {
                    t!("common:linkCopied")
                } else {
                    t!("common:copyLink")
                },
            )
            .variant(if copied {
                ButtonVariant::Accent
            } else {
                ButtonVariant::Soft
            })
            .size(ButtonSize::Small)
            .icon(if copied { Icon::Check } else { Icon::Copy })
            .on_click(cx.listener(move |share, _, _, cx| share.copy(&copy_url, cx))),
        );
    let preview = Button::new("stats-share-preview", t!("statsShare:preview"))
        .variant(ButtonVariant::Soft)
        .icon(Icon::ArrowSquareOut)
        .on_click(move |_, _, cx| cx.open_url(&open_url));
    let revoke = if confirming {
        div()
            .p(px(16.0))
            .rounded(theme::RADIUS_XL)
            .bg(p.danger_surface)
            .child(
                div()
                    .text_size(px(14.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.text_primary)
                    .child(t!("statsShare:revokeConfirmTitle")),
            )
            .child(
                div()
                    .mt(px(4.0))
                    .text_size(px(13.0))
                    .line_height(px(18.0))
                    .text_color(p.text_secondary)
                    .child(t!("statsShare:revokeConfirmBody")),
            )
            .child(
                div()
                    .mt(px(12.0))
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        Button::new("stats-share-revoke-cancel", t!("statsShare:cancel"))
                            .variant(ButtonVariant::Soft)
                            .size(ButtonSize::Small)
                            .on_click(cx.listener(|share, _, _, cx| share.set_confirming(false, cx))),
                    )
                    .child(
                        Button::new("stats-share-revoke-confirm", t!("statsShare:revokeConfirm"))
                            .variant(ButtonVariant::Danger)
                            .size(ButtonSize::Small)
                            .disabled(revoking)
                            .on_click(cx.listener(|share, _, _, cx| share.ask_revoke(cx))),
                    ),
            )
    } else {
        div().ml(px(-8.0)).child(
            Button::new("stats-share-revoke", t!("statsShare:revoke"))
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Small)
                .on_click(cx.listener(|share, _, _, cx| share.set_confirming(true, cx))),
        )
    };
    div()
        .child(field)
        .child(div().mt(px(12.0)).flex().gap(px(8.0)).child(preview))
        .child(
            div()
                .mt(px(20.0))
                .pt(px(16.0))
                .border_t_1()
                .border_color(p.border_subtle)
                .child(revoke),
        )
}

impl ShareStats {
    pub(super) fn copy(&mut self, url: &str, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(url.to_owned()));
        self.copied = true;
        cx.notify();
        cx.spawn(async move |share, cx| {
            cx.background_executor().timer(std::time::Duration::from_secs(2)).await;
            let _ = share.update(cx, |share, cx| {
                share.copied = false;
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn copied(&self) -> bool {
        self.copied
    }

    pub(super) fn confirming(&self) -> (bool, bool) {
        (self.confirming, self.revoking)
    }

    pub(super) fn set_confirming(&mut self, confirming: bool, cx: &mut Context<Self>) {
        self.confirming = confirming;
        cx.notify();
    }

    pub(super) fn ask_revoke(&mut self, cx: &mut Context<Self>) {
        self.revoke(cx);
    }
}
