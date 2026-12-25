//! Un VOLET : une vue d'extension SURVEILLÉE par le moteur (`viewWatch`) — la page d'une entrée de
//! navigation, une page empilée par un geste, une feuille. Le moteur la relit seul (`refreshMs`,
//! génération de l'extension) et dit ce qui a changé (`viewUpdated`) ; ici on la DESSINE.
//!
//! « Ultra réactif » : la vue reste affichée pendant toute relecture (jamais de retour au
//! squelette) ; un état déjà vu (onglet, filtre, période) se montre dans l'image du clic depuis le
//! cache, puis la réponse le remplace ; un état jamais vu garde la vue d'avant, l'onglet cliqué
//! déjà allumé. Une feuille jamais vue s'ouvre avec ce que la carte cliquée savait (`seed.rs`). Un volet lâché
//! cesse d'être surveillé, et ce qu'il attendait n'est plus demandé.
mod arrival;
mod film;
pub mod forms;
pub(crate) mod head;
pub(crate) mod landing;
mod life;
mod lost;
pub(crate) mod memory;
pub(crate) mod place;
mod render;
pub mod rows;
pub(crate) mod seeded;
pub mod ui;

use std::collections::{BTreeMap, HashSet};
use std::rc::Rc;
use std::time::Instant;

use gpui::{Context, Subscription, Task, WeakEntity};
use tentacle_client::{Event, ExtensionsEvent, ViewDocument};
use tentacle_gpui_kit::engine;

use crate::ask::ViewAddress;
use crate::seed::Seed;
use crate::stack::ViewStack;
use crate::{cache, media};
use ui::Ui;

/// Ce qu'est le volet pour l'écran : sa fermeture et son en-tête en dépendent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaneKind {
    /// La page de l'entrée de navigation.
    Page,
    /// Une page empilée par un geste `view` (elle a son Retour).
    Stacked,
    /// Le premier volet d'une feuille.
    Sheet,
    /// Une vue posée hors des pages de l'extension (l'accueil, une fiche, une recherche).
    Slot,
}

pub struct Pane {
    pub(crate) address: ViewAddress,
    pub(crate) kind: PaneKind,
    pub(crate) stack: WeakEntity<ViewStack>,
    /// Le volet dont un geste a ouvert celui-ci : relu quand celui-ci se ferme sur un geste abouti.
    pub(crate) opener: Option<WeakEntity<Pane>>,
    pub(crate) handle: Option<u32>,
    pub(crate) doc: Option<Rc<ViewDocument>>,
    /// Ce que la carte cliquée savait : montré tant que la vue n'est pas là.
    pub(crate) seed: Option<Seed>,
    /// L'état VOULU (onglet cliqué, filtre posé), montré avant que la réponse n'arrive.
    pub(crate) wanted: Option<BTreeMap<String, String>>,
    /// Les clés que ce changement en attente a touchées (un onglet ne s'allume d'avance que si
    /// c'est SA clé qui change).
    pub(crate) touched: Vec<String>,
    /// Le code du refus, quand la vue ne s'est jamais lue.
    pub(crate) failed: Option<String>,
    /// La vue ne se relit plus (`viewLost`) : la dernière reste affichée, on réessaie.
    pub(crate) stale: bool,
    pub(crate) restating: bool,
    pub(crate) refreshing: usize,
    /// Les gestes en vol (clé : `<portée>/<id du geste>`) : leur bouton dit « en cours » aussitôt.
    pub(crate) running: HashSet<String>,
    pub(crate) ui: Ui,
    pub(crate) born: Instant,
    pub(crate) watch_serial: u64,
    /// La lecture en vol de la vue, et celle du dernier état demandé : lâchées, elles s'arrêtent.
    watching: Option<Task<()>>,
    turning: Option<Task<()>>,
    /// La vue dessinée à la dernière image (la trace de réactivité dit quand une NOUVELLE paraît).
    pub(crate) drawn: usize,
    /// La première vue est arrivée : le `open` d'un document ne s'ouvre qu'à CETTE arrivée.
    pub(crate) arrived: bool,
    _subscriptions: Vec<Subscription>,
}

