//! Les MESSAGES DE L'ADMINISTRATEUR (`SessionMessageHost.tsx`) : ce que le tableau de bord (« Sessions en direct » de
//! Tentacle, ou celui de Jellyfin) écrit à CET appareil paraît parmi les avis (`kit::notice`), sur une page comme
//! sur un film : « Message de l'administrateur », son titre, son texte. Avec un délai (3 à 60 s), il s'efface seul et le
//! MONTRE (l'anneau autour de son signe), suspendu au survol ; sans délai, il reste jusqu'à ce qu'on le ferme. Trois au
//! plus : le plus ancien cède sa place. La pile et son temps sont au moteur (`session/admin_messages.rs` du cœur), la même
//! que sur un téléphone ; ici on dessine ce qu'elle dit. Il ne prend jamais le focus.
//!
//! Avant le 06/12 le bureau n'écoutait pas ces messages : ils n'apparaissaient nulle part (« les messages ne
//! fonctionnent pas », retours du 06/12).
use std::time::Instant;

use gpui::{App, AppContext, Context, Entity, Subscription, Task};
use tentacle_client::{Event, SessionEvent, SessionIntent, ShownAdminMessage};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::notice::{self, Notice, TICK, Weight};
use tentacle_gpui_kit::{engine, session, t};

/// Ce qui reste d'un message, de 1 à 0, `elapsed_ms` après que le moteur l'a dit ; `None` : il n'a pas de délai. PUR.
fn left(message: &ShownAdminMessage, elapsed_ms: f32) -> Option<f32> {
    let (total, remaining) = (message.message.duration_ms?, message.remaining_ms?);
    let elapsed = if message.running { elapsed_ms } else { 0.0 };
    Some(((remaining as f32 - elapsed) / (total as f32).max(1.0)).clamp(0.0, 1.0))
}

struct AdminMessages {
    shown: Vec<ShownAdminMessage>,
    /// Quand le moteur l'a dit : l'anneau court depuis.
    said_at: Instant,
    events: Option<Subscription>,
    _session: Option<Subscription>,
    _tick: Option<Task<()>>,
}

impl AdminMessages {
    /// Le moteur est là (la séance relue) : on écoute, une fois.
    fn attach(&mut self, cx: &mut Context<Self>) {
        if self.events.is_some() || !engine::is_installed(cx) {
            return;
        }
        self.events = Some(engine::on_event(cx, |messages, event, cx| {
            if let Event::Session(SessionEvent::AdminMessages { messages: shown }) = event {
                messages.shown.clone_from(shown);
                messages.said_at = Instant::now();
                messages.run_ring(cx);
                notice::changed(cx);
            }
        }));
    }

    /// L'anneau se redessine tant qu'un message voit son temps courir.
    fn run_ring(&mut self, cx: &mut Context<Self>) {
        if self._tick.is_some() || !self.runs() {
            return;
        }
        self._tick = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let runs = this.update(cx, |messages, cx| {
                    notice::changed(cx);
                    let runs = messages.runs();
                    if !runs {
                        messages._tick = None;
                    }
                    runs
                });
                if !runs.unwrap_or(false) {
                    break;
                }
            }
        }));
    }

    fn runs(&self) -> bool {
        self.shown.iter().any(|message| message.running)
    }
}

/// Dit un geste au moteur ; la pile qui en sort arrive par évènement.
fn tell(intent: SessionIntent, cx: &App) {
    let client = engine::client(cx);
    cx.spawn(async move |_| {
        let _ = client.ask(intent).await;
    })
    .detach();
}

fn said(entity: &Entity<AdminMessages>, cx: &App) -> Vec<Notice> {
    let messages = entity.read(cx);
    let elapsed_ms = messages.said_at.elapsed().as_secs_f32() * 1_000.0;
    let one = |shown: &ShownAdminMessage| {
        let id = shown.id;
        let mut notice = Notice::new(format!("admin-message-{id}"), Weight::Info, Icon::ChatCircleTextFill)
            .title(t!("sessions:messageFrom"))
            .close(move |_, cx| tell(SessionIntent::AdminMessageClose { id }, cx))
            .hover(move |hovered, cx| tell(SessionIntent::AdminMessageHold { id, held: hovered }, cx));
        if !shown.message.header.is_empty() {
            notice = notice.line(shown.message.header.clone());
        }
        notice = notice.line(shown.message.text.clone());
        match left(shown, elapsed_ms) {
            Some(left) => notice.countdown(left, shown.running),
            None => notice,
        }
    };
    messages.shown.iter().map(one).collect()
}

/// La source des messages, et son écoute du moteur.
pub fn install(cx: &mut App) {
    let messages: Entity<AdminMessages> = cx.new(|cx| {
        let mut messages = AdminMessages {
            shown: Vec::new(),
            said_at: Instant::now(),
            events: None,
            _session: Some(session::observe(cx, AdminMessages::attach)),
            _tick: None,
        };
        messages.attach(cx);
        messages
    });
    notice::source(cx, move |_, _, cx| said(&messages, cx));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(duration_ms: Option<u32>, remaining_ms: Option<u32>, running: bool) -> ShownAdminMessage {
        let said = serde_json::json!({ "id": 1, "header": "", "text": "x", "durationMs": duration_ms,
            "remainingMs": remaining_ms, "running": running });
        serde_json::from_value(said).expect("un message du moteur")
    }

    #[test]
    fn l_anneau_suit_ce_que_le_moteur_a_dit() {
        let near = |ring: Option<f32>, wanted: f32| (ring.expect("un délai") - wanted).abs() < 1e-3;
        let running = message(Some(10_000), Some(8_000), true);
        assert!(near(left(&running, 0.0), 0.8) && near(left(&running, 4_000.0), 0.4));
        assert!(near(left(&running, 60_000.0), 0.0));
        // Survolé, il ne s'écoule pas.
        assert!(near(left(&message(Some(10_000), Some(8_000), false), 4_000.0), 0.8));
        // Sans délai, pas d'anneau.
        assert_eq!(left(&message(None, None, false), 1_000.0), None);
    }
}
