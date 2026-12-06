//! Les MESSAGES DE L'ADMINISTRATEUR (`SessionMessageHost.tsx`) : ce que le tableau de bord (« Sessions
//! en direct » de Tentacle, ou celui de Jellyfin) écrit à CET appareil paraît en haut, au-dessus de
//! tout — page comme lecteur plein cadre : « Message de l'administrateur », son titre, son texte. Avec
//! un délai (3 à 60 s, borné par le moteur), il s'efface seul et le DIT (« Disparaît dans 8 s », une
//! barre qui se vide), suspendu au survol ; sans délai, il reste jusqu'à ce qu'on le ferme. Trois au
//! plus : le plus ancien cède sa place. Le moteur traduit (`session/remote.rs` du cœur) ; ici on
//! affiche. Il ne prend jamais le focus.
//!
//! Avant le 06/12 le bureau n'écoutait pas ces messages : ils n'apparaissaient nulle part (« les
//! messages ne fonctionnent pas », retours du 06/12).
use std::time::{Duration, Instant};

use gpui::{
    AnimationExt, App, AppContext, Context, Entity, IntoElement, Render, Subscription, Task, Window, div, prelude::*,
    px,
};
use tentacle_client::{Event, SessionAdminMessage, SessionEvent};
use tentacle_gpui_kit::components::{Floats as _, NoticeCard, NoticeCountdown, NoticeSeverity, NoticeSurface};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::{device, engine, layers, route, session, t, theme};

const TICK: Duration = Duration::from_millis(250);
/// Au-delà, les plus anciens cèdent la place : l'écran reste lisible.
const MAX_VISIBLE: usize = 3;

#[derive(Clone, Debug, PartialEq)]
struct Shown {
    id: u64,
    message: SessionAdminMessage,
    /// Ce qui reste à l'écran (ms) ; `None` : jusqu'à ce qu'on le ferme.
    remaining_ms: Option<f32>,
}

/// La pile, en règles pures (le temps lui est donné).
#[derive(Default)]
struct Stack {
    shown: Vec<Shown>,
    seq: u64,
}

impl Stack {
    fn push(&mut self, message: SessionAdminMessage) {
        self.seq += 1;
        let remaining_ms = message.duration_ms.map(|duration| duration as f32);
        self.shown.push(Shown {
            id: self.seq,
            message,
            remaining_ms,
        });
        let extra = self.shown.len().saturating_sub(MAX_VISIBLE);
        self.shown.drain(..extra);
    }

    /// Le temps passe : chacun s'écoule, sauf celui qu'on survole ; un message échu s'en va.
    fn tick(&mut self, elapsed_ms: f32, hovered: Option<u64>) {
        for shown in self.shown.iter_mut().filter(|shown| Some(shown.id) != hovered) {
            if let Some(remaining) = shown.remaining_ms.as_mut() {
                *remaining = (*remaining - elapsed_ms).max(0.0);
            }
        }
        self.shown
            .retain(|shown| shown.remaining_ms.is_none_or(|remaining| remaining > 0.0));
    }

    fn dismiss(&mut self, id: u64) {
        self.shown.retain(|shown| shown.id != id);
    }

    fn timed(&self) -> bool {
        self.shown.iter().any(|shown| shown.remaining_ms.is_some())
    }
}

struct AdminMessages {
    stack: Stack,
    hovered: Option<u64>,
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
            if let Event::Session(SessionEvent::AdminMessage { message }) = event {
                messages.stack.push(message.clone());
                messages.run_clock(cx);
                cx.notify();
                cx.refresh_windows();
            }
        }));
    }

    /// Le compte à rebours tourne tant qu'un message a un délai.
    fn run_clock(&mut self, cx: &mut Context<Self>) {
        if self._tick.is_some() || !self.stack.timed() {
            return;
        }
        self._tick = Some(cx.spawn(async move |this, cx| {
            let mut last = Instant::now();
            loop {
                cx.background_executor().timer(TICK).await;
                let now = Instant::now();
                let elapsed = now.duration_since(last).as_secs_f32() * 1000.0;
                last = now;
                let Ok(timed) = this.update(cx, |messages, cx| {
                    messages.stack.tick(elapsed, messages.hovered);
                    cx.notify();
                    cx.refresh_windows();
                    let timed = messages.stack.timed();
                    if !timed {
                        messages._tick = None;
                    }
                    timed
                }) else {
                    break;
                };
                if !timed {
                    break;
                }
            }
        }));
    }
}

