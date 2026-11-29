//! La recherche TOLÉRANTE aux fautes en connexion directe (F-26) : la règle
//! pure sur les cas de Damien (« americain » → « American Pie »), puis PAR LA
//! PORTE face à un Jellyfin qui ne trouve qu'à la lettre, et sa mesure sur une
//! grande bibliothèque.

use serde_json::{Value, json};

use super::fuzzy::{IndexedTitle, distances, folded_words, fuzziness, tolerant_ids, worth_tolerance};
use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost, json_response, path_and_query};

const LIBRARY: &[(&str, &str, Option<&str>)] = &[
    ("a1", "American Pie", None),
    ("a2", "American Beauty", None),
    ("a3", "The Americans", None),
    ("a4", "Le Fabuleux Destin d'Amélie Poulain", None),
    ("s1", "Sherlock Junior", Some("Sherlock Jr.")),
    ("m1", "Le Mécano de la Générale", Some("The General")),
    ("p1", "Spider-Man", None),
    ("u1", "Up", None),
    ("u2", "Us", None),
    ("d1", "Die Hard", Some("Piège de cristal")),
];

fn library() -> Vec<IndexedTitle> {
    LIBRARY
        .iter()
        .map(|(id, name, original)| IndexedTitle::new(id, name, *original))
        .collect()
}

fn found(query: &str) -> Vec<String> {
    tolerant_ids(&library(), query, &[], 10)
}

#[test]
fn a_term_tolerates_no_typo_up_to_three_letters_one_up_to_six_two_beyond() {
    // La règle du serveur (`fuzziness.ts`).
    let tolerated: Vec<usize> = (0..=9).map(fuzziness).collect();
    assert_eq!(tolerated, [0, 0, 0, 0, 1, 1, 1, 2, 2, 2]);
    assert!(!worth_tolerance("up") && worth_tolerance("pies") && worth_tolerance("up us"));
}

#[test]
fn a_swap_of_two_letters_costs_one_and_the_bound_cuts_short() {
    let word = |text: &str| -> Vec<char> { text.chars().collect() };
    let whole = |a: &str, b: &str, max: usize| distances(&word(a), &word(b), max).0;
    assert_eq!(whole("americain", "american", 2), Some(1));
    assert_eq!(whole("amercian", "american", 2), Some(1));
    assert_eq!(whole("sherlok", "sherlock", 2), Some(1));
    assert_eq!(whole("abc", "abc", 0), Some(0));
    assert_eq!(whole("chat", "chien", 2), None);
    assert_eq!(whole("abcd", "a", 2), None);
    // Face au DÉBUT d'un mot (un mot pas fini de taper) : « shrelo » commence « sherlock » à une inversion près.
    assert_eq!(distances(&word("shrelo"), &word("sherlock"), 1), (None, Some(1)));
    assert_eq!(distances(&word("americai"), &word("americans"), 2), (Some(2), Some(1)));
    // Un terme vide, ou trop long pour être mesuré : rien.
    assert_eq!(distances(&word(""), &word("ab"), 2), (None, None));
    assert_eq!(
        distances(&word(&"a".repeat(41)), &word(&"a".repeat(41)), 2),
        (None, None)
    );
}

#[test]
fn the_cases_of_damien_find_their_title_the_least_wrong_first() {
    // « americain » : une faute face à « american » (deux titres, le plus court d'abord), deux
    // face à « americans ».
    assert_eq!(found("americain"), ["a1", "a2", "a3"]);
    assert_eq!(found("americain pie"), ["a1"]);
    assert_eq!(found("amercian beauty"), ["a2"]);
    assert_eq!(found("sherlok"), ["s1"]);
    assert_eq!(found("shrelock junoir"), ["s1"]);
    // Sans accent, dans le désordre, par son titre original, soudé.
    assert_eq!(found("generale mecano"), ["m1"]);
    assert_eq!(found("the genral"), ["m1"]);
    assert_eq!(found("spiderman"), ["p1"]);
    assert_eq!(found("amelie poulin"), ["a4"]);
    // Un mot pas fini de taper, avec sa faute.
    assert_eq!(found("americai"), ["a1", "a2", "a3"]);
    assert_eq!(found("shrelo"), ["s1"]);
}

