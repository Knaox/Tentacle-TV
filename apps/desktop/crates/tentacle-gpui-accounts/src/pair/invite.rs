//! « CONNECTER UN TÉLÉPHONE » (moteur `rapid/invite`) : cette page montre un QR code et six chiffres, un téléphone
//! les lit, et l'on dit ici si c'est le sien. Le code ne sert qu'une fois ; l'écran quitté, il ne vaut plus rien.
//!
//! Rien n'est décidé ici : qui a lu le code, ce qu'il recevra, l'expiration et les refus viennent du moteur. Le
//! dessin : `invite_view`.
use std::time::{Duration, Instant};

use gpui::{AppContext, Context, EventEmitter, Subscription, Window};
use tentacle_client::{
    Event, RapidAnswer, RapidApproval, RapidEvent, RapidIntent, RapidInvite, RapidInviting, RapidRequest,
};
use tentacle_gpui_kit::{engine, t};

use super::PairPage;
use super::rapid::refusal;
use super::steps::At;

/// Un appareil vient d'être confirmé : il rejoint « Mes appareils ».
pub struct Connected;

#[derive(Clone)]
pub(super) enum Step {
    Opening,
    Shown {
        invite: RapidInvite,
        until: Instant,
    },
    /// Un appareil a lu le code ; `said` : pourquoi la dernière réponse n'est pas partie.
    Asked {
        request: RapidRequest,
        said: Option<String>,
    },
    Answering(RapidRequest),
    /// Il n'y a plus de code : ce qui s'est passé, et ce qu'on peut faire.
    Over {
        said: String,
        hint: String,
    },
    /// `connected` : le nom de l'appareil ; rien : « Ce n'est pas moi ».
    Done {
        connected: Option<String>,
    },
}

pub struct InvitePanel {
    pub(super) step: Step,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<Connected> for InvitePanel {}

/// Les refus après lesquels la demande n'existe plus : il faut un autre code.
fn gone(code: &str) -> bool {
    matches!(code, "unknown_code" | "expired" | "already_approved")
}

fn waited_too_long() -> Step {
    Step::Over {
        said: t!("quickConnect:invite.gone"),
        hint: t!("quickConnect:invite.goneHint"),
    }
}

impl InvitePanel {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let subscriptions = vec![
            engine::on_event(cx, |panel, event, cx| match event {
                Event::Rapid(RapidEvent::Asked { request }) => panel.asked(request.clone(), cx),
                Event::Rapid(RapidEvent::InviteEnded) => panel.ended(cx),
                _ => {}
            }),
            cx.on_release(|_, cx| {
                let client = engine::client(cx);
                cx.spawn(async move |_| {
                    let _ = client.ask(RapidIntent::InviteCancel).await;
                })
                .detach();
            }),
        ];
        let mut panel = Self {
            step: Step::Opening,
            _subscriptions: subscriptions,
        };
        panel.open(cx);
        panel
    }

