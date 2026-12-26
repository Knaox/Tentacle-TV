//! LA LIMITE DU SERVEUR TENTACLE — mille requêtes d'API par minute et par foyer (`rateLimitPolicy.ts` du serveur,
//! `RATE_LIMIT`). Au-delà il répond 429 à TOUT, avec le nombre de secondes à attendre. Continuer de demander ne
//! ferait que prolonger la file des refus : la voie se ferme ici, pour toutes les demandes à la fois.
//!
//! - l'attente est courte (`PATIENCE_MS`) : la demande attend, puis repart — personne ne voit rien ;
//! - elle est longue : refus `rate_limited` tout de suite, sans rien envoyer. L'écran garde ce qu'il montre ;
//! - une limite propre à UNE route (cinq connexions par minute, dix jumelages par heure) ne ferme rien d'autre
//!   qu'elle-même : elle se reconnaît à son petit plafond.

use std::cell::Cell;

use crate::context::CoreContext;
use crate::host::HttpResponse;

/// Le refus d'un serveur qui demande d'attendre, tel qu'il traverse la porte.
pub const REFUSAL_RATE_LIMITED: &str = "rate_limited";
/// On attend jusque-là sans le dire.
pub const PATIENCE_MS: u64 = 5_000;
/// Sans indication du serveur, ou au-delà : sa fenêtre est d'une minute.
const WINDOW_MS: u64 = 60_000;
/// Le plafond commun est de mille ; le plus grand d'une route, cent vingt.
const SHARED_LIMIT_MIN: u32 = 300;

/// Jusqu'à quand la voie du serveur est fermée (heure de l'hôte).
#[derive(Default)]
pub(crate) struct Throttle {
    until: Cell<i64>,
}

impl Throttle {
    fn left(&self, now_ms: i64) -> Option<u64> {
        // Une horloge reculée ne ferme pas la voie plus longtemps que la fenêtre.
        u64::try_from(self.until.get() - now_ms)
            .ok()
            .filter(|left| (1..=WINDOW_MS).contains(left))
    }

    fn close(&self, until_ms: i64) {
        self.until.set(self.until.get().max(until_ms));
    }
}

/// Cette réponse ferme-t-elle la voie, et pour combien de temps ? PUR.
pub fn closes_for(response: &HttpResponse) -> Option<u64> {
    let number = |name: &str| response.header(name).and_then(|value| value.trim().parse::<u32>().ok());
    if response.status != 429 || number("x-ratelimit-limit").is_none_or(|limit| limit < SHARED_LIMIT_MIN) {
        return None;
    }
    let asked = number("retry-after").map_or(WINDOW_MS, |seconds| u64::from(seconds) * 1_000);
    Some(asked.clamp(1_000, WINDOW_MS))
}

/// Le refus rendu sans rien envoyer : la même forme que celui du serveur.
fn held_back() -> HttpResponse {
    HttpResponse {
        status: 429,
        headers: Vec::new(),
        body: Vec::new(),
    }
}

/// À passer avant d'envoyer au serveur : attend que la voie s'ouvre si c'est bientôt ; `Some` : le refus à rendre.
pub(crate) async fn admitted(context: &CoreContext) -> Option<HttpResponse> {
    let left = context.net.throttle().left(context.now_ms())?;
    if left > PATIENCE_MS {
        return Some(held_back());
    }
    context.timers.wait(left).await;
    None
}

/// À passer après sa réponse ; vrai : la voie s'est fermée, puis rouverte — rejouer la demande (le serveur ne
/// l'a pas traitée, une écriture se rejoue donc sans doublon).
pub(crate) async fn replays(context: &CoreContext, response: &HttpResponse) -> bool {
    let Some(wait) = closes_for(response) else {
        return false;
    };
    context
        .net
        .throttle()
        .close(context.now_ms().saturating_add(wait as i64));
    if wait > PATIENCE_MS {
        return false;
    }
    context.timers.wait(wait).await;
    true
}

#[cfg(test)]
#[path = "throttle_tests.rs"]
mod tests;
