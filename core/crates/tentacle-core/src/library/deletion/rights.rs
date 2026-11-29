//! OÙ ce compte peut supprimer — lu dans SA politique Jellyfin, jamais gardé.
//! Portage à l'identique de `packages/shared/src/libraryDelete/libraryDeleteContract.ts`
//! (`normalizeLibraryItemId`, `deletionAllowedIn`, `deletionAllowedSomewhere`)
//! et de `apps/backend/src/services/libraryDelete/libraryDeletion.ts`
//! (`deletionRightsOfPolicy`, `readDeletionRights`).
//!
//! Avec un serveur qui déclare `library.delete` : SA réponse
//! (`GET /api/library/deletion/rights` — « nulle part » pour une TV jumelée, une
//! session de profil ou « voir en tant que » : c'est lui qui le dit). En
//! direct : la politique du compte, relue par son propre jeton (`/Users/Me`).
//! Chaque titre reste jugé par Jellyfin (`CanDelete`, puis le refus).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::capabilities::Feature;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::Provider;

/// La route du serveur (contrat gelé).
pub const RIGHTS_PATH: &str = "/api/library/deletion/rights";

/// Où ce compte peut supprimer.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "LibraryDeletionRights")]
pub struct DeletionRights {
    /// `EnableContentDeletion` : dans toutes les bibliothèques.
    #[serde(default)]
    pub everywhere: bool,
    /// `EnableContentDeletionFromFolders` : ces bibliothèques-là (identifiants normalisés).
    #[serde(default)]
    pub library_ids: Vec<String>,
}

/// Un identifiant de titre Jellyfin, normalisé (minuscules, sans tirets) ;
/// `None` s'il n'en est pas un.
pub fn normalize_item_id(value: &str) -> Option<String> {
    let id: String = value.chars().filter(|c| *c != '-').collect::<String>().to_lowercase();
    (id.len() == 32 && id.chars().all(|c| c.is_ascii_hexdigit())).then_some(id)
}

/// La politique d'un compte → où il peut supprimer. Absente, illisible : nulle part.
pub fn rights_of_policy(policy: Option<&Value>) -> DeletionRights {
    let Some(record) = policy.and_then(Value::as_object) else {
        return DeletionRights::default();
    };
    let mut library_ids: Vec<String> = Vec::new();
    let folders = record.get("EnableContentDeletionFromFolders").and_then(Value::as_array);
    for raw in folders.into_iter().flatten() {
        if let Some(id) = raw.as_str().and_then(normalize_item_id)
            && !library_ids.contains(&id)
        {
            library_ids.push(id);
        }
    }
    DeletionRights {
        everywhere: record.get("EnableContentDeletion") == Some(&Value::Bool(true)),
        library_ids,
    }
}

/// Ce compte peut-il supprimer dans cette bibliothèque ? (Chaque titre reste jugé par Jellyfin.)
pub fn allowed_in(rights: &DeletionRights, library_id: &str) -> bool {
    rights.everywhere || normalize_item_id(library_id).is_some_and(|id| rights.library_ids.contains(&id))
}

/// Ce compte peut-il supprimer QUELQUE PART ? (La recherche mêle les bibliothèques.)
pub fn allowed_somewhere(rights: &DeletionRights) -> bool {
    rights.everywhere || !rights.library_ids.is_empty()
}

/// Où ce compte peut supprimer, par le fournisseur de la fonction ; sans lui :
/// nulle part, sans requête ni erreur.
pub async fn read_rights(context: &CoreContext, feature: &Feature) -> Result<DeletionRights, Refusal> {
    match context.capabilities.provider_of(feature, context) {
        Some(Provider::Tentacle) => Ok(context.tentacle()?.get::<DeletionRights>(RIGHTS_PATH).await?),
        Some(Provider::Jellyfin) => {
            let me: Value = context.jellyfin()?.get("/Users/Me", &[]).await?;
            let policy = me.get("Policy");
            // Un compte désactivé ne supprime rien, quoi que dise le reste.
            if policy.and_then(|policy| policy.get("IsDisabled")) == Some(&Value::Bool(true)) {
                return Ok(DeletionRights::default());
            }
            Ok(rights_of_policy(policy))
        }
        _ => Ok(DeletionRights::default()),
    }
}
