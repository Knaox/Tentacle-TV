//! Parler au lecteur du moteur en JSON : les gestes, les nouvelles du moteur
//! audio, et ses évènements — la forme EXACTE de la porte (celle que le mobile
//! envoie), sans recopier ici la forme de ses énumérations.

use serde_json::{Value, json};
use tentacle_client::Client;
use tentacle_client::OctaveIntent;

/// Une intention d'Octave décrite en JSON (`{ "type": "player", "do": "toggle" }`) → la donnée de sa réponse.
pub async fn ask(client: &Client, mut intent: Value) -> Result<Value, String> {
    intent["domain"] = json!("octave");
    let typed: OctaveIntent = serde_json::from_value(intent).map_err(|_| "invalid_intent".to_owned())?;
    let answer = client.ask(typed).await.map_err(|refused| refused.code)?;
    let value = serde_json::to_value(&answer).map_err(|_| "unreadable".to_owned())?;
    Ok(value.get("data").cloned().unwrap_or(Value::Null))
}

/// Un geste du lecteur (`player`) → ce que le lecteur est devenu (`OctavePlayerTold`).
pub async fn player(client: &Client, action: Value) -> Result<Value, String> {
    let mut intent = json!({ "type": "player" });
    if let (Some(intent), Some(action)) = (intent.as_object_mut(), action.as_object()) {
        intent.extend(action.clone());
    }
    ask(client, intent).await
}

/// Ce que le moteur audio rapporte (`playerEngine`).
pub async fn engine_news(client: &Client, event: Value) -> Result<Value, String> {
    ask(client, json!({ "type": "playerEngine", "event": event })).await
}

/// La file vivante (`liveQueue`).
pub async fn live_queue(client: &Client) -> Result<Value, String> {
    ask(client, json!({ "type": "liveQueue" })).await
}
