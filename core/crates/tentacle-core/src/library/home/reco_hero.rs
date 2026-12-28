//! La bannière « Pour vous » de l'accueil (modes `reco`, `recoMovies`, `recoSeries`) —
//! `heroSelectionFromRows` et `selectHeroSlides` (`api-client/src/reco/recoHeroSlides.ts`),
//! `topRecoHeroItems` (`shared/src/hero/heroModes.ts`) : quels titres de la page des
//! recommandations du compte (celle de « Pour vous », filtre de plateformes compris) montent dans
//! la bannière. Module pur ; la page arrive telle que le contrat `RecoPage` la décrit.
//!
//! Écart assumé : seuls les titres de la BIBLIOTHÈQUE (`jellyfinItemId`) y montent. Un titre hors
//! bibliothèque ne se montre que par une extension de demande (contrat `titles`), pas encore portée (D-45) ; et
//! sans titre de la bibliothèque, la bannière retombe sur la reprise, comme la référence.
use serde_json::Value;

/// Diapositives au plus (`SLIDES_MAX`, `RECO_HERO_TOP_MAX`).
pub const RECO_HERO_MAX: usize = 5;

/// Le rang d'un titre dans le tirage d'une graine (`drawRank`) : FNV-1a de la graine et de la
/// CLÉ du titre, puis le mélange final de mulberry32 — jamais sa place dans la rangée. `seed` vaut
/// `Math.floor(seed * 2 ** 32)` de la référence. Les caractères comptent en unités UTF-16.
pub fn draw_rank(seed: u32, key: &str) -> f64 {
    let mut h = seed ^ 0x811c_9dc5;
    for unit in key.encode_utf16() {
        h = (h ^ u32::from(unit)).wrapping_mul(0x0100_0193);
    }
    let mut t = h.wrapping_add(0x6d2b_79f5);
    t = (t ^ (t >> 15)).wrapping_mul(t | 1);
    t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
    f64::from(t ^ (t >> 14)) / 4_294_967_296.0
}

fn row_items<'a>(page: &'a Value, key: &str) -> &'a [Value] {
    page["rows"]
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["key"] == key))
        .and_then(|row| row["items"].as_array())
        .map_or(&[], Vec::as_slice)
}

/// Le titre de la bibliothèque qu'un élément désigne ; `None` : hors bibliothèque.
fn library_id(item: &Value) -> Option<&str> {
    item["jellyfinItemId"].as_str().filter(|id| !id.is_empty())
}

/// Un titre « Pour vous » retenu : le titre de la bibliothèque, et la clé de la recommandation
/// (`movie:603`) — celle que « Ne plus me proposer » renvoie au moteur.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoPick {
    pub id: String,
    pub key: String,
}

/// Les titres de la bibliothèque à montrer, dans l'ordre de la bannière. `kind` : « all »
/// (un tirage au hasard parmi « Pour vous », la graine d'une visite), « movie » ou « tv » (les
/// mieux recommandés de ce genre, dans l'ordre servi, sans titres d'exploration ; les films
/// complétés par « Films pour vous »).
///
/// « Pour vous » se compose de tout ce qui existe : avec une extension de demande, il peut n'avoir AUCUN titre de la
/// bibliothèque, et la bannière retombait sur la reprise — le réglage semblait sans effet (Damien, 28/12). La rangée
/// « Dans votre bibliothèque » de la même page, au même goût, prend alors sa place.
pub fn reco_hero_picks(page: &Value, kind: &str, seed: u32) -> Vec<RecoPick> {
    let picks = picks_from(page, "forYou", kind, seed);
    if picks.is_empty() {
        return picks_from(page, "inLibrary", kind, seed);
    }
    picks
}

fn picks_from(page: &Value, row: &str, kind: &str, seed: u32) -> Vec<RecoPick> {
    if kind != "all" {
        let mut candidates: Vec<&Value> = row_items(page, row).iter().collect();
        if kind == "movie" {
            candidates.extend(row_items(page, "forYouMovies"));
        }
        let mut picked: Vec<RecoPick> = Vec::new();
        for item in candidates {
            if picked.len() >= RECO_HERO_MAX {
                break;
            }
            let exploring = item["exploration"].as_bool() == Some(true);
            if item["mediaType"] != kind || exploring {
                continue;
            }
            let key = item["key"].as_str().unwrap_or_default();
            if let Some(id) = library_id(item).filter(|id| !picked.iter().any(|seen| seen.id == *id)) {
                picked.push(RecoPick {
                    id: id.to_owned(),
                    key: key.to_owned(),
                });
            }
        }
        return picked;
    }
    let mut drawn: Vec<(f64, &str, &str)> = row_items(page, row)
        .iter()
        .filter_map(|item| {
            let key = item["key"].as_str()?;
            Some((draw_rank(seed, key), library_id(item)?, key))
        })
        .collect();
    drawn.sort_by(|a, b| a.0.total_cmp(&b.0));
    drawn
        .into_iter()
        .take(RECO_HERO_MAX)
        .map(|(_, id, key)| RecoPick {
            id: id.to_owned(),
            key: key.to_owned(),
        })
        .collect()
}

