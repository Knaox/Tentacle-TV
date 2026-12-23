//! Le dessin de la « Connexion rapide » (`rapid`) : le code en grandes cases, ce que le
//! dernier geste a donné, la CONFIRMATION (l'appareil, sa sorte, d'où il vient, ce qu'il reçoit,
//! les mises en garde), puis « Appareils connectés ».
use gpui::{Context, Div, FontWeight, IntoElement, ParentElement, Render, Styled, Window, div, prelude::*, px};
use tentacle_client::{RapidRequest, RapidSession};
use tentacle_gpui_kit::components::{
    Button, ButtonSize, ButtonVariant, ThemedInput, TitleSize, focus_on_press, panel, title,
};
use tentacle_gpui_kit::engine::Loadable;
use tentacle_gpui_kit::{Icon, bench, icon, t, theme};

use super::cells::{Mood, cells};
use super::rapid::{RapidPanel, Step};

fn line(text: String, color: gpui::Rgba) -> Div {
    div()
        .text_size(px(15.0))
        .line_height(px(23.0))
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
    /// Le code en grandes cases. Le champ est là, par-dessus et invisible : il reçoit le clic, la frappe et
    /// le collage ; les cases montrent ce qu'il tient.
    fn typing(&self, said: Option<&(bool, String)>, busy: bool, window: &Window, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let wrong = said.is_some_and(|(good, _)| !good);
        let code = tidy(&self.input.read(cx).value());
        let mood = if busy {
            Mood::Busy
        } else if wrong {
            Mood::Wrong
        } else {
            Mood::Typing
        };
        let boxes = cells(
            &code,
            length_of(&code),
            mood,
            super::view::room(window),
            window.viewport_size().width,
        );
        let entry = div()
            .relative()
            .children(bench::probe("rapid-code"))
            .child(boxes)
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .opacity(0.0)
                    .cursor_text()
                    .on_mouse_down(gpui::MouseButton::Left, focus_on_press(&self.input))
                    .child(ThemedInput::new(&self.input)),
            );
        div()
            .flex()
            .flex_col()
            .gap(px(26.0))
            .child(div().flex().child(entry))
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
                    .child(icon(glyph, px(20.0), ink))
                    .child(line(text.clone(), ink))
            }))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(14.0))
                    .child(
                        Button::new("rapid-check", t!("quickConnect:checkCode"))
                            .variant(ButtonVariant::Solid)
                            .size(ButtonSize::Large)
                            .disabled(busy || code.is_empty())
                            .on_click(cx.listener(|panel, _, _, cx| panel.lookup(cx))),
                    )
                    .child(super::view::beside(t!("quickConnect:approveExpireNote"))),
            )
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
                title(t!("quickConnect:confirmTitle"), TitleSize::D2)
                    .max_width(px(640.0))
                    .lines(2),
            )
            .child(
                div()
                    .p(px(18.0))
                    .rounded(px(15.0))
                    .bg(p.fill_subtle)
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(px(17.0))
                            .line_height(px(24.0))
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
            .mt(px(48.0))
            .child(title(t!("quickConnect:sessionsTitle"), TitleSize::D3))
            .child(panel().mt(px(14.0)).px(px(22.0)).py(px(10.0)).child(body))
    }
}

impl Render for RapidPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let main = match self.step.clone() {
            Step::Typing { said } => self.typing(said.as_ref(), false, window, cx),
            Step::Looking => self.typing(None, true, window, cx),
            Step::Confirm(request) => panel().p(px(24.0)).child(self.confirm(&request, false, cx)),
            Step::Answering(request) => panel().p(px(24.0)).child(self.confirm(&request, true, cx)),
        };
        div()
            .when(!self.entry.account, |page| {
                page.child(line(t!("quickConnect:accountUnavailable"), p.text_tertiary).mb(px(18.0)))
            })
            .child(main)
            .child(self.sessions_section(cx))
    }
}

/// Le code sans ses espaces ni ses tirets, en capitales, huit signes au plus. PUR.
fn tidy(typed: &str) -> String {
    typed
        .chars()
        .filter(|sign| !sign.is_whitespace() && *sign != '-')
        .flat_map(char::to_uppercase)
        .take(8)
        .collect()
}

/// Six chiffres (le serveur), ou huit signes dès qu'une lettre ou un septième signe paraît (le relais).
fn length_of(code: &str) -> usize {
    if code.chars().count() > 6 || code.chars().any(|sign| !sign.is_ascii_digit()) {
        8
    } else {
        6
    }
}

#[cfg(test)]
mod tests {
    use super::{day, length_of, tidy};

    #[test]
    fn the_boxes_follow_the_kind_of_code() {
        assert_eq!((tidy("482 913"), length_of("482913")), ("482913".to_owned(), 6));
        assert_eq!((tidy("k7qf-2m9h"), length_of("K7")), ("K7QF2M9H".to_owned(), 8));
        assert_eq!((length_of(""), length_of("4829137")), (6, 8));
    }

    #[test]
    fn a_connection_date_reads_day_first() {
        assert_eq!(day("2026-11-24T15:02:00.000Z"), "24/11/2026");
        assert_eq!(day("?"), "?");
    }
}
