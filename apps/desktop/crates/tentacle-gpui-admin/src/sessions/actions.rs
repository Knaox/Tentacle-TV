//! Les gestes de la page : chaque commande suivie jusqu'à ce que l'instantané en montre l'effet
//! (pause, reprise, arrêt confirmé).
use gpui::{App, AppContext, Context};
use tentacle_client::{AdminAnswer, AdminCommandKind, AdminFeedback, AdminIntent, AdminSessionAction};
use tentacle_gpui_kit::components::toast;
use tentacle_gpui_kit::{engine, t};

use super::{SessionsPage, now_ms};

impl SessionsPage {
    /// Chaque commande suivie apprend de l'instantané ; un arrêt confirmé se dit.
    pub(super) fn settle(&mut self, cx: &mut Context<Self>) {
        let targets = self.page.as_ref().map(|page| page.targets.clone()).unwrap_or_default();
        let mut stopped = Vec::new();
        let now = self.now;
        self.feedback = self
            .feedback
            .iter()
            .filter_map(|(id, feedback)| {
                let target = targets.iter().find(|(known, _)| known == id).map(|(_, state)| *state);
                let settled = feedback.settle(target, now);
                if feedback.confirmed_by(settled) && feedback.command == AdminCommandKind::Stop {
                    stopped.push(id.clone());
                }
                settled.map(|settled| (id.clone(), settled))
            })
            .collect();
        for id in stopped {
            let name = self
                .page
                .as_ref()
                .and_then(|page| page.playing.iter().find(|card| card.id == id))
                .map(|card| card.user_name.clone());
            toast::show(
                cx,
                name.map_or_else(|| t!("sessions:stopped"), |name| t!("sessions:stoppedWho", name = name)),
            );
        }
    }

    pub(super) fn mark(&mut self, id: &str, change: impl Fn(Option<AdminFeedback>) -> Option<AdminFeedback>) {
        let index = self.feedback.iter().position(|(known, _)| known == id);
        match (index, change(index.map(|index| self.feedback[index].1))) {
            (Some(index), Some(next)) => self.feedback[index].1 = next,
            (Some(index), None) => {
                self.feedback.remove(index);
            }
            (None, Some(next)) => self.feedback.push((id.to_owned(), next)),
            (None, None) => {}
        }
    }

    /// Pause, reprise, arrêt d'une session : la pilule suit la commande.
    pub(crate) fn playstate(&mut self, id: String, command: AdminCommandKind, cx: &mut Context<Self>) {
        let now = self.now;
        self.mark(&id, |_| Some(AdminFeedback::sending(command, now)));
        let name = match command {
            AdminCommandKind::Pause => "Pause",
            AdminCommandKind::Unpause => "Unpause",
            _ => "Stop",
        };
        let action = AdminSessionAction::Playstate {
            session_id: id.clone(),
            command: name.to_owned(),
        };
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let done = matches!(
                client.ask(AdminIntent::SessionAction { action }).await,
                Ok(AdminAnswer::SessionAction(_))
            );
            let _ = page.update(cx, |page, cx| {
                let now = now_ms();
                page.mark(&id, |feedback| {
                    feedback.map(|feedback| {
                        if done {
                            feedback.accepted(now)
                        } else {
                            feedback.failed(now)
                        }
                    })
                });
                if !done {
                    toast::failed(cx, t!("sessions:actionFailed"));
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// « Arrêter » demande confirmation (la bulle de la référence ; ici, la modale du kit).
    pub(crate) fn confirm_stop(&mut self, id: String, cx: &mut Context<Self>) {
        let weak = cx.entity().downgrade();
        let name = self
            .page
            .as_ref()
            .and_then(|page| page.playing.iter().find(|card| card.id == id))
            .map(|card| (card.user_name.clone(), card.app.device_name()));
        let (who, device) = name.unwrap_or_default();
        tentacle_gpui_kit::components::modal::open(cx, 400.0, move |_, cx| {
            cx.new(|_| crate::confirm::Confirm {
                title: t!("sessions:stopConfirm"),
                body: t!("sessions:stopConfirmBody", name = who, device = device),
                confirm: t!("sessions:confirmStop"),
                on_confirm: Box::new(move |cx: &mut App| {
                    let _ = weak.update(cx, |page, cx| page.playstate(id.clone(), AdminCommandKind::Stop, cx));
                }),
            })
            .into()
        });
    }
}
