//! Les invitations que la BOÎTE a déjà présentées d'elle-même, gardées sur l'APPAREIL — pendant de
//! `packages/shared/src/watchTogether/ui/inboxShown.ts` : refermée sans réponse, une invitation ne
//! revient ni au démarrage suivant ni après un rechargement ; elle reste dans le panneau et le
//! compteur. Les identifiants sont ceux du serveur, éphémères : seuls les derniers sont gardés.
//! Le bureau GPUI ne les retenait que pour un lancement (audit `coeur` de la vague 4K).
//!
//! ⚠️ Clé traversée par une chaîne (le stockage des appareils) : jamais renommée.

use serde_json::Value;

use crate::context::CoreContext;
use crate::door::Refusal;

pub const WT_INVITES_SHOWN_KEY: &str = "tentacle_wt_invites_shown";
/// Les derniers identifiants gardés : une invitation vit quelques minutes.
pub const WT_INVITES_SHOWN_MAX: usize = 50;

/// Les invitations déjà présentées (vide si rien, ou illisible) — `readShownInvites`.
pub fn read_shown(raw: Option<&str>) -> Vec<String> {
    serde_json::from_str::<Value>(raw.unwrap_or("[]"))
        .ok()
        .and_then(|parsed| {
            parsed
                .as_array()
                .map(|list| list.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        })
        .unwrap_or_default()
}

/// Les invitations de `ids` pas encore présentées, et la liste à garder une fois qu'elles le sont
/// (ordre d'arrivée, les plus récentes au bout, `WT_INVITES_SHOWN_MAX` au plus) —
/// `rememberShownInvites`. `None` pour la liste : rien de nouveau, rien à écrire.
pub fn claim(shown: &[String], ids: &[String]) -> (Vec<String>, Option<Vec<String>>) {
    let fresh: Vec<String> = ids
        .iter()
        .filter(|id| !shown.contains(id))
        .fold(Vec::new(), |mut fresh, id| {
            if !fresh.contains(id) {
                fresh.push(id.clone());
            }
            fresh
        });
    if fresh.is_empty() {
        return (fresh, None);
    }
    let all: Vec<String> = shown.iter().chain(fresh.iter()).cloned().collect();
    let kept = all[all.len().saturating_sub(WT_INVITES_SHOWN_MAX)..].to_vec();
    (fresh, Some(kept))
}

/// La boîte va s'ouvrir pour ces invitations : celles qu'elle n'a jamais présentées sur cet
/// appareil, désormais retenues. Vide : rien à présenter.
pub async fn claim_on_device(context: &CoreContext, ids: &[String]) -> Result<Vec<String>, Refusal> {
    let store = &context.services.store;
    let host = |error: crate::host::HostError| Refusal(error.code());
    let shown = read_shown(store.get(WT_INVITES_SHOWN_KEY).await.map_err(host)?.as_deref());
    let (fresh, kept) = claim(&shown, ids);
    if let Some(kept) = kept {
        // `JSON.stringify` d'une liste de textes.
        store
            .set(WT_INVITES_SHOWN_KEY, &Value::from(kept).to_string())
            .await
            .map_err(host)?;
    }
    Ok(fresh)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|id| (*id).to_owned()).collect()
    }

    #[test]
    fn an_unreadable_or_absent_list_is_empty() {
        assert!(read_shown(None).is_empty());
        assert!(read_shown(Some("pas du json")).is_empty());
        assert!(read_shown(Some("{\"a\":1}")).is_empty());
        assert_eq!(read_shown(Some("[\"a\", 3, \"b\"]")), ids(&["a", "b"]));
    }

    #[test]
    fn only_new_invitations_are_claimed_and_remembered() {
        let (fresh, kept) = claim(&ids(&["a"]), &ids(&["a", "b", "b"]));
        assert_eq!(fresh, ids(&["b"]));
        assert_eq!(kept, Some(ids(&["a", "b"])));
        assert_eq!(claim(&ids(&["a", "b"]), &ids(&["b", "a"])), (Vec::new(), None));
    }

    #[test]
    fn by_the_door_an_invitation_is_presented_once_per_device() {
        let host = crate::host::testing::TestHost::new();
        let ask = |ids: &[&str]| {
            host.ask(serde_json::json!({ "domain": "watchTogether", "type": "inboxClaim", "inviteIds": ids }))
        };
        let first = ask(&["i1", "i2"]);
        assert_eq!(first["data"], serde_json::json!(["i1", "i2"]), "{first}");
        let again = ask(&["i2", "i3"]);
        assert_eq!(again["data"], serde_json::json!(["i3"]), "{again}");
        assert_eq!(
            host.platform.item(WT_INVITES_SHOWN_KEY).as_deref(),
            Some("[\"i1\",\"i2\",\"i3\"]")
        );
    }

    #[test]
    fn only_the_latest_fifty_are_kept() {
        let shown: Vec<String> = (0..50).map(|n| n.to_string()).collect();
        let (_, kept) = claim(&shown, &ids(&["nouvelle"]));
        let kept = kept.unwrap_or_default();
        assert_eq!(kept.len(), WT_INVITES_SHOWN_MAX);
        assert_eq!(kept.first().map(String::as_str), Some("1"));
        assert_eq!(kept.last().map(String::as_str), Some("nouvelle"));
    }
}
