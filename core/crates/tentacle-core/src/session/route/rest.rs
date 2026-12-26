//! LE REPOS DE LA SONDE — une adresse directe injoignable ne se sonde pas sans fin sur un
//! appareil à batterie. Mesuré le 23/12 sur le mobile : une requête à 0, 30, 90 et 210 s, puis
//! toutes les cinq minutes, app derrière comprise.
//!
//! - mobile : quatre échecs d'affilée, et la route reste au relais ;
//! - l'app derrière (`session/appActive`) : la sonde s'arrête, aucune ne part ;
//! - le retour au premier plan ou un changement de réseau la relancent, compteur à zéro.
//!
//! Le bureau est branché et ne dit jamais qu'il passe derrière : il sonde comme avant.

use super::{JellyfinRouteReason, start_probe};
use crate::context::CoreContext;
use crate::host::Platform;
use crate::session::SessionMode;

/// Les sondes sans réponse avant de renoncer, sur le mobile : 0, 30, 90 et 210 s.
pub(super) const MOBILE_PATIENCE: u32 = 4;

/// Combien d'échecs d'affilée cet appareil supporte ; `None` : la sonde n'a pas de fin.
fn patience(platform: Platform) -> Option<u32> {
    match platform {
        Platform::Mobile => Some(MOBILE_PATIENCE),
        // Les autres : branchés au secteur, ou jamais sondés (`rules::eligibility`).
        Platform::Desktop | Platform::Web | Platform::Tv | Platform::Server => None,
    }
}

/// La sonde renonce-t-elle après ces échecs ?
pub(super) async fn gives_up(context: &CoreContext, failures: u32) -> bool {
    match context.services.device().await {
        Ok(device) => patience(device.platform).is_some_and(|limit| failures >= limit),
        Err(_) => false,
    }
}

/// Le relais n'est-il qu'un repli, à revoir ? Un relais par construction (jeton refusé, compte
/// restreint, aucune adresse publiée) ne change pas parce que l'app revient.
fn may_become_direct(reason: JellyfinRouteReason) -> bool {
    matches!(
        reason,
        JellyfinRouteReason::Probing | JellyfinRouteReason::Unreachable | JellyfinRouteReason::DirectFailed
    )
}

/// L'app est derrière : peut-être sur un téléphone verrouillé, où un secret ne se lit pas.
pub(crate) fn app_is_behind(context: &CoreContext) -> bool {
    context.session.route().asleep()
}

/// L'app passe derrière (`false`) ou revient devant (`true`).
pub(crate) fn app_active(context: &CoreContext, active: bool) {
    let route = context.session.route();
    let slept = route.set_asleep(!active);
    if active && slept {
        crate::connectivity::cadence::app_returned(context);
    }
    if !active {
        // La sonde en cours, ou la prochaine, s'arrête ici.
        route.next_generation();
        return;
    }
    // Devant sans avoir dormi, sonde en cours : rien à relancer.
    if !slept && route.probing() {
        return;
    }
    if context.session.mode() == Some(SessionMode::Server)
        && route.configured()
        && may_become_direct(route.view().reason)
    {
        route.set_failures(0);
        start_probe(context, 0);
    }
}