impl Pane {
    pub fn new(
        address: ViewAddress,
        kind: PaneKind,
        stack: WeakEntity<ViewStack>,
        opener: Option<WeakEntity<Pane>>,
        seed: Option<Seed>,
        cx: &mut Context<Self>,
    ) -> Self {
        // Le cache d'abord : une page déjà vue (ou préchargée au survol) est là dans l'image.
        let doc = cache::read(cx, &address);
        let seed = seed.filter(|_| doc.is_none());
        let shown = match (&doc, &seed) {
            (Some(_), _) => "cache",
            (None, Some(_)) => "graine",
            (None, None) => "attente",
        };
        crate::trace::mark("open", &address.path, shown);
        let subscriptions = vec![
            engine::on_event(cx, |pane: &mut Pane, event, cx| pane.on_engine_event(event, cx)),
            media::sources::observe(cx),
        ];
        cx.on_release(|pane, cx| pane.released(cx)).detach();
        let mut pane = Self {
            address,
            kind,
            stack,
            opener,
            handle: None,
            doc,
            seed,
            wanted: None,
            touched: Vec::new(),
            failed: None,
            stale: false,
            restating: false,
            refreshing: 0,
            running: HashSet::new(),
            ui: Ui::default(),
            born: Instant::now(),
            watch_serial: 0,
            watching: None,
            turning: None,
            drawn: 0,
            arrived: false,
            _subscriptions: subscriptions,
        };
        pane.recall_more(cx);
        pane.sow(cx);
        pane.watch(cx);
        pane.arm_skeleton(cx);
        pane
    }

    /// Un volet FIGÉ sur une vue donnée, sans moteur ni surveillance : la galerie des exemples.
    pub fn fixed(
        address: ViewAddress,
        doc: Rc<ViewDocument>,
        stack: WeakEntity<ViewStack>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            address,
            kind: PaneKind::Page,
            stack,
            opener: None,
            handle: None,
            doc: Some(doc),
            seed: None,
            wanted: None,
            touched: Vec::new(),
            failed: None,
            stale: false,
            restating: false,
            refreshing: 0,
            running: HashSet::new(),
            ui: Ui::default(),
            born: Instant::now(),
            watch_serial: 0,
            watching: None,
            turning: None,
            drawn: 0,
            arrived: true,
            _subscriptions: vec![media::sources::observe(cx)],
        }
    }

    /// L'état courant de la vue : celui qu'on veut montrer, sinon celui que la vue déclare.
    pub fn state(&self) -> BTreeMap<String, String> {
        self.wanted
            .clone()
            .or_else(|| self.doc.as_ref().map(|doc| doc.state.clone()))
            .unwrap_or_else(|| self.address.state.clone())
    }

    /// Une relecture ou un geste est-il en vol ? (L'app le dit au banc et à l'en-tête.)
    pub fn is_busy(&self) -> bool {
        self.restating || self.refreshing > 0 || !self.running.is_empty()
    }

    fn on_engine_event(&mut self, event: &Event, cx: &mut Context<Self>) {
        let Event::Extensions(event) = event else { return };
        match event {
            // Un changement d'état en vol : la réponse du `restate` suit, cette vue est déjà d'avant.
            ExtensionsEvent::ViewUpdated { handle, view } if Some(*handle) == self.handle && !self.restating => {
                let asked = ViewAddress {
                    state: view.state.clone(),
                    ..self.address.clone()
                };
                self.stale = false;
                crate::trace::mark("updated", &self.address.path, "");
                self.set_doc(Rc::new((**view).clone()), &asked, cx);
                cx.notify();
            }
            ExtensionsEvent::ViewLost { handle, code } if Some(*handle) == self.handle => self.lost(code, cx),
            _ => {}
        }
    }
}
