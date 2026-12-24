//! Les BULLES du chat de Watch Together à l'écran (demande 2 du 05/12 : « que je voie en notif pop-up
//! sur l'écran ce que j'écris, avec des animations quand j'envoie des GIF »).
//!
//! Chaque message du fil — les miens ET ceux des autres —, chaque GIF, chaque rafale d'emojis paraît
//! en bulle par-dessus la page (la vidéo, en lecture) : avatar, nom, texte ou GIF ANIMÉ (`kit::images::
//! animated`), entrée glissée et fondue (un GIF : un rebond, plus marqué), quatre au plus, partie après
//! quelques secondes. Les règles (ce qui entre, fusionne, part) sont dans `rules.rs`, la place dans
//! `place.rs`, le dessin dans `view.rs`.
//!
//! Écarts avec le web, tranchés : le web ne montre que les messages des AUTRES, panneau fermé
//! (`MessageToastLayer`), et ses réactions flottent en voies à part (`ReactionLayer`). Ici une seule
//! pile tient tout (messages, GIF, emojis), les miens compris, PARTOUT dans l'app : panneau ouvert, elle
//! se pose à sa gauche (on écrit depuis le panneau : sans elle, ses propres messages ne paraîtraient
//! jamais). Retours du 06/12 : panneau ouvert hors de la vidéo, rien n'entrait (« on voit les messages
//! dans la conversation, mais pas dans l'app ») — plus de cas à part (`feed::take`). PiP : la pile
//! reste dans la fenêtre de l'app, rien dans la vignette (trop petite pour la lire).
//!
//! Les bulles ne prennent ni la saisie ni le pointeur : de simples dessins, sans écouteur ni `floats`.
pub(in crate::wt) mod demo;
mod feed;
mod place;
mod rules;
mod view;

use std::time::{Duration, Instant};

use gpui::{AnyElement, App, AppContext, Context, Entity, Global, Subscription, Window};
use tentacle_client::{ChatView, Event, WatchTogetherAnswer, WatchTogetherEvent, WatchTogetherIntent};
use tentacle_gpui_kit::{engine, session};

pub(in crate::wt) use place::ChatSpot;
pub(in crate::wt) use view::Ink;

pub struct Bubbles {
    stack: rules::Stack,
    epoch: Instant,
    /// Le minuteur en cours (un nouveau remplace l'ancien).
    timer: usize,
    /// La démonstration du menu de débogage tient la pile : le moteur n'y entre pas.
    demo: bool,
    /// Le tour de démonstration en cours (un nouveau fait taire l'ancien).
    demo_run: usize,
    _events: Option<Subscription>,
}

struct BubblesHandle(Entity<Bubbles>);

impl Global for BubblesHandle {}

pub(super) fn init(cx: &mut App) {
    let bubbles = cx.new(|_| Bubbles {
        stack: rules::Stack::default(),
        epoch: Instant::now(),
        timer: 0,
        demo: false,
        demo_run: 0,
        _events: None,
    });
    cx.set_global(BubblesHandle(bubbles));
    demo::install(cx);
}

fn handle(cx: &App) -> Option<Entity<Bubbles>> {
    cx.try_global::<BubblesHandle>().map(|handle| handle.0.clone())
}

/// Branché avec le chat, quand le moteur est là : le fil d'arrivée d'abord (vu, il ne ressort pas),
/// puis chaque vue du chat.
pub(super) fn attach(cx: &mut App) {
    let Some(bubbles) = handle(cx) else {
        return;
    };
    bubbles.update(cx, |bubbles, cx| {
        if bubbles._events.is_some() || !engine::is_installed(cx) {
            return;
        }
        bubbles._events = Some(engine::on_event(cx, |bubbles: &mut Bubbles, event, cx| {
            if let Event::WatchTogether(WatchTogetherEvent::Chat { view }) = event {
                bubbles.ingest_view(view, cx);
            }
        }));
        let client = engine::client(cx);
        cx.spawn(async move |bubbles, cx| {
            if let Ok(WatchTogetherAnswer::ChatView(view)) = client.ask(WatchTogetherIntent::ChatView).await {
                let _ = bubbles.update(cx, |bubbles, cx| bubbles.ingest_view(&view, cx));
            }
        })
        .detach();
    });
}

impl Bubbles {
    fn now(&self) -> f64 {
        self.epoch.elapsed().as_secs_f64() * 1000.0
    }

    fn ingest_view(&mut self, view: &ChatView, cx: &mut Context<Self>) {
        if self.demo {
            return;
        }
        let self_id = session::view(cx).map(|session| session.user_id);
        let now = self.now();
        if feed::take(&mut self.stack, view, self_id.as_deref(), now) {
            self.changed(cx);
        }
    }

    /// La pile a changé : redessiner, et réveiller au prochain départ.
    fn changed(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        cx.refresh_windows();
        self.timer += 1;
        let Some(deadline) = self.stack.next_deadline() else {
            return;
        };
        let serial = self.timer;
        let wait = Duration::from_secs_f64(((deadline - self.now()).max(0.0) + 1.0) / 1000.0);
        cx.spawn(async move |bubbles, cx| {
            cx.background_executor().timer(wait).await;
            let _ = bubbles.update(cx, |bubbles, cx| {
                if bubbles.timer == serial {
                    let now = bubbles.now();
                    bubbles.stack.tick(now);
                    bubbles.changed(cx);
                }
            });
        })
        .detach();
    }
}

/// La pile, posée d'après la place du chat (appelé par le calque du chat, à chaque rendu). `quiet` : le fil est
/// à l'écran, les messages écrits n'y volent pas en double.
pub(in crate::wt) fn layer(
    spot: ChatSpot,
    ink: Ink,
    quiet: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let bubbles = handle(cx)?;
    let stack = bubbles.read(cx);
    if stack.stack.bubbles().is_empty() {
        return None;
    }
    let flies = |bubble: &&rules::Bubble| !quiet || !matches!(bubble.body, rules::Body::Text { .. });
    let shown: Vec<rules::Bubble> = stack.stack.bubbles().iter().filter(flies).cloned().collect();
    let now = stack.now();
    Some(view::stack(&shown, place::anchor(spot), ink, now, window, cx))
}
