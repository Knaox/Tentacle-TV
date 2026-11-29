//! Le LANCEMENT EN OCTAVE branché sur la coquille (« Au démarrage, ouvrir », REC-16 / D-41) : la règle et
//! les lectures sont à Octave (`tentacle_gpui_octave::launch`), la coquille ne dépend pas d'Octave — c'est
//! l'assemblage qui les relie.
//!
//! - Au premier état de séance connu, `launch::arrival` décide ; si c'est Octave, l'app y arrive dès qu'elle
//!   est sur l'accueil (« Qui regarde ? » et la connexion passent avant), jamais par-dessus une autre page.
//!   Une adresse d'ouverture imposée (banc, relance de la mise à jour) n'est jamais détournée.
//! - Ensuite, chaque page affichée tient le mode retenu pour le prochain lancement (`launch::note_route`).
use gpui::{App, AppContext, Context, Entity, Global, Subscription};
use tentacle_gpui_kit::route;
use tentacle_gpui_kit::session::{self, SessionStatus};
use tentacle_gpui_octave::launch::{self, Arrival};

/// Les pages qui passent AVANT l'arrivée sans l'annuler.
const BEFORE_HOME: [&str; 2] = ["/login", "/who-is-watching"];

struct Watch {
    /// La décision est prise (ou n'a pas lieu d'être).
    decided: bool,
    /// Octave décidé, en attente de l'accueil.
    pending: Option<String>,
    last_path: String,
    _route: Subscription,
    _session: Subscription,
}

struct Kept(#[allow(dead_code)] Entity<Watch>);

impl Global for Kept {}

/// `imposed` : une adresse d'ouverture est donnée (le lancement ne décide rien).
pub fn install(imposed: bool, cx: &mut App) {
    let watch = cx.new(|cx| Watch {
        decided: imposed,
        pending: None,
        last_path: String::new(),
        _route: route::observe(cx, |watch: &mut Watch, cx| watch.on_route(cx)),
        _session: session::observe(cx, |watch: &mut Watch, cx| watch.decide(cx)),
    });
    watch.update(cx, |watch, cx| watch.decide(cx));
    cx.set_global(Kept(watch));
}

impl Watch {
    fn decide(&mut self, cx: &mut Context<Self>) {
        if self.decided {
            return;
        }
        match session::status(cx) {
            SessionStatus::Unknown => return,
            // Pas de séance au lancement : la connexion, puis Tentacle.
            SessionStatus::SignedOut => {
                self.decided = true;
                return;
            }
            SessionStatus::SignedIn(_) => self.decided = true,
        }
        let arrival = launch::arrival(cx);
        cx.spawn(async move |watch, cx| {
            if let Arrival::Octave(path) = arrival.await {
                let _ = watch.update(cx, |watch, cx| {
                    watch.pending = Some(path);
                    watch.land(cx);
                });
            }
        })
        .detach();
    }

    /// Octave attendu : on y entre dès l'accueil ; une autre page ouverte entre-temps l'annule.
    fn land(&mut self, cx: &mut Context<Self>) {
        let here = route::current(cx).path;
        if here == "/" {
            if let Some(path) = self.pending.take() {
                route::replace(path.as_str(), cx);
            }
        } else if !BEFORE_HOME.iter().any(|before| here.starts_with(before)) {
            self.pending = None;
        }
    }

    fn on_route(&mut self, cx: &mut Context<Self>) {
        if self.pending.is_some() {
            self.land(cx);
        }
        let path = route::current(cx).path;
        if path == self.last_path {
            return;
        }
        self.last_path = path;
        // Tant que le lancement n'a pas décidé, l'accueil d'arrivée ne dit rien du mode d'avant.
        if self.decided && self.pending.is_none() {
            launch::note_route(&self.last_path, cx);
        }
    }
}
