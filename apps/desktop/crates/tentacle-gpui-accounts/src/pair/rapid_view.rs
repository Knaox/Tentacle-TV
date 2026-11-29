//! Le dessin de la « Connexion rapide » (`rapid`) : la saisie du code dans un panneau, ce que le
//! dernier geste a donné, la CONFIRMATION (l'appareil, sa sorte, d'où il vient, ce qu'il reçoit,
//! les mises en garde), puis « Appareils connectés ».
use gpui::{Context, Div, FontWeight, IntoElement, ParentElement, Render, Styled, Window, div, prelude::*, px};
use tentacle_client::{RapidRequest, RapidSession};
use tentacle_gpui_kit::components::{Button, ButtonVariant, Field, panel};
use tentacle_gpui_kit::engine::Loadable;
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::rapid::{RapidPanel, Step};

fn line(text: String, color: gpui::Rgba) -> Div {
    div()
        .text_size(px(14.0))
        .line_height(px(22.0))
        .text_color(color)
        .child(text)
}

/// `2026-11-24T…` → « 24/11/2026 » : la date d'une connexion.
fn day(iso: &str) -> String {
    match (iso.get(0..4), iso.get(5..7), iso.get(8..10)) {
        (Some(year), Some(month), Some(day)) => format!("{day}/{month}/{year}"),
        _ => iso.to_owned(),
    }
}

impl RapidPanel {
    fn typing(&self, said: Option<&(bool, String)>, busy: bool) -> Div {
        let p = theme::palette();
        let wrong = said.is_some_and(|(good, _)| !good);
        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .text_size(px(14.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.text_secondary)
                    .child(t!("quickConnect:codeLabel")),
            )
            .child(
                div()
                    .max_w(px(320.0))
                    .when(busy, |field| field.opacity(0.5))
                    .child(Field::new(&self.input).invalid(wrong)),
            )
            .children(said.map(|(good, text)| {
                let (glyph, ink) = if *good {
                    (Icon::CheckCircle, p.status_success_fg)
                } else {
                    (Icon::WarningCircle, p.status_error_fg)
                };
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(icon(glyph, px(16.0), ink))
                    .child(line(text.clone(), ink))
            }))
        // Pas de « visez le QR code » ici (H-17) : ce QR s'affiche sur l'AUTRE appareil et ne se vise
        // qu'avec un téléphone ; sur l'ordinateur, la page ne parle que de ce qu'on y fait — taper le code.
    }

    fn confirm(&self, request: &RapidRequest, busy: bool, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let remote = request.origin == "remote";
        let kind = t!(&format!("quickConnect:kinds.{}", request.kind));
        let origin = t!(&format!("quickConnect:origin.{}", request.origin));
        let grants = t!(&format!("quickConnect:grants.{}", request.grants));
        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                div()
                    .text_size(px(18.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(p.text_primary)
                    .child(t!("quickConnect:confirmTitle")),
            )
            .child(
                div()
                    .p(px(16.0))
                    .rounded(theme::RADIUS_LG)
                    .bg(p.surface_2)
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(px(16.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text_primary)
                            .child(request.device_name.clone()),
                    )
                    .child(line(format!("{kind} · {origin}"), p.text_secondary))
                    .child(line(grants, p.text_primary))
                    .when(request.key_verified, |card| {
                        card.child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .child(icon(Icon::ShieldCheck, px(14.0), p.status_success_fg))
                                .child(line(t!("quickConnect:keyVerified"), p.status_success_fg)),
                        )
                    }),
            )
            .when(request.administrator, |body| {
                body.child(line(t!("quickConnect:administratorNote"), p.status_warning_fg))
            })
            .when(remote, |body| {
                body.child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(8.0))
                        .child(icon(Icon::Warning, px(16.0), p.status_warning_fg).mt(px(3.0)))
                        .child(line(t!("quickConnect:remoteWarning"), p.status_warning_fg)),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(
                        Button::new("rapid-connect", t!("quickConnect:connect"))
                            .variant(ButtonVariant::Solid)
                            .disabled(busy)
                            .on_click(cx.listener(|panel, _, window, cx| panel.answer(true, window, cx))),
                    )
                    .child(
                        Button::new("rapid-deny", t!("quickConnect:deny"))
                            .variant(ButtonVariant::Soft)
                            .disabled(busy)
                            .on_click(cx.listener(|panel, _, window, cx| panel.answer(false, window, cx))),
                    ),
            )
    }

    fn sessions_section(&self, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let rows: Vec<RapidSession> = self.sessions.get().cloned().unwrap_or_default();
        let body = match self.sessions.state() {
            Loadable::Failed(_) => line(t!("quickConnect:refusals.server_error"), p.text_tertiary),
            _ if rows.is_empty() => line(t!("quickConnect:noSessions"), p.text_tertiary),
            _ => div()
                .flex()
                .flex_col()
                .children(rows.into_iter().enumerate().map(|(index, session)| {
                    let kind = t!(&format!("quickConnect:kinds.{}", session.kind));
                    let detail = format!(
                        "{kind} · {}",
                        t!("quickConnect:connectedOn", date = day(&session.created_at))
                    );
                    let target = session.clone();
                    div()
                        .py(px(12.0))
                        .when(index > 0, |row| row.border_t_1().border_color(p.border_subtle))
                        .flex()
                        .items_center()
                        .gap(px(12.0))
                        .child(
                            div()
                                .min_w_0()
                                .flex_1()
                                .child(line(session.device_name.clone(), p.text_primary))
                                .child(line(detail, p.text_tertiary).text_size(px(12.0))),
                        )
                        .child(
                            Button::new(("rapid-revoke", index), t!("quickConnect:disconnect"))
                                .variant(ButtonVariant::Soft)
                                .on_click(cx.listener(move |panel, _, _, cx| panel.confirm_revoke(&target, cx))),
                        )
                })),
        };
        div()
            .mt(px(40.0))
            .child(
                div()
                    .mb(px(12.0))
                    .text_size(px(12.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_tertiary)
                    .child(t!("quickConnect:sessionsTitle").to_uppercase()),
            )
            .child(panel().px(px(20.0)).py(px(8.0)).child(body))
    }
}

impl Render for RapidPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let main = match self.step.clone() {
            Step::Typing { said } => self.typing(said.as_ref(), false),
            Step::Looking => self.typing(None, true),
            Step::Confirm(request) => self.confirm(&request, false, cx),
            Step::Answering(request) => self.confirm(&request, true, cx),
        };
        div()
            .child(
                panel()
                    .p(px(24.0))
                    .flex()
                    .flex_col()
                    .gap(px(16.0))
                    .when(!self.entry.account, |card| {
                        card.child(line(t!("quickConnect:accountUnavailable"), p.text_tertiary))
                    })
                    .child(main),
            )
            .child(self.sessions_section(cx))
    }
}

#[cfg(test)]
mod tests {
    use super::day;

    #[test]
    fn a_connection_date_reads_day_first() {
        assert_eq!(day("2026-11-24T15:02:00.000Z"), "24/11/2026");
        assert_eq!(day("?"), "?");
    }
}
