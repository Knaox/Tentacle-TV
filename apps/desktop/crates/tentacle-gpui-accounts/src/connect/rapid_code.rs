//! « CONNEXION RAPIDE » sur le NOUVEL appareil, devant un serveur Tentacle (F-23, moteur `rapid`) :
//! le moteur demande un code (`rapid/start`, au serveur visé, sinon au relais) ; on l'affiche en
//! grand, avec son QR code (la MATRICE vient du moteur, noir sur blanc quel que soit le thème) et le
//! temps qui lui reste. La suite arrive par évènement (`rapid/state`) : validé (la session s'ouvre,
//! `session/changed` fait le reste), refusé, expiré, échoué. L'écran quitté : `rapid/cancel`.
use std::time::{Duration, Instant};

use gpui::{
    Context, Div, EventEmitter, IntoElement, ParentElement, Pixels, Render, Styled, Subscription, Window, div, px, rgb,
};
use tentacle_client::{Event, RapidAnswer, RapidCode, RapidEvent, RapidIntent, RapidQr, RapidState};
use tentacle_gpui_kit::components::{Button, ButtonVariant, TitleSize, title};
use tentacle_gpui_kit::{bench, engine, t, theme};

use crate::auth::{AuthButton, AuthFrame, actions, auth_layout, form_width, is_low};

/// Ce que demande la vue à la page de connexion.
pub enum RapidCodeEvent {
    UsePassword,
}

enum Phase {
    Asking,
    Code { code: RapidCode, until: Instant },
    Said(String),
    Approved,
}

pub struct RapidCodeView {
    server_url: Option<String>,
    phase: Phase,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<RapidCodeEvent> for RapidCodeView {}

/// Le côté d'un module du QR code, en points ; dans une fenêtre basse, un cran de moins (six pixels sur
/// un écran Retina : il se vise encore d'un bras).
const MODULE: f32 = 4.0;
const MODULE_LOW: f32 = 3.0;

/// « 482913 » → « 482 913 » ; « K7QF2M9H » → « K7QF-2M9H » : le code tel qu'on le recopie.
pub(super) fn spaced(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    match chars.len() {
        6 => format!(
            "{} {}",
            chars[..3].iter().collect::<String>(),
            chars[3..].iter().collect::<String>()
        ),
        8 => format!(
            "{}-{}",
            chars[..4].iter().collect::<String>(),
            chars[4..].iter().collect::<String>()
        ),
        _ => code.to_owned(),
    }
}

/// Le QR code : une ligne par rangée, les modules noirs consécutifs en UN rectangle ; la marge
/// blanche (`RAPID_QR_QUIET_ZONE`) autour.
pub(crate) fn qr(matrix: &RapidQr, module: f32) -> impl IntoElement + use<> {
    let quiet = tentacle_client::RAPID_QR_QUIET_ZONE as f32 * module;
    let side = f32::from(matrix.size) * module;
    let rows = (0..usize::from(matrix.size)).map(|y| {
        let mut row = div().h(px(module)).w(px(side)).flex();
        let mut x = 0;
        while x < usize::from(matrix.size) {
            let dark = matrix.dark(x, y);
            let start = x;
            while x < usize::from(matrix.size) && matrix.dark(x, y) == dark {
                x += 1;
            }
            let run = div().h_full().w(px((x - start) as f32 * module));
            row = row.child(if dark { run.bg(rgb(0x000000)) } else { run });
        }
        row
    });
    div()
        .p(px(quiet))
        .bg(rgb(0xffffff))
        .rounded(theme::RADIUS_LG)
        .children(rows)
}

impl RapidCodeView {
    pub fn new(server_url: Option<String>, cx: &mut Context<Self>) -> Self {
        let subscriptions = vec![
            engine::on_event(cx, |view, event, cx| {
                if let Event::Rapid(RapidEvent::State { state }) = event {
                    view.moved(*state, cx);
                }
            }),
            cx.on_release(|_, cx| {
                let client = engine::client(cx);
                cx.spawn(async move |_| {
                    let _ = client.ask(RapidIntent::Cancel).await;
                })
                .detach();
            }),
        ];
        let mut view = Self {
            server_url,
            phase: Phase::Asking,
            _subscriptions: subscriptions,
        };
        view.start(cx);
        view
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        self.phase = Phase::Asking;
        cx.notify();
        let (client, server_url) = (engine::client(cx), self.server_url.clone());
        cx.spawn(async move |view, cx| {
            let answer = client.ask(RapidIntent::Start { server_url }).await;
            let _ = view.update(cx, |view, cx| {
                view.phase = match answer {
                    Ok(RapidAnswer::Start(code)) => Phase::Code {
                        until: Instant::now() + Duration::from_secs(u64::from(code.expires_in)),
                        code,
                    },
                    Ok(_) => Phase::Said(t!("quickConnect:refusals.server_error")),
                    // Un serveur d'avant : sa connexion par mot de passe.
                    Err(refused) if refused.code == "rapid_unavailable" => {
                        Phase::Said(t!("quickConnect:serverFromBefore"))
                    }
                    Err(refused) => Phase::Said(t!(&format!("quickConnect:refusals.{}", refused.code))),
                };
                cx.notify();
            });
            // Le décompte avance à la seconde, tant que le code vit.
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                let alive = view.update(cx, |view, cx| {
                    cx.notify();
                    matches!(view.phase, Phase::Code { .. })
                });
                if !matches!(alive, Ok(true)) {
                    return;
                }
            }
        })
        .detach();
    }

