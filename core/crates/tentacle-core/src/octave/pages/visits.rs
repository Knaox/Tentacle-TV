//! Les pages consultées d'Octave (`recentVisits.ts`, `@tentacle-tv/shared/octave`) : les albums et les
//! artistes ouverts, gardés SUR L'APPAREIL (`tentacle_octave_recent_visits`), par identité (serveur et
//! compte), douze au plus, quatre identités au plus. La recherche les montre avant la frappe.

use serde_json::{Map, Value, json};

/// Clé de stockage de l'appareil : ne jamais la renommer.
pub const RECENT_VISITS_KEY: &str = "tentacle_octave_recent_visits";
pub const VISITS_MAX: usize = 12;
const MAX_OWNERS: usize = 4;

fn read_all(stored: Option<&str>) -> Map<String, Value> {
    stored
        .and_then(|text| serde_json::from_str::<Value>(text).ok())
        .and_then(|value| value.as_object().cloned())
        .unwrap_or_default()
}

fn is_visit(value: &Value) -> bool {
    matches!(value.get("kind").and_then(Value::as_str), Some("album" | "artist"))
        && value.pointer("/item/key").is_some_and(Value::is_string)
        && value.get("at").is_some_and(Value::is_number)
}

/// Les pages consultées de cette identité, la plus récente d'abord.
pub fn recent_visits(stored: Option<&str>, owner: &str) -> Vec<Value> {
    if owner.is_empty() {
        return Vec::new();
    }
    read_all(stored)
        .get(owner)
        .and_then(|entry| entry.get("visits"))
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter(|visit| is_visit(visit))
                .take(VISITS_MAX)
                .cloned()
                .collect()
        })
        .unwrap_or_default()
}

/// Ce que l'on garde d'une page : jamais ses titres ni ses albums (`visitOf`).
fn visit_of(kind: &str, item: &Value, at: f64) -> Value {
    let mut item = item.as_object().cloned().unwrap_or_default();
    for heavy in ["tracks", "topTracks", "albums"] {
        item.remove(heavy);
    }
    json!({ "kind": kind, "item": Value::Object(item), "at": at })
}

/// Le stockage après l'ouverture de cette page : elle passe en tête, la même (clé ou élément Jellyfin) n'est
/// gardée qu'une fois ; les identités les moins récentes partent au-delà de quatre.
pub fn record_visit(stored: Option<&str>, owner: &str, kind: &str, item: &Value, at: f64) -> Option<String> {
    if owner.is_empty() || !matches!(kind, "album" | "artist") {
        return None;
    }
    let visit = visit_of(kind, item, at);
    let key = visit.pointer("/item/key").cloned();
    let jellyfin = visit.pointer("/item/jellyfinId").filter(|id| id.is_string()).cloned();
    let same = |other: &Value| {
        other.pointer("/item/key").cloned() == key
            || (jellyfin.is_some() && other.pointer("/item/jellyfinId").cloned() == jellyfin)
    };
    let mut visits = vec![visit.clone()];
    visits.extend(recent_visits(stored, owner).into_iter().filter(|other| !same(other)));
    visits.truncate(VISITS_MAX);
    let mut all = read_all(stored);
    all.insert(owner.to_owned(), json!({ "visits": visits, "at": at }));
    let mut owners: Vec<(String, Value)> = all.into_iter().collect();
    owners.sort_by(|(_, a), (_, b)| {
        let at = |entry: &Value| entry.get("at").and_then(Value::as_f64).unwrap_or(0.0);
        at(b).total_cmp(&at(a))
    });
    owners.truncate(MAX_OWNERS);
    serde_json::to_string(&Value::Object(owners.into_iter().collect())).ok()
}

/// Au plus autant d'albums et d'artistes par étagère (`RECENT_SHELF_MAX`).
pub const RECENT_SHELF_MAX: usize = 12;

