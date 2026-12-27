//! LA SÉANCE d'un titre, tenue par le MOTEUR (`playback::session`) ; ici, son image pour la scène et ses deux bouts :
//! les ordres du moteur joués par le lecteur (`obey.rs`), ce que fait le lecteur raconté au moteur (`tell.rs`). Une
//! entité de GPUI : elle notifie à chaque nouvelle ; l'habillage du lecteur la lit. Rien n'est décidé ici.

use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use futures_util::FutureExt;
use gpui::{App, Context, Entity, EventEmitter, RenderImage, Subscription, Task};
use tentacle_client::{
    Client, Event, PlaybackAnswer, PlaybackEvent, PlaybackIntent, PlaybackOverlayView, PlaybackSessionAnswer,
    PlaybackSessionIntent, PlaybackWatchItem, PlayerExit, PlayerGesture, PlayerOpening, PlayerPresence,
    PlayerSessionNews, PlayerSessionState, QualityDropNoticeView,
};

use super::engine::Failure;
use super::setup::{neighbours, setup, target_of};
use super::step;
use super::tell::Told;
use crate::contract::PlayerState;
use crate::stage::WatchTarget;
use crate::video::Player;

/// Ce que la séance dit une fois, et qui n'est pas dans son état.
#[derive(Clone, Debug)]
pub enum SessionNews {
    /// Le bouton de saut, la carte de la suite.
    Overlay(Box<PlaybackOverlayView>),
    /// « Qualité réduite ».
    Quality(QualityDropNoticeView),
    /// L'app doit aller ailleurs : un titre sans flux, la suite, la fin.
    Leave(PlayerExit),
}

pub struct WatchSession {
    pub(super) client: Client,
    pub(super) player: Entity<Player>,
    /// Son numéro chez le moteur.
    id: Option<u32>,
    pub watch: Option<Result<Rc<PlaybackWatchItem>, Failure>>,
    /// L'état dit par le moteur : pistes, qualité, titre gardé, panne, échec.
    pub state: PlayerSessionState,
    /// « Vous regardez encore ? », et depuis quand (le décompte coule entre deux battements).
    pub presence: (PlayerPresence, Instant),
    /// La dernière image montrée, tenue à l'écran pendant que le même titre se rouvre.
    pub held: Option<Arc<RenderImage>>,
    /// Un flux est reçu, pas encore au lecteur : l'attente dure encore.
    pub(super) handing: bool,
    /// L'ouverture du moteur, et celle du lecteur qui la joue.
    pub(super) load: Option<(u32, u64)>,
    pub(super) told: Told,
    closed: bool,
    _subscriptions: [Subscription; 3],
    _news: Task<()>,
}

impl EventEmitter<SessionNews> for WatchSession {}

impl WatchSession {
    /// Où en est le film, à montrer et d'où sauter : la place que dit le lecteur, sauf quand le moteur sait qu'il ment
    /// (un saut perdu faute de réseau : mpv se croit à la fin).
    pub fn film_position(&self, player: &PlayerState) -> Option<f64> {
        self.state.seek_target.or(player.position_seconds)
    }

    /// La séance d'un titre : le moteur l'ouvre tout de suite, et dit la suite.
    pub fn open(client: Client, player: Entity<Player>, target: &WatchTarget, cx: &mut Context<Self>) -> Self {
        step("start");
        let on_notice = cx.subscribe(&player, Self::heard);
        let on_state = cx.observe(&player, Self::watched);
        // La séance lâchée sans `close` (fenêtre fermée) : le dernier rapport part quand même.
        let on_release = cx.on_release(|this: &mut Self, cx: &mut App| this.finish(cx));
        // L'écoute d'abord : rien de ce que dit l'ouverture ne se perd.
        let mut events = client.events();
        let intent = PlaybackSessionIntent::OpenSession {
            target: target_of(target),
            setup: setup(),
            neighbours: neighbours(&target.item_id),
        };
        let id = match ask_now(&client, intent, cx) {
            Some(PlaybackSessionAnswer::OpenSession(open)) => Some(open.session),
            _ => None,
        };
        #[cfg(feature = "bench")]
        super::setup::arm_still_trial(&client, cx);
        let hearing = cx.spawn(async move |this, cx| {
            while let Some(event) = events.next().await {
                let Event::Playback(PlaybackEvent::Session { session, news }) = event else {
                    continue;
                };
                if Some(session) == id && this.update(cx, |this, cx| this.on_news(*news, cx)).is_err() {
                    return;
                }
            }
        });
        Self {
            client,
            player,
            id,
            watch: None,
            state: PlayerSessionState::default(),
            presence: (PlayerPresence::Quiet, Instant::now()),
            held: None,
            handing: false,
            load: None,
            told: Told::default(),
            closed: false,
            _subscriptions: [on_notice, on_state, on_release],
            _news: hearing,
        }
    }