    fn moved(&mut self, state: RapidState, cx: &mut Context<Self>) {
        self.phase = match state {
            RapidState::Approved => Phase::Approved,
            RapidState::Denied => Phase::Said(t!("quickConnect:states.denied")),
            RapidState::Expired => Phase::Said(t!("quickConnect:states.expired")),
            RapidState::Failed => Phase::Said(t!("quickConnect:states.failed")),
        };
        cx.notify();
    }
}

/// Une ligne de texte sous le code (`.m`, 15).
fn note(text: String) -> Div {
    div()
        .text_size(px(15.0))
        .line_height(px(22.0))
        .text_color(theme::palette().text_secondary)
        .child(text)
}

impl RapidCodeView {
    /// Le code en très grand ; à côté de son QR code, où le taper et le temps qui lui reste.
    fn code(&self, code: &RapidCode, until: Instant, width: Pixels, low: bool) -> Div {
        let p = theme::palette();
        let left = until.saturating_duration_since(Instant::now()).as_secs();
        let time = format!("{}:{:02}", left / 60, left % 60);
        let quiet = |text: String| note(text).text_color(p.text_tertiary);
        let says = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(note(t!("mue:enter.typeCodeHint")))
            .children(code.qr.as_ref().filter(|_| !low).map(|_| quiet(t!("mue:enter.scan"))))
            .children((code.via == tentacle_client::RapidVia::Relay).then(|| quiet(t!("quickConnect:relayNote"))))
            .children(code.server_name.clone().filter(|_| !low).map(quiet))
            .child(quiet(t!("quickConnect:expiresIn", time = time)));
        div()
            .flex()
            .flex_col()
            .gap(px(18.0))
            .child(
                div().relative().children(bench::probe("auth.rapid.code")).child(
                    title(spaced(&code.code), TitleSize::D0)
                        .max_width(width)
                        .color(p.accent),
                ),
            )
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(20.0))
                    .children(code.qr.as_ref().map(|matrix| {
                        div()
                            .flex_none()
                            .child(qr(matrix, if low { MODULE_LOW } else { MODULE }))
                    }))
                    .child(says),
            )
    }
}

impl Render for RapidCodeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let width = form_width(window);
        let low = is_low(window);
        let body = match &self.phase {
            Phase::Asking => note(t!("auth:connecting")),
            Phase::Approved => note(t!("auth:signingIn")),
            Phase::Code { code, until } => self.code(code, *until, width, low),
            Phase::Said(text) => note(text.clone()),
        };
        let again = matches!(self.phase, Phase::Said(_)).then(|| {
            AuthButton::new("auth.rapid.new-code", t!("quickConnect:newCode"))
                .on_click(cx.listener(|view, _, _, cx| view.start(cx)))
        });
        let back = Button::new("auth.rapid.use-password", t!("mue:enter.backToPassword"))
            .variant(ButtonVariant::Soft)
            .on_click(cx.listener(|_, _, _, cx| cx.emit(RapidCodeEvent::UsePassword)));
        auth_layout(
            AuthFrame {
                key: "rapid",
                title: t!("mue:enter.typeCode").into(),
                subtitle: None,
                header: None,
                body: body.into_any_element(),
                footer: Some(actions().children(again).child(back).into_any_element()),
            },
            window,
            cx,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::spaced;

    #[test]
    fn a_code_reads_as_it_is_copied() {
        assert_eq!(spaced("482913"), "482 913");
        assert_eq!(spaced("K7QF2M9H"), "K7QF-2M9H");
        assert_eq!(spaced("ABC"), "ABC");
    }
}
