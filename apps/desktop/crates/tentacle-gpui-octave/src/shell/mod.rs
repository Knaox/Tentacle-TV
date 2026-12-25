//! Le cadre d'Octave : la page, sous la colonne de l'app (qui porte ses vues et ses playlists, `rail.rs`), la
//! barre de lecture qui flotte dessus, la file d'attente à droite. Trois vues à part, chacune en cache : la
//! barre de lecture bat une fois par seconde sans que la page se redessine.
//!
//! L'état qui doit survivre d'une vue à l'autre (le lecteur, la file ouverte) vit dans le lecteur global ; les
//! playlists de la colonne sont gardées en cache du moteur.

pub mod appearance;
mod arrival;
mod body;
pub use body::pushed;
pub mod crossfade_chip;
mod crossfade_dial;
pub mod dock;
mod dock_fit;
mod first_visit;
pub mod format_badge;
pub mod listening_chips;
pub mod now_playing;
mod ocean;
mod queue_panel;
pub mod queue_view;
pub mod rail;
mod range;
mod sea_view;
mod showcase;
pub mod transport;
pub use range::duration_label;
pub use showcase::install as install_showcase;

use gpui::{AnyView, Context, Entity, IntoElement, Render, StyleRefinement, Subscription, Window, div, prelude::*, px};
use tentacle_gpui_kit::engine::Resource;
use tentacle_gpui_kit::motion::mover::{self, Go, Pose, mover};
use tentacle_gpui_kit::motion::spring::SLIDE;
use tentacle_gpui_kit::motion::swap::{Swap, Turn};
use tentacle_gpui_kit::paint::ambient::{self, Backdrop};
use tentacle_gpui_kit::paint::frost::crown;
use tentacle_gpui_kit::route::Route;
use tentacle_gpui_kit::{carry, page, session};

use crate::data::{art, cover, models::Playlist, queries};
use crate::paths::View;
use crate::player::runtime::{self, OctavePlayer};
use crate::theme as oc;
use body::Body;

pub struct OctavePage {
    body: Entity<Body>,
    dock: Entity<dock::Dock>,
    queue: Entity<queue_view::QueueView>,
    player: Entity<OctavePlayer>,
    /// La pochette en cours et la file ouverte, au dernier rendu : le reste ne concerne que la barre.
    heard: (Option<String>, bool),
    /// La mer sous l'écran de l'écoute.
    sea: Option<Entity<sea_view::SeaView>>,
    /// L'écran de l'écoute a son propre transport : ni barre de lecture, ni file à droite.
    listening: bool,
    /// La file, qui entre et qui sort ; la barre, qui remonte quand on revient de l'écoute.
    drawer: Swap<()>,
    dock_rises: bool,
    playlists: Resource<Vec<Playlist>>,
    /// La séance pour laquelle les adresses de pochettes et les playlists valent.
    session: Option<tentacle_client::SessionView>,
    _subscriptions: Vec<Subscription>,
}

/// Hors de l'écran, à droite, puis en bas.
const AWAY_RIGHT: Pose = Pose {
    x: 56.0,
    ..Pose::born(1.0)
};
const AWAY_BELOW: Pose = Pose {
    y: 44.0,
    ..Pose::born(1.0)
};
const DRAWER: Turn = Turn {
    enters: AWAY_RIGHT,
    leaves: AWAY_RIGHT,
    how: Go::with(SLIDE).glassy(),
    born: AWAY_RIGHT,
};

/// La dernière page d'Octave était-elle l'écoute, qui n'a pas de barre ?
#[derive(Default)]
struct LastPage(bool);

impl gpui::Global for LastPage {}

/// La pochette du titre en cours, et la file est-elle ouverte ?
fn heard(player: &OctavePlayer) -> (Option<String>, bool) {
    let current = player.snapshot.current.as_ref();
    (current.and_then(|track| track.artwork_url.clone()), player.queue_open)
}

/// Une vue qui remplit sa boîte, et se rejoue tant qu'elle n'a rien de neuf.
fn held(view: impl Into<AnyView>) -> impl IntoElement {
    carry::carry_in(view.into(), StyleRefinement::default().size_full())
}

