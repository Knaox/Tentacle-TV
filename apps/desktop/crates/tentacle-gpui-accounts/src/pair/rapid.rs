//! « CONNEXION RAPIDE » vers un serveur Tentacle (F-23, contrat du moteur `rapid`) — le côté de
//! l'appareil DÉJÀ connecté : on tape le code que le nouvel appareil affiche (six chiffres, ou huit
//! signes par le relais ; espaces et tiret pardonnés), la recherche part au dernier signe ; puis
//! l'écran de CONFIRMATION, obligatoire (la parade à « valide mon code ») : l'appareil, sa sorte,
//! d'où il vient, ce qu'il reçoit — « Connecter » ou « Ce n'est pas moi ». Dessous, les appareils
//! connectés par code, déconnectables. Rien n'est décidé ici : les refus et les droits viennent
//! du moteur. Le dessin : `rapid_view`.
use gpui::{AppContext, Context, Entity, Window};
use tentacle_client::{
    Client, RapidAnswer, RapidApproval, RapidEntry, RapidIntent, RapidLookup, RapidRequest, RapidSession,
};
use tentacle_gpui_kit::components::{ConfirmSpec, InputEvent, InputState, confirm_dialog, modal};
use tentacle_gpui_kit::engine::{Refused, Resource};
use tentacle_gpui_kit::{engine, t};

/// Le téléphone relève toutes les deux secondes, puis le serveur inscrit sa session.
const REGISTERED_AFTER: std::time::Duration = std::time::Duration::from_millis(3_500);

#[derive(Clone)]
pub(crate) enum Step {
    /// La saisie ; `said` : pourquoi le dernier code n'a pas abouti.
    Typing {
        said: Option<String>,
    },
    Looking,
    Confirm(RapidRequest),
    Answering(RapidRequest),
    /// Le geste a abouti ; `connected` : le nom de l'appareil (vide : le serveur ne le dit pas), rien s'il est refusé.
    Done {
        connected: Option<String>,
    },
}

pub struct RapidPanel {
    pub(crate) entry: RapidEntry,
    pub(crate) input: Entity<InputState>,
    pub(crate) step: Step,
    pub(crate) sessions: Resource<Vec<RapidSession>>,
}

/// La forme d'un code complet : six chiffres (serveur) ou huit signes (relais), après avoir ôté
/// espaces et tirets. Le moteur juge la clé de contrôle ; ici on sait seulement QUAND chercher.
pub(crate) fn complete(typed: &str) -> bool {
    let tidy: Vec<char> = typed.chars().filter(|c| !c.is_whitespace() && *c != '-').collect();
    (tidy.len() == 6 && tidy.iter().all(char::is_ascii_digit)) || tidy.len() == 8
}

async fn read_sessions(client: Client) -> Result<Vec<RapidSession>, Refused> {
    match client.ask(RapidIntent::Sessions { all: false }).await? {
        RapidAnswer::Sessions(list) | RapidAnswer::Revoke(list) => Ok(list),
        _ => Err(Refused::internal()),
    }
}

/// Ce que le serveur de la session dit de la connexion rapide (`rapid/entry`) : offerte (`Ok`),
/// coupée par l'administration (`Err(true)`), ou inconnue — serveur d'avant (`Err(false)`).
pub(crate) async fn read_entry(client: Client) -> Result<RapidEntry, bool> {
    match client.ask(RapidIntent::Entry).await {
        Ok(RapidAnswer::Entry(entry)) if entry.available => Ok(entry),
        Ok(RapidAnswer::Entry(_)) => Err(true),
        _ => Err(false),
    }
}

pub(super) fn refusal(code: &str) -> String {
    t!(&format!("quickConnect:refusals.{code}"))
}

