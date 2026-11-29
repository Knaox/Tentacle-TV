//! La composition de la page en direct, sur des entrées écrites à la main :
//! ce que les réponses enregistrées ne montrent pas (un titre vu qui n'est pas
//! une graine, un mélange plein, un titre sans identité TMDB).

use serde_json::{Value, json};

use super::reco_compose::compose_page;
use super::reco_direct::{DirectInputs, PersonTitles};
use super::reco_page::{ROW_BEST_OF_LIBRARY, ROW_FOR_YOU, RecoPage, RecoState};
use crate::jellyfin::models::MediaItem;

fn title(id: &str, name: &str, tmdb: u32, played: bool, rating: f64) -> MediaItem {
    let raw = json!({ "Id": id, "Name": name, "Type": "Movie", "ProductionYear": 2001, "CommunityRating": rating,
        "ProviderIds": { "Tmdb": tmdb.to_string() }, "UserData": { "Played": played, "IsFavorite": false } });
    serde_json::from_value(raw).unwrap_or_else(|error| panic!("titre de test illisible : {error}"))
}

fn many(prefix: &str, name: &str, first_tmdb: u32, count: u32) -> Vec<MediaItem> {
    (0..count)
        .map(|n| {
            title(
                &format!("{prefix}{n}"),
                &format!("{name} {n:02}"),
                first_tmdb + n,
                false,
                6.0,
            )
        })
        .collect()
}

fn row_titles(page: &RecoPage, key: &str) -> Vec<String> {
    page.rows
        .iter()
        .filter(|row| row.key == key)
        .flat_map(|row| row.items.iter().map(|item| item.title.clone()))
        .collect()
}

fn row_keys(page: &RecoPage) -> Vec<&str> {
    page.rows.iter().map(|row| row.key.as_str()).collect()
}

#[test]
fn a_watched_title_that_is_not_a_seed_never_comes_back() {
    // « Vieux film » est VU mais n'est pas une graine (au-delà de ce que le compte a listé) :
    // Jellyfin le rend parmi les proches et parmi les mieux notés — il ne se recommande pas.
    let seen = title("s", "Vieux film", 99, true, 9.9);
    let mut similar = vec![seen.clone()];
    similar.extend(many("n", "Proche", 10, 4));
    let mut best = vec![seen];
    best.extend((0..3).map(|n| {
        title(
            &format!("b{n}"),
            &format!("Salué {n}"),
            50 + n,
            false,
            9.0 - f64::from(n),
        )
    }));
    let inputs = DirectInputs {
        loved: vec![title("a", "Aimé", 1, true, 8.0)],
        watched: Vec::new(),
        similar: vec![("a".to_owned(), similar)],
        best,
        dismissed: Vec::new(),
        people: Vec::new(),
    };
    let page = compose_page(&inputs, "2026-11-12T00:00:00.000Z".to_owned());
    assert_eq!(
        row_titles(&page, ROW_FOR_YOU),
        ["Proche 00", "Proche 01", "Proche 02", "Proche 03"]
    );
    assert_eq!(
        row_titles(&page, ROW_BEST_OF_LIBRARY),
        ["Salué 0", "Salué 1", "Salué 2"]
    );
    assert_eq!(page.state, RecoState::Ready);
}

#[test]
fn a_loved_title_gets_its_own_row_once_the_blend_is_full_and_a_watched_one_never_does() {
    // Deux titres aimés et un seulement vu, seize proches chacun : vingt dans le mélange, le reste
    // dans « Parce que vous avez aimé … » — jamais pour le titre seulement vu (le mot est « aimé »).
    let mut near = many("n", "Proche", 100, 15);
    near.push(title("vu", "Déjà vu", 199, true, 6.0));
    let inputs = DirectInputs {
        loved: vec![
            title("a", "Aimé", 1, false, 8.0),
            title("b", "Autre aimé", 2, false, 8.0),
        ],
        watched: vec![title("c", "Seulement vu", 3, true, 8.0)],
        similar: vec![
            ("a".to_owned(), near),
            ("b".to_owned(), many("f", "Voisin", 200, 16)),
            ("c".to_owned(), many("w", "Cousin", 300, 16)),
        ],
        best: Vec::new(),
        dismissed: Vec::new(),
        people: Vec::new(),
    };
    let page = compose_page(&inputs, String::new());
    // Le mélange prend les vingt meilleurs ; ce qui reste des proches du titre seulement vu n'a pas de rangée.
    assert_eq!(
        row_keys(&page),
        ["forYou", "becauseYouLiked:movie:1", "becauseYouLiked:movie:2"]
    );
    assert_eq!(page.rows[0].items.len(), 20);
    assert_eq!(page.rows[1].seed_title.as_deref(), Some("Aimé"));
    let all: Vec<&str> = page
        .rows
        .iter()
        .flat_map(|row| row.items.iter().map(|item| item.title.as_str()))
        .collect();
    assert!(!all.contains(&"Déjà vu"), "{all:?}");
    // Chaque titre une seule fois sur la page.
    let mut once = all.clone();
    once.sort_unstable();
    once.dedup();
    assert_eq!(once.len(), all.len());
    let json: Value = serde_json::to_value(&page).unwrap_or_default();
    assert_eq!(json["rows"][1]["seedTitle"], "Aimé");
    let why = json!({ "kind": "similarTo", "titles": [{ "key": "movie:1", "title": "Aimé" }], "signal": "loved" });
    assert_eq!(json["rows"][1]["items"][0]["why"][0], why);
    assert!(json["rows"][0].get("seedTitle").is_none());
}