impl Render for AdminMessages {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Sur la vidéo, l'encre sombre en dur du lecteur ; ailleurs, les jetons du thème.
        let surface = if route::current(cx).path.starts_with("/watch/") {
            NoticeSurface::Player
        } else {
            NoticeSurface::App
        };
        let still = device::reduced_motion();
        let cards = self.stack.shown.iter().map(|shown| {
            let id = shown.id;
            let countdown = shown
                .remaining_ms
                .zip(shown.message.duration_ms)
                .map(|(left, duration)| NoticeCountdown {
                    seconds_left: (left / 1000.0).ceil() as u32,
                    running: self.hovered != Some(id),
                    remaining: left / duration.max(1) as f32,
                });
            let (close, hover) = (cx.weak_entity(), cx.weak_entity());
            let mut card = NoticeCard::new(
                format!("admin-message-{id}"),
                NoticeSeverity::Info,
                Icon::ChatCircleText,
            )
            .surface(surface)
            .title(t!("sessions:messageFrom"))
            .countdown(countdown)
            .on_close(move |_, _, cx| {
                close
                    .update(cx, |messages, cx| {
                        messages.stack.dismiss(id);
                        cx.notify();
                    })
                    .ok();
            })
            .on_hover(move |hovered, _, cx| {
                hover
                    .update(cx, |messages, cx| {
                        messages.hovered = if hovered {
                            Some(id)
                        } else {
                            messages.hovered.filter(|was| *was != id)
                        };
                        cx.notify();
                    })
                    .ok();
            });
            if !shown.message.header.is_empty() {
                card = card.line(shown.message.header.clone());
            }
            card = card.line(shown.message.text.clone());
            // H-29 : la carte arrête le clic et le survol de ce qu'elle couvre ; entrée `fade-slide-down`.
            let card = div().w(px(448.0)).max_w_full().floats().child(card);
            if still {
                return card.into_any_element();
            }
            card.with_animation(
                gpui::ElementId::Name(format!("admin-message-in-{id}").into()),
                gpui::Animation::new(theme::DURATION_BASE).with_easing(theme::ease_out()),
                |card, t| card.opacity(t).mt(px(-12.0 * (1.0 - t))),
            )
            .into_any_element()
        });
        // `fixed inset-x-0 top-4 flex flex-col items-center gap-2 px-4` de la référence — sous le bandeau
        // de titre de la fenêtre (38 points, qui se glisse sous macOS), pas dedans.
        div()
            .absolute()
            .top(px(48.0))
            .left_0()
            .right_0()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.0))
            .px(px(16.0))
            .children(cards)
    }
}

/// Le calque des messages (rang des avis, au-dessus du lecteur) et son écoute du moteur.
pub fn install(cx: &mut App) {
    let messages: Entity<AdminMessages> = cx.new(|cx| {
        let mut messages = AdminMessages {
            stack: Stack::default(),
            hovered: None,
            events: None,
            _session: Some(session::observe(cx, AdminMessages::attach)),
            _tick: None,
        };
        messages.attach(cx);
        messages
    });
    layers::register(cx, layers::TOAST, move |_, cx| {
        (!messages.read(cx).stack.shown.is_empty()).then(|| messages.clone().into_any_element())
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(text: &str, duration_ms: Option<u32>) -> SessionAdminMessage {
        SessionAdminMessage {
            header: String::new(),
            text: text.to_owned(),
            duration_ms,
        }
    }

    fn texts(stack: &Stack) -> Vec<&str> {
        stack.shown.iter().map(|shown| shown.message.text.as_str()).collect()
    }

    #[test]
    fn trois_au_plus_le_plus_ancien_cede_sa_place() {
        let mut stack = Stack::default();
        for text in ["a", "b", "c", "d"] {
            stack.push(message(text, None));
        }
        assert_eq!(texts(&stack), ["b", "c", "d"]);
    }

    #[test]
    fn un_message_a_delai_s_efface_seul_sauf_survole() {
        let mut stack = Stack::default();
        stack.push(message("dix secondes", Some(10_000)));
        stack.push(message("jusqu'à la croix", None));
        let first = stack.shown[0].id;
        // Survolé, il ne s'écoule pas.
        stack.tick(9_000.0, Some(first));
        assert_eq!(stack.shown[0].remaining_ms, Some(10_000.0));
        stack.tick(9_000.0, None);
        assert_eq!(texts(&stack), ["dix secondes", "jusqu'à la croix"]);
        stack.tick(1_000.0, None);
        // Sans délai, il reste ; le compte à rebours n'a plus rien à suivre.
        assert_eq!(texts(&stack), ["jusqu'à la croix"]);
        assert!(!stack.timed());
        let last = stack.shown[0].id;
        stack.dismiss(last);
        assert!(stack.shown.is_empty());
    }
}
