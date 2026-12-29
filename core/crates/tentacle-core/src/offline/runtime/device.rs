//! L'APPAREIL, tel que la plateforme le dit au moteur : son réseau, l'app devant ou derrière. Le moteur en
//! tire ce que les transferts ont le droit de faire (`rules::connectivity::transfer_gate`) et l'applique,
//! sans qu'aucun écran ne soit là.
//!
//! Un ordinateur ne dit rien ici : il garde les réglages donnés à l'ouverture (`EngineLimits`).

use super::step::{announce_changed, step};
use super::{expiry, follow, hevc_repair, local, purge, resume_tokens, returns, verdicts, wake};
use crate::connectivity;
use crate::context::CoreContext;
use crate::offline::engine::db::setting_get;
use crate::offline::engine::engine_types::EngineLimits;
use crate::offline::rules::connectivity::{
    GateMove, GateTerms, OfflineDeviceFacts, OfflineNetworkType, OfflineSystem, TransferGate, transfer_gate,
};
use crate::offline::state::OfflineState;

/// ⚠️ Clés de la base locale : les téléphones d'aujourd'hui les ont déjà. Absentes : oui.
pub const WIFI_ONLY_KEY: &str = "wifi_only";
pub const BACKGROUND_KEY: &str = "background_transfers";

/// Ce qu'un téléphone laisse libre sur son disque : 750 Mio (2 Gio sur un ordinateur).
const PHONE_MARGIN_BYTES: i64 = 750 * 1024 * 1024;

/// Ce que l'appareil a dit, et ce que le moteur en a fait.
#[derive(Clone, Copy, Debug, Default)]
pub struct DeviceState {
    facts: Option<OfflineDeviceFacts>,
    /// « Continuer en données mobiles » : en mémoire seulement. Relancée en données mobiles, l'app
    /// redemande ; le Wi-Fi revenu l'efface.
    cellular_ack: bool,
    /// Le dernier portillon appliqué : le même ne se rejoue pas.
    applied: Option<TransferGate>,
    /// L'app était hors ligne la dernière fois qu'on a regardé.
    offline: bool,
}

/// L'app tire-t-elle par le moteur ? Sur Android, oui : le processus reste en vie derrière, le moteur avec lui.
/// Sur iOS, le système tire à sa place, app suspendue comprise.
pub(super) fn pulls(context: &CoreContext) -> bool {
    context.read_state(|state: &OfflineState| {
        let facts = state.device.facts;
        facts.is_some_and(|facts| facts.system == OfflineSystem::Android)
    })
}

impl DeviceState {
    /// Le système de l'appareil ; `None` : un ordinateur.
    pub(super) fn system(&self) -> Option<OfflineSystem> {
        self.facts.map(|facts| facts.system)
    }
}

/// Le réseau de l'appareil ; `None` : il n'en a rien dit (un ordinateur).
pub fn network(context: &CoreContext) -> Option<OfflineNetworkType> {
    context.read_state(|state: &OfflineState| state.device.facts.map(|facts| facts.network))
}

fn is_on(context: &CoreContext, key: &str) -> bool {
    local::with_base(context, |opened| {
        Ok(setting_get(opened.engine.db(), key).ok().flatten())
    })
    .ok()
    .flatten()
    .is_none_or(|value| value == "1")
}

/// « Wi-Fi seulement », « Continuer en arrière-plan », et les données mobiles acceptées pour cette fois.
pub fn settings(context: &CoreContext) -> (bool, bool, bool) {
    let accepted = context.read_state(|state: &OfflineState| state.device.cellular_ack);
    (is_on(context, WIFI_ONLY_KEY), is_on(context, BACKGROUND_KEY), accepted)
}

/// Le portillon du moment ; `None` : un ordinateur.
pub fn gate(context: &CoreContext) -> Option<TransferGate> {
    let device = context.read_state(|state: &OfflineState| state.device);
    let facts = device.facts?;
    let terms = GateTerms {
        wifi_only: is_on(context, WIFI_ONLY_KEY),
        background: is_on(context, BACKGROUND_KEY),
        cellular_ack: device.cellular_ack,
        offline: connectivity::offline_now(context),
        reachable: connectivity::reachable(context),
    };
    Some(transfer_gate(&facts, &terms))
}

/// Les réglages d'un appareil qu'on emporte, avant même que rien ne parte.
pub(super) fn limits(context: &CoreContext, given: EngineLimits) -> EngineLimits {
    match gate(context) {
        Some(gate) => limits_of(&gate, given),
        None => given,
    }
}

fn limits_of(gate: &TransferGate, given: EngineLimits) -> EngineLimits {
    EngineLimits {
        parallel: gate.parallel,
        music_parallel: gate.music_parallel,
        can_transfer: Some(gate.can_transfer),
        immediate_network_retries: gate.immediate_network_retries,
        // L'Allégé arrive en MP4 fragmenté : aucun lecteur de téléphone ne s'y déplace sans son index.
        finalizes_light: true,
        margin_bytes: PHONE_MARGIN_BYTES,
        cellular: gate.cellular,
        ..given
    }
}

