//! Le CHOIX DE CET APPAREIL pour « Qui regarde ? » à l'ouverture (bureau, web) —
//! `stayOnDevice.ts` : `stay` (« Ne plus proposer » : ce profil retenu), `ask` (il propose),
//! ou `unset` (jamais choisi : le défaut de l'administration). Gardé PAR SERVEUR ET PAR
//! COMPTE ; l'un efface l'autre ; un stockage illisible vaut « jamais choisi ».
//!
//! ⚠️ Clés et champs traversés : jamais renommés.

use serde_json::{Value, json};

use super::picker::PickerStay;
use super::picker_device::PickerDeviceChoice;
use crate::context::CoreContext;
use crate::door::Refusal;

pub const STAY_ON_DEVICE_KEY: &str = "tentacle_profile_launch_stay";
pub const ASK_ON_DEVICE_KEY: &str = "tentacle_profile_launch_ask";

fn parsed(raw: Option<&str>) -> Option<Value> {
    serde_json::from_str(raw?).ok()
}

fn same(value: &Value, server: &str, account: &str) -> bool {
    value.get("server").and_then(Value::as_str) == Some(server)
        && value.get("accountId").and_then(Value::as_str) == Some(account)
}

/// Le profil retenu pour ce serveur et ce compte (pur).
pub fn stay_of(raw: Option<&str>, server: &str, account: &str) -> Option<PickerStay> {
    let value = parsed(raw).filter(|value| same(value, server, account))?;
    Some(PickerStay {
        profile_id: value
            .get("profileId")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())?
            .to_owned(),
        has_pin: value.get("hasPin").and_then(Value::as_bool)?,
    })
}

/// Le choix de l'appareil (pur) : le profil retenu, sinon la marque « proposer », sinon rien.
pub fn choice_of(stay: Option<&str>, ask: Option<&str>, server: &str, account: &str) -> PickerDeviceChoice {
    if stay_of(stay, server, account).is_some() {
        return PickerDeviceChoice::Stay;
    }
    match parsed(ask).is_some_and(|value| same(&value, server, account)) {
        true => PickerDeviceChoice::Ask,
        false => PickerDeviceChoice::Unset,
    }
}

/// Ce que l'appareil a choisi, et le profil retenu.
pub async fn read_choice(
    context: &CoreContext,
    server: &str,
    account: &str,
) -> Result<(PickerDeviceChoice, Option<PickerStay>), Refusal> {
    let store = &context.services.store;
    let stay = store.get(STAY_ON_DEVICE_KEY).await.ok().flatten();
    let ask = store.get(ASK_ON_DEVICE_KEY).await.ok().flatten();
    Ok((
        choice_of(stay.as_deref(), ask.as_deref(), server, account),
        stay_of(stay.as_deref(), server, account),
    ))
}

/// « Ne plus proposer » coché : ce profil retenu ; décoché : l'appareil propose.
pub async fn write_choice(
    context: &CoreContext,
    server: &str,
    account: &str,
    stay: Option<&PickerStay>,
) -> Result<(), Refusal> {
    let store = &context.services.store;
    let host = |error: crate::host::HostError| Refusal(error.code());
    match stay {
        Some(stay) => {
            let value =
                json!({ "server": server, "accountId": account, "profileId": stay.profile_id, "hasPin": stay.has_pin });
            store.set(STAY_ON_DEVICE_KEY, &value.to_string()).await.map_err(host)?;
            store.remove(ASK_ON_DEVICE_KEY).await.map_err(host)
        }
        None => {
            store.remove(STAY_ON_DEVICE_KEY).await.map_err(host)?;
            let value = json!({ "server": server, "accountId": account });
            store.set(ASK_ON_DEVICE_KEY, &value.to_string()).await.map_err(host)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn par_serveur_et_par_compte() {
        let stay = r#"{"server":"http://s","accountId":"a","profileId":"p","hasPin":true}"#;
        assert_eq!(choice_of(Some(stay), None, "http://s", "a"), PickerDeviceChoice::Stay);
        assert_eq!(choice_of(Some(stay), None, "http://s", "b"), PickerDeviceChoice::Unset);
        let ask = r#"{"server":"http://s","accountId":"a"}"#;
        assert_eq!(choice_of(None, Some(ask), "http://s", "a"), PickerDeviceChoice::Ask);
        assert_eq!(
            choice_of(Some("illisible"), None, "http://s", "a"),
            PickerDeviceChoice::Unset
        );
    }
}