impl OctavePage {
    pub fn new(route: &Route, window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Octave dit lui-même quand il se montre (F-8) : avant de rien demander, pour compter SES demandes.
        let arrival = arrival::claim(cx);
        appearance::enter(cx);
        ambient::set_backdrop(Backdrop::Ours, cx);
        // La scène d'une page (`components::scene`) passe sous la colonne, et reste sombre en clair.
        page::claim_dark_band(cx);
        // La file flotte jusqu'en haut : le bandeau d'une page défilée passe sous elle.
        crown::claim(cx);
        // La page prendra les couleurs de sa pochette, ou de celle du titre en cours, dès son premier rendu.
        cover::reset(cx);
        first_visit::arm(cx);
        // Une autre page : la liste qui tenait la sélection n'est plus là.
        crate::components::selection::clear(cx);
        let player = runtime::get(cx);
        let body = cx.new(|cx| Body::new(route, window, cx));
        let playlists = Resource::cached(
            cx,
            queries::playlists_key(),
            queries::FRESH,
            |page| &mut page.playlists,
            queries::playlists,
        );
        arrival.follow(cx);
        let subscriptions = vec![
            cx.observe(&player, |page, player, cx| {
                if heard(player.read(cx)) != page.heard {
                    cx.notify();
                }
            }),
            // Une adresse de pochette arrivée (les couleurs de la page), un menu ouvert dans la colonne.
            art::observe(cx),
            crate::components::fade::observe(cx),
            // Les ordres gardés sans réseau partent au démarrage en ligne et à chaque retour du réseau.
            crate::data::order_outbox::observe(cx),
            // La musique gardée se relit aux nouvelles du moteur des transferts.
            tentacle_gpui_kit::engine::on_event(cx, |_, event, cx| {
                if let tentacle_client::Event::Offline(event) = event {
                    crate::data::offline::on_event(event, cx);
                }
            }),
            // Octave passe hors ligne (ou en revient) : la colonne relit sa source (`modeScope`).
            crate::data::scope::observe(cx, |page, cx| {
                page.playlists = Resource::load(cx, |page| &mut page.playlists, queries::playlists);
                cx.notify();
            }),
            // Une playlist créée, renommée, dupliquée, supprimée, remplie : la colonne se relit.
            crate::data::playlist_add::observe(cx, |page, cx| {
                page.playlists = Resource::load(cx, |page| &mut page.playlists, queries::playlists);
            }),
            // Seulement quand la SÉANCE change (autre compte, autre serveur, reconnexion) : la séance du kit change
            // aussi pour sa photo, ses fonctions, la séance de profil — oublier alors toutes les adresses de
            // pochettes les faisait clignoter, plusieurs fois au lancement (D-48).
            session::observe_faces(cx, |page, cx| {
                let now = session::view(cx);
                if now == page.session {
                    return;
                }
                page.session = now;
                art::forget(cx);
                crate::data::order_outbox::flush(cx);
                crate::data::offline::reload(cx);
                page.playlists = Resource::load(cx, |page| &mut page.playlists, queries::playlists);
            }),
        ];
        let listening = View::of(&route.path) == View::Listening;
        Self {
            body,
            sea: listening.then(|| cx.new(sea_view::SeaView::new)),
            dock: cx.new(dock::Dock::new),
            queue: cx.new(|cx| queue_view::QueueView::new(queue_view::Place::Side, cx)),
            heard: heard(player.read(cx)),
            player,
            listening,
            drawer: Swap::new(cx.entity_id(), "queue"),
            dock_rises: std::mem::replace(&mut cx.default_global::<LastPage>().0, listening) && !listening,
            playlists,
            session: session::view(cx),
            _subscriptions: subscriptions,
        }
    }
}

impl Render for OctavePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.heard = heard(self.player.read(cx));
        cover::of_player(self.heard.0.as_deref(), cx);
        let playlists = self.playlists.get().cloned().unwrap_or_default();
        crate::data::playlist_add::remember(&playlists, cx);
        rail::publish(&playlists, cx);
        let left = page::bleed() + oc::DOCK_SIDE;
        // La file glisse du bord droit, et y retourne.
        let queue_open = self.heard.1 && !self.listening;
        self.drawer
            .follow(queue_open.then_some(("queue", ())), DRAWER, window, cx);
        let drawn = (self.drawer.ghost().map(|(key, ())| key)).or(queue_open.then(|| self.drawer.key()));
        let queue = drawn.map(|key| {
            div()
                .absolute()
                .top(px(14.0))
                .right(oc::DOCK_SIDE)
                .bottom(oc::DOCK_HEIGHT + oc::DOCK_BOTTOM * 2.0)
                .w(oc::QUEUE_WIDTH)
                .child(mover(key, div().size_full().child(held(self.queue.clone()))))
        });
        let dock_key = mover::key(("octave-dock", cx.entity_id()));
        if std::mem::take(&mut self.dock_rises) {
            mover::leave_from(dock_key, AWAY_BELOW, Go::with(SLIDE).glassy(), window, cx);
        }
        let dock = (!self.listening).then(|| {
            div()
                .absolute()
                .left(left)
                .right(oc::DOCK_SIDE)
                .bottom(oc::DOCK_BOTTOM)
                .h(oc::DOCK_HEIGHT)
                .child(mover(dock_key, div().size_full().child(held(self.dock.clone()))))
        });
        div()
            .id("octave-shell")
            .absolute()
            .inset_0()
            .children(self.sea.clone().map(|sea| div().absolute().inset_0().child(held(sea))))
            .child(div().absolute().inset_0().child(self.body.clone()))
            .child(crown::own())
            .children(crate::components::selection::bar::bar(cx))
            .children(queue)
            .children(dock)
            .children(first_visit::bubble(cx))
            .children(crate::components::collection_float::floating(cx))
    }
}
