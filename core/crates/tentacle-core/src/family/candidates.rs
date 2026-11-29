//! Les comptes qu'un propriétaire peut chercher pour inviter — pendant de
//! `familyCandidates` (`familyRights.ts`). Règle du SERVEUR : il l'applique
//! aux comptes de son Jellyfin ; un client ne fait que lire sa réponse.
//!
//! Le tri par nom est `localeCompare` : le cœur décide QUOI trier (les
//! invitables d'abord), l'hôte compare les noms (`host::collation`).
//!
//! Non portée : `selectCandidates` (`familyRules.ts`), dépréciée depuis la v2.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::rules::fold_user_id;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::TextCollation;
use crate::library::search::text::normalize_search;

/// Un compte du serveur, tel que la règle le lit.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyCandidateSource {
    pub id: String,
    pub name: String,
    pub is_disabled: bool,
    pub image_tag: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyCandidateOptions {
    pub query: String,
    /// Jamais rendus : soi-même, les invités de toutes les familles, le compte de démonstration.
    pub exclude: Vec<String>,
    /// Déjà dans une famille, n'importe laquelle (propriétaires et membres).
    pub in_family: Vec<String>,
    /// Une invitation de VOTRE famille les attend.
    pub invited: Vec<String>,
    pub limit: u32,
}

/// ⚠️ Ces valeurs traversent le réseau (`FamilyCandidateStatus`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum FamilyCandidateStatus {
    Available,
    InFamily,
    Invited,
}

/// `FamilyCandidateDto`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyCandidate {
    pub user_id: String,
    pub name: String,
    pub image_tag: Option<String>,
    pub status: FamilyCandidateStatus,
}

fn folded(ids: &[String]) -> HashSet<String> {
    ids.iter().map(|id| fold_user_id(id)).collect()
}

/// Les comptes retenus, dans l'ordre où le serveur les a donnés — AVANT le
/// tri : jamais un compte désactivé ni exclu ; la saisie affine (accents et
/// casse indifférents) ; un compte déjà pris est MARQUÉ.
pub fn family_candidates_unsorted(
    users: &[FamilyCandidateSource],
    options: &FamilyCandidateOptions,
) -> Vec<FamilyCandidate> {
    let excluded = folded(&options.exclude);
    let in_family = folded(&options.in_family);
    let invited = folded(&options.invited);
    let query = normalize_search(&options.query);
    let status_of = |id: &str| {
        let id = fold_user_id(id);
        if in_family.contains(&id) {
            FamilyCandidateStatus::InFamily
        } else if invited.contains(&id) {
            FamilyCandidateStatus::Invited
        } else {
            FamilyCandidateStatus::Available
        }
    };
    users
        .iter()
        .filter(|user| !user.is_disabled && !excluded.contains(&fold_user_id(&user.id)))
        .filter(|user| query.is_empty() || normalize_search(&user.name).contains(&query))
        .map(|user| FamilyCandidate {
            user_id: user.id.clone(),
            name: user.name.clone(),
            image_tag: user.image_tag.clone(),
            status: status_of(&user.id),
        })
        .collect()
}

/// `familyCandidates` : les invitables d'abord, puis par nom (comme
/// `localeCompare` sans option), les `limit` premiers.
pub async fn family_candidates(
    context: &CoreContext,
    users: &[FamilyCandidateSource],
    options: &FamilyCandidateOptions,
) -> Result<Vec<FamilyCandidate>, Refusal> {
    let kept = family_candidates_unsorted(users, options);
    let names = kept.iter().map(|candidate| candidate.name.clone()).collect();
    let order = context
        .services
        .collate(names, &TextCollation::default())
        .await
        .map_err(|error| Refusal(error.code()))?;
    let taken = |index: usize| kept[index].status != FamilyCandidateStatus::Available;
    let mut indices: Vec<usize> = (0..kept.len()).collect();
    // `sort_by` est stable, comme `Array.prototype.sort`.
    indices.sort_by(|&a, &b| taken(a).cmp(&taken(b)).then(order.compare(a, b)));
    indices.truncate(options.limit as usize);
    Ok(indices.into_iter().map(|index| kept[index].clone()).collect())
}