impl RapidPanel {
    pub fn new(entry: RapidEntry, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("482 913"));
        cx.subscribe_in(&input, window, |panel, state, event: &InputEvent, _, cx| match event {
            InputEvent::Change => {
                let typed = !state.read(cx).value().is_empty();
                // On corrige, ou l'on tape déjà le code suivant.
                if typed && matches!(panel.step, Step::Typing { said: Some(_) } | Step::Done { .. }) {
                    panel.step = Step::Typing { said: None };
                }
                if complete(&state.read(cx).value()) {
                    panel.lookup(cx);
                }
                cx.notify();
            }
            InputEvent::PressEnter { .. } => panel.lookup(cx),
            _ => {}
        })
        .detach();
        input.update(cx, |state, cx| state.focus(window, cx));
        Self {
            entry,
            input,
            step: Step::Typing { said: None },
            sessions: Resource::load(cx, |panel| &mut panel.sessions, read_sessions),
        }
    }

    pub(crate) fn lookup(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.step, Step::Typing { .. }) {
            return;
        }
        let typed = self.input.read(cx).value().to_string();
        if typed.trim().is_empty() {
            return;
        }
        self.step = Step::Looking;
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |panel, cx| {
            let answer = client.ask(RapidIntent::Lookup { input: typed }).await;
            let _ = panel.update(cx, |panel, cx| {
                panel.step = match answer {
                    Ok(RapidAnswer::Lookup(RapidLookup::Found(request))) => Step::Confirm(request),
                    Ok(RapidAnswer::Lookup(RapidLookup::BadCode)) => Step::Typing {
                        said: Some(t!("quickConnect:badCode")),
                    },
                    Ok(RapidAnswer::Lookup(RapidLookup::Refused { code })) => Step::Typing {
                        said: Some(refusal(code)),
                    },
                    _ => Step::Typing {
                        said: Some(refusal("server_error")),
                    },
                };
                cx.notify();
            });
        })
        .detach();
    }

    /// « Connecter » (`approve`) ou « Ce n'est pas moi » (`deny`).
    pub(crate) fn answer(&mut self, approve: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Step::Confirm(request) = self.step.clone() else {
            return;
        };
        self.step = Step::Answering(request.clone());
        cx.notify();
        let client = engine::client(cx);
        let request_id = request.request_id.clone();
        let input = self.input.clone();
        cx.spawn_in(window, async move |panel, cx| {
            let intent = if approve {
                RapidIntent::Approve { request_id }
            } else {
                RapidIntent::Deny { request_id }
            };
            let answer = client.ask(intent).await;
            let _ = panel.update_in(cx, |panel, window, cx| {
                let refused = |said: String| Step::Typing { said: Some(said) };
                let step = match answer {
                    Ok(RapidAnswer::Approve(RapidApproval::Done { device_name })) => Step::Done {
                        connected: Some(device_name.unwrap_or_default()),
                    },
                    Ok(RapidAnswer::Deny(RapidApproval::Done { .. })) => Step::Done { connected: None },
                    Ok(
                        RapidAnswer::Approve(RapidApproval::Refused { code, .. })
                        | RapidAnswer::Deny(RapidApproval::Refused { code, .. }),
                    ) => refused(refusal(code)),
                    Ok(RapidAnswer::Approve(RapidApproval::AccountRefused { code, max_sessions })) => refused(t!(
                        &format!("accountAccess:refusals.{code}"),
                        count = max_sessions.unwrap_or(1.0) as i64
                    )),
                    _ => refused(refusal("server_error")),
                };
                let connected = matches!(step, Step::Done { connected: Some(_) });
                panel.step = step;
                input.update(cx, |state, cx| {
                    state.set_value("", window, cx);
                    state.focus(window, cx);
                });
                if connected {
                    panel.sessions.reload(cx, |panel| &mut panel.sessions, read_sessions);
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Un appareil vient d'être confirmé : il est au registre dès qu'il a retiré sa session, deux secondes plus tard.
    pub(super) fn reload_sessions_soon(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |panel, cx| {
            cx.background_executor().timer(REGISTERED_AFTER).await;
            let _ = panel.update(cx, |panel, cx| {
                panel.sessions.reload(cx, |panel| &mut panel.sessions, read_sessions);
            });
        })
        .detach();
    }

    /// « Connecter un autre appareil » : le code repart de zéro.
    pub(crate) fn again(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.step = Step::Typing { said: None };
        self.input.update(cx, |state, cx| {
            state.set_value("", window, cx);
            state.focus(window, cx);
        });
        cx.notify();
    }

    /// « Déconnecter » un appareil connecté par code, après confirmation ; la liste relue.
    pub(crate) fn confirm_revoke(&mut self, session: &RapidSession, cx: &mut Context<Self>) {
        let panel = cx.entity().downgrade();
        let id = session.id.clone();
        let spec = ConfirmSpec {
            title: session.device_name.clone().into(),
            message: t!("quickConnect:disconnectConfirm").into(),
            confirm: t!("quickConnect:disconnect").into(),
            cancel: t!("common:cancel").into(),
            danger: true,
        };
        confirm_dialog(cx, spec, move |dialog, _, cx| {
            dialog.update(cx, |dialog, cx| dialog.set_pending(true, cx)).ok();
            let (id, client, panel) = (id.clone(), engine::client(cx), panel.clone());
            cx.spawn(async move |cx| {
                let answer = client.ask(RapidIntent::Revoke { id }).await;
                cx.update(|cx| {
                    modal::close(cx);
                    let _ = panel.update(cx, |panel, cx| {
                        if let Ok(RapidAnswer::Revoke(list)) = answer {
                            panel.sessions.set(list);
                            cx.notify();
                        } else {
                            panel.sessions.reload(cx, |panel| &mut panel.sessions, read_sessions);
                        }
                    });
                });
            })
            .detach();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::complete;

    #[test]
    fn the_lookup_starts_at_the_sixth_digit_or_the_eighth_sign() {
        assert!(complete("482 913"));
        assert!(complete("K7QF-2M9H"));
        assert!(!complete("48291"));
        assert!(!complete("K7QF-2M9"));
        assert!(!complete("4829AB"));
    }
}
