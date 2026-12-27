//! Sur la porte : les PAGES du hors ligne, chacune en une réponse (« Sur cet appareil », l'accueil hors
//! ligne), et ce que l'APPAREIL dit au moteur pour ses transferts — son réseau, l'app devant ou derrière, les
//! réglages de l'utilisateur (`runtime/device.rs`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::engine_handle::{listed, read};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::search::text::matches_search;
use crate::offline::engine::db::setting_set;
use crate::offline::engine::usage::disk_usage;
use crate::offline::resume_snapshot;
use crate::offline::rules::connectivity::{OfflineDeviceFacts, OfflineTransferWait};
use crate::offline::runtime::device::{self, BACKGROUND_KEY, WIFI_ONLY_KEY};
use crate::offline::runtime::local::stored;
use crate::offline::runtime::surface::{self, OfflineOnDevice, OfflineSurfaceView};
use crate::offline::runtime::{self};
use crate::offline::shelf::device::{OfflineDeviceView, view as device_view};
use crate::offline::shelf::home::{HomeAsk, OfflineHomeView, view as home_view};
use crate::offline::shelf::live_publish::OfflineLiveStep;
use crate::offline::shelf::watch;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum OfflinePageIntent {
    /// La page « Sur cet appareil » : la file en route, ce qui est prêt, la place. Pendant un profil : vide.
    DeviceView {
        /// L'espace libre du disque, mesuré par l'app.
        #[serde(default)]
        #[ts(optional = nullable)]
        free_bytes: Option<i64>,
        /// La langue de l'interface (les tailles écrites).
        #[serde(default)]
        #[ts(optional = nullable)]
        lang: Option<String>,
    },
    /// L'accueil hors ligne : reprendre, à suivre, et toutes les œuvres gardées.
    OfflineHome {
        #[serde(default)]
        #[ts(optional = nullable)]
        search: Option<String>,
        #[serde(default)]
        #[ts(optional = nullable)]
        library_id: Option<String>,
    },
    /// L'appareil a changé de réseau, l'app passe derrière ou revient. Un ordinateur ne le dit jamais.
    DeviceFacts {
        facts: OfflineDeviceFacts,
    },
    /// « Continuer en données mobiles », jusqu'au prochain Wi-Fi ou au prochain lancement.
    AcceptCellular {
        on: bool,
    },
    /// Le suivi en direct d'un lot (écran verrouillé, notification), un pas plus loin : que dessiner ? `shown` : faux,
    /// rien ne se montre et le lot continue. `force` : redessiner l'état du moment.
    LiveStep {
        shown: bool,
        force: bool,
    },
    /// Ce que cette session voit du hors ligne, et ce qu'elle peut garder.
    Surface,
    /// Chaque titre déjà sur l'appareil, et le compte de chaque série.
    OnDevice,
    TransferSettings,
    /// Un réglage des transferts ; absent : inchangé.
    SetTransferSettings {
        #[serde(default)]
        #[ts(optional = nullable)]
        wifi_only: Option<bool>,
        #[serde(default)]
        #[ts(optional = nullable)]
        background: Option<bool>,
    },
}

/// Les réglages des transferts, et ce qu'ils retiennent en ce moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineTransferSettings {
    pub wifi_only: bool,
    pub background: bool,
    pub cellular_accepted: bool,
    /// Ce que la file attend ; `null` : rien.
    pub waits: Option<OfflineTransferWait>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum OfflinePageAnswer {
    DeviceView(Box<OfflineDeviceView>),
    OfflineHome(Box<OfflineHomeView>),
    DeviceFacts(()),
    AcceptCellular(()),
    LiveStep(OfflineLiveStep),
    Surface(OfflineSurfaceView),
    OnDevice(OfflineOnDevice),
    TransferSettings(OfflineTransferSettings),
    SetTransferSettings(OfflineTransferSettings),
}

/// Les réglages se lisent même pendant un profil : ils sont à l'appareil.
fn settings(context: &CoreContext) -> OfflineTransferSettings {
    let (wifi_only, background, cellular_accepted) = device::settings(context);
    OfflineTransferSettings {
        wifi_only,
        background,
        cellular_accepted,
        waits: device::gate(context).and_then(|gate| gate.waits),
    }
}

fn set(context: &CoreContext, key: &str, on: Option<bool>) -> Result<(), Refusal> {
    let Some(on) = on else { return Ok(()) };
    read(context, |opened| {
        stored(setting_set(opened.engine.db(), key, if on { "1" } else { "0" }))
    })
}

pub async fn handle(context: &CoreContext, intent: OfflinePageIntent) -> Result<OfflinePageAnswer, Refusal> {
    // Ce que dit l'appareil vaut avant même que la base soit ouverte : elle s'ouvrira avec.
    match intent {
        OfflinePageIntent::DeviceFacts { facts } => {
            device::tell(context, facts);
            return Ok(OfflinePageAnswer::DeviceFacts(()));
        }
        OfflinePageIntent::AcceptCellular { on } => {
            device::accept_cellular(context, on);
            return Ok(OfflinePageAnswer::AcceptCellular(()));
        }
        _ => {}
    }
    runtime::follow_session(context).await;
    Ok(match intent {
        OfflinePageIntent::DeviceView { free_bytes, lang } => {
            let entries = listed(context)?;
            let used = read(context, |opened| stored(disk_usage(opened.engine.db())))?;
            let view = device_view(context, entries, used, free_bytes, lang.as_deref().unwrap_or("fr"));
            OfflinePageAnswer::DeviceView(Box::new(view))
        }
        OfflinePageIntent::OfflineHome { search, library_id } => {
            let ask = HomeAsk {
                search: search.as_deref().unwrap_or(""),
                library_id: library_id.as_deref(),
            };
            let since = resume_snapshot::read(context);
            let view = home_view(&listed(context)?, since.as_ref(), &ask, &matches_search);
            OfflinePageAnswer::OfflineHome(Box::new(view))
        }
        OfflinePageIntent::Surface => OfflinePageAnswer::Surface(surface::view(context).await),
        OfflinePageIntent::OnDevice => OfflinePageAnswer::OnDevice(surface::on_device(context)),
        OfflinePageIntent::LiveStep { shown, force } => {
            // Un profil est ouvert : le lot du compte continue en coulisse, et ne se montre pas.
            let entries = listed(context)?;
            OfflinePageAnswer::LiveStep(watch::live(context, entries, shown, force))
        }
        OfflinePageIntent::SetTransferSettings { wifi_only, background } => {
            set(context, WIFI_ONLY_KEY, wifi_only)?;
            set(context, BACKGROUND_KEY, background)?;
            device::apply(context);
            OfflinePageAnswer::SetTransferSettings(settings(context))
        }
        _ => OfflinePageAnswer::TransferSettings(settings(context)),
    })
}
