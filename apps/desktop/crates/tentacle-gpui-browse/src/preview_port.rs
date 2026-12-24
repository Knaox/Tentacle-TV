//! La PORTE de la vidéo d'aperçu, posée pour le kit : les cartes demandent leur bande-annonce au
//! lecteur d'aperçu (`tentacle_gpui_player::preview` — UN lecteur pour toute l'app, jamais
//! démonté d'une carte à l'autre). Rien n'est décidé ici : la carte demande, le lecteur joue.
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use gpui::{AnyElement, App, IntoElement, Subscription, Task, Window};
use tentacle_gpui_kit::cards::preview::port::{
    self, PreviewPort, VideoEvent, VideoListener, VideoRequest, VideoTicket,
};
use tentacle_gpui_kit::cards::preview::trace;
use tentacle_gpui_player::preview::{self, PreviewEvent, PreviewLoaded, PreviewRequest, PreviewTicket, StreamHeader};

type Listener = Rc<dyn Fn(VideoEvent, &mut App)>;

#[derive(Default)]
struct Tickets {
    next: VideoTicket,
    /// Le ticket du lecteur et l'écouteur de la carte, par ticket du kit.
    live: HashMap<VideoTicket, (PreviewTicket, Listener)>,
}

#[derive(Default)]
struct PlayerPort {
    tickets: Rc<RefCell<Tickets>>,
    /// L'abonnement aux avis du lecteur (posé à sa première demande).
    events: RefCell<Option<[Subscription; 2]>>,
    /// Le guet « vidéo plus peinte » (`watch`), vivant tant qu'un ticket l'est.
    watch: Rc<RefCell<Option<Task<()>>>>,
}

impl PlayerPort {
    fn watch_slot(&self) -> Rc<RefCell<Option<Task<()>>>> {
        self.watch.clone()
    }

    fn ticket_of(&self, ticket: VideoTicket) -> Option<PreviewTicket> {
        self.tickets.borrow().live.get(&ticket).map(|(player, _)| *player)
    }

    /// Les avis du lecteur reviennent à la carte qui tient le ticket.
    fn listen(&self, cx: &mut App) {
        if self.events.borrow().is_some() {
            return;
        }
        let tickets = self.tickets.clone();
        let player = preview::player(cx);
        let subscription = cx.subscribe(&player, move |_, event: &PreviewEvent, cx| {
            let (ticket, told, last) = match *event {
                PreviewEvent::FirstFrame { ticket } => (ticket, VideoEvent::FirstFrame, false),
                PreviewEvent::Ended { ticket } => (ticket, VideoEvent::Ended, false),
                PreviewEvent::Failed { ticket } => (ticket, VideoEvent::Failed, true),
                PreviewEvent::Preempted { ticket } => (ticket, VideoEvent::Preempted, true),
            };
            let found = {
                let mut tickets = tickets.borrow_mut();
                let key = tickets
                    .live
                    .iter()
                    .find(|(_, (player, _))| *player == ticket)
                    .map(|(key, _)| *key);
                key.and_then(|key| {
                    if last {
                        tickets.live.remove(&key).map(|(_, listener)| listener)
                    } else {
                        tickets.live.get(&key).map(|(_, listener)| listener.clone())
                    }
                })
            };
            if let Some(listener) = found {
                listener(told, cx);
            }
        });
        // La source ouverte (`PreviewLoaded`, un avis à part) : la mini-carte peut se montrer sur
        // son image fixe avant la première image (D-5, comme la référence).
        let opened = {
            let tickets = self.tickets.clone();
            cx.subscribe(&player, move |_, event: &PreviewLoaded, cx| {
                let listener = {
                    let tickets = tickets.borrow();
                    tickets
                        .live
                        .values()
                        .find(|(player, _)| *player == event.ticket)
                        .map(|(_, listener)| listener.clone())
                };
                if let Some(listener) = listener {
                    listener(VideoEvent::Loaded, cx);
                }
            })
        };
        *self.events.borrow_mut() = Some([subscription, opened]);
    }
}

impl PreviewPort for PlayerPort {
    fn warm(&self, cx: &mut App) {
        self.listen(cx);
        preview::player(cx).update(cx, |player, cx| player.warm(cx));
    }

    fn request(&self, request: VideoRequest, on_event: VideoListener, window: &Window, cx: &mut App) -> VideoTicket {
        self.listen(cx);
        let wanted = PreviewRequest {
            url: request.url,
            headers: request
                .headers
                .into_iter()
                .map(|(name, value)| StreamHeader { name, value })
                .collect(),
            start_seconds: request.start_seconds,
            muted: request.muted,
            volume: request.volume,
            size: request.size,
            corners: request.corners,
            crop: OVERSCAN,
        };
        let ticket = preview::player(cx).update(cx, |player, cx| player.request(wanted, window, cx));
        let key = {
            let mut tickets = self.tickets.borrow_mut();
            tickets.next += 1;
            let key = tickets.next;
            tickets.live.insert(key, (ticket, Rc::from(on_event)));
            key
        };
        let alive = self.watch.borrow().is_some();
        if !alive {
            let task = watch(self.tickets.clone(), self.watch_slot(), cx);
            *self.watch.borrow_mut() = Some(task);
        }
        key
    }

