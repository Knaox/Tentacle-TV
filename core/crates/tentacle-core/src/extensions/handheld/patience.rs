//! LA PATIENCE d'une ouverture : l'app s'ouvre (une notification touchée, un lien), la séance ou le réseau n'y sont pas encore.
//! Deux essais rapprochés avant de dire une panne ; un refus qui ne changera pas de lui-même se dit tout de suite.

use std::future::Future;

use crate::context::CoreContext;
use crate::door::Refusal;

pub const RETRY_MS: [u64; 2] = [700, 2_000];
/// Ces refus-là ne changeront pas d'eux-mêmes.
const FINAL: [&str; 4] = [
    "view_forbidden",
    "view_not_found",
    "view_unknown_plugin",
    "title_invalid",
];

pub fn is_final(refusal: Refusal) -> bool {
    FINAL.contains(&refusal.0)
}

pub async fn patiently<T, F: Future<Output = Result<T, Refusal>>>(
    context: &CoreContext,
    mut ask: impl FnMut() -> F,
) -> Result<T, Refusal> {
    for delay in RETRY_MS {
        match ask().await {
            Err(refusal) if !is_final(refusal) => context.timers.wait(delay).await,
            settled => return settled,
        }
    }
    ask().await
}
