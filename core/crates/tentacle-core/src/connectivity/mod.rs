//! LA CONNECTIVITÉ de l'application — le sondeur du serveur (`monitor`, une
//! sonde à la fois : `probe`), la vue que les écrans lisent (`view`) : en
//! ligne ou non, POURQUOI (les trois cas de `connectivityCase`), la qualité du
//! lien, et la base du serveur en migration (l'écran d'attente, `migrationEnded`
//! au retour). Les règles pures vivent où elles étaient : `library::health`
//! (cas, mots, migration), `offline::rules::connectivity` (hystérésis).

pub mod cadence;
pub mod data_saver;
pub mod link;
pub mod monitor;
pub mod probe;
pub mod quiet;
#[cfg(test)]
mod quiet_tests;
pub mod retry;
#[cfg(test)]
mod retry_tests;
#[cfg(test)]
mod suspect_tests;
#[cfg(test)]
mod tests;
pub mod view;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use data_saver::{DataSaverNow, DataSaverSetting};
use quiet::ProbeQuiet;
use view::{ConnectivityView, view_of};

/// La première sonde attend un instant : le démarrage passe d'abord.
pub const START_DELAY_MS: u64 = 1_000;
/// Ce qu'on attend au plus l'instantané de l'en ligne avant de passer hors ligne À LA MAIN.
const MANUAL_SNAPSHOT_BUDGET_MS: u64 = 2_500;
/// La cadence en ligne par défaut (la sonde légère du web : 5 min).
pub const ONLINE_PROBE_INTERVAL_MS: u64 = 300_000;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum ConnectivityIntent {
    /// Démarre le sondeur (une fois) ; `onlineIntervalMs` : la cadence en ligne de la plateforme
    /// (web 300 000, bureau et mobile 90 000). `onlineFull` : en ligne aussi, la sonde va jusqu'à Jellyfin — le mobile,
    /// où une panne de Jellyfin seul doit se voir au repos ; sinon la latence du serveur suffit.
    Start {
        #[serde(default)]
        #[ts(optional)]
        online_interval_ms: Option<u64>,
        #[serde(default)]
        #[ts(optional)]
        online_full: Option<bool>,
    },
    View,
    /// Une sonde complète tout de suite — la réponse arrive une fois la sonde menée (un écran qui
    /// soupçonne le serveur, le diagnostic du lecteur). Sans attente montrée : voir `Retry`.
    Probe,
    /// Une requête menée HORS du moteur a échoué façon panne (réseau, délai, 5xx), ou l'app a un doute : une sonde,
    /// au plus une toutes les deux secondes. Les requêtes du moteur le disent d'elles-mêmes (`net.on_suspect`).
    Suspect,
    /// Ce qui joue sur l'appareil, à chaque changement : la sonde périodique se tait (`quiet`).
    Quiet {
        playing: ProbeQuiet,
    },
    /// « Réessayer », le GESTE de l'utilisateur hors ligne (K-2, `retry`) : la vue dit `checking`
    /// dès le geste, l'essai est borné, et la réponse arrive avec le verdict (`retry` de la vue).
    Retry,
    /// Le mode hors ligne manuel (bureau).
    SetManual {
        on: bool,
    },
    /// La plateforme dit que l'appareil a (ou n'a plus) de réseau.
    DeviceOnline {
        online: bool,
    },
    /// L'économie de données : le réglage de l'appareil, et ce qu'il vaut maintenant.
    DataSaver,
    SetDataSaver {
        setting: DataSaverSetting,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum ConnectivityAnswer {
    Start(Box<ConnectivityView>),
    View(Box<ConnectivityView>),
    Probe(Box<ConnectivityView>),
    Suspect,
    Quiet,
    Retry(Box<ConnectivityView>),
    SetManual,
    DeviceOnline,
    DataSaver(DataSaverNow),
    SetDataSaver(DataSaverNow),
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum ConnectivityEvent {
    /// La vue a changé.
    Changed { view: Box<ConnectivityView> },
    /// La base du serveur est prête après une migration : tout se relit (le compte ne bouge pas).
    MigrationEnded,
    /// L'économie de données s'allume, s'éteint, ou son réglage a changé.
    DataSaver { view: DataSaverNow },
}

/// Le moteur est-il HORS LIGNE ? Le mode manuel, ou le serveur confirmé injoignable (`reachable ==
/// false`) — « pas encore sondé » n'en est pas. La même règle que `connectivity::offline` du bureau :
/// les écrans et le moteur disent la même chose (contrat du hors ligne, vague 4I).
pub fn offline_now(context: &CoreContext) -> bool {
    context.read_state(|monitor: &monitor::Monitor| monitor.manual || monitor.hysteresis().reachable == Some(false))
}

/// Le serveur, d'après la dernière sonde ; `None` : aucune n'a encore répondu.
pub fn reachable(context: &CoreContext) -> Option<bool> {
    context.read_state(|monitor: &monitor::Monitor| monitor.hysteresis().reachable)
}

/// La vue à cet instant.
pub fn current(context: &CoreContext) -> ConnectivityView {
    let declared = context.capabilities.server_has("server.databaseMigration");
    let direct = context.session.mode() == Some(crate::session::SessionMode::Direct);
    context.read_state(|monitor: &monitor::Monitor| view_of(monitor, declared, direct))
}

pub async fn handle(context: &CoreContext, intent: ConnectivityIntent) -> Result<ConnectivityAnswer, Refusal> {
    Ok(match intent {
        ConnectivityIntent::Start {
            online_interval_ms,
            online_full,
        } => {
            let pace = cadence::OnlinePace {
                interval_ms: online_interval_ms.unwrap_or(ONLINE_PROBE_INTERVAL_MS),
                full: online_full.unwrap_or(false),
            };
            monitor::start(context, pace).await;
            ConnectivityAnswer::Start(Box::new(current(context)))
        }
        ConnectivityIntent::View => ConnectivityAnswer::View(Box::new(current(context))),
        ConnectivityIntent::Probe => {
            monitor::run(context, false).await;
            ConnectivityAnswer::Probe(Box::new(current(context)))
        }
        ConnectivityIntent::Suspect => {
            monitor::probe_now(context, false);
            ConnectivityAnswer::Suspect
        }
        ConnectivityIntent::Quiet { playing } => {
            cadence::set_quiet(context, playing);
            ConnectivityAnswer::Quiet
        }
        ConnectivityIntent::Retry => {
            retry::run(context).await;
            ConnectivityAnswer::Retry(Box::new(current(context)))
        }
        ConnectivityIntent::SetManual { on } => {
            if on && !offline_now(context) {
                // Juste avant de couper, l'INSTANTANÉ de l'en ligne (I-12) : progression, vu, « Reprendre »
                // des titres gardés — borné, au mieux ; le hors ligne le tient ensuite localement.
                use crate::offline::runtime::resync::{OfflineSyncScope, sync};
                let snapshot = async {
                    let _ = sync(context, OfflineSyncScope::All, true).await;
                    crate::offline::resume_snapshot::refresh(context).await
                };
                let _ = context.timers.timeout(MANUAL_SNAPSHOT_BUDGET_MS, snapshot).await;
            }
            let was = context.read_state(|monitor: &monitor::Monitor| monitor.manual);
            monitor::set_manual(context, on).await;
            if was != on {
                suspend_transfers(context, on);
            }
            ConnectivityAnswer::SetManual
        }
        ConnectivityIntent::DeviceOnline { online } => {
            monitor::device_online(context, online);
            ConnectivityAnswer::DeviceOnline
        }
        ConnectivityIntent::DataSaver => ConnectivityAnswer::DataSaver(data_saver::view(context)),
        ConnectivityIntent::SetDataSaver { setting } => {
            data_saver::set(context, setting).await;
            ConnectivityAnswer::SetDataSaver(data_saver::view(context))
        }
    })
}

/// Le mode manuel suspend aussi les TRANSFERTS (pause système : le pilote du bureau a son propre réseau,
/// I-11) ; en sortir les relance — jamais les pauses de l'utilisateur. Moteur fermé : rien.
fn suspend_transfers(context: &CoreContext, on: bool) {
    let _ = crate::offline::runtime::step(context, |opened, now_ms| {
        let asked = if on {
            opened.engine.suspend_for_system(now_ms)
        } else {
            opened.engine.resume_system_pauses(now_ms)
        };
        Ok(((), asked?))
    });
}
