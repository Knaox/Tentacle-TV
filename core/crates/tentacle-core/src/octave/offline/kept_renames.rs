//! Les identités qui CHANGENT — `music/keptRenames.ts` : une entrée importée que l'extension
//! rapproche d'une source change de clé (`ext:<extension>:imp:<clé>` → `ext:<extension>:<source>:<id>`) ;
//! l'extension le dit dans ses attentes (`formerIds`, contrat additif). Sans cela, la copie gardée
//! sous l'ancienne clé n'était plus reconnue, et la tenue à jour la gardait une seconde fois.

use serde_json::Value;

use crate::octave::track::TrackRef;

/// Les identités d'hier, chacune vers le titre d'AUJOURD'HUI (clé `ext:` → titre), dans l'ordre des
/// attentes. Une identité ambiguë (deux titres d'aujourd'hui) est écartée : on ne choisit pas.
pub fn renames_of(items: &[Value]) -> Vec<(String, TrackRef)> {
    let mut out: Vec<(String, TrackRef)> = Vec::new();
    let mut ambiguous: Vec<String> = Vec::new();
    for item in items {
        let track = &item["track"];
        let (Some(plugin), Some(formers)) = (track["external"]["pluginId"].as_str(), item["formerIds"].as_array())
        else {
            continue;
        };
        let Some(today) = track["key"].as_str() else { continue };
        for former in formers.iter().filter_map(Value::as_str) {
            if former.is_empty() || Some(former) == item["externalId"].as_str() {
                continue;
            }
            let key = format!("ext:{plugin}:{former}");
            if key == today || ambiguous.contains(&key) {
                continue;
            }
            match out.iter().position(|(known, _)| *known == key) {
                Some(at) if out[at].1.key() != today => {
                    out.remove(at);
                    ambiguous.push(key);
                }
                Some(_) => {}
                None => {
                    if let Ok(track) = serde_json::from_value::<TrackRef>(track.clone()) {
                        out.push((key, track));
                    }
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn pending(external: &str, formers: Value) -> Value {
        json!({ "operationId": "o", "externalId": external, "formerIds": formers,
            "track": { "key": format!("ext:sillon:{external}"), "title": "T",
                "external": { "pluginId": "sillon", "id": external } } })
    }

    #[test]
    fn une_identite_d_hier_mene_au_titre_d_aujourd_hui() {
        let items = [pending("ytm:t:abc", json!(["imp:1", "ytm:t:abc", ""]))];
        let renames = renames_of(&items);
        assert_eq!(renames.len(), 1);
        assert_eq!(renames[0].0, "ext:sillon:imp:1");
        assert_eq!(renames[0].1.key(), "ext:sillon:ytm:t:abc");
    }

    #[test]
    fn une_identite_ambigue_n_est_pas_rapprochee() {
        let items = [
            pending("ytm:t:abc", json!(["imp:1"])),
            pending("ytm:t:def", json!(["imp:1", "imp:2"])),
            pending("ytm:t:ghi", json!(["imp:1"])),
        ];
        let renames = renames_of(&items);
        let keys: Vec<&str> = renames.iter().map(|(key, _)| key.as_str()).collect();
        assert_eq!(keys, ["ext:sillon:imp:2"]);
        // Sans `formerIds`, sans extension : rien.
        assert!(renames_of(&[json!({ "track": { "key": "jf:a" } })]).is_empty());
    }
}