/// `mergeDistinct` : `first` puis `then`, chacun une fois (même clé, ou même élément Jellyfin), `max` au plus.
fn merge_distinct(first: &[Value], then: &[Value], max: usize) -> Vec<Value> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for item in first.iter().chain(then) {
        let Some(key) = item.get("key").and_then(Value::as_str) else {
            continue;
        };
        let jellyfin = item
            .get("jellyfinId")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
            .map(|id| format!("jf:{id}"));
        if seen.contains(key) || jellyfin.as_ref().is_some_and(|id| seen.contains(id)) {
            continue;
        }
        seen.insert(key.to_owned());
        seen.extend(jellyfin);
        out.push(item.clone());
        if out.len() >= max {
            break;
        }
    }
    out
}

/// Les étagères de la recherche vide (`buildRecentShelves`) : les pages consultées d'abord, puis les récents
/// de l'accueil d'Octave (`forYou` › `recentAlbums`, `recentArtists`) — un compte sans visite sur cet appareil
/// voit quand même ce qu'il écoute.
pub fn recent_shelves(visits: &[Value], from_home: Option<&Value>) -> (Vec<Value>, Vec<Value>) {
    let of = |kind: &str| -> Vec<Value> {
        visits
            .iter()
            .filter(|visit| visit.get("kind").and_then(Value::as_str) == Some(kind))
            .filter_map(|visit| visit.get("item").cloned())
            .collect()
    };
    let home = |field: &str| -> Vec<Value> {
        from_home
            .and_then(|home| home.get(field))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    (
        merge_distinct(&of("album"), &home("recentAlbums"), RECENT_SHELF_MAX),
        merge_distinct(&of("artist"), &home("recentArtists"), RECENT_SHELF_MAX),
    )
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn la_page_ouverte_passe_en_tete_une_seule_fois_sans_ses_titres() {
        let album = json!({ "key": "jf:a", "jellyfinId": "a", "title": "Alpha", "tracks": [1, 2] });
        let other = json!({ "key": "jf:b", "jellyfinId": "b", "title": "Bêta" });
        let one = record_visit(None, "srv|u", "album", &album, 1.0).unwrap();
        let two = record_visit(Some(&one), "srv|u", "album", &other, 2.0).unwrap();
        let three = record_visit(Some(&two), "srv|u", "album", &album, 3.0).unwrap();
        let visits = recent_visits(Some(&three), "srv|u");
        assert_eq!(visits.len(), 2);
        assert_eq!(visits[0].pointer("/item/key"), Some(&json!("jf:a")));
        assert!(visits[0].pointer("/item/tracks").is_none());
        assert!(recent_visits(Some(&three), "autre|v").is_empty());
    }

    #[test]
    fn quatre_identites_au_plus() {
        let item = json!({ "key": "jf:a" });
        let mut stored: Option<String> = None;
        for (index, owner) in ["a", "b", "c", "d", "e"].iter().enumerate() {
            stored = record_visit(stored.as_deref(), owner, "artist", &item, index as f64);
        }
        assert!(recent_visits(stored.as_deref(), "a").is_empty());
        assert_eq!(recent_visits(stored.as_deref(), "e").len(), 1);
    }

    #[test]
    fn les_etageres_prennent_les_visites_puis_les_recents_de_l_accueil() {
        let alpha = json!({ "key": "jf:a", "jellyfinId": "a" });
        let stored = record_visit(None, "srv|u", "album", &alpha, 1.0).unwrap();
        let visits = recent_visits(Some(&stored), "srv|u");
        let home = json!({
            "recentAlbums": [{ "key": "lib:a", "jellyfinId": "a" }, { "key": "jf:b", "jellyfinId": "b" }],
            "recentArtists": [{ "key": "jf:x", "jellyfinId": "x" }],
        });
        let (albums, artists) = recent_shelves(&visits, Some(&home));
        let keys: Vec<_> = albums.iter().filter_map(|album| album["key"].as_str()).collect();
        assert_eq!(
            keys,
            ["jf:a", "jf:b"],
            "le même album Jellyfin n'est montré qu'une fois"
        );
        assert_eq!(artists.len(), 1);
        assert_eq!(recent_shelves(&[], None), (Vec::new(), Vec::new()));
    }
}