/// La plateforme dit ce qui a changé.
pub fn tell(context: &CoreContext, facts: OfflineDeviceFacts) {
    let (came_back, woken, before) = context.with_state(|state: &mut OfflineState| {
        let before = state.device.facts.replace(facts);
        if facts.network == OfflineNetworkType::Wifi {
            state.device.cellular_ack = false;
        }
        let was_behind = before.is_some_and(|before| before.behind);
        let network = before.map(|before| before.network);
        (was_behind && !facts.behind, facts.behind && was_behind, network)
    });
    if before != Some(facts.network) {
        connectivity::link::moved(context, before, facts.network);
    }
    apply(context);
    connectivity::data_saver::follow(context);
    if came_back || woken {
        catch_up(context);
    }
    if came_back {
        returns::on_return(context, false);
    }
    if came_back || facts.behind {
        follow::place_changed(context, facts.behind);
    }
    if came_back {
        expiry::watch(context);
    }
}

/// « Continuer en données mobiles », jusqu'au prochain Wi-Fi.
pub fn accept_cellular(context: &CoreContext, on: bool) {
    context.with_state(|state: &mut OfflineState| state.device.cellular_ack = on);
    apply(context);
}

/// Un réglage, la connexion au serveur, l'appareil : quelque chose a pu changer. Sans changement, rien.
pub fn apply(context: &CoreContext) {
    let Some(gate) = gate(context) else {
        return;
    };
    let offline = connectivity::offline_now(context);
    let returned = context.with_state(|state: &mut OfflineState| {
        std::mem::replace(&mut state.device.offline, offline) && !offline && state.opened.is_some()
    });
    if returned {
        returns::on_return(context, true);
    }
    // Moteur fermé : son ouverture appliquera ce qui vaut alors.
    let Some(before) = context.with_state(|state: &mut OfflineState| {
        state.opened.as_ref()?;
        Some(state.device.applied.replace(gate))
    }) else {
        return;
    };
    if before == Some(gate) {
        return;
    }
    let _ = step(context, |opened, now_ms| {
        let limits = limits_of(&gate, opened.engine.limits().clone());
        let mut asked = opened.engine.set_limits(limits, now_ms)?;
        asked.extend(match gate.gesture {
            GateMove::Suspend => opened.engine.suspend_for_system(now_ms)?,
            GateMove::Resume => opened.engine.resume_system_pauses(now_ms)?,
            GateMove::Leave => Vec::new(),
        });
        Ok(((), asked))
    });
    // « En attente du Wi-Fi » se lit sur la file, même quand rien n'y bouge.
    if before.is_none_or(|before| before.waits != gate.waits) {
        announce_changed(context);
    }
}

/// Le moteur vient de s'ouvrir : le portillon s'applique à lui, et ce qui se fait à chaque retour en ligne
/// se fait une première fois. Un ordinateur mène cela lui-même.
pub(super) fn opened(context: &CoreContext) {
    if context.read_state(|state: &OfflineState| state.device.facts.is_none()) {
        return;
    }
    context.with_state(|state: &mut OfflineState| {
        state.device.applied = None;
        state.device.offline = false;
    });
    resume_tokens::adopt(context);
    hevc_repair::run(context);
    apply(context);
    returns::on_return(context, true);
    expiry::watch(context);
}

/// Un titre gardé se regarde, ou ne se regarde plus : la sonde périodique se tait le temps du film, elle réveillerait le
/// modem pour rien. Un ordinateur n'a pas de modem à laisser dormir : il sonde toujours.
pub(crate) fn hush(context: &CoreContext) {
    let kept_video = context.read_state(|state: &OfflineState| {
        let carried = state.device.facts.is_some();
        carried.then(|| state.local.now_playing.is_some())
    });
    if let Some(kept_video) = kept_video {
        connectivity::cadence::set_quiet(context, connectivity::quiet::ProbeQuiet { kept_video });
    }
}

/// L'app est-elle derrière ? Un ordinateur ne le dit jamais : non.
pub(super) fn behind(context: &CoreContext) -> bool {
    context.read_state(|state: &OfflineState| state.device.facts.is_some_and(|facts| facts.behind))
}

/// Un compte vu pour la première fois sur cet appareil : ses trente jours hors ligne commencent.
pub(super) async fn first_seen(context: &CoreContext) {
    if context.read_state(|state: &OfflineState| state.device.facts.is_some()) {
        crate::offline::intents::keep::first_photo(context).await;
    }
}

/// Un autre compte, base déjà ouverte : ce qui se fait à l'ouverture se fait pour lui aussi, sans attendre le prochain
/// lancement. Son droit de garder et sa date de contact en viennent ; en direct, rien d'autre ne les apprend.
pub(super) fn account_changed(context: &CoreContext) {
    let carried = context.read_state(|state: &OfflineState| state.device.facts.is_some());
    if carried && context.session.user_id().is_some() {
        returns::on_return(context, true);
    }
}

/// La file a bougé : les droits d'un titre arrivé se jugent.
pub(super) fn kept_changed(context: &CoreContext) {
    if context.read_state(|state: &OfflineState| state.device.facts.is_some()) {
        verdicts::kept_changed(context);
    }
}

/// Le système a gelé les minuteries de l'app : ce qui était à l'heure se fait maintenant.
pub fn catch_up(context: &CoreContext) {
    let _ = step(context, |opened, now_ms| {
        Ok(((), opened.engine.resume_system_pauses(now_ms)?))
    });
    let _ = wake::sweep(context);
    purge::sweep(context);
}
