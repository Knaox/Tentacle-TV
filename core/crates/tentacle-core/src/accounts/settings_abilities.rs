//! LES DROITS DE LA SESSION pour le catalogue des réglages (`SettingsAbility`) :
//! ce que le SERVEUR Tentacle permet à ce compte — tickets, gérer son compte,
//! jumeler des appareils, notifications, invitations. Lus à
//! `/api/account/abilities` quand le serveur déclare `account.abilities` ; un
//! serveur d'avant : le comportement d'avant (tout ce qu'une session
//! personnelle faisait). Sans serveur, ou tant que le serveur n'a pas répondu :
//! aucun droit — une ligne qui en demande un ne se montre pas.

use serde_json::Value;

use super::settings_catalog::SettingsRequirement;
use crate::context::CoreContext;
use crate::host::HttpMethod;
use crate::session::SessionMode;

/// Le chemin du contrat (`ACCOUNT_ABILITIES_PATH`).
const ACCOUNT_ABILITIES_PATH: &str = "/api/account/abilities";
/// La capacité du serveur qui l'apporte.
const ACCOUNT_ABILITIES_CAPABILITY: &str = "account.abilities";

/// Les droits que le catalogue des réglages connaît, et leur champ dans la réponse du serveur.
const SETTINGS_ABILITIES: [(&str, SettingsRequirement); 5] = [
    ("tickets", SettingsRequirement::Tickets),
    ("manageAccount", SettingsRequirement::ManageAccount),
    ("pairDevices", SettingsRequirement::PairDevices),
    ("push", SettingsRequirement::Push),
    ("invites", SettingsRequirement::Invites),
];

/// Les droits dits par la réponse du serveur : seuls les `true` comptent. Règle PURE.
pub fn abilities_of_answer(answer: &Value) -> Vec<SettingsRequirement> {
    SETTINGS_ABILITIES
        .iter()
        .filter(|(field, _)| answer.get(field) == Some(&Value::Bool(true)))
        .map(|(_, ability)| *ability)
        .collect()
}

/// Les droits de la session en cours, pour le catalogue des réglages.
pub async fn settings_abilities(context: &CoreContext) -> Vec<SettingsRequirement> {
    let mode = context.session.current().map(|session| session.mode);
    match mode {
        // Sans serveur, le compte gère SON mot de passe chez Jellyfin (`account_actions` :
        // `POST /Users/{id}/Password`) — REC-30 ; le reste des droits n'existe qu'avec un serveur.
        Some(SessionMode::Direct) => return vec![SettingsRequirement::ManageAccount],
        Some(SessionMode::Server) => {}
        None => return Vec::new(),
    }
    if !context.capabilities.server_has(ACCOUNT_ABILITIES_CAPABILITY) {
        // Un serveur d'avant `account.abilities` : ce que l'écran faisait avant.
        return SETTINGS_ABILITIES.iter().map(|(_, ability)| *ability).collect();
    }
    let Ok(server) = context.tentacle() else {
        return Vec::new();
    };
    let request = server.request(HttpMethod::Get, ACCOUNT_ABILITIES_PATH, &[]);
    match context.host.http.send(request).await {
        Ok(response) if response.is_success() => serde_json::from_slice::<Value>(&response.body)
            .map(|answer| abilities_of_answer(&answer))
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{SettingsRequirement, abilities_of_answer};

    #[test]
    fn only_the_rights_the_server_grants_count() {
        let answer = json!({ "session": "personal", "manageAccount": true, "pairDevices": true, "tickets": false, "push": "oui" });
        assert_eq!(
            abilities_of_answer(&answer),
            vec![SettingsRequirement::ManageAccount, SettingsRequirement::PairDevices]
        );
        // Une réponse illisible : aucun droit.
        assert!(abilities_of_answer(&json!(null)).is_empty());
    }
}