/// La graine d'une visite (`Math.random()` d'un montage) : l'horloge suffit, rien n'en dépend.
pub fn visit_seed() -> u32 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.subsec_nanos() ^ (elapsed.as_secs() as u32));
    nanos.wrapping_mul(0x9e37_79b9)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn le_tirage_est_celui_de_la_reference() {
        // Valeurs de `drawRank` relevées sous Node (graine 0,25 → 1073741824 ; 0,7 → 3006477107).
        assert_eq!(draw_rank(1_073_741_824, "movie:603"), 0.740368286613375);
        assert_eq!(draw_rank(1_073_741_824, "tv:1399"), 0.2515097758732736);
        assert_eq!(draw_rank(3_006_477_107, "movie:603"), 0.051705791149288416);
        assert_eq!(draw_rank(0, "é"), 0.4557567301671952);
    }

    fn item(key: &str, kind: &str, id: Option<&str>) -> Value {
        json!({ "key": key, "mediaType": kind, "jellyfinItemId": id, "backdropPath": null })
    }

    #[test]
    fn pour_vous_tire_parmi_les_titres_de_la_bibliotheque() {
        let page = json!({ "rows": [{ "key": "forYou", "items": [
            item("movie:603", "movie", Some("a")),
            item("tv:1399", "tv", Some("b")),
            item("movie:9", "movie", None),
        ]}]});
        // tv:1399 (0,25) avant movie:603 (0,74) ; le titre hors bibliothèque ne monte pas.
        let ids = |picks: Vec<RecoPick>| picks.into_iter().map(|pick| pick.id).collect::<Vec<_>>();
        assert_eq!(ids(reco_hero_picks(&page, "all", 1_073_741_824)), ["b", "a"]);
        assert_eq!(reco_hero_picks(&page, "all", 1_073_741_824)[0].key, "tv:1399");
    }

    #[test]
    fn sans_titre_a_soi_la_banniere_prend_ceux_de_la_bibliotheque() {
        let page = json!({ "rows": [
            { "key": "forYou", "items": [item("movie:9", "movie", None)] },
            { "key": "inLibrary", "items": [item("movie:603", "movie", Some("a")), item("tv:1399", "tv", Some("b"))] },
        ]});
        let ids = |kind| -> Vec<String> {
            reco_hero_picks(&page, kind, 7)
                .into_iter()
                .map(|pick| pick.id)
                .collect()
        };
        assert_eq!(ids("all").len(), 2);
        assert_eq!((ids("movie"), ids("tv")), (vec!["a".to_owned()], vec!["b".to_owned()]));
        // Un seul titre à soi suffit : la rangée de secours ne s'y mêle pas.
        let own = json!({ "rows": [
            { "key": "forYou", "items": [item("tv:1", "tv", Some("z"))] },
            { "key": "inLibrary", "items": [item("movie:603", "movie", Some("a"))] },
        ]});
        assert_eq!(reco_hero_picks(&own, "all", 7).len(), 1);
    }

    #[test]
    fn un_genre_prend_les_mieux_recommandes_dans_l_ordre_servi() {
        let mut exploring = item("movie:2", "movie", Some("x"));
        exploring["exploration"] = json!(true);
        let page = json!({ "rows": [
            { "key": "forYou", "items": [item("tv:1", "tv", Some("t")), exploring, item("movie:3", "movie", Some("m"))] },
            { "key": "forYouMovies", "items": [item("movie:3", "movie", Some("m")), item("movie:4", "movie", Some("n"))] },
        ]});
        let ids = |picks: Vec<RecoPick>| picks.into_iter().map(|pick| pick.id).collect::<Vec<_>>();
        assert_eq!(ids(reco_hero_picks(&page, "movie", 0)), ["m", "n"]);
        assert_eq!(ids(reco_hero_picks(&page, "tv", 0)), ["t"]);
    }

    #[test]
    fn une_page_vide_ne_donne_rien() {
        assert!(reco_hero_picks(&json!({}), "all", 7).is_empty());
        assert!(reco_hero_picks(&json!({ "rows": [] }), "movie", 7).is_empty());
    }
}
