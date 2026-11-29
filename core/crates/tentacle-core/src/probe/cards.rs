//! Une liste de cartes de la taille d'une vraie (les champs qu'une rangée
//! affiche) : c'est elle qui dit ce que coûte un aller-retour par la porte.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Une carte comme une rangée en reçoit : de quoi la dessiner, rien de plus.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ProbeCard {
    pub id: String,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub kind: crate::wire::FixedStr,
    pub title: String,
    pub original_title: String,
    pub year: u16,
    pub overview: String,
    pub poster_url: String,
    pub backdrop_url: String,
    pub community_rating: f32,
    pub personal_rating: Option<u8>,
    pub in_my_list: bool,
    pub favorite: bool,
    pub played: bool,
    pub progress: f32,
    pub runtime_minutes: u16,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub genres: Vec<&'static str>,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub quality_badges: Vec<&'static str>,
}

const GENRES: [&str; 6] = [
    "Science-fiction",
    "Drame",
    "Aventure",
    "Animation",
    "Thriller",
    "Comédie",
];
const BADGES: [&str; 3] = ["4K", "VISION", "ATMOS"];

/// `count` cartes, déterministes (la même liste à chaque appel).
pub fn probe_cards(count: u32) -> Vec<ProbeCard> {
    (0..count).map(probe_card).collect()
}

fn probe_card(index: u32) -> ProbeCard {
    let id = format!("{:032x}", u128::from(index) * 0x9e37_79b9_7f4a_7c15 + 1);
    ProbeCard {
        kind: if index.is_multiple_of(3) { "series" } else { "movie" },
        title: format!("Titre d'essai numéro {index}"),
        original_title: format!("Probe title number {index}"),
        year: 1990 + (index % 36) as u16,
        overview: format!(
            "Résumé de la carte {index} : une phrase entière, de la longueur d'un vrai synopsis court, \
             pour que la liste pèse ce que pèse une rangée de l'accueil."
        ),
        poster_url: format!("/Items/{id}/Images/Primary?maxHeight=500&quality=90&tag=p{index:08x}"),
        backdrop_url: format!("/Items/{id}/Images/Backdrop/0?maxWidth=1280&quality=80&tag=b{index:08x}"),
        community_rating: 5.0 + (index % 50) as f32 / 10.0,
        personal_rating: index.is_multiple_of(4).then_some((index % 10) as u8 + 1),
        in_my_list: index.is_multiple_of(5),
        favorite: index.is_multiple_of(7),
        played: index.is_multiple_of(2),
        progress: (index % 100) as f32 / 100.0,
        runtime_minutes: 80 + (index % 90) as u16,
        genres: vec![GENRES[index as usize % 6], GENRES[(index as usize + 2) % 6]],
        quality_badges: BADGES[..(index as usize % 4).min(3)].to_vec(),
        id,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_of_two_hundred_cards_weighs_like_a_real_one() {
        let cards = probe_cards(200);
        assert_eq!(cards.len(), 200);
        let json = serde_json::to_string(&cards).unwrap();
        // Une rangée réelle de 200 cartes pèse de l'ordre de 100 à 200 Ko.
        assert!((90_000..260_000).contains(&json.len()), "{} octets", json.len());
    }
}
