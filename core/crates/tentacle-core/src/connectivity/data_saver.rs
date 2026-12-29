//! L'ÉCONOMIE DE DONNÉES : le réglage de l'appareil (`tentacle_data_saver`), et ce qu'il vaut maintenant. En
//! automatique, un lien lent ou les données mobiles l'allument : la qualité d'une connexion dépend de l'endroit où
//! l'on est, pas du compte. Les couches réseau de l'app lisent la décision ; elle est prise ici, une fois.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::ConnectivityEvent;
use crate::context::CoreContext;
use crate::door::Event;
use crate::offline::rules::connectivity::{OfflineLinkQuality, OfflineNetworkType};
use crate::offline::runtime::device;

/// ⚠️ La clé des appareils d'aujourd'hui, la même que le web : `on`, `off` ; absente : automatique.
pub const DATA_SAVER_KEY: &str = "tentacle_data_saver";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum DataSaverSetting {
    #[default]
    Auto,
    On,
    Off,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DataSaverNow {
    pub setting: DataSaverSetting,
    /// Ce qu'il vaut en ce moment.
    pub active: bool,
}

#[derive(Default)]
struct Saver {
    setting: DataSaverSetting,
    /// Ce qui a été dit en dernier ; avant tout : automatique, éteinte.
    said: DataSaverNow,
}

/// Le réglage, tranché. PUR.
fn active(setting: DataSaverSetting, slow: bool, mobile_data: bool) -> bool {
    match setting {
        DataSaverSetting::On => true,
        DataSaverSetting::Off => false,
        DataSaverSetting::Auto => slow || mobile_data,
    }
}

pub fn view(context: &CoreContext) -> DataSaverNow {
    let setting = context.read_state(|saver: &Saver| saver.setting);
    let slow = super::current(context).link_quality == OfflineLinkQuality::Slow;
    let mobile_data = device::network(context) == Some(OfflineNetworkType::Cellular);
    DataSaverNow {
        setting,
        active: active(setting, slow, mobile_data),
    }
}

/// Le lien, le réseau ou le réglage a pu changer : dit seulement ce qui est neuf.
pub fn follow(context: &CoreContext) {
    let now = view(context);
    let known = context.with_state(|saver: &mut Saver| std::mem::replace(&mut saver.said, now) == now);
    if !known {
        context
            .events
            .emit(&Event::Connectivity(ConnectivityEvent::DataSaver { view: now }));
    }
}

/// Au démarrage du sondeur : le réglage laissé la dernière fois.
pub(super) async fn load(context: &CoreContext) {
    let stored = context.services.store.get(DATA_SAVER_KEY).await.ok().flatten();
    let setting = match stored.as_deref() {
        Some("on") => DataSaverSetting::On,
        Some("off") => DataSaverSetting::Off,
        _ => DataSaverSetting::Auto,
    };
    context.with_state(|saver: &mut Saver| saver.setting = setting);
    follow(context);
}

pub(super) async fn set(context: &CoreContext, setting: DataSaverSetting) {
    context.with_state(|saver: &mut Saver| saver.setting = setting);
    follow(context);
    let store = &context.services.store;
    let _ = match setting {
        DataSaverSetting::Auto => store.remove(DATA_SAVER_KEY).await,
        DataSaverSetting::On => store.set(DATA_SAVER_KEY, "on").await,
        DataSaverSetting::Off => store.set(DATA_SAVER_KEY, "off").await,
    };
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::host::testing::TestHost;
    use crate::offline::rules::connectivity::facts_named;

    #[test]
    fn a_choice_beats_the_link_and_auto_follows_it() {
        assert!(active(DataSaverSetting::On, false, false));
        assert!(!active(DataSaverSetting::Off, true, true));
        assert!(active(DataSaverSetting::Auto, true, false) && active(DataSaverSetting::Auto, false, true));
        assert!(!active(DataSaverSetting::Auto, false, false));
    }

    fn ask(host: &TestHost, kind: &str, mut fields: serde_json::Value) -> serde_json::Value {
        fields["domain"] = json!("connectivity");
        fields["type"] = json!(kind);
        host.ask(fields)["data"].clone()
    }

    #[test]
    fn mobile_data_turns_it_on_and_the_choice_is_kept_under_the_key_of_today() {
        let host = TestHost::with_server_session();
        assert_eq!(
            ask(&host, "dataSaver", json!({})),
            json!({ "setting": "auto", "active": false })
        );
        host.ask(json!({ "domain": "offline", "type": "deviceFacts",
            "facts": { "system": "ios", "network": facts_named("cellular"), "behind": false } }));
        assert_eq!(ask(&host, "dataSaver", json!({}))["active"], true);
        let off = ask(&host, "setDataSaver", json!({ "setting": "off" }));
        assert_eq!(off, json!({ "setting": "off", "active": false }));
        assert_eq!(host.platform.item(DATA_SAVER_KEY).as_deref(), Some("off"));
        ask(&host, "setDataSaver", json!({ "setting": "auto" }));
        assert_eq!(host.platform.item(DATA_SAVER_KEY), None);
    }
}
