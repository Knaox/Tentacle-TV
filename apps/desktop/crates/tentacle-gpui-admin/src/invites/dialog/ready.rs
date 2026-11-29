//! « Invitation prête » : le lien entier, « Copier le lien », l'échéance, le lien local.
use super::*;

impl NewInvite {
    /// « Invitation prête » : le lien entier, « Copier le lien », l'échéance, le lien local.
    pub(super) fn ready(&mut self, invite: &AdminInviteCreated, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let url = invite.url.clone();
        div()
            .child(header(t!("adminInvites:readyTitle"), t!("adminInvites:readySubtitle")))
            .child(
                div()
                    .px(px(24.0))
                    .pb(px(24.0))
                    .pt(px(20.0))
                    .flex()
                    .flex_col()
                    .gap(px(16.0))
                    .child(
                        div().child(label(t!("adminInvites:linkLabel"))).child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .min_w_0()
                                        .flex_1()
                                        .rounded(theme::RADIUS_MD)
                                        .bg(p.fill_subtle)
                                        .border_1()
                                        .border_color(p.border_subtle)
                                        .px(px(12.0))
                                        .py(px(10.0))
                                        .font_family(tentacle_gpui_kit::theme::FONT_MONO)
                                        .text_size(px(14.0))
                                        .text_color(p.text_primary)
                                        .child(invite.url.clone()),
                                )
                                .child(
                                    Button::new(
                                        "invite-ready-copy",
                                        if self.copied {
                                            t!("adminInvites:copied")
                                        } else {
                                            t!("adminInvites:copyLink")
                                        },
                                    )
                                    .variant(ButtonVariant::Solid)
                                    .icon(if self.copied { Icon::Check } else { Icon::Copy })
                                    .on_click(cx.listener(
                                        move |dialog, _, _, cx| {
                                            cx.write_to_clipboard(ClipboardItem::new_string(url.clone()));
                                            dialog.copied = true;
                                            cx.notify();
                                        },
                                    )),
                                ),
                        ),
                    )
                    .children(invite.deadline.clone().map(|date| {
                        div().text_size(px(14.0)).text_color(p.text_tertiary).child(t!(
                            "adminInvites:summary",
                            people = plural("people", invite.max_uses),
                            date = date
                        ))
                    }))
                    .when(invite.local_only, |block| {
                        block.child(
                            kit::notice(Tone::Warning, None, t!("adminInvites:localLinkWarning")).child(
                                div()
                                    .id("invite-local-action")
                                    .mt(px(8.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.status_warning_fg)
                                    .cursor_pointer()
                                    .hover(|style| style.underline())
                                    .child(t!("adminInvites:localLinkAction"))
                                    .on_click(|_, _, cx: &mut App| {
                                        modal::close(cx);
                                        route::navigate("/admin/remote-access", cx);
                                    }),
                            ),
                        )
                    })
                    .child(
                        div().flex().justify_end().child(
                            Button::new("invite-done", t!("adminInvites:done"))
                                .variant(ButtonVariant::Soft)
                                .on_click(|_, _, cx| modal::close(cx)),
                        ),
                    ),
            )
    }
}