#[test]
fn a_title_without_a_tmdb_identity_is_neither_a_seed_nor_a_recommendation() {
    let raw = json!({ "Id": "x", "Name": "Sans identité", "Type": "Movie", "UserData": { "Played": false } });
    let nameless: MediaItem = serde_json::from_value(raw).unwrap_or_else(|error| panic!("{error}"));
    let inputs = DirectInputs {
        loved: vec![nameless.clone()],
        watched: Vec::new(),
        // Même si Jellyfin rendait ses proches, rien n'en partirait : il ne peut pas être cité.
        similar: vec![("x".to_owned(), many("n", "Proche", 10, 5))],
        best: vec![nameless],
        dismissed: Vec::new(),
        people: Vec::new(),
    };
    let page = compose_page(&inputs, String::new());
    assert!(page.rows.is_empty(), "{:?}", row_keys(&page));
    // Il compte dans le goût (le compte l'a aimé), mais rien ne peut en partir.
    assert_eq!(page.signal_count, 1);
    assert_eq!(page.state, RecoState::Ready);
    assert!(!page.personalized);
}

#[test]
fn a_liked_person_gets_a_row_of_the_titles_she_plays_in() {
    // Une personne aimée : ses titres jamais vus, les mieux notés d'abord tels que Jellyfin les rend.
    let mut with_her = many("p", "Avec elle", 300, 4);
    with_her.push(title("vu", "Déjà vu", 399, true, 9.0));
    let inputs = DirectInputs {
        people: vec![
            PersonTitles {
                key: 320_255_973_501_901.0,
                name: "Bryan Cranston".to_owned(),
                titles: with_her,
            },
            // Trop peu de titres : pas de rangée.
            PersonTitles {
                key: 7.0,
                name: "Peu".to_owned(),
                titles: many("q", "Rare", 500, 2),
            },
        ],
        ..DirectInputs::default()
    };
    let page = compose_page(&inputs, String::new());
    assert_eq!(row_keys(&page), ["withActor:320255973501901"]);
    assert_eq!(page.rows[0].seed_title.as_deref(), Some("Bryan Cranston"));
    assert_eq!(row_titles(&page, "withActor:320255973501901").len(), 4);
    // Un compte sans goût garde sa page froide : une rangée d'acteur n'est pas un signal.
    assert_eq!(page.state, RecoState::Cold);
}

#[test]
fn a_title_ranked_by_taste_says_its_match_and_the_others_do_not() {
    let inputs = DirectInputs {
        loved: vec![title("a", "Aimé", 1, true, 8.0)],
        similar: vec![("a".to_owned(), many("n", "Proche", 10, 4))],
        best: (0..3)
            .map(|n| title(&format!("b{n}"), &format!("Salué {n}"), 50 + n, false, 9.0))
            .collect(),
        ..DirectInputs::default()
    };
    let page = compose_page(&inputs, String::new());
    let for_you = page.rows.iter().find(|row| row.key == ROW_FOR_YOU).expect("le mélange");
    let matches: Vec<f64> = for_you.items.iter().filter_map(|item| item.r#match).collect();
    assert_eq!(matches.len(), for_you.items.len());
    // Un seul signal : un profil maigre plafonne à 72 %, la queue du classement à 50 %.
    assert_eq!(matches.first(), Some(&72.0));
    assert_eq!(matches.last(), Some(&50.0));
    assert!(matches.windows(2).all(|pair| pair[0] >= pair[1]));
    // Un titre seulement salué par le public n'annonce aucune correspondance.
    let best = page
        .rows
        .iter()
        .find(|row| row.key == ROW_BEST_OF_LIBRARY)
        .expect("les mieux notés");
    assert!(best.items.iter().all(|item| item.r#match.is_none()));
    assert_eq!(page.featured.and_then(|featured| featured.item.r#match), Some(72.0));
}
