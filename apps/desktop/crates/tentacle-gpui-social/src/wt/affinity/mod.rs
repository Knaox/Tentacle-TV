//! L'AFFINITÉ — le swipe de groupe (`AffinityRoot.tsx`, `AffinityModal.tsx`, `AffinityPill.tsx`,
//! `AffinityEntry.tsx`). Tout est au moteur (`WtAffinityIntent` → `WtAffinityView`, évènement
//! `affinity`) : la séance, la pile, le match, les avis. Ici, la modale (le choix du type, la pile,
//! le match), la pilule d'invitation, l'entrée du panneau et de la salle — et leurs mouvements.
mod card;
mod chrome;
mod deck;
mod details;
mod entry;
mod kinds;
mod match_view;
mod modal;
mod motion;
mod open_card;
mod pill;
mod said;

use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use gpui::{App, AppContext, Bounds, Context, Entity, FocusHandle, Global, Pixels, Subscription};
use tentacle_client::{
    Event, WatchTogetherAnswer, WatchTogetherEvent, WatchTogetherIntent, WtAffinityAnswer, WtAffinityIntent,
    WtAffinityLaunchTarget, WtAffinityView,
};
use tentacle_gpui_kit::components::toast;
use tentacle_gpui_kit::{engine, layers, route};

pub(crate) use entry::hall_entry;

pub struct Affinity {
    view: Option<WtAffinityView>,
    pub(crate) motion: motion::DeckMotion,
    focus: FocusHandle,
    /// Les ouvertures de la modale (chacune rejoue son entrée), et le match montré (le rebond).
    opened: usize,
    match_at: Option<(String, Instant)>,
    /// Les titres localisés et durées des cartes (`details.rs`).
    details: details::Details,
    /// La place de la carte du dessus dans la fenêtre, et les pages des titres hors bibliothèque :
    /// un clic sur la carte ouvre sa page depuis elle (`open_card.rs`).
    top_place: Rc<Cell<Option<Bounds<Pixels>>>>,
    pages: open_card::Pages,
    _events: Option<Subscription>,
    _route: Subscription,
}

struct Handle(Entity<Affinity>);

impl Global for Handle {}

/// Redessine `view` quand l'affinité change (elle s'ouvre, quelqu'un arrive, on n'est plus seul).
pub(crate) fn observe<V: 'static>(cx: &mut Context<V>) -> Option<Subscription> {
    let affinity = handle(cx)?;
    Some(cx.observe(&affinity, |_, _, cx| cx.notify()))
}

pub fn init(cx: &mut App) {
    let affinity = cx.new(Affinity::new);
    cx.set_global(Handle(affinity.clone()));
    let layer = affinity.clone();
    layers::register(cx, layers::MODAL, move |window, cx| modal::layer(&layer, window, cx));
    let pill = cx.new(|cx| pill::Pill::new(affinity.clone(), cx));
    layers::register(cx, layers::OVERLAY, move |_, cx| pill::layer(&affinity, &pill, cx));
}

fn handle(cx: &App) -> Option<Entity<Affinity>> {
    cx.try_global::<Handle>().map(|handle| handle.0.clone())
}

/// Le moteur vient d'être installé (la séance s'ouvre) : l'affinité s'y abonne.
pub(crate) fn attach_global(cx: &mut App) {
    if let Some(affinity) = handle(cx) {
        affinity.update(cx, |affinity, cx| affinity.attach(cx));
    }
}

/// Quelqu'un arrive ou s'en va : la vue se redemande (le moteur ne la redit que pour ses propres gestes).
pub(crate) fn refresh(cx: &mut App) {
    if let Some(affinity) = handle(cx) {
        affinity.update(cx, |affinity, cx| affinity.ask(WtAffinityIntent::View, cx));
    }
}

/// Ouvre l'affinité depuis une entrée (la salle) : la pile s'il y a une séance, sinon le choix.
pub(crate) fn open(cx: &mut App) {
    if let Some(affinity) = handle(cx) {
        affinity.update(cx, |affinity, cx| {
            affinity.ask(WtAffinityIntent::Open { view: None }, cx)
        });
    }
}

