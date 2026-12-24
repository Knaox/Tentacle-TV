//! « Invitation prête » : le lien entier, « Copier le lien », l'échéance, le lien local.
use super::*;

impl NewInvite {
    /// « Invitation prête » : le lien entier, « Copier le lien », l'échéance, le lien local.
    pub(super) fn ready(&mut self, invite: &AdminInviteCreated, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let url = invite.url.clone();
        let copy = cx.listener(move |dialog, _: &gpui::ClickEvent, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(url.clone()));
            dialog.copied = true;
            cx.notify();
        });
        div()
            .p(dialog::PAD)
            .child(dialog::head(
                t!("adminInvites:readyTitle"),
                Some(t!("adminInvites:readySubtitle").into()),
                WIDTH,
            ))
            .child(
                div()
                    .mt(px(20.0))
                    .flex()
                    .flex_col()
                    .gap(px(16.0))
                    .child(link_field("invite-ready", invite.url.clone(), self.copied, copy))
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
                        dialog::foot().mt_0().child(
                            Button::new("invite-done", t!("adminInvites:done"))
                                .variant(ButtonVariant::Soft)
                                .on_click(|_, _, cx| modal::close(cx)),
                        ),
                    ),
            )
    }
}
