//! Le dessin de la « Connexion rapide » (`rapid`) : le code en grandes cases, la CONFIRMATION (quel appareil demande,
//! d'où, ce qu'il reçoit, les mises en garde), puis le résultat.
use gpui::{Context, Div, IntoElement, ParentElement, Render, Styled, Window, div, prelude::*, px};
use tentacle_client::RapidRequest;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, ThemedInput, TitleSize, focus_on_press, title};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::{bench, icon, t, theme};

use super::cells::{Mood, cells};
use super::mine::glyph;
use super::outcome::{Verdict, done, refused};
use super::rapid::{RapidPanel, Step};
use super::view::{beside, room};

/// Une remarque, son signe devant.
fn note(sign: Icon, text: String, ink: gpui::Rgba) -> Div {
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

impl RapidPanel {
    /// Le code en grandes cases. Le champ est là, par-dessus et invisible : il reçoit le clic, la frappe et
    /// le collage ; les cases montrent ce qu'il tient.
    fn typing(&self, said: Option<&String>, busy: bool, window: &Window, cx: &mut Context<Self>) -> Div {
        let code = tidy(&self.input.read(cx).value());
        let mood = match (busy, said) {
            (true, _) => Mood::Busy,
            (false, Some(_)) => Mood::Wrong,
            (false, None) => Mood::Typing,
        };
        let boxes = cells(
            &code,
            length_of(&code),
            mood,
            room(window),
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
        let check = if busy {
            t!("quickConnect:checking")
        } else {
            t!("quickConnect:checkCode")
        };
        // Pas de « visez le QR code » ici (H-17) : ce QR s'affiche sur l'AUTRE appareil et ne se vise
        // qu'avec un téléphone ; sur l'ordinateur, la page ne parle que de ce qu'on y fait — taper le code.
        div()
            .flex()
            .flex_col()
            .gap(px(22.0))
            .child(div().flex().child(entry))
            .children(said.cloned().map(refused))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(14.0))
                    .child(
                        Button::new("rapid-check", check)
                            .variant(ButtonVariant::Solid)
                            .size(ButtonSize::Large)
                            .disabled(busy || code.is_empty())
                            .on_click(cx.listener(|panel, _, _, cx| panel.lookup(cx))),
                    )
                    .child(beside(t!("quickConnect:approveExpireNote"))),
            )
    }

    /// « Connecter cet appareil ? » : on le reconnaît d'abord.
    fn confirm(&self, request: &RapidRequest, busy: bool, window: &Window, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let kind = t!(&format!("quickConnect:kinds.{}", request.kind));
        let origin = t!(&format!("quickConnect:origin.{}", request.origin));
        let grants = t!(&format!("quickConnect:grants.{}", request.grants));
        let said = |text: String, ink| {
            div()
                .text_size(px(16.0))
                .line_height(px(24.0))
                .text_color(ink)
                .child(text)
        };
        let who = div()
            .flex()
            .items_center()
            .gap(px(24.0))
            .child(
                div()
                    .size(px(104.0))
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .rounded(px(28.0))
                    .bg(p.fill_soft)
                    .child(icon(glyph(&request.kind), px(52.0), p.text_primary)),
            )
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(said(t!("quickConnect:confirmTitle"), p.text_secondary))
                    .child(
                        title(request.device_name.clone(), TitleSize::D2)
                            .max_width(room(window) - px(220.0))
                            .lines(2),
                    )
                    .child(said(format!("{kind} · {origin} · {grants}"), p.text_secondary)),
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
                card.child(note(
                    Icon::Warning,
                    t!("quickConnect:remoteWarning"),
                    p.status_warning_fg,
                ))
            })
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(12.0))
                    .child(
                        Button::new("rapid-connect", t!("quickConnect:connect"))
                            .variant(ButtonVariant::Solid)
                            .size(ButtonSize::Large)
                            .disabled(busy)
                            .on_click(cx.listener(|panel, _, window, cx| panel.answer(true, window, cx))),
                    )
                    .child(
                        Button::new("rapid-deny", t!("quickConnect:deny"))
                            .variant(ButtonVariant::Soft)
                            .size(ButtonSize::Large)
                            .disabled(busy)
                            .on_click(cx.listener(|panel, _, window, cx| panel.answer(false, window, cx))),
                    ),
            )
    }

    fn result(&self, connected: Option<&String>, window: &Window, cx: &mut Context<Self>) -> Div {
        let (verdict, said, after) = match connected {
            Some(name) if name.is_empty() => (
                Verdict::Connected,
                t!("quickConnect:approvedUnnamed"),
                t!("mue:connect.doneHint"),
            ),
            Some(name) => (
                Verdict::Connected,
                t!("quickConnect:approved", name = name),
                t!("mue:connect.doneHint"),
            ),
            None => (Verdict::Denied, t!("quickConnect:denied"), t!("mue:connect.deniedHint")),
        };
        let again = Button::new("rapid-again", t!("mue:connect.again"))
            .variant(ButtonVariant::Soft)
            .on_click(cx.listener(|panel, _, window, cx| panel.again(window, cx)));
        done(verdict, said, after, room(window), again.into_any_element())
    }
}

impl Render for RapidPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let main = match self.step.clone() {
            Step::Typing { said } => self.typing(said.as_ref(), false, window, cx),
            Step::Looking => self.typing(None, true, window, cx),
            Step::Confirm(request) => self.confirm(&request, false, window, cx),
            Step::Answering(request) => self.confirm(&request, true, window, cx),
            Step::Done { connected } => self.result(connected.as_ref(), window, cx),
        };
        div()
            .flex()
            .flex_col()
            .gap(px(20.0))
            .when(!self.entry.account, |page| {
                page.child(note(
                    Icon::Info,
                    t!("quickConnect:accountUnavailable"),
                    p.text_secondary,
                ))
            })
            .child(main)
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
    use super::{length_of, tidy};

    #[test]
    fn the_boxes_follow_the_kind_of_code() {
        assert_eq!((tidy("482 913"), length_of("482913")), ("482913".to_owned(), 6));
        assert_eq!((tidy("k7qf-2m9h"), length_of("K7")), ("K7QF2M9H".to_owned(), 8));
        assert_eq!((length_of(""), length_of("4829137")), (6, 8));
    }
}
