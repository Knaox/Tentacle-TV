//! La FORME des réponses de recherche du mode direct — celle du moteur du
//! serveur (`SearchResponse`, shared `search/searchTypes.ts`), en plus pauvre :
//! l'ordre de Jellyfin fait le score, pas de correction d'orthographe.
//! Portage de `packages/api-client/src/search/directSearch.ts` (`searchItemOf`,
//! `directSearchResponse`), PUR : testé sans réseau.

use serde_json::{Map, Value, json};

/// Les champs de l'index (`SearchMediaItem`) qu'un titre de Jellyfin garde.
const SEARCH_ITEM_FIELDS: &[&str] = &[
    "Id",
    "Name",
    "Type",
    "OriginalTitle",
    "ProductionYear",
    "EndDate",
    "CommunityRating",
    "OfficialRating",
    "RunTimeTicks",
    "Status",
    "ChildCount",
    "PrimaryImageAspectRatio",
    "Genres",
    "ImageTags",
    "BackdropImageTags",
    "ProviderIds",
    "SeriesName",
    "SeriesId",
    "SeriesPrimaryImageTag",
    "ParentBackdropImageTags",
    "IndexNumber",
    "ParentIndexNumber",
    "UserData",
];

/// Un titre de Jellyfin réduit à la forme de l'index ; autre chose qu'un film,
/// une série, une collection ou un épisode : rien.
pub fn search_item_of(item: &Value) -> Option<Value> {
    let kind = item.get("Type").and_then(Value::as_str)?;
    if !matches!(kind, "Movie" | "Series" | "BoxSet" | "Episode") {
        return None;
    }
    let mut out = Map::new();
    for field in SEARCH_ITEM_FIELDS {
        if let Some(value) = item.get(*field).filter(|value| !value.is_null()) {
            out.insert((*field).to_owned(), value.clone());
        }
    }
    Some(Value::Object(out))
}

/// Les titres trouvés, en résultats : l'ordre de Jellyfin fait le score.
pub fn hits_of(items: &[Value]) -> Vec<Value> {
    let mut hits = Vec::new();
    for raw in items {
        if let Some(item) = search_item_of(raw) {
            let score = items.len() - hits.len();
            hits.push(json!({ "item": item, "match": { "field": "title" }, "score": score }));
        }
    }
    hits
}

fn hit_type(hit: &Value) -> &str {
    hit.pointer("/item/Type").and_then(Value::as_str).unwrap_or("")
}

/// Une personne trouvée par son nom (`SearchPersonHit`).
pub fn person_hit(person: &Value, count: f64, score: f64) -> Option<Value> {
    let id = person.get("Id").and_then(Value::as_str)?;
    let name = person.get("Name").and_then(Value::as_str)?;
    let image = person.pointer("/ImageTags/Primary").and_then(Value::as_str);
    Some(json!({ "id": id, "name": name, "imageTag": image, "roles": [], "count": count, "score": score }))
}

/// Un genre ou un studio (`SearchFacetHit`) : son nom et ses films et séries.
pub fn facet_hit(facet: &Value) -> Option<Value> {
    let name = facet.get("Name").and_then(Value::as_str)?;
    let count = ["MovieCount", "SeriesCount"]
        .iter()
        .filter_map(|field| facet.get(*field).and_then(Value::as_f64))
        .sum::<f64>();
    Some(json!({ "name": name, "count": count }))
}

/// Ce que le mode direct trouve à côté des titres.
#[derive(Default)]
pub struct Facets {
    pub people: Vec<Value>,
    pub genres: Vec<Value>,
    pub studios: Vec<Value>,
}

/// La réponse d'une recherche de titres, rangée comme celle du serveur.
pub fn direct_search_response(query: &str, items: &[Value], facets: Facets, limit: usize, took_ms: f64) -> Value {
    let hits = hits_of(items);
    let of = |kind: &str| -> Vec<Value> { hits.iter().filter(|hit| hit_type(hit) == kind).cloned().collect() };
    let (movies, series, collections) = (of("Movie"), of("Series"), of("BoxSet"));
    // Le meilleur résultat : le premier que Jellyfin rend, hors collections ;
    // sans titre, la personne dont le nom répond.
    let first = hits.iter().find(|hit| hit_type(hit) != "BoxSet").or(hits.first());
    let top = match (first, facets.people.first()) {
        (Some(hit), _) => json!({ "kind": "item", "hit": hit }),
        (None, Some(person)) => json!({ "kind": "person", "hit": person }),
        (None, None) => Value::Null,
    };
    // Comme le serveur (`respond`, `searchService.ts`) : les listes ne RÉPÈTENT pas le meilleur
    // résultat — le client le remet en tête de son groupe (`withTop`) —, les totaux le comptent.
    let top_item = top.pointer("/hit/item/Id").and_then(Value::as_str);
    let top_person = (top["kind"] == "person").then(|| top.pointer("/hit/id")).flatten();
    let bounded = |rows: &[Value]| -> Vec<Value> {
        rows.iter()
            .filter(|row| {
                let id = row
                    .pointer("/item/Id")
                    .or_else(|| row.get("id"))
                    .and_then(Value::as_str);
                id.is_none() || (id != top_item && id != top_person.and_then(Value::as_str))
            })
            .take(limit)
            .cloned()
            .collect()
    };
    json!({
        "query": query,
        "ready": true,
        "tookMs": took_ms,
        "correction": null,
        "partial": false,
        "top": top,
        "movies": bounded(&movies),
        "series": bounded(&series),
        "collections": bounded(&collections),
        "people": bounded(&facets.people),
        "genres": bounded(&facets.genres),
        "studios": bounded(&facets.studios),
        "totals": {
            "movies": movies.len(),
            "series": series.len(),
            "collections": collections.len(),
            "people": facets.people.len(),
        },
    })
}

