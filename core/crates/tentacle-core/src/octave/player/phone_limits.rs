//! CE QUE LE LECTEUR DU TÉLÉPHONE REÇOIT D'AVANCE, une fois, quand il s'attache : son rythme et sa réserve. Une seule valeur
//! pour l'iPhone et pour Android ; le bureau garde les siennes.

use super::EngineCommand;

/// Un état toutes les 250 ms en lecture, app devant (marge pour la gigue de l'horloge).
const STATE_EVERY_MS: f64 = 240.0;
/// App derrière : rien ne montre la position, les rapports d'écoute s'en contentent.
const STATE_BEHIND_EVERY_MS: f64 = 5_000.0;
/// En dessous, la réserve se remplit ; au-dessus de l'autre, plus rien ne part : le modem dort entre deux.
const AHEAD_LOW_MS: f64 = 30_000.0;
const AHEAD_HIGH_MS: f64 = 60_000.0;
/// Une minute de FLAC 24 bits / 96 kHz tient dedans.
const AHEAD_BYTES: f64 = 24.0 * 1024.0 * 1024.0;
/// Un serveur muet est tenu pour perdu : la reprise (`recovery.rs`) prend la relève.
const NETWORK_TIMEOUT_MS: f64 = 20_000.0;

pub fn configure() -> EngineCommand {
    EngineCommand::Configure {
        state_every_ms: STATE_EVERY_MS,
        state_behind_every_ms: STATE_BEHIND_EVERY_MS,
        ahead_low_ms: AHEAD_LOW_MS,
        ahead_high_ms: AHEAD_HIGH_MS,
        ahead_bytes: AHEAD_BYTES,
        network_timeout_ms: NETWORK_TIMEOUT_MS,
    }
}
