//! Ce que l'accueil garde au MIROIR DU LANCEMENT (L-7, vague 4L) : sa page, ses rangées décrites, les
//! cartes de chaque rangée — les noms de demandes de la liste fermée du moteur (`session::launch_mirror`).
//! Au lancement suivant, l'accueil naît rempli du dernier contenu connu ; le réseau le rafraîchit ensuite.
use tentacle_client::{CardModel, HomePageModel, HomeRowsModel};
use tentacle_gpui_kit::engine::Mirror;

pub(super) fn page() -> Mirror<HomePageModel> {
    Mirror {
        slot: "home.page".to_owned(),
        encode: |page| serde_json::to_string(page).ok(),
        decode: |text| serde_json::from_str(text).ok(),
    }
}

pub(super) fn rows() -> Mirror<HomeRowsModel> {
    Mirror {
        slot: "home.rows".to_owned(),
        encode: |rows| serde_json::to_string(rows).ok(),
        decode: |text| serde_json::from_str(text).ok(),
    }
}

/// Les cartes de la rangée `key` (une rangée « Pour vous », sans cartes à elle, n'y écrit qu'une liste vide).
pub(super) fn row(key: &str) -> Mirror<Vec<CardModel>> {
    Mirror {
        slot: format!("home.row:{key}"),
        encode: |cards| serde_json::to_string(cards).ok(),
        decode: |text| serde_json::from_str(text).ok(),
    }
}