/// Barre vide : les genres de la bibliothèque, les plus fournis d'abord.
pub fn direct_discover(genres: &[Value]) -> Value {
    let mut hits: Vec<Value> = genres.iter().filter_map(facet_hit).collect();
    hits.retain(|hit| hit["count"].as_f64().unwrap_or(0.0) > 0.0);
    hits.sort_by(|a, b| {
        let count = |hit: &Value| hit["count"].as_f64().unwrap_or(0.0);
        count(b).total_cmp(&count(a))
    });
    hits.truncate(12);
    json!({ "ready": true, "genres": hits })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, kind: &str) -> Value {
        json!({ "Id": id, "Name": id, "Type": kind, "Path": "/secret", "UserData": { "Played": false } })
    }

    #[test]
    fn titles_are_grouped_scored_in_jellyfin_order_and_reduced_to_the_index_form() {
        let items = [
            item("c", "BoxSet"),
            item("m1", "Movie"),
            item("s1", "Series"),
            item("p", "Person"),
            item("m2", "Movie"),
        ];
        let page = direct_search_response("x", &items, Facets::default(), 1, 3.0);
        assert_eq!(page["top"]["hit"]["item"]["Id"], "m1", "le premier hors collection");
        assert_eq!(page["movies"].as_array().unwrap().len(), 1, "borné à `limit`");
        assert_eq!(page["totals"]["movies"], 2);
        assert_eq!(page["collections"][0]["score"], 5, "l'ordre de Jellyfin fait le score");
        assert!(
            page["movies"][0]["item"].get("Path").is_none(),
            "seuls les champs de l'index"
        );
        assert_eq!(page["movies"][0]["match"]["field"], "title");
    }

    #[test]
    fn the_top_title_is_never_repeated_in_its_group_but_counts_in_the_totals() {
        // Le client le remet en tête de son groupe (`withTop`) : répété ici, il paraissait DEUX fois.
        let items = [item("m1", "Movie"), item("m2", "Movie"), item("s1", "Series")];
        let page = direct_search_response("x", &items, Facets::default(), 6, 0.0);
        assert_eq!(page["top"]["hit"]["item"]["Id"], "m1");
        let movies: Vec<&str> = page["movies"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|hit| hit["item"]["Id"].as_str())
            .collect();
        assert_eq!(movies, ["m2"]);
        assert_eq!(page["series"][0]["item"]["Id"], "s1");
        assert_eq!(page["totals"]["movies"], 2, "les totaux comptent le meilleur résultat");
        let single = direct_search_response("x", &[item("m1", "Movie")], Facets::default(), 6, 0.0);
        assert!(single["movies"].as_array().unwrap().is_empty());
        assert_eq!(single["totals"]["movies"], 1);
    }

    #[test]
    fn without_titles_a_person_tops_and_facets_count_movies_and_series() {
        let person = person_hit(
            &json!({ "Id": "p1", "Name": "Tom", "ImageTags": { "Primary": "t" } }),
            0.0,
            1.0,
        );
        let facets = Facets {
            people: vec![person.unwrap()],
            ..Facets::default()
        };
        let page = direct_search_response("tom", &[], facets, 6, 0.0);
        assert_eq!(page["top"]["kind"], "person");
        assert_eq!(page["top"]["hit"]["imageTag"], "t");
        assert!(
            page["people"].as_array().unwrap().is_empty(),
            "la personne en tête n'est pas répétée"
        );
        assert_eq!(page["totals"]["people"], 1);
        let genre = facet_hit(&json!({ "Name": "Drame", "MovieCount": 3, "SeriesCount": 2 })).unwrap();
        assert_eq!(genre, json!({ "name": "Drame", "count": 5.0 }));
        let discover = direct_discover(&[
            json!({ "Name": "A", "MovieCount": 1 }),
            json!({ "Name": "B", "MovieCount": 4 }),
            json!({ "Name": "Vide" }),
        ]);
        assert_eq!(discover["genres"][0]["name"], "B");
        assert_eq!(discover["genres"].as_array().unwrap().len(), 2);
    }
}
