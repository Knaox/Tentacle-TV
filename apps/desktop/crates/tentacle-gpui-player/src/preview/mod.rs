//! L'APERÇU des bandes-annonces au cadre d'une carte : UN lecteur mpv à part, partagé par toutes
//! les cartes — seule sa SOURCE change d'une carte à l'autre, il n'est jamais démonté entre deux
//! (il part après `IDLE` sans aperçu). L'image est RENDUE EN MÉMOIRE par mpv, à la taille du cadre,
//! puis PEINTE par GPUI : un élément comme un autre, dans le cadre de la carte, sous ses calques,
//! coupé par les zones de défilement, dans la même image que le reste de la page. (Une couche
//! native sous la page ne convient pas ici : GPUI ne sait pas effacer ce qu'il a déjà peint, et la
//! mini-carte recouvre ses voisines.)
//!
//! - `stage.rs` : le lecteur partagé (cœur, propriétaire du moment, minuterie du repos) ;
//! - `types.rs` : ce qu'une carte demande, ce que le lecteur lui dit ;
//! - `events.rs` : ce que mpv et le fil de rendu disent, traduit en avis pour la carte ;
//! - `render.rs` : le fil de rendu (mpv → image en mémoire), et la porte qui écarte l'image d'avant ;
//! - `view.rs` : l'élément — l'image courante, peinte dans le cadre de son parent ;
//! - `options.rs` : les options du cœur d'aperçu ;
//! - `letterbox.rs` : le rognage des bandes noires incrustées, mesuré sur la première image.
//!
//! Les règles (quand demander, quand montrer) sont au moteur (`discovery::preview`) et à la carte.

mod events;
mod letterbox;
mod options;
mod render;
mod stage;
mod types;
mod view;

use gpui::{App, AppContext, Entity, Global};

/// L'en-tête d'un flux, pour qui écrit une `PreviewRequest` (les zones n'emploient que `preview::*`).
pub use crate::contract::StreamHeader;
pub use options::preview_options;
pub use stage::{IDLE, PreviewPlayer};
pub use types::{PreviewEvent, PreviewLoaded, PreviewRequest, PreviewStats, PreviewTicket};

struct GlobalPreview(Entity<PreviewPlayer>);

impl Global for GlobalPreview {}

/// LE lecteur d'aperçu de l'app (créé à la première demande ; aucun cœur de mpv tant que personne
/// ne préchauffe ni ne demande).
pub fn player(cx: &mut App) -> Entity<PreviewPlayer> {
    if let Some(global) = cx.try_global::<GlobalPreview>() {
        return global.0.clone();
    }
    let player = cx.new(PreviewPlayer::new);
    cx.set_global(GlobalPreview(player.clone()));
    player
}