    fn element(&self, ticket: VideoTicket, cx: &mut App) -> Option<AnyElement> {
        let ticket = self.ticket_of(ticket)?;
        let player = preview::player(cx);
        player.read(cx).owns(ticket).then(|| player.clone().into_any_element())
    }

    fn set_muted(&self, ticket: VideoTicket, muted: bool, cx: &mut App) {
        if let Some(ticket) = self.ticket_of(ticket) {
            preview::player(cx).read(cx).set_muted(ticket, muted);
        }
    }

    fn set_paused(&self, ticket: VideoTicket, paused: bool, cx: &mut App) {
        if let Some(ticket) = self.ticket_of(ticket) {
            preview::player(cx).read(cx).set_paused(ticket, paused);
        }
    }

    fn set_volume(&self, ticket: VideoTicket, volume: f64, cx: &mut App) {
        if let Some(ticket) = self.ticket_of(ticket) {
            preview::player(cx).read(cx).set_volume(ticket, volume);
        }
    }

    fn release(&self, ticket: VideoTicket, cx: &mut App) {
        let removed = self.tickets.borrow_mut().live.remove(&ticket);
        if let Some((ticket, _)) = removed {
            preview::player(cx).update(cx, |player, cx| player.release(ticket, cx));
        }
    }
}

/// L'image déborde d'un cheveu de son cadre : beaucoup de bandes-annonces ont un filet noir d'un ou deux pixels au
/// bord, trop mince pour la règle des bandes noires, et qui se voyait en haut de la carte.
const OVERSCAN: f32 = 1.014;

/// Le pas du guet, et le nombre de pas de suite où des images arrivent sans être peintes avant
/// de rendre l'aperçu (0,6 s : une page qui se pose, une mini-carte qui s'ouvre ne le trompent pas).
const WATCH_STEP: Duration = Duration::from_millis(300);
const UNSEEN_STEPS: u8 = 2;

/// Le GUET de la vidéo d'aperçu (D-4, D-12) : GPUI ne dit pas « sortie » à une carte qu'il ne
/// dessine plus (recouverte, page quittée sans relâche, fenêtre cachée) — le lecteur, lui, compte
/// les images REÇUES et PEINTES. Une vidéo déjà vue qui reçoit des images sans plus en peindre
/// n'est plus à l'écran : la porte rend son ticket et le dit à la carte (`Unseen`). Le guet ne vit
/// que tant qu'un ticket vit (rien au repos).
fn watch(tickets: Rc<RefCell<Tickets>>, slot: Rc<RefCell<Option<Task<()>>>>, cx: &mut App) -> Task<()> {
    cx.spawn(async move |cx| {
        // (ticket du lecteur, images peintes à sa naissance, dernières reçues / peintes, pas muets)
        let mut seen: Option<(PreviewTicket, u64, u64, u64, u8)> = None;
        loop {
            cx.background_executor().timer(WATCH_STEP).await;
            let live = tickets
                .borrow()
                .live
                .iter()
                .map(|(key, (player, _))| (*key, *player))
                .next();
            let Some((key, ticket)) = live else {
                slot.borrow_mut().take();
                return;
            };
            let unseen = cx.update(|cx| {
                let player = preview::player(cx);
                let (stats, showing) = {
                    let read = player.read(cx);
                    (read.stats(), read.is_showing(ticket))
                };
                let entry = match seen {
                    Some(entry) if entry.0 == ticket => entry,
                    _ => (ticket, stats.painted, stats.received, stats.painted, 0),
                };
                let (_, base, received, painted, mut mute) = entry;
                // Au banc : les images rendues, reçues, peintes à ce pas (une image reçue sans être peinte est perdue).
                trace::line("video", || {
                    let (new, shown) = (stats.received - received, stats.painted - painted);
                    format!("rendues {} reçues {new} peintes {shown}", stats.rendered)
                });
                let drawn_once = showing && stats.painted > base;
                mute = if drawn_once && stats.received > received && stats.painted == painted {
                    mute + 1
                } else {
                    0
                };
                seen = Some((ticket, base, stats.received, stats.painted, mute));
                mute >= UNSEEN_STEPS
            });
            if !unseen {
                continue;
            }
            seen = None;
            let removed = tickets.borrow_mut().live.remove(&key);
            if let Some((ticket, listener)) = removed {
                cx.update(|cx| {
                    preview::player(cx).update(cx, |player, cx| player.release(ticket, cx));
                    listener(VideoEvent::Unseen, cx);
                });
            }
        }
    })
}

/// Pose la porte : les cartes du kit jouent leurs aperçus par le lecteur d'aperçu.
pub fn install(cx: &mut App) {
    port::install(Rc::new(PlayerPort::default()), cx);
}
