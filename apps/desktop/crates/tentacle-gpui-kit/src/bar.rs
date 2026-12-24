//! Ce que la BARRE DU HAUT déclenche et qu'une ZONE fournit : la palette de recherche, le panneau
//! des notifications, celui de Watch Together, la galerie des photos, l'éditeur de la barre.
//!
//! La coquille tient la barre (ses boutons, leurs places) ; la zone tient ce qui s'ouvre. Aucune
//! des deux ne dépend de l'autre : la zone se DÉCLARE ici, la coquille demande.
//!
//! ```ignore
//! // Dans `init` de la zone :
//! bar::provide(cx, BarAction::Search, |anchor, window, cx| palette::open(window, cx));
//! ```
//! `anchor` : la place du bouton dans la fenêtre (un panneau s'y ancre) ; `None` quand le geste
//! vient d'un raccourci (⌘K). Sans zone déclarée, la coquille ne fait rien — et le dit (`run`).
//!
//! La zone dit aussi ce que le BOUTON montre : sa pastille (`set_badge` : la cloche, ses non lues)
//! et son panneau ouvert (`set_open` : le bouton prend `--fill-soft`, `NotificationBell.tsx`).
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use gpui::{App, Bounds, Context, Global, Pixels, Subscription, Window};

/// Les gestes de la barre qu'une zone peut prendre. Liste FERMÉE.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BarAction {
    /// Le champ de recherche, ⌘K : la palette (`parcourir`).
    Search,
    /// La cloche : le panneau des notifications (`ensemble`).
    Notifications,
    /// Le bouton Watch Together : son panneau (`ensemble`).
    WatchTogether,
    /// La bascule du mode musique (`octave`).
    Octave,
    /// « Changer la photo de profil » du menu du compte : la galerie (`comptes`).
    ChangePhoto,
    /// « Personnaliser la barre » du panneau « Plus ».
    CustomizeBar,
    /// « Passer hors ligne » du menu du compte.
    GoOffline,
    /// « Changer de profil » du menu du compte (sous l'identité) : « Qui regarde ? » plein écran,
    /// PIN compris (`comptes`) — atteignable une fois connecté, que « Qui regarde ? » s'ouvre au
    /// lancement ou non (D-18 ; `useProfileMenuItems.tsx`).
    SwitchProfile,
    /// La discussion du groupe Watch Together : son panneau (`ensemble`), ouvert par le bouton du lecteur.
    /// La colonne ne le montre pas.
    GroupChat,
    /// « Se déconnecter » : la fenêtre de confirmation (la coquille le tient, le menu du compte et les
    /// réglages l'appellent).
    SignOut,
}

type Handler = Rc<dyn Fn(Option<Bounds<Pixels>>, &mut Window, &mut App)>;
/// Le geste est-il proposé MAINTENANT ? (« Changer de profil » : une famille d'au moins deux
/// profils, en ligne.) Relu à chaque ouverture du menu.
type Available = Rc<dyn Fn(&App) -> bool>;

#[derive(Default)]
struct Providers(HashMap<BarAction, (Handler, Option<Available>)>);

impl Global for Providers {}

/// Une zone prend un geste de la barre (la dernière déclarée l'emporte).
pub fn provide(
    cx: &mut App,
    action: BarAction,
    handler: impl Fn(Option<Bounds<Pixels>>, &mut Window, &mut App) + 'static,
) {
    cx.default_global::<Providers>()
        .0
        .insert(action, (Rc::new(handler), None));
}

/// Comme `provide`, avec la condition qui dit si le geste est proposé maintenant (relue à chaque
/// ouverture du menu) : sans elle, une entrée qui ne mène à rien.
pub fn provide_when(
    cx: &mut App,
    action: BarAction,
    available: impl Fn(&App) -> bool + 'static,
    handler: impl Fn(Option<Bounds<Pixels>>, &mut Window, &mut App) + 'static,
) {
    cx.default_global::<Providers>()
        .0
        .insert(action, (Rc::new(handler), Some(Rc::new(available))));
}

/// Retire un geste (l'inverse de `provide`) : son entrée quitte la barre et les menus.
pub fn withdraw(cx: &mut App, action: BarAction) {
    if cx.has_global::<Providers>() {
        cx.global_mut::<Providers>().0.remove(&action);
    }
}

/// Le geste est-il proposé maintenant ? (Pris par une zone, et sa condition tient.)
pub fn available(action: BarAction, cx: &App) -> bool {
    cx.try_global::<Providers>()
        .and_then(|providers| providers.0.get(&action))
        .is_some_and(|(_, available)| available.as_ref().is_none_or(|available| available(cx)))
}

/// Une zone a-t-elle pris ce geste ? (La coquille masque ce que personne ne sait ouvrir.)
pub fn provided(action: BarAction, cx: &App) -> bool {
    cx.try_global::<Providers>()
        .is_some_and(|providers| providers.0.contains_key(&action))
}

