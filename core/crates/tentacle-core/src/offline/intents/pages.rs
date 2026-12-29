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
use crate::offline::rules::connectivity::{OfflineDeviceReport, OfflineTransferWait};
use crate::offline::runtime::device::{self, BACKGROUND_KEY, WIFI_ONLY_KEY};
use crate::offline::runtime::local::stored;
use crate::offline::runtime::surface::{self, OfflineOnDevice, OfflineSurfaceView};
use crate::offline::runtime::{self};
use crate::offline::shelf::art::{dress_device, dress_home};
use crate::offline::shelf::device::{OfflineDeviceView, view as device_view};
use crate::offline::shelf::home::{HomeAsk, OfflineHomeView, view as home_view};
use crate::offline::shelf::words::{self, OfflinePhrase};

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
        /// La langue de l'interface (les durées écrites).
        #[serde(default)]
        #[ts(optional = nullable)]
        lang: Option<String>,
    },
    /// L'appareil a changé de réseau, l'app passe derrière ou revient. Un ordinateur ne le dit jamais.
    DeviceFacts {
        facts: OfflineDeviceReport,
    },
    /// Le système vient de réveiller l'app derrière : ce qui était à l'heure se fait maintenant.
    Woken,
    /// « Continuer en données mobiles », jusqu'au prochain Wi-Fi ou au prochain lancement.
    AcceptCellular {
        on: bool,
    },
    /// Ce que cette session voit du hors ligne, et ce qu'elle peut garder.
    Surface,
    /// « Se supprime dans 3 h » : `at`, l'échéance d'un titre vu (epoch, SECONDES) ; `null` : dans plus d'un jour, l'app
    /// écrit la date.
    DeletionText {
        at: i64,
        lang: String,
    },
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
    Woken(()),
    AcceptCellular(()),
    Surface(OfflineSurfaceView),
    DeletionText(Option<OfflinePhrase>),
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
            device::tell(context, facts.into());
            return Ok(OfflinePageAnswer::DeviceFacts(()));
        }
        OfflinePageIntent::AcceptCellular { on } => {
            device::accept_cellular(context, on);
            return Ok(OfflinePageAnswer::AcceptCellular(()));
        }
        // Moteur pas encore ouvert (app tuée par le système) : son ouverture remet la file en route d'elle-même.
        OfflinePageIntent::Woken => {
            device::catch_up(context);
            return Ok(OfflinePageAnswer::Woken(()));
        }
        OfflinePageIntent::DeletionText { at, lang } => {
            let said = words::deletion(at, context.now_ms(), &lang);
            return Ok(OfflinePageAnswer::DeletionText(said));
        }
        _ => {}
    }
    runtime::follow_session(context).await;
    Ok(match intent {
        OfflinePageIntent::DeviceView { free_bytes, lang } => {
            let entries = listed(context)?;
            let used = read(context, |opened| stored(disk_usage(opened.engine.db())))?;
            let mut view = device_view(context, entries, used, free_bytes, lang.as_deref().unwrap_or("fr"));
            dress_device(context, &mut view);
            OfflinePageAnswer::DeviceView(Box::new(view))
        }
        OfflinePageIntent::OfflineHome {
            search,
            library_id,
            lang,
        } => {
            let ask = HomeAsk {
                search: search.as_deref().unwrap_or(""),
                library_id: library_id.as_deref(),
                lang: lang.as_deref().unwrap_or("fr"),
            };
            let since = resume_snapshot::read(context);
            let mut view = home_view(&listed(context)?, since.as_ref(), &ask, &matches_search);
            dress_home(context, &mut view);
            OfflinePageAnswer::OfflineHome(Box::new(view))
        }
        OfflinePageIntent::Surface => OfflinePageAnswer::Surface(surface::view(context).await),
        OfflinePageIntent::OnDevice => OfflinePageAnswer::OnDevice(surface::on_device(context)),
        OfflinePageIntent::SetTransferSettings { wifi_only, background } => {
            set(context, WIFI_ONLY_KEY, wifi_only)?;
            set(context, BACKGROUND_KEY, background)?;
            device::apply(context);
            OfflinePageAnswer::SetTransferSettings(settings(context))
        }
        _ => OfflinePageAnswer::TransferSettings(settings(context)),
    })
}
