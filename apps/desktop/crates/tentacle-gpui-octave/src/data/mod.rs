//! Ce que les vues d'Octave lisent du moteur (la musique, le lecteur) — une demande, sa réponse ou
//! le code de son refus ; aucune règle ici.

pub mod art;
pub mod bulk_add;
pub mod door;
pub mod enrich;
pub mod enrich_gestures;
pub mod extension;
pub mod first_screen;
pub mod for_you;
pub mod import_into;
pub mod kept_sources;
pub mod known;
pub mod likes;
pub mod list_view;
pub mod models;
pub mod music;
pub mod offline;
mod offline_collection;
pub mod offline_release;
pub mod offline_sync;
pub mod order_outbox;
pub mod pending_totals;
pub mod playlist_add;
pub mod playlist_manage;
pub mod playlist_models;
pub mod playlist_pending;
pub mod playlist_pick;
mod playlist_pick_external;
pub mod playlist_removal;
pub mod playlist_sharing;
pub mod queries;
pub mod scope;
pub mod search_external;
pub mod search_history;
pub mod shelves;
pub mod tint;
pub mod visits;
