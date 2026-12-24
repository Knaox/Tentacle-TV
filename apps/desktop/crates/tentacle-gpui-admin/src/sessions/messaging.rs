//! Les gestes vers une PERSONNE ou une SALLE (`AdminSessions.tsx` : `send`, `onGroupStop`) : un
//! message (bandeau sur l'écran d'une session, bandeau par lecteur ou chat d'une salle) et
//! « Arrêter pour tous » (confirmé ; une salle où personne ne lit se FERME). Le résultat se dit en
//! avis ; la pilule suit la commande.
use gpui::{App, AppContext, Context};
use tentacle_client::{AdminAnswer, AdminCommandKind, AdminFeedback, AdminIntent, AdminSessionAction};
use tentacle_gpui_kit::components::{modal, toast};
use tentacle_gpui_kit::{engine, t};

use super::compose::{self, Recipient};
use super::{SessionsPage, now_ms};

impl SessionsPage {
    /// « Message » d'une session (en lecture ou au repos).
    pub(crate) fn compose_to_session(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(page) = self.page.as_ref() else {
            return;
        };
        let found = page
            .playing
            .iter()
            .find(|card| card.id == id)
            .map(|card| (card.user_name.clone(), card.app_text.clone()))
            .or_else(|| {
                page.idle
                    .iter()
                    .find(|session| session.id == id)
                    .map(|session| (session.user_name.clone(), session.app.device_name()))
            });
        let Some((name, where_)) = found else {
            return;
        };
        compose::open(cx.entity().downgrade(), Recipient::Session { id, name, where_ }, cx);
    }

    /// « Message au groupe » : dans son chat si le serveur sait le faire (`sessions.groupChat`).
    pub(crate) fn compose_to_group(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(page) = self.page.as_ref() else {
            return;
        };
        let Some(group) = page.groups.iter().find(|group| group.group_id == id) else {
            return;
        };
        let names = group.members.iter().map(|member| member.user_name.clone()).collect();
        let to_chat = page.group_chat;
        compose::open(cx.entity().downgrade(), Recipient::Group { id, names, to_chat }, cx);
    }

    /// Envoie ce que la rédaction a écrit ; réussi, elle se ferme et l'avis le dit ; refusé, elle
    /// reste ouverte, le texte gardé, et dit l'échec.
    pub(crate) fn send_message(
        &mut self,
        recipient: Recipient,
        header: String,
        text: String,
        timeout_ms: Option<u32>,
        cx: &mut Context<Self>,
    ) {
        let id = recipient.id().to_owned();
        let now = self.now;
        self.mark(&id, |_| Some(AdminFeedback::sending(AdminCommandKind::Message, now)));
        let action = match &recipient {
            Recipient::Session { .. } => AdminSessionAction::Message {
                session_id: id.clone(),
                header,
                text,
                timeout_ms,
            },
            Recipient::Group { .. } => AdminSessionAction::GroupMessage {
                group_id: id.clone(),
                header,
                text,
                timeout_ms,
            },
        };
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let answer = client.ask(AdminIntent::SessionAction { action }).await;
            let _ = page.update(cx, |page, cx| {
                let result = match answer {
                    Ok(AdminAnswer::SessionAction(result)) => Some(result),
                    _ => None,
                };
                // Un message à une salle sans aucun lecteur atteint (hors chat) : un échec qui se dit.
                let reached = result.as_ref().is_some_and(|result| {
                    matches!(recipient, Recipient::Session { .. }) || result.via_chat || result.delivered > 0
                });
                page.settle_command(&id, reached);
                // La rédaction encore ouverte : refusé, elle le dit et garde le texte ; reçu, elle se ferme.
                let composer = page.composer.take().and_then(|weak| weak.upgrade());
                if let Some(composer) = &composer {
                    composer.update(cx, |composer, cx| {
                        composer.pending = false;
                        composer.failed = result.is_none();
                        cx.notify();
                    });
                    if result.is_none() {
                        page.composer = Some(composer.downgrade());
                    }
                }
                let Some(result) = result else {
                    return;
                };
                if composer.is_some() {
                    modal::close(cx);
                }
                let (delivered, total) = (result.delivered, result.total);
                let said = match &recipient {
                    Recipient::Session { name, .. } => t!("sessions:sentTo", name = name.clone()),
                    Recipient::Group { .. } if result.via_chat => {
                        t!(
                            "sessions:sentGroupChat",
                            count = delivered,
                            delivered = delivered,
                            total = total
                        )
                    }
                    Recipient::Group { .. } => {
                        t!(
                            "sessions:sentGroup",
                            count = delivered,
                            delivered = delivered,
                            total = total
                        )
                    }
                };
                toast::show(cx, said);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// « Arrêter pour tous » : confirmé d'abord (une salle où personne ne lit se ferme).
    pub(crate) fn confirm_group_stop(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(group) = self
            .page
            .as_ref()
            .and_then(|page| page.groups.iter().find(|group| group.group_id == id))
        else {
            return;
        };
        let (closing, count) = (group.closing, group.members.len());
        let weak = cx.entity().downgrade();
        modal::open(cx, 400.0, move |_, cx| {
            cx.new(|_| crate::confirm::Confirm {
                title: t!(if closing {
                    "sessions:stopAllCloseConfirm"
                } else {
                    "sessions:stopAllConfirm"
                }),
                body: if closing {
                    t!("sessions:stopAllCloseBody", count = count)
                } else {
                    t!("sessions:stopAllConfirmBody", count = count)
                },
                confirm: t!("sessions:confirmStop"),
                on_confirm: Box::new(move |cx: &mut App| {
                    let id = id.clone();
                    let _ = weak.update(cx, |page, cx| page.group_stop(id, cx));
                }),
            })
            .into()
        });
    }

    fn group_stop(&mut self, id: String, cx: &mut Context<Self>) {
        let now = self.now;
        self.mark(&id, |_| Some(AdminFeedback::sending(AdminCommandKind::Stop, now)));
        let action = AdminSessionAction::GroupStop { group_id: id.clone() };
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let answer = client.ask(AdminIntent::SessionAction { action }).await;
            let _ = page.update(cx, |page, cx| {
                match answer {
                    Ok(AdminAnswer::SessionAction(result)) => {
                        let delivered = result.delivered;
                        page.settle_command(&id, result.dissolved || delivered > 0);
                        let said = if result.dissolved {
                            t!("sessions:groupClosed", count = delivered, delivered = delivered)
                        } else {
                            t!(
                                "sessions:stoppedGroup",
                                count = delivered,
                                delivered = delivered,
                                total = result.total
                            )
                        };
                        toast::show(cx, said);
                    }
                    _ => {
                        page.settle_command(&id, false);
                        toast::failed(cx, t!("sessions:actionFailed"));
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// La commande a été reçue (ou non) : la pilule le dit.
    fn settle_command(&mut self, id: &str, done: bool) {
        let now = now_ms();
        self.mark(id, |feedback| {
            feedback.map(|feedback| {
                if done {
                    feedback.accepted(now)
                } else {
                    feedback.failed(now)
                }
            })
        });
    }
}
