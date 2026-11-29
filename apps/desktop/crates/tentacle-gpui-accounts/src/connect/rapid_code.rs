//! « CONNEXION RAPIDE » sur le NOUVEL appareil, devant un serveur Tentacle (F-23, moteur `rapid`) :
//! le moteur demande un code (`rapid/start`, au serveur visé, sinon au relais) ; on l'affiche en
//! grand, avec son QR code (la MATRICE vient du moteur, noir sur blanc quel que soit le thème) et le
//! temps qui lui reste. La suite arrive par évènement (`rapid/state`) : validé (la session s'ouvre,
//! `session/changed` fait le reste), refusé, expiré, échoué. L'écran quitté : `rapid/cancel`.
use std::time::{Duration, Instant};

use gpui::{
    Context, EventEmitter, IntoElement, ParentElement, Render, Styled, Subscription, Window, div, prelude::*, px, rgb,
};
use tentacle_client::{Event, RapidAnswer, RapidCode, RapidEvent, RapidIntent, RapidQr, RapidState};
use tentacle_gpui_kit::theme::{self, TextScale};
use tentacle_gpui_kit::{bench, engine, t};

use crate::auth::{AuthButton, AuthButtonKind, text_button};
use crate::text::tracked;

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

const CODE: TextScale = theme::DISPLAY_2;
/// Le côté d'un module du QR code, en points.
const MODULE: f32 = 4.0;

/// « 482913 » → « 482 913 » ; « K7QF2M9H » → « K7QF-2M9H » : le code tel qu'on le recopie.
fn spaced(code: &str) -> String {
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
fn qr(matrix: &RapidQr) -> impl IntoElement {
    let quiet = tentacle_client::RAPID_QR_QUIET_ZONE as f32 * MODULE;
    let side = f32::from(matrix.size) * MODULE;
    let rows = (0..usize::from(matrix.size)).map(|y| {
        let mut row = div().h(px(MODULE)).w(px(side)).flex();
        let mut x = 0;
        while x < usize::from(matrix.size) {
            let dark = matrix.dark(x, y);
            let start = x;
            while x < usize::from(matrix.size) && matrix.dark(x, y) == dark {
                x += 1;
            }
            let run = div().h_full().w(px((x - start) as f32 * MODULE));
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

impl Render for RapidCodeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let small = |text: String| {
            div()
                .text_size(px(14.0))
                .line_height(px(20.0))
                .text_color(p.text_secondary)
                .child(text)
        };
        let mut block = div().flex().flex_col().items_center().gap(px(16.0));
        block = match &self.phase {
            Phase::Asking => block.child(small(t!("auth:connecting")).text_color(p.text_tertiary)),
            Phase::Approved => block.child(small(t!("auth:signingIn"))),
            Phase::Code { code, until } => {
                let left = until.saturating_duration_since(Instant::now()).as_secs();
                let time = format!("{}:{:02}", left / 60, left % 60);
                block
                    .child(small(t!("quickConnect:showCode")).text_center())
                    .child(
                        div()
                            .relative()
                            .children(bench::probe("auth.rapid.code"))
                            .child(tracked(
                                spaced(&code.code).into(),
                                CODE,
                                CODE.size * 0.2,
                                p.text_primary,
                                window,
                            )),
                    )
                    .children(
                        code.server_name
                            .clone()
                            .map(|name| small(name).text_color(p.text_tertiary)),
                    )
                    .children(code.qr.as_ref().map(|matrix| {
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(8.0))
                            .child(qr(matrix))
                            .child(
                                small(t!("quickConnect:showQr"))
                                    .text_center()
                                    .text_color(p.text_tertiary),
                            )
                    }))
                    .when(code.via == tentacle_client::RapidVia::Relay, |block| {
                        block.child(
                            small(t!("quickConnect:relayNote"))
                                .text_center()
                                .text_color(p.text_tertiary),
                        )
                    })
                    .child(small(t!("quickConnect:expiresIn", time = time)).text_color(p.text_tertiary))
            }
            Phase::Said(text) => block.child(small(text.clone()).text_center()).child(
                AuthButton::new("auth.rapid.new-code", t!("quickConnect:newCode"))
                    .kind(AuthButtonKind::Secondary)
                    .on_click(cx.listener(|view, _, _, cx| view.start(cx))),
            ),
        };
        block.child(text_button(
            "auth.rapid.use-password",
            t!("quickConnect:usePassword"),
            None,
            cx.listener(|_, _, _, cx| cx.emit(RapidCodeEvent::UsePassword)),
        ))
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
