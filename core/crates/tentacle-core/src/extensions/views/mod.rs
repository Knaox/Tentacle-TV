//! LES VUES DES EXTENSIONS — le contrat d'interface DÉCLARATIF v1 (capacité
//! serveur `plugins.views`). Une extension ne livre plus de code d'interface :
//! elle sert des schémas (liste, grille, carte, feuille, onglets, formulaire,
//! gestes vers SES routes…), et chaque app les dessine avec son système de
//! design. Aucune iframe, aucune WebView.
//!
//! Ce dossier LIT ce qu'une extension sert — à l'identique du TypeScript
//! (`packages/shared/src/plugins/views/`, parité `core/parity/extensions/view*`)
//! — et BORNE chaque requête à `/api/plugins/<id>/` (`path`). Aucune ligne
//! propre à une extension : le contrat est générique.

pub mod action;
pub mod block;
pub mod days;
pub mod document;
pub mod field;
pub mod item;
pub mod media;
pub mod model;
pub mod model_fields;
pub mod model_node;
pub mod model_nodes;
pub mod node;
pub mod path;
pub mod read;
#[cfg(test)]
mod tests;
pub mod values;
pub mod wall;

pub use document::{
    MoreKind, ViewSource, read_action_result, read_more_page, read_plugin_views_meta, read_view_document,
};
pub use model::*;
pub use model_fields::*;
pub use model_nodes::*;
pub use path::{is_under_plugin_root, view_request_url};
