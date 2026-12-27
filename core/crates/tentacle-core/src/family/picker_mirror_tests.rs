//! Le miroir de « Qui regarde ? » et l'interrupteur « Demander qui regarde à l'ouverture » :
//! la dernière famille se relit sans le serveur, et « Ne plus proposer » se défait.

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::TestHost;

const LISTING: &str = r#"{"account":{"userId":"u1"},"pickerRequired":true,"currentProfileId":"u1","profiles":[
  {"userId":"u1","name":"Léa","kind":"owner","color":"violet","hasPin":false,"personal":true},
  {"userId":"g1","name":"Invité","kind":"guest","color":"rose","hasPin":false}]}"#;

fn ask(host: &TestHost, intent: Value) -> Value {
    let mut intent = intent;
    intent["domain"] = json!("family");
    host.ask(intent)
}

#[test]
fn la_famille_gardee_se_relit_sans_attendre_et_ne_plus_proposer_se_defait() {
    let host = TestHost::with_server_session();
    let kept = ask(&host, json!({ "type": "pickerProfilesKept" }));
    assert_eq!(kept["data"], Value::Null, "rien de gardé au premier lancement : {kept}");
    host.http
        .json(HttpMethod::Get, "/api/family/picker/profiles", 200, LISTING);
    let fresh = ask(&host, json!({ "type": "pickerProfiles" }));
    assert_eq!(fresh["data"]["launchSetting"]["proposes"], true, "{fresh}");
    let kept = ask(&host, json!({ "type": "pickerProfilesKept" }));
    assert_eq!(kept["data"]["tiles"].as_array().map(Vec::len), Some(2), "{kept}");
    assert_eq!(kept["data"]["showsAtLaunch"], true);
    // Éteint : l'appareil retient le profil en cours, la question ne se pose plus…
    let off = ask(
        &host,
        json!({ "type": "pickerSetLaunch", "stay": { "profileId": "u1", "hasPin": false } }),
    );
    assert_eq!(off["data"], "stay", "{off}");
    let kept = ask(&host, json!({ "type": "pickerProfilesKept" }));
    assert_eq!(kept["data"]["showsAtLaunch"], false);
    assert_eq!(kept["data"]["launchSetting"]["stayProfileId"], "u1");
    // … rallumé, elle revient : le choix est réversible (D-18).
    let on = ask(&host, json!({ "type": "pickerSetLaunch" }));
    assert_eq!(on["data"], "ask", "{on}");
    let kept = ask(&host, json!({ "type": "pickerProfilesKept" }));
    assert_eq!(kept["data"]["showsAtLaunch"], true);
    assert_eq!(kept["data"]["launchSetting"]["stayProfileId"], Value::Null);
}
