//! Un changement de source demandé par l'utilisateur — une qualité, une piste
//! audio, un sous-titre à incruster : l'indicateur de chargement s'allume DÈS
//! le geste, pas quand le serveur a commencé à travailler.
//!
//! Portage à l'identique de `player/sourceSwitch.ts` (shared). Entre le clic
//! et la nouvelle URL, un lecteur attend que l'ancien encodage soit arrêté,
//! puis que Jellyfin renégocie : une ou deux secondes d'image figée. La
//! règle : l'indicateur tient tant que la source posée est encore celle du
//! geste ; le lecteur prend ensuite le relais avec son propre chargement.
//! Jamais éternel : au-delà du délai, il s'efface — un changement qui
//! n'aboutit pas a son propre écran d'erreur.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const SOURCE_SWITCH_TIMEOUT_MS: f64 = 20_000.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SourceSwitch {
    /// La source jouée au moment du geste (`null` : aucune encore).
    pub from_src: Option<String>,
    /// Quand le geste a eu lieu.
    pub at: f64,
}

pub fn begin_source_switch(current_src: Option<&str>, now: f64) -> SourceSwitch {
    SourceSwitch {
        from_src: current_src.map(str::to_owned),
        at: now,
    }
}

/// L'indicateur du geste est-il encore à montrer ?
pub fn source_switch_pending(switch: Option<&SourceSwitch>, current_src: Option<&str>, now: f64) -> bool {
    let Some(switch) = switch else {
        return false;
    };
    if now - switch.at > SOURCE_SWITCH_TIMEOUT_MS {
        return false;
    }
    current_src == switch.from_src.as_deref() || current_src.is_none()
}