    fn on_news(&mut self, news: PlayerSessionNews, cx: &mut Context<Self>) {
        // Fermée, elle ne commande plus le lecteur : un autre titre l'a peut-être pris.
        if self.closed {
            return;
        }
        match news {
            PlayerSessionNews::Item { item } => {
                step("watch");
                self.watch = Some(Ok(Rc::from(item)));
            }
            PlayerSessionNews::ItemRefused { code } => self.watch = Some(Err(code)),
            PlayerSessionNews::State { state } => self.state = *state,
            PlayerSessionNews::Order { order } => return self.obey(order, cx),
            PlayerSessionNews::Presence { presence } => {
                crate::video::mpv::trace::line("still", || serde_json::json!({ "shown": presence }));
                self.presence = (presence, Instant::now());
            }
            PlayerSessionNews::Overlay { view } => return cx.emit(SessionNews::Overlay(view)),
            PlayerSessionNews::QualityNotice { notice, .. } => return cx.emit(SessionNews::Quality(notice)),
            // La salle du bureau est tenue par le moteur : il lui parle sans passer par ici.
            PlayerSessionNews::Room { .. } => return,
            PlayerSessionNews::Leave { to } => return cx.emit(SessionNews::Leave(to)),
        }
        cx.notify();
    }

    /// Le moteur (les demandes de l'habillage : épisodes, vignettes, notes).
    pub fn client(&self) -> Client {
        self.client.clone()
    }

    pub(super) fn is_closed(&self) -> bool {
        self.closed
    }

    /// Une intention sur CETTE séance ; fermée, plus rien ne part.
    pub(crate) fn tell_engine(&self, intent: impl FnOnce(u32) -> PlaybackSessionIntent, cx: &App) {
        if let Some(session) = self.id.filter(|_| !self.closed) {
            ask_now(&self.client, intent(session), cx);
        }
    }

    /// Un geste de l'utilisateur, transmis au moteur.
    pub fn gesture(&self, gesture: PlayerGesture, cx: &App) {
        self.tell_engine(|session| PlaybackSessionIntent::SessionGesture { session, gesture }, cx);
    }

    /// Où en est l'ouverture : un flux que le lecteur n'a pas encore reçu se prépare toujours.
    pub fn opening(&self) -> PlayerOpening {
        if self.handing {
            PlayerOpening::Pending
        } else {
            self.state.opening
        }
    }

    /// Le flux ouvert est-il préparé par le serveur ?
    pub fn transcoded(&self) -> bool {
        self.state.prepared
    }

    /// Ferme la séance : la dernière position, l'arrêt (Jellyfin), le lecteur rendu.
    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.finish(cx);
        self.player.update(cx, |player, cx| player.stop(cx));
    }

    /// Ferme la séance SANS rendre le lecteur (l'épisode suivant s'enchaîne dans la fenêtre PiP).
    pub fn release(&mut self, cx: &mut Context<Self>) {
        self.finish(cx);
    }

    fn finish(&mut self, cx: &mut App) {
        // Les derniers faits d'abord : la position de la fin est celle de la reprise.
        self.tell_facts(cx);
        if std::mem::replace(&mut self.closed, true) {
            return;
        }
        let Some(session) = self.id else { return };
        let client = self.client.clone();
        super::pending::spawn(cx, async move {
            let intent = PlaybackSessionIntent::CloseSession { session };
            let _ = client.ask(PlaybackIntent::Session(Box::new(intent))).await;
        });
    }
}

/// Une demande au moteur, jouée tout de suite : il vit sur ce fil, la plupart de ses réponses n'attendent rien. Celle
/// qui attend quand même finit de son côté, sans réponse ici.
pub(super) fn ask_now(client: &Client, intent: PlaybackSessionIntent, cx: &App) -> Option<PlaybackSessionAnswer> {
    let client = client.clone();
    let asked = async move { client.ask(PlaybackIntent::Session(Box::new(intent))).await };
    let mut asked = Box::pin(asked);
    match asked.as_mut().now_or_never() {
        Some(Ok(PlaybackAnswer::Session(answer))) => Some(*answer),
        Some(_) => None,
        None => {
            cx.foreground_executor()
                .spawn(async move {
                    let _ = asked.await;
                })
                .detach();
            None
        }
    }
}