    /// Un code neuf (l'ouverture, « Nouveau code », « Connecter un autre appareil »).
    pub(super) fn open(&mut self, cx: &mut Context<Self>) {
        self.step = Step::Opening;
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |panel, cx| {
            let answer = client.ask(RapidIntent::Invite).await;
            let _ = panel.update(cx, |panel, cx| {
                panel.step = match answer {
                    Ok(RapidAnswer::Invite(RapidInviting::Open(invite))) => Step::Shown {
                        until: Instant::now() + Duration::from_secs(u64::from(invite.expires_in)),
                        invite,
                    },
                    Ok(RapidAnswer::Invite(RapidInviting::Refused { code })) => Step::Over {
                        said: refusal(code),
                        hint: String::new(),
                    },
                    _ => Step::Over {
                        said: refusal("server_error"),
                        hint: String::new(),
                    },
                };
                cx.notify();
            });
            // Le décompte avance à la seconde, tant que le code est à l'écran.
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                let shown = panel.update(cx, |panel, cx| {
                    let shown = matches!(panel.step, Step::Shown { .. });
                    if shown {
                        cx.notify();
                    }
                    shown
                });
                if !matches!(shown, Ok(true)) {
                    return;
                }
            }
        })
        .detach();
    }

    fn asked(&mut self, request: RapidRequest, cx: &mut Context<Self>) {
        if matches!(self.step, Step::Shown { .. }) {
            self.step = Step::Asked { request, said: None };
            cx.notify();
        }
    }

    fn ended(&mut self, cx: &mut Context<Self>) {
        self.step = match &self.step {
            Step::Shown { .. } => Step::Over {
                said: t!("quickConnect:invite.expired"),
                hint: t!("quickConnect:invite.expiredHint"),
            },
            Step::Asked { .. } => waited_too_long(),
            _ => return,
        };
        cx.notify();
    }

    /// « Connecter » (`approve`) ou « Ce n'est pas moi » (`deny`).
    pub(super) fn answer(&mut self, approve: bool, cx: &mut Context<Self>) {
        let Step::Asked { request, .. } = self.step.clone() else {
            return;
        };
        self.step = Step::Answering(request.clone());
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |panel, cx| {
            let request_id = request.request_id.clone();
            let intent = if approve {
                RapidIntent::Approve { request_id }
            } else {
                RapidIntent::Deny { request_id }
            };
            let answer = client.ask(intent).await;
            let _ = panel.update(cx, |panel, cx| {
                // La réponse n'est pas partie : la question reste à l'écran, avec la raison.
                let again = |said: String| Step::Asked {
                    request,
                    said: Some(said),
                };
                panel.step = match answer {
                    Ok(RapidAnswer::Approve(RapidApproval::Done { device_name })) => Step::Done {
                        connected: Some(device_name.unwrap_or_default()),
                    },
                    Ok(RapidAnswer::Deny(RapidApproval::Done { .. })) => Step::Done { connected: None },
                    Ok(
                        RapidAnswer::Approve(RapidApproval::Refused { code })
                        | RapidAnswer::Deny(RapidApproval::Refused { code }),
                    ) if gone(code) => waited_too_long(),
                    Ok(
                        RapidAnswer::Approve(RapidApproval::Refused { code })
                        | RapidAnswer::Deny(RapidApproval::Refused { code }),
                    ) => again(refusal(code)),
                    Ok(RapidAnswer::Approve(RapidApproval::AccountRefused { code, max_sessions })) => again(t!(
                        &format!("accountAccess:refusals.{code}"),
                        count = max_sessions.unwrap_or(1.0) as i64
                    )),
                    _ => again(refusal("server_error")),
                };
                if matches!(panel.step, Step::Done { connected: Some(_) }) {
                    cx.emit(Connected);
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Où l'on en est, pour les trois temps de la page.
    pub(super) fn at(&self) -> At {
        match self.step {
            Step::Opening | Step::Shown { .. } | Step::Over { .. } => At::Code,
            Step::Asked { .. } | Step::Answering(_) => At::Confirm,
            Step::Done { .. } => At::Done,
        }
    }
}

impl PairPage {
    /// L'un ou l'autre sens de la connexion rapide ; quitter l'invitation la ferme (`InvitePanel`, à sa mort).
    pub(super) fn show_code(&mut self, show: bool, window: &mut Window, cx: &mut Context<Self>) {
        if show == self.invite.is_some() {
            return;
        }
        // Le champ du code tapé n'est plus à l'écran : il ne doit plus rien recevoir.
        if show {
            window.focus(&self.focus, cx);
        } else if let Some(rapid) = &self.rapid {
            let input = rapid.read(cx).input.clone();
            input.update(cx, |state, cx| state.focus(window, cx));
        }
        self.invite = show.then(|| {
            let invite = cx.new(InvitePanel::new);
            cx.observe(&invite, |_, _, cx| cx.notify()).detach();
            cx.subscribe(&invite, |page, _, _: &Connected, cx| {
                if let Some(rapid) = page.rapid.clone() {
                    rapid.update(cx, |rapid, cx| rapid.reload_sessions_soon(cx));
                }
            })
            .detach();
            invite
        });
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::gone;

    #[test]
    fn a_request_that_no_longer_exists_needs_another_code() {
        assert!(["unknown_code", "expired", "already_approved"].into_iter().all(gone));
        assert!(
            !["jellyfin_unreachable", "server_error", "disabled"]
                .into_iter()
                .any(gone)
        );
    }
}
