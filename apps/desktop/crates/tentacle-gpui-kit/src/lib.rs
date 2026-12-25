//! Le KIT du bureau GPUI — ce que toute zone emploie, et rien d'autre :
//!
//! - `theme` : les jetons de la référence (`tokens.css`), SOMBRE et CLAIR, générés ;
//! - `i18n` : les textes par les clés existantes (FR, EN) ;
//! - `engine` : LE patron des écrans — demander au moteur, cache et fraîcheur, évènements ;
//! - `session` : qui est connecté, ce que le serveur sait faire ;
//! - `page` : le défilement de la page et sa transition, vus d'une page ;
//! - `route` : la table des routes (les chemins du web) et la navigation ;
//! - `components`, `icons`, `images`, `motion` : les pièces communes ;
//! - `cards`, `rail` : les cartes et les rangées (session `parcourir`).
//!
//! Session `socle` (vague 4). Guide : `refonte/vague4/socle/GUIDE-ECRANS.md`.

pub mod activity;
/// L'arrivée d'une page : l'origine du clic (le vol de l'affiche), ce que la carte sait déjà.
pub mod arrival;
/// Les gestes de la barre du haut qu'une zone fournit (palette, notifications…).
pub mod bar;
pub mod bench;
/// Les cartes d'un titre (session `parcourir`).
pub mod cards;
#[cfg(test)]
mod carried_tests;
pub mod carry;
pub mod column;
pub mod comeback;
/// Tab complète une barre de recherche (la suite grisée) : la règle, et pourquoi la barre écoute `FocusNext`.
pub mod completion;
pub mod components;
/// La connectivité du moteur et le mode hors ligne (`useConnectivity`, `useOfflineMode`).
pub mod connectivity;
/// Le menu de débogage : ce qu'une zone y ajoute (actions, sections du diagnostic).
pub mod debug;
/// Les réglages de l'appareil (clés `tentacle_*` du stockage de l'app).
pub mod device;
mod disk_table;
pub mod engine;
/// Le premier écran et l'ouverture : quand il est là, ce qui attend l'arrivée.
pub mod first_screen;
pub mod focus;
/// Tentacle est-il devant, la main vise-t-elle vraiment ? Ce qui se lance au survol en dépend.
pub mod front;
/// Le Liquid Glass : la surface de verre, primitive unique (session `verre`).
pub mod glass;
pub mod i18n;
pub mod icons;
pub mod images;
/// La touche de commande et les libellés des raccourcis selon le clavier (⌘ ou Ctrl).
pub mod keys;
/// L'horloge du lancement : les jalons du démarrage (L-7).
pub mod launch_clock;
pub mod layers;
pub mod motion;
pub mod near;
/// Tout ce qui surgit : pannes, mises à jour, messages, confirmations. Une famille, un hôte.
pub mod notice;
pub mod opening_sound;
/// Les prises : une vue qu'une zone fabrique et qu'une autre monte (les pages d'extension).
pub mod outlet;
/// Ce paquet, tel qu'il a été compilé (son numéro de build).
pub mod package;
pub mod page;
pub mod paint;
mod place;
pub mod playback;
/// Le pointeur qui QUITTE une fenêtre : GPUI apprend qu'il est loin dehors (survol rendu, 06/12).
pub mod pointer_leave;
/// Le rail d'une rangée (session `parcourir`).
pub mod rail;
pub mod ribbon;
pub mod route;
pub mod runtime;
#[cfg(test)]
mod scene_zoom_tests;
pub mod session;
pub mod settings_slot;
pub mod theme;
/// Le titre d'un film : son logo, ou son nom écrit.
pub mod title_logo;
pub mod view_slot;
/// La molette : une piste horizontale ne prend que le geste horizontal (F-6).
pub mod wheel;
#[cfg(test)]
mod wheel_glide_tests;
/// Les dates à l'écran : la règle du moteur, à l'heure de l'appareil (H-10).
pub mod when;

pub use icons::{Assets, Icon, icon};

/// Un canal asynchrone (smol) pour qui parle au fil de l'interface depuis un autre fil.
pub type SmolSender<T> = smol::channel::Sender<T>;

pub fn smol_channel<T>() -> (smol::channel::Sender<T>, smol::channel::Receiver<T>) {
    smol::channel::unbounded()
}

/// Branche le kit dans l'app : thème et polices, cache des images, routeur.
/// Le moteur se pose à part (`engine::install`), par la coquille qui le démarre.
pub fn init(cx: &mut gpui::App) {
    theme::install(cx);
    session::install(cx);
    page::install(cx);
    images::install(cx);
    route::install(cx);
    notice::install(cx);
    components::install(cx);
    focus::install(cx);
    cards::opening::install(cx);
}