/// Échap : la modale ouverte se ferme — c'est QUITTER l'affinité (à deux, chez l'autre aussi).
pub(crate) fn escape(cx: &mut App) -> bool {
    let Some(affinity) = handle(cx) else { return false };
    affinity.update(cx, |affinity, cx| {
        let open = affinity.view.as_ref().is_some_and(|view| view.open);
        if open {
            affinity.ask(WtAffinityIntent::Quit, cx);
        }
        open
    })
}

impl Affinity {
    fn new(cx: &mut Context<Self>) -> Self {
        let watching = |cx: &App| route::current(cx).path.starts_with("/watch/");
        let mut affinity = Self {
            view: None,
            motion: motion::DeckMotion::default(),
            focus: cx.focus_handle(),
            opened: 0,
            match_at: None,
            details: details::Details::default(),
            top_place: Rc::default(),
            pages: open_card::Pages::default(),
            _events: None,
            _route: route::observe(cx, move |affinity: &mut Affinity, cx| {
                let watching = watching(cx);
                affinity.ask(WtAffinityIntent::Watching { watching }, cx);
            }),
        };
        affinity.attach(cx);
        affinity
    }

    /// S'abonne aux évènements du moteur dès qu'il est installé.
    pub(crate) fn attach(&mut self, cx: &mut Context<Self>) {
        if self._events.is_some() || !engine::is_installed(cx) {
            return;
        }
        self._events = Some(engine::on_event(cx, |affinity: &mut Affinity, event, cx| match event {
            Event::WatchTogether(WatchTogetherEvent::Affinity { view, toasts }) => {
                for toast in toasts {
                    toast::show(cx, said::text(&toast.said));
                }
                affinity.set_view((**view).clone(), cx);
            }
            Event::WatchTogether(WatchTogetherEvent::AffinityDeckOpened) => super::invite_sheet::close_if_open(cx),
            _ => {}
        }));
        self.ask(WtAffinityIntent::View, cx);
    }

    fn set_view(&mut self, view: WtAffinityView, cx: &mut Context<Self>) {
        let was_open = self.view.as_ref().is_some_and(|view| view.open);
        if view.open && !was_open {
            self.opened += 1;
        }
        let proposal = view
            .proposal
            .as_ref()
            .filter(|_| view.open)
            .map(|proposal| proposal.key.clone());
        if proposal != self.match_at.as_ref().map(|(key, _)| key.clone()) {
            self.match_at = proposal.map(|key| (key, Instant::now()));
        }
        self.motion.follow(&view.deck.cards);
        self.view = Some(view);
        self.dress(cx);
        self.want_pages(cx);
        cx.notify();
        cx.refresh_windows();
    }

    pub(crate) fn view(&self) -> Option<&WtAffinityView> {
        self.view.as_ref()
    }

    /// Un geste de l'affinité ; la vue revient par la réponse (et l'évènement).
    pub(crate) fn ask(&mut self, intent: WtAffinityIntent, cx: &mut Context<Self>) {
        if !engine::is_installed(cx) {
            return;
        }
        let client = engine::client(cx);
        cx.spawn(async move |affinity, cx| {
            let answer = client.ask(WatchTogetherIntent::Affinity { intent }).await;
            // « Regarder ensemble » refusé : la vue (et son avis) arrive par l'évènement.
            let _ = affinity.update(cx, |affinity, cx| {
                if let Ok(WatchTogetherAnswer::Affinity(answer)) = answer {
                    match *answer {
                        WtAffinityAnswer::View(view) => affinity.set_view(*view, cx),
                        WtAffinityAnswer::Launch(Some(target)) => go(&target, cx),
                        WtAffinityAnswer::Launch(None) => {}
                    }
                }
            });
        })
        .detach();
    }
}

/// Après « Regarder ensemble » : le lecteur, sinon la fiche.
fn go(target: &WtAffinityLaunchTarget, cx: &mut App) {
    let path = match target {
        WtAffinityLaunchTarget::Watch { item_id } => format!("/watch/{item_id}"),
        WtAffinityLaunchTarget::Detail { item_id } => format!("/media/{item_id}"),
    };
    route::navigate(path.as_str(), cx);
}
