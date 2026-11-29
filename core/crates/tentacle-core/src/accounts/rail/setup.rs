//! La PRÉCONFIGURATION du rail (Apple TV, Android TV) : la page, proposée une
//! fois par identité et par appareil, où l'on choisit les bibliothèques du
//! rail et leur ordre. Pendant de `railSetup.ts` (tv-core). Module pur.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::profiles::RailLayout;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum RailSetupStatus {
    Show,
    Skip,
    Wait,
}

/// Le moins de bibliothèques pour qu'il y ait un choix à faire.
pub const RAIL_SETUP_MIN_LIBRARIES: i64 = 2;
/// L'attente la plus longue avant de renoncer pour cette fois.
pub const RAIL_SETUP_MAX_WAIT_MS: i64 = 5_000;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RailSetupInput {
    /// L'identité active (compte jumelé ou profil ouvert) ; rien : pas de session.
    pub identity: Option<String>,
    /// Sa préconfiguration est déjà faite sur cet appareil.
    pub setup_done: bool,
    /// Le nombre de ses bibliothèques ; `null` : pas encore lues ; `"failed"` : lecture en échec.
    #[ts(type = "number | null | \"failed\"")]
    pub libraries: Value,
    /// Le serveur répond.
    pub online: bool,
    /// Depuis combien de temps on attend (ms) ; absent : 0.
    #[serde(default)]
    #[ts(optional, type = "number")]
    pub waited_ms: Option<i64>,
}

/// Une identité vide vaut « pas de session » (`!input.identity`).
fn identity_of(input: &RailSetupInput) -> Option<&str> {
    input.identity.as_deref().filter(|identity| !identity.is_empty())
}

/// La décision, à un instant donné.
pub fn decide_rail_setup(input: &RailSetupInput) -> RailSetupStatus {
    if identity_of(input).is_none() || input.setup_done {
        return RailSetupStatus::Skip;
    }
    if !input.online {
        return RailSetupStatus::Skip;
    }
    match &input.libraries {
        // Pas encore lues : on attend, dans la limite de la borne.
        Value::Null if input.waited_ms.unwrap_or(0) >= RAIL_SETUP_MAX_WAIT_MS => RailSetupStatus::Skip,
        Value::Null => RailSetupStatus::Wait,
        #[allow(clippy::cast_precision_loss)]
        Value::Number(count)
            if count
                .as_f64()
                .is_some_and(|count| count >= RAIL_SETUP_MIN_LIBRARIES as f64) =>
        {
            RailSetupStatus::Show
        }
        // Une seule bibliothèque, ou la lecture en échec (`"failed"`).
        _ => RailSetupStatus::Skip,
    }
}

/// Une préconfiguration RESTE-t-elle à proposer, sans attendre les
/// bibliothèques ? Non faite, et la dernière fois qu'on les a vues il y en
/// avait deux au moins — ou on ne les a jamais vues.
pub fn is_rail_setup_pending(setup_done: bool, last_library_count: Option<i64>) -> bool {
    !setup_done && last_library_count.is_none_or(|count| count >= RAIL_SETUP_MIN_LIBRARIES)
}

/// Ce qui a été tranché, et pour qui.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct RailSetupLatch {
    pub identity: Option<String>,
    pub status: RailSetupStatus,
}

/// La décision TENUE pour une identité, le temps d'une session de l'app : une
/// fois tranchée, elle ne bouge plus. Deux exceptions : une page affichée se
/// ferme quand la préconfiguration est faite, et un changement d'identité
/// recommence tout.
pub fn settle_rail_setup(previous: Option<&RailSetupLatch>, input: &RailSetupInput) -> RailSetupLatch {
    let fresh = |status| RailSetupLatch {
        identity: input.identity.clone(),
        status,
    };
    match previous {
        Some(previous) if previous.identity == input.identity && previous.status != RailSetupStatus::Wait => {
            if previous.status == RailSetupStatus::Show && (input.setup_done || identity_of(input).is_none()) {
                fresh(RailSetupStatus::Skip)
            } else {
                previous.clone()
            }
        }
        _ => fresh(decide_rail_setup(input)),
    }
}

/// Ce que la page a recueilli : les entrées qu'elle proposait, et celles gardées.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RailSetupChoice {
    /// Les clés proposées par la page (ses bibliothèques).
    pub offered: Vec<String>,
    /// Les clés gardées dans le rail, dans l'ordre voulu.
    pub pinned: Vec<String>,
}

/// Une liste sans doublon, dans l'ordre d'arrivée (`[...new Set(liste)]`).
fn unique(keys: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for key in keys {
        if !out.contains(&key) {
            out.push(key);
        }
    }
    out
}

/// La disposition qui découle du choix de la page, sans rien perdre du reste :
/// masquées = celles d'avant HORS de la page, plus les proposées non gardées ;
/// ordre = l'ordre complet, où les places des entrées proposées reçoivent
/// d'abord les gardées dans l'ordre choisi, puis les autres dans leur ordre
/// d'avant. Les entrées hors de la page gardent leur place.
pub fn rail_layout_from_setup(current: &RailLayout, catalog_keys: &[String], choice: &RailSetupChoice) -> RailLayout {
    let offered = unique(choice.offered.iter().cloned());
    let pinned: Vec<String> = unique(choice.pinned.iter().cloned())
        .into_iter()
        .filter(|key| offered.contains(key))
        .collect();
    let masquees = unique(
        current
            .masquees
            .iter()
            .filter(|key| !offered.contains(key))
            .chain(offered.iter().filter(|key| !pinned.contains(key)))
            .cloned(),
    );
    let keys = unique(catalog_keys.iter().chain(&offered).cloned());
    let mut fill = pinned
        .iter()
        .chain(keys.iter().filter(|key| offered.contains(key) && !pinned.contains(key)));
    let order = keys
        .iter()
        .map(|key| {
            if offered.contains(key) {
                fill.next().unwrap_or(key).clone()
            } else {
                key.clone()
            }
        })
        .collect();
    RailLayout { masquees, order }
}

/// Ce qu'il faut savoir d'un profil de la famille pour la diffusion.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RailSetupProfile {
    pub user_id: String,
    pub kind: String,
}

/// À qui le PROPRIÉTAIRE de la famille peut appliquer sa disposition sur cette
/// TV : les AUTRES profils de la famille. Personne pour un membre, un invité,
/// une TV sans famille ou un propriétaire seul.
pub fn rail_setup_target_ids(profiles: Option<&[RailSetupProfile]>, identity: Option<&str>) -> Vec<String> {
    let (Some(profiles), Some(identity)) = (profiles, identity.filter(|identity| !identity.is_empty())) else {
        return Vec::new();
    };
    let owner = profiles
        .iter()
        .find(|profile| profile.user_id == identity)
        .is_some_and(|me| me.kind == "owner");
    if !owner {
        return Vec::new();
    }
    profiles
        .iter()
        .filter(|profile| !profile.user_id.is_empty() && profile.user_id != identity)
        .map(|profile| profile.user_id.clone())
        .collect()
}
