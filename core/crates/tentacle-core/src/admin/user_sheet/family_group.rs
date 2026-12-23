//! La rubrique « Famille » de la fiche d'un compte — portage de
//! `apps/web/src/components/admin/users/familyRights/familyRightsModel.ts`
//! (gelé). Règles PURES : le serveur a déjà tout décidé (`allowed`), on ne
//! fait que choisir les mots. Le DTO (`AccountFamilyRightsDto`,
//! `GET /api/admin/family/accounts/:userId`) est lu tel que le serveur le rend.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

/// Les deux droits de création, dans l'ordre de la rubrique.
pub const CREATION_RIGHT_KEYS: [&str; 2] = ["createFamily", "createGuests"];
/// 1.30.0 (`family.guestRequestsAdmin`) : « Autoriser ses invités à demander des films ».
pub const GRANT_GUEST_REQUESTS: &str = "grantGuestRequests";
/// `FAMILY_CREATION_RIGHT_VALUES`.
pub const CREATION_RIGHT_VALUES: [&str; 3] = ["inherit", "allow", "deny"];

/// Le réglage du compte pour ce droit (`grantGuestRequests` absent d'un serveur d'avant : `inherit`).
pub fn right_value<'a>(dto: &'a Value, key: &str) -> &'a str {
    dto["rights"][key].as_str().unwrap_or("inherit")
}

/// Ce qui vaut pour ce droit, tout compris.
pub fn is_allowed(dto: &Value, key: &str) -> bool {
    dto["allowed"][key] == Value::Bool(true)
}

/// Le défaut à rappeler dans le choix « Par défaut (…) ».
pub fn inherit_value(dto: &Value, key: &str) -> bool {
    dto["defaults"][key] == Value::Bool(true)
}

fn is_administrator(dto: &Value) -> bool {
    dto["isAdministrator"] == Value::Bool(true)
}

/// Pourquoi la valeur en vigueur est ce qu'elle est, au-delà du réglage : une clé de
/// `familyWeb:accountRights.*`, ou `None`.
pub fn creation_note(dto: &Value, key: &str) -> Option<&'static str> {
    let admin = is_administrator(dto);
    if admin && is_allowed(dto, key) {
        return Some("adminAlways");
    }
    let value = right_value(dto, key);
    let would_allow = value == "allow" || (value == "inherit" && inherit_value(dto, key));
    if is_allowed(dto, key) || !(would_allow || admin) {
        return None;
    }
    Some(if key == GRANT_GUEST_REQUESTS {
        "switchedOffRequests"
    } else {
        "switchedOff"
    })
}

/// La place du compte dans une famille : la clé (`owner`, `member`, `parent`, `guest`) et son
/// propriétaire ; `None` : aucune famille.
pub fn family_place(dto: &Value) -> Option<(&'static str, String)> {
    let family = dto.get("family").filter(|family| family.is_object())?;
    let key = match family["role"].as_str()? {
        "member" if family["parent"] == Value::Bool(true) => "parent",
        "member" => "member",
        "owner" => "owner",
        "guest" => "guest",
        _ => return None,
    };
    Some((key, family["ownerName"].as_str().unwrap_or_default().to_owned()))
}

/// Un invité ne se règle pas : le panneau le dit, sans choix.
pub fn is_editable(dto: &Value) -> bool {
    dto["family"]["role"].as_str() != Some("guest")
}

/// Les droits que la fiche montre : les deux droits de création, puis — serveur
/// `family.guestRequestsAdmin` ET une extension qui sait demander un titre — le troisième.
pub fn right_keys_of(dto: &Value, guest_requests_admin: bool) -> Vec<&'static str> {
    let mut keys = CREATION_RIGHT_KEYS.to_vec();
    if guest_requests_admin && dto["requestExtension"] == Value::Bool(true) {
        keys.push(GRANT_GUEST_REQUESTS);
    }
    keys
}

/// Celui qui restreint le compte (le propriétaire de la famille qui lui pose un contrôle parental).
pub fn restricted_by(dto: &Value) -> Option<String> {
    dto["restrictedBy"]["ownerName"].as_str().map(str::to_owned)
}

/// Un fragment du résumé : une clé de `familyWeb:accountRights.*`, ses valeurs, et une valeur
/// elle-même à traduire (`summaryAllowed` / `summaryDenied`, posée sous `value`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminFamilySummaryPart")]
pub struct FamilySummaryPart {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub key: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub values: Vec<(crate::wire::FixedStr, String)>,
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub value_key: Option<crate::wire::FixedStr>,
}

