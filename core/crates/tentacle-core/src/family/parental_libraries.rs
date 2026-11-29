//! Les BIBLIOTHÈQUES du contrôle parental simplifié (TV, mobile) — pendant de
//! `familyParentalLibraries.ts`. Une case par bibliothèque que le profil
//! verrait sans la famille ; `allowed` absent = toutes. C'est Jellyfin qui
//! applique ; le client n'envoie que la liste voulue.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::rules::same_user_id;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ParentalLibraryOption {
    pub id: String,
    pub name: String,
    pub collection_type: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ParentalLibraryRow {
    pub id: String,
    pub name: String,
    pub collection_type: Option<String>,
    pub checked: bool,
}

/// La liste à envoyer (`allowed` absent : toutes), ou le refus de vider la liste.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum ParentalLibrariesToggle {
    Set { allowed: Option<Vec<String>> },
    Last,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ParentalLibrariesCount {
    pub on: usize,
    pub total: usize,
}

fn is_allowed(allowed: Option<&[String]>, id: &str) -> bool {
    allowed.is_none_or(|allowed| allowed.iter().any(|entry| same_user_id(entry, id)))
}

/// Les lignes, dans l'ordre du serveur, chacune cochée ou non.
pub fn parental_library_rows(
    available: &[ParentalLibraryOption],
    allowed: Option<&[String]>,
) -> Vec<ParentalLibraryRow> {
    available
        .iter()
        .map(|library| ParentalLibraryRow {
            id: library.id.clone(),
            name: library.name.clone(),
            collection_type: library.collection_type.clone(),
            checked: is_allowed(allowed, &library.id),
        })
        .collect()
}

/// Coche ou décoche une bibliothèque ; la liste à envoyer, ou le refus de
/// vider la liste. Tout coché s'envoie « toutes ».
pub fn toggle_parental_library(
    available: &[ParentalLibraryOption],
    allowed: Option<&[String]>,
    id: &str,
) -> ParentalLibrariesToggle {
    // Dans l'ordre du serveur : la case visée bascule, les autres gardent leur état.
    let next: Vec<String> = available
        .iter()
        .filter(|library| is_allowed(allowed, &library.id) != same_user_id(&library.id, id))
        .map(|library| library.id.clone())
        .collect();
    if next.is_empty() {
        return ParentalLibrariesToggle::Last;
    }
    ParentalLibrariesToggle::Set {
        allowed: (next.len() != available.len()).then_some(next),
    }
}

/// Combien de bibliothèques sur combien ; rien s'il n'y a rien à restreindre.
pub fn parental_libraries_count(
    available: &[ParentalLibraryOption],
    allowed: Option<&[String]>,
) -> Option<ParentalLibrariesCount> {
    (!available.is_empty()).then(|| ParentalLibrariesCount {
        on: available
            .iter()
            .filter(|library| is_allowed(allowed, &library.id))
            .count(),
        total: available.len(),
    })
}
