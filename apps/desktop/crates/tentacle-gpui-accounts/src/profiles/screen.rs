//! « Qui regarde ? » (`WhoIsWatchingView.tsx`) : l'état de l'écran et ses gestes. Les profils, le
//! code PIN, l'ouverture d'un profil : au moteur (`ops`). La vue garde ce qui n'est QUE de
//! l'écran — le pavé ouvert, l'avis, le focus du clavier, le survol.
use gpui::{Context, FocusHandle, ScrollHandle, SharedString, Task, Window};
use tentacle_client::PinEntry;
use tentacle_gpui_kit::engine::{self, Resource};
use tentacle_gpui_kit::theme::extract;
use tentacle_gpui_kit::{activity, route, session};

use super::entry::Entry;
use super::model::{Listing, Tile};
use super::ops::{self, Mode, Opened};

pub(super) struct PinState {
    pub tile: Tile,
    pub entry: PinEntry,
    pub message: Option<SharedString>,
    pub refusals: usize,
}

pub struct WhoIsWatching {
    pub(super) mode: Mode,
    /// À l'ouverture de l'app (jamais « Annuler », « Gérer » passe par SON profil).
    pub(super) at_launch: bool,
    pub(super) listing: Resource<Listing>,
    pub(super) pin: Option<PinState>,
    pub(super) notice: Option<SharedString>,
    /// Le profil qui s'ouvre (les autres s'effacent).
    pub(super) entering: Option<String>,
    /// « Ouverture de … » : seulement si le serveur tarde (`OPENING_HINT_DELAY_MS`, 500).
    pub(super) slow_opening: bool,
    /// L'anneau de chargement du profil choisi (F-9) : jamais pour une ouverture instantanée.
    pub(super) spinning: bool,
    /// « Changer de profil » : posé SUR l'app (`switch.rs`), jamais une route.
    pub(super) overlay: bool,
    /// Le choix de la case ; `None` : celui du moteur.
    stay: Option<bool>,
    /// Où mener une fois le profil ouvert (la page de la Famille après « Gérer »).
    pub(super) landing: Option<&'static str>,
    /// Le profil du clavier.
    pub(super) focused: usize,
    /// Qui est désigné, et le glissement des colonnes (`motion.rs`).
    pub(super) glide: super::motion::Glide,
    /// Le défilement de la rangée, quand la famille ne tient pas dans la fenêtre.
    pub(super) strip: ScrollHandle,
    pub(super) focus: FocusHandle,
    pending: Option<Task<()>>,
    /// Le réveil de la fenêtre quand les profils arrivent (`wake.rs`).
    _wake: Task<()>,
    /// Le serveur injoignable et ses sorties (`unreachable.rs`).
    pub(super) unreachable: super::unreachable::Unreachable,
}

impl WhoIsWatching {
    pub fn new(mode: Mode, entry: Entry, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let at_launch = !matches!(entry, Entry::Switch);
        let (listing, pending) = match entry {
            Entry::Switch => {
                let user = session::view(cx).map(|view| view.user_id);
                let listing = Resource::load(
                    cx,
                    |view: &mut Self| &mut view.listing,
                    move |client| ops::session_listing(client, mode, user),
                );
                (listing, None)
            }
            Entry::Fresh(listing) => (Resource::ready(listing), None),
            // À l'ouverture : on attend de savoir si la question se pose (l'anneau d'attente).
            Entry::Mirror => (Resource::idle(), Some(Self::decide(mode, true, cx))),
            Entry::Server => (Resource::idle(), Some(Self::decide(mode, false, cx))),
        };
        let mut screen = Self {
            mode,
            at_launch,
            listing,
            pin: None,
            notice: None,
            entering: None,
            slow_opening: false,
            spinning: false,
            overlay: false,
            stay: None,
            landing: None,
            focused: 0,
            glide: Default::default(),
            strip: ScrollHandle::new(),
            focus,
            pending,
            _wake: crate::wake::wake_when(cx, |view: &Self| !view.listing.is_loading()),
            unreachable: Default::default(),
        };
        screen.watch_connectivity(cx);
        screen
    }