fn verdict(key: &'static str, allowed: bool) -> FamilySummaryPart {
    FamilySummaryPart {
        key,
        values: Vec::new(),
        value_key: Some(if allowed { "summaryAllowed" } else { "summaryDenied" }),
    }
}

fn named(key: &'static str, owner: String) -> FamilySummaryPart {
    FamilySummaryPart {
        key,
        values: vec![("owner", owner)],
        value_key: None,
    }
}

/// La rubrique repliée en une ligne : ce qui vaut pour chaque droit de création, puis « restreint
/// par la famille de … » — ou, pour un invité, sa famille seulement (il ne crée rien).
pub fn family_rights_summary(dto: &Value, guest_requests_admin: bool) -> Vec<FamilySummaryPart> {
    if let Some(("guest", owner)) = family_place(dto) {
        return vec![named("summaryGuest", owner)];
    }
    let mut parts = vec![
        verdict("summaryFamily", is_allowed(dto, "createFamily")),
        verdict("summaryGuests", is_allowed(dto, "createGuests")),
    ];
    if right_keys_of(dto, guest_requests_admin).contains(&GRANT_GUEST_REQUESTS) {
        parts.push(verdict("summaryGuestRequests", is_allowed(dto, GRANT_GUEST_REQUESTS)));
    }
    if let Some(owner) = restricted_by(dto) {
        parts.push(named("summaryRestricted", owner));
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn dto(changes: Value) -> Value {
        let mut base = json!({
            "userId": "u",
            "rights": { "createFamily": "inherit", "createGuests": "inherit" },
            "defaults": { "createFamily": true, "createGuests": false },
            "allowed": { "createFamily": true, "createGuests": false },
            "requestExtension": false, "isAdministrator": false, "family": null, "restrictedBy": null
        });
        for (key, value) in changes.as_object().unwrap() {
            base[key] = value.clone();
        }
        base
    }

    #[test]
    fn un_droit_absent_vaut_le_defaut() {
        let plain = dto(json!({}));
        assert_eq!(right_value(&plain, GRANT_GUEST_REQUESTS), "inherit");
        assert!(inherit_value(&plain, "createFamily"));
        assert!(!is_allowed(&plain, "createGuests"));
        assert_eq!(creation_note(&plain, "createFamily"), None);
    }

    #[test]
    fn la_note_dit_pourquoi_le_reglage_ne_decide_pas() {
        let admin = dto(json!({ "isAdministrator": true }));
        assert_eq!(creation_note(&admin, "createFamily"), Some("adminAlways"));
        // Administrateur, mais la Famille est coupée : l'interrupteur l'emporte.
        assert_eq!(creation_note(&admin, "createGuests"), Some("switchedOff"));
        let cut = dto(json!({
            "rights": { "createFamily": "allow", "createGuests": "deny", "grantGuestRequests": "allow" },
            "allowed": { "createFamily": false, "createGuests": false, "grantGuestRequests": false }
        }));
        assert_eq!(creation_note(&cut, "createFamily"), Some("switchedOff"));
        assert_eq!(creation_note(&cut, "createGuests"), None);
        assert_eq!(creation_note(&cut, GRANT_GUEST_REQUESTS), Some("switchedOffRequests"));
    }

    #[test]
    fn la_place_dans_la_famille() {
        assert_eq!(family_place(&dto(json!({}))), None);
        let parent = dto(json!({ "family": { "role": "member", "parent": true, "ownerName": "Ada" } }));
        assert_eq!(family_place(&parent), Some(("parent", "Ada".to_owned())));
        assert!(is_editable(&parent));
        let guest = dto(json!({ "family": { "role": "guest", "ownerName": "Ada" } }));
        assert!(!is_editable(&guest));
        assert_eq!(
            family_rights_summary(&guest, true),
            [named("summaryGuest", "Ada".to_owned())]
        );
    }

    #[test]
    fn le_resume_suit_ce_qui_vaut() {
        let plain = dto(json!({}));
        assert_eq!(
            family_rights_summary(&plain, true),
            [verdict("summaryFamily", true), verdict("summaryGuests", false)]
        );
        let full = dto(json!({
            "requestExtension": true,
            "allowed": { "createFamily": true, "createGuests": true, "grantGuestRequests": true },
            "restrictedBy": { "ownerName": "Ada" }
        }));
        let keys: Vec<&str> = family_rights_summary(&full, true).iter().map(|part| part.key).collect();
        assert_eq!(
            keys,
            [
                "summaryFamily",
                "summaryGuests",
                "summaryGuestRequests",
                "summaryRestricted"
            ]
        );
        // Sans la capacité du serveur, le troisième droit ne se montre pas.
        assert_eq!(right_keys_of(&full, false), CREATION_RIGHT_KEYS);
    }
}