#[test]
fn short_words_stay_exact_and_nothing_unrelated_comes_in() {
    // « up » ne devient pas « us », « pie » ne devient pas « die ».
    assert_eq!(found("up"), ["u1"]);
    assert_eq!(found("pie"), ["a1", "d1"]);
    assert_eq!(found("zzzzzz"), Vec::<String>::new());
    assert_eq!(found("american history"), Vec::<String>::new());
    assert_eq!(found(""), Vec::<String>::new());
    // Ce que Jellyfin a déjà trouvé n'est pas rendu deux fois ; la borne est tenue.
    assert_eq!(tolerant_ids(&library(), "americain", &["a1"], 10), ["a2", "a3"]);
    assert_eq!(tolerant_ids(&library(), "americain", &[], 1), ["a1"]);
    assert_eq!(folded_words("L'Été — Spider-Man !").len(), 4);
}

/// Un Jellyfin qui ne cherche qu'à la lettre : « americain » ne lui dit rien.
fn host() -> TestHost {
    let host = TestHost::with_direct_session();
    host.http.handle(|request| {
        let path = path_and_query(&request.url);
        let row = |id: &str, name: &str| json!({ "Id": id, "Name": name, "Type": "Movie" });
        let items = |rows: Vec<Value>| Some(Ok(json_response(200, &json!({ "Items": rows }).to_string())));
        if !path.starts_with(&format!("/Users/{TEST_USER_ID}/Items?")) {
            // Personnes, genres, studios : rien.
            return (request.method == HttpMethod::Get).then(|| Ok(json_response(200, r#"{"Items":[]}"#)));
        }
        if path.contains("searchTerm=") {
            return items(Vec::new());
        }
        if path.contains("Ids=") {
            // Jellyfin rend les lignes dans SON ordre.
            return items(vec![row("a2", "American Beauty"), row("a1", "American Pie")]);
        }
        items(LIBRARY.iter().map(|(id, name, _)| row(id, name)).collect())
    });
    host
}

fn search(host: &TestHost, query: &str) -> Value {
    host.ask(json!({ "domain": "library", "type": "searchQuery", "query": query, "limit": 2 }))
}

fn index_reads(host: &TestHost) -> usize {
    let listed = |url: &String| url.contains("Fields=OriginalTitle") && !url.contains("searchTerm=");
    host.http.urls().iter().filter(|url| listed(url)).count()
}

#[test]
fn without_a_server_a_typo_still_finds_the_title_and_the_library_is_read_once() {
    let host = host();
    let reply = search(&host, "americain");
    assert_eq!(reply["status"], "ok", "{reply}");
    // Le meilleur résultat en tête de son groupe, comme l'écran le remet (`withTop`).
    let top = reply["data"]["top"]["hit"]["item"]["Name"].as_str();
    let names: Vec<&str> = top
        .into_iter()
        .chain(
            reply["data"]["movies"]
                .as_array()
                .expect("des films")
                .iter()
                .filter_map(|hit| hit["item"]["Name"].as_str()),
        )
        .collect();
    // Les moins fautifs, le nom le plus court d'abord — pas l'ordre de Jellyfin.
    assert_eq!(names, ["American Pie", "American Beauty"]);
    assert_eq!(index_reads(&host), 1);
    // La frappe suivante relit la mémoire, pas la bibliothèque ; dix minutes plus tard, elle se relit en fond.
    assert_eq!(search(&host, "americain p")["status"], "ok");
    assert_eq!(index_reads(&host), 1);
    host.advance(601_000);
    search(&host, "americain");
    host.settle();
    assert_eq!(index_reads(&host), 2);
    // Rien ne sort de Jellyfin.
    assert!(
        host.http
            .urls()
            .iter()
            .all(|url| url.starts_with("https://jellyfin.test/"))
    );
}

/// La MESURE sur une grande bibliothèque (trente mille titres) : `cargo test -p tentacle-core
/// --lib fuzzy_tests::measure -- --ignored --nocapture`.
#[test]
#[ignore = "mesure : à lancer à la main, au calme"]
fn measure_a_keystroke_on_thirty_thousand_titles() {
    let syllables = [
        "bru", "ma", "ne", "lo", "ti", "can", "der", "sul", "phi", "ro", "ve", "ka",
    ];
    let word = |seed: usize| -> String { (0..3).map(|n| syllables[(seed / 12_usize.pow(n)) % 12]).collect() };
    let index: Vec<IndexedTitle> = (0..30_000)
        .map(|n| {
            let name = format!("{} {} {}", word(n), word(n * 7 + 3), word(n * 13 + 5));
            IndexedTitle::new(&format!("{n:032x}"), &name, None)
        })
        .collect();
    for query in ["brumane", "brumnae loti", "candersulphi ro", "zzzzzzzz"] {
        let started = std::time::Instant::now();
        let hits = tolerant_ids(&index, query, &[], 20);
        println!(
            "« {query} » : {} titres en {:.1} ms",
            hits.len(),
            started.elapsed().as_secs_f64() * 1000.0
        );
    }
}