    /// « Changer de profil », depuis une session : l'écran posé sur l'app.
    pub fn switching(mode: Mode, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            overlay: true,
            ..Self::new(mode, Entry::Switch, window, cx)
        }
    }

    /// L'ouverture a sa réponse : la question se pose (les profils), ou l'app s'ouvre. Un refus
    /// (serveur muet, serveur sans Famille) n'arrête jamais l'ouverture.
    pub(super) fn launched(&mut self, found: Result<(Listing, bool), engine::Refused>, cx: &mut Context<Self>) {
        match found {
            Ok((listing, left_session)) if listing.wanted_at_launch => {
                if left_session {
                    session::set_status(None, cx);
                }
                self.listing = Resource::ready(listing);
                cx.notify();
            }
            _ => route::replace(super::return_address(), cx),
        }
    }

    /// La réponse du serveur après le miroir : elle remplace la liste montrée (jamais pendant
    /// l'ouverture d'un profil ni sur le pavé ; une app déjà ouverte ne se referme pas).
    pub(super) fn refreshed(&mut self, fresh: Result<Listing, engine::Refused>, cx: &mut Context<Self>) {
        let Ok(fresh) = fresh else {
            // Le miroir montré, le serveur muet : le moteur resonde (l'écran suit son verdict).
            self.suspect_server(cx);
            return;
        };
        if self.listing.get().is_none() || self.entering.is_some() || self.pin.is_some() {
            return;
        }
        self.listing = Resource::ready(fresh.at_launch());
        cx.notify();
    }

    pub(super) fn reload(&mut self, cx: &mut Context<Self>) {
        let (mode, user) = (self.mode, session::view(cx).map(|view| view.user_id));
        self.listing.reload(
            cx,
            |view: &mut Self| &mut view.listing,
            move |client| ops::session_listing(client, mode, user),
        );
    }

    /// La case « Ne plus proposer » telle qu'elle se montre.
    pub(super) fn stay_shown(&self) -> Option<bool> {
        let initial = self.listing.get()?.stay?;
        Some(self.stay.unwrap_or(initial))
    }

    pub(super) fn toggle_stay(&mut self, cx: &mut Context<Self>) {
        if let Some(shown) = self.stay_shown() {
            self.stay = Some(!shown);
            cx.notify();
        }
    }

    /// Une tuile choisie : son pavé si elle est protégée (ou bloquée), sinon l'ouverture.
    pub(super) fn pick(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(tile) = self.listing.get().and_then(|listing| listing.tiles.get(index)).cloned() else {
            return;
        };
        if self.entering.is_some() {
            return;
        }
        self.notice = None;
        self.focused = index;
        self.read_skin(&tile, cx);
        if tile.needs_pin || tile.locked {
            let message = tile.locked.then(|| tile.caption.clone()).flatten();
            self.pin = Some(PinState {
                tile,
                entry: ops::pin_start(),
                message,
                refusals: 0,
            });
            cx.notify();
        } else {
            self.open(tile, None, None, cx);
        }
    }

    fn open(&mut self, tile: Tile, code: Option<String>, entry: Option<PinEntry>, cx: &mut Context<Self>) {
        let (client, mode, stay) = (engine::client(cx), self.mode, self.stay);
        if code.is_none() {
            self.entering = Some(tile.id.clone());
        }
        self.arm_opening_hints(tile.id.clone(), cx);
        cx.notify();
        self.pending = Some(cx.spawn(async move |view, cx| {
            let _flight = activity::track();
            let opened = ops::open(&client, mode, &tile, code, entry, stay).await;
            let session = match opened {
                Opened::In { .. } => ops::current_session(&client).await,
                _ => None,
            };
            let _ = view.update(cx, |view, cx| view.opened(tile, opened, session, cx));
        }));
    }

    fn opened(
        &mut self,
        tile: Tile,
        mut opened: Opened,
        session: Option<tentacle_client::SessionView>,
        cx: &mut Context<Self>,
    ) {
        self.entering = None;
        self.slow_opening = false;
        self.spinning = false;
        if let Opened::Offline(said) = opened {
            self.suspect_server(cx);
            opened = *said;
        }
        match opened {
            Opened::In { switched } => {
                super::opened_in_this_process();
                if session.is_some() {
                    session::set_status(session, cx);
                }
                self.arrive(tile, switched, cx);
                return;
            }
            Opened::Pin { entry, message, reload } => {
                let refusals = self.pin.as_ref().map_or(0, |pin| pin.refusals) + usize::from(message.is_some());
                self.pin = Some(PinState {
                    tile,
                    entry,
                    message: message.map(SharedString::from),
                    refusals,
                });
                if reload {
                    self.reload(cx);
                }
            }
            Opened::Notice { text, reload } => {
                self.pin = None;
                self.notice = Some(text.into());
                if reload {
                    self.reload(cx);
                }
            }
            Opened::SignIn(server_url) => self.reconnect(server_url, cx),
            Opened::Ended => route::replace("/login", cx),
            Opened::Offline(_) => {}
        }
        cx.notify();
    }

    /// Un chiffre du pavé : la règle des quatre chiffres est au moteur ; le quatrième part.
    pub(super) fn digit(&mut self, digit: &'static str, cx: &mut Context<Self>) {
        let Some(pin) = &self.pin else { return };
        let (client, entry) = (engine::client(cx), pin.entry.clone());
        self.pending = Some(cx.spawn(async move |view, cx| {
            let Some(press) = ops::press(&client, entry, digit).await else {
                return;
            };
            let _ = view.update(cx, |view, cx| {
                let Some(pin) = view.pin.as_mut() else { return };
                pin.entry = press.entry.clone();
                pin.message = None;
                if let Some(code) = press.submit {
                    let tile = pin.tile.clone();
                    view.open(tile, Some(code), Some(press.entry), cx);
                }
                cx.notify();
            });
        }));
    }

    /// Les couleurs du portrait, si l'on ne les a pas encore : le code PIN et l'arrivée les prennent.
    fn read_skin(&self, tile: &Tile, cx: &mut Context<Self>) {
        let Some(url) = super::portrait::photo_of(tile) else {
            return;
        };
        let read = extract::of(&url, cx);
        cx.spawn(async move |view, cx| {
            if read.await.is_some() {
                let _ = view.update(cx, |_, cx| cx.notify());
            }
        })
        .detach();
    }

    pub(super) fn erase(&mut self, cx: &mut Context<Self>) {
        let Some(pin) = &self.pin else { return };
        let (client, entry) = (engine::client(cx), pin.entry.clone());
        self.pending = Some(cx.spawn(async move |view, cx| {
            let Some(next) = ops::erase(&client, entry).await else {
                return;
            };
            let _ = view.update(cx, |view, cx| {
                if let Some(pin) = view.pin.as_mut() {
                    pin.entry = next;
                    pin.message = None;
                }
                cx.notify();
            });
        }));
    }
}