/// Joue le geste ; faux si aucune zone ne l'a pris.
pub fn run(action: BarAction, anchor: Option<Bounds<Pixels>>, window: &mut Window, cx: &mut App) -> bool {
    let Some(handler) = cx
        .try_global::<Providers>()
        .and_then(|providers| providers.0.get(&action).map(|(handler, _)| handler.clone()))
    else {
        return false;
    };
    handler(anchor, window, cx);
    true
}

/// Ce que les boutons de la barre montrent, dit par les zones.
#[derive(Default)]
pub struct BarMarks {
    badges: HashMap<BarAction, usize>,
    open: HashSet<BarAction>,
    queue: Option<f32>,
    pages: Vec<BarPage>,
    /// Le compteur d'une page ajoutée, par son chemin.
    page_counts: HashMap<String, String>,
}

impl Global for BarMarks {}

/// La pastille d'un bouton (la cloche : ses non lues ; 0 : aucune). « 9+ » au-delà de neuf.
pub fn set_badge(cx: &mut App, action: BarAction, count: usize) {
    if badge(action, cx) != count {
        // `default_global` prévient les observateurs (la barre).
        cx.default_global::<BarMarks>().badges.insert(action, count);
    }
}

pub fn badge(action: BarAction, cx: &App) -> usize {
    cx.try_global::<BarMarks>()
        .and_then(|marks| marks.badges.get(&action).copied())
        .unwrap_or(0)
}

/// Le panneau d'un bouton est-il ouvert ? (la zone le dit à l'ouverture ET à la fermeture).
pub fn set_open(cx: &mut App, action: BarAction, open: bool) {
    if is_open(action, cx) != open {
        let marks = cx.default_global::<BarMarks>();
        if open {
            marks.open.insert(action);
        } else {
            marks.open.remove(&action);
        }
    }
}

pub fn is_open(action: BarAction, cx: &App) -> bool {
    cx.try_global::<BarMarks>()
        .is_some_and(|marks| marks.open.contains(&action))
}

/// Le LOT hors ligne en cours (`useOfflineQueueProgress`, dit par `fiche`) : `None`, rien en file ;
/// `Some(avancement)` entre 0 et 1 (0 : en file, avant le premier octet). Le bouton des transferts
/// en fait son anneau (`DownloadsNavButton.tsx` : glyphe plein, anneau de jauge autour).
pub fn set_queue(cx: &mut App, progress: Option<f32>) {
    let progress = progress.map(|ratio| if ratio.is_finite() { ratio.clamp(0.0, 1.0) } else { 0.0 });
    if queue(cx) != progress {
        cx.default_global::<BarMarks>().queue = progress;
    }
}

pub fn queue(cx: &App) -> Option<f32> {
    cx.try_global::<BarMarks>().and_then(|marks| marks.queue)
}

/// La barre se redessine quand une pastille ou un panneau change.
pub fn observe<V: 'static>(
    cx: &mut Context<V>,
    mut on_change: impl FnMut(&mut V, &mut Context<V>) + 'static,
) -> Subscription {
    cx.observe_global::<BarMarks>(move |view, cx| on_change(view, cx))
}

/// Une PAGE qu'une zone ajoute à la navigation — la page d'une extension, telle que SON extension
/// la déclare (libellé, icône, chemin). La coquille la dessine (onglet de la barre si `in_bar`,
/// ligne de « Plus » toujours) sans rien savoir de l'extension ; la zone la tient à jour.
#[derive(Clone, Debug, PartialEq)]
pub struct BarPage {
    /// La clé de son épingle (stable d'un lancement à l'autre).
    pub key: gpui::SharedString,
    pub label: gpui::SharedString,
    pub icon: crate::Icon,
    /// Le chemin à ouvrir (`route::navigate`).
    pub path: String,
    /// Dans la barre principale (sinon dans « Plus » seulement).
    pub in_bar: bool,
    /// L'appareil peut l'épingler ou la retirer de la barre.
    pub pinnable: bool,
    /// Ce qui la fournit (le nom de son extension), pour un intertitre.
    pub group: gpui::SharedString,
}

/// La zone dit les pages qu'elle ajoute (la liste entière ; vide : plus aucune).
pub fn set_pages(cx: &mut App, pages: Vec<BarPage>) {
    if self::pages(cx) != pages {
        cx.default_global::<BarMarks>().pages = pages;
    }
}

pub fn pages(cx: &App) -> Vec<BarPage> {
    cx.try_global::<BarMarks>()
        .map(|marks| marks.pages.clone())
        .unwrap_or_default()
}

/// Les compteurs des pages ajoutées, par chemin (la liste entière) : un petit nombre au bout de leur ligne.
pub fn set_page_counts(cx: &mut App, counts: HashMap<String, String>) {
    if self::page_counts(cx) != counts {
        cx.default_global::<BarMarks>().page_counts = counts;
    }
}

pub fn page_counts(cx: &App) -> HashMap<String, String> {
    cx.try_global::<BarMarks>()
        .map(|marks| marks.page_counts.clone())
        .unwrap_or_default()
}
