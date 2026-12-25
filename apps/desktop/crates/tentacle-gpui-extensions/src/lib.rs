//! Les PAGES DES EXTENSIONS, dessinées par l'app d'après leurs vues déclaratives (contrat v1,
//! `docs/EXTENSIONS-VUES.md`) — ni webview, ni code d'extension chargé. Le moteur lit, borne et
//! surveille chaque vue (`extensions.views`) ; ici on la DESSINE, avec les composants du kit.
//!
//! Le PONT est générique : cette crate ne connaît aucune extension. Une page vient de la liste du
//! moteur (`viewPages` : son chemin, son libellé, son icône, tels que SON extension les déclare) ;
//! chaque mot, chaque nœud, chaque geste vient de la vue servie.
//!
//! Ce qu'elle pose (`init`) :
//! - la ROUTE de chaque page, sous la barre de Tentacle (`registry`) ;
//! - la PRISE `extension.page` (`kit::outlet`) : la même page, montée dans le cadre d'un hôte ;
//! - les actions nommées `extensions::Warm { nav }` (préchargement) et
//!   `extensions::OpenSheet { plugin_id, path, params }` (une vue en feuille) ;
//! - l'EMPLACEMENT `extension.slot` (`kit::view_slot`) et les compteurs de la navigation (`slots`) ;
//! - la galerie `/dev/vues`, seulement si `TENTACLE_VIEWS_GALLERY` donne un fichier d'exemples.
//!
//! Mode d'emploi pour les hôtes : `refonte/vague4f/ext-vues/API.md`.

mod act;
mod address;
mod ahead;
mod ask;
mod cache;
mod confirm;
mod fields;
mod filter_sheet;
mod gallery;
mod host;
mod look;
mod look_more;
mod media;
mod nav;
mod nodes;
mod pane;
mod parts;
mod rate_sheet;
mod registry;
mod registry_state;
mod seed;
mod sheet;
mod slots;
mod stack;
mod stars;
mod summaries;
mod title;
mod trace;
mod waiting;
mod warm;

pub use nav::PinPage;
pub use registry::Refresh;
pub use sheet::OpenSheet;
pub use warm::Warm;

/// Branche la crate dans l'app (routes, prise, actions) : appelée une fois par le binaire.
pub fn init(cx: &mut gpui::App) {
    registry::init(cx);
    sheet::init(cx);
    warm::init(cx);
    nav::init(cx);
    slots::init(cx);
    slots::watch_badges(cx);
    gallery::init(cx);
}
