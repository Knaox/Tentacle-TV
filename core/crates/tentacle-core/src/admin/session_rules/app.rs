//! L'application d'une session telle que l'administrateur la lit
//! (`sessionApp.ts`) : son nom, sa version, et l'appareil quand il dit quelque
//! chose de plus. « Tentacle TV - Desktop » se lit « Tentacle Desktop ».

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminSessionApp")]
pub struct SessionApp {
    /// « Tentacle Desktop », « Infuse »… — vide si Jellyfin ne l'a pas dit.
    pub name: String,
    pub version: Option<String>,
    /// L'appareil, s'il n'est pas déjà dit par le nom de l'application.
    pub device: Option<String>,
}

fn own_device_name(raw: &str) -> &str {
    match raw {
        "Tentacle-iOS" => "iOS",
        "Tentacle-Android" => "Android",
        "AndroidTV" => "Android TV",
        other => other,
    }
}

pub fn session_app(session: &Value) -> SessionApp {
    let text = |key: &str| session.get(key).and_then(Value::as_str).unwrap_or("").trim().to_owned();
    let client = text("client");
    let platform = client
        .strip_prefix("Tentacle TV - ")
        .map(str::trim)
        .filter(|p| !p.is_empty());
    let raw_device = text("deviceName");
    let device = if platform.is_some() {
        own_device_name(&raw_device).to_owned()
    } else {
        raw_device
    };
    let redundant = platform.is_some_and(|p| device.to_lowercase() == p.to_lowercase());
    let version = text("applicationVersion");
    SessionApp {
        name: platform.map_or_else(|| client.clone(), |p| format!("Tentacle {p}")),
        version: (!version.is_empty()).then_some(version),
        device: (!device.is_empty() && !redundant).then_some(device),
    }
}

impl SessionApp {
    /// En une ligne : « Tentacle Mobile 1.6.0 · iOS ».
    pub fn text(&self) -> String {
        let head = [Some(self.name.as_str()), self.version.as_deref()]
            .into_iter()
            .flatten()
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        [Some(head.as_str()), self.device.as_deref()]
            .into_iter()
            .flatten()
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join(" · ")
    }

    /// Ce qu'on nomme quand on parle de l'appareil : « sur Android TV ».
    pub fn device_name(&self) -> String {
        self.device.clone().unwrap_or_else(|| self.name.clone())
    }
}
