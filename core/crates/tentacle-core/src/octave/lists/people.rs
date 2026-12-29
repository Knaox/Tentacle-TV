//! CE QU'UNE PLAYLIST PERMET À CE COMPTE, posé sur chaque playlist rendue (`rows::dress`) — `musicPlaylistMembers.ts`,
//! `playlistSharingRules` et `playlistTrackTotal` :
//!
//! - `canAdd`, `canRemove` : la sienne, ou partagée avec ce droit ;
//! - `isShared`, `isMember`, `people` : qui d'autre l'a, propriétaire en tête, sans le compte qui lit ;
//! - `total` : ses titres, ses ajouts encore en attente de l'extension compris — ce que sa page montre.
//!
//! Un serveur qui ne sait pas partager (`music.playlistMembers`) : le partage est ignoré, seule la propriété compte. PUR.

use std::collections::HashSet;

use serde_json::{Map, Value, json};

use super::shelves::is_shared_playlist;

/// Les champs posés sur une playlist : un écran les lit, rien ne les renvoie au serveur.
pub const PLAYLIST_FIELDS: [&str; 6] = ["canAdd", "canRemove", "isShared", "isMember", "people", "total"];

/// Du plus faible au plus fort : chaque droit contient les précédents (`MUSIC_PLAYLIST_MEMBER_RIGHTS`).
const RIGHTS: [&str; 3] = ["read", "add", "remove"];

fn rank(right: &str) -> Option<usize> {
    RIGHTS.iter().position(|known| *known == right)
}

/// `memberRightAllows` : le propriétaire peut tout.
fn allows(right: Option<&str>, gesture: &str) -> bool {
    match right {
        Some("owner") => true,
        Some(right) => rank(right).is_some_and(|own| Some(own) >= rank(gesture)),
        None => false,
    }
}

fn folded(id: &str) -> String {
    id.replace('-', "").to_lowercase()
}

/// `playlistPeople` : ceux qui y ont accès, propriétaire en tête, une fois chacun, sans le compte qui lit.
fn people(sharing: &Value, me: &str) -> Vec<Value> {
    let mut seen = HashSet::from([folded(me)]);
    let members = sharing["members"].as_array().into_iter().flatten();
    std::iter::once(&sharing["owner"])
        .chain(members)
        .filter(|person| person["userId"].as_str().is_some_and(|id| seen.insert(folded(id))))
        .cloned()
        .collect()
}

/// Ce que le compte lit d'une playlist, avec ce qu'il faut savoir de lui.
pub struct Reader<'a> {
    pub me: &'a str,
    /// Le serveur sait partager une playlist entre comptes.
    pub members: bool,
}

/// Une playlist de la bibliothèque dans une réponse : elle dit si elle se modifie, et combien de titres elle a.
pub fn is_playlist(fields: &Map<String, Value>) -> bool {
    fields.get("jellyfinId").is_some_and(Value::is_string)
        && fields.get("editable").is_some_and(Value::is_boolean)
        && fields.contains_key("trackCount")
}

/// Pose les champs ; `waiting` : ses ajouts en attente.
pub fn put(fields: &mut Map<String, Value>, reader: &Reader<'_>, waiting: usize) {
    let editable = fields.get("editable") == Some(&Value::Bool(true));
    let sharing = fields
        .get("sharing")
        .filter(|sharing| reader.members && sharing.is_object());
    let right = sharing.and_then(|sharing| sharing["right"].as_str());
    let told = [
        ("canAdd", json!(editable || allows(right, "add"))),
        ("canRemove", json!(editable || allows(right, "remove"))),
        ("isShared", json!(is_shared_playlist(sharing))),
        (
            "isMember",
            json!(sharing.is_some_and(|sharing| sharing["role"] == "member")),
        ),
        (
            "people",
            json!(sharing.map(|sharing| people(sharing, reader.me)).unwrap_or_default()),
        ),
        (
            "total",
            json!(fields.get("trackCount").and_then(Value::as_u64).unwrap_or_default() + waiting as u64),
        ),
    ];
    for (name, value) in told {
        fields.insert(name.to_owned(), value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(playlist: Value, reader: &Reader<'_>, waiting: usize) -> Value {
        let mut fields = playlist.as_object().unwrap().clone();
        assert!(is_playlist(&fields));
        put(&mut fields, reader, waiting);
        Value::Object(fields)
    }

    fn person(id: &str) -> Value {
        json!({ "userId": id, "name": id, "imageTag": null })
    }

    const ME: Reader<'_> = Reader {
        me: "AA-11",
        members: true,
    };

    #[test]
    fn mine_alone_allows_everything_and_shows_nobody() {
        let mine = told(
            json!({ "jellyfinId": "p", "editable": true, "trackCount": 154 }),
            &ME,
            35,
        );
        assert_eq!(
            (&mine["canAdd"], &mine["canRemove"]),
            (&Value::Bool(true), &Value::Bool(true))
        );
        assert_eq!((&mine["isShared"], &mine["people"]), (&Value::Bool(false), &json!([])));
        assert_eq!(mine["total"], 189, "ses attentes comptent");
    }

    #[test]
    fn a_member_does_what_his_right_says() {
        let shared = |right: &str| {
            json!({ "jellyfinId": "p", "editable": false, "trackCount": 3,
                "sharing": { "role": "member", "right": right, "owner": person("bb"), "members": [person("aa11"), person("cc"), person("bb")] } })
        };
        for (right, add, remove) in [("read", false, false), ("add", true, false), ("remove", true, true)] {
            let told = told(shared(right), &ME, 0);
            assert_eq!(
                (&told["canAdd"], &told["canRemove"]),
                (&json!(add), &json!(remove)),
                "{right}"
            );
            assert_eq!(
                (&told["isShared"], &told["isMember"]),
                (&Value::Bool(true), &Value::Bool(true))
            );
            assert_eq!(
                told["people"],
                json!([person("bb"), person("cc")]),
                "le propriétaire en tête, sans moi, une fois chacun"
            );
        }
    }

    #[test]
    fn a_server_that_does_not_share_ignores_the_sharing() {
        let shared = json!({ "jellyfinId": "p", "editable": false, "trackCount": 3,
            "sharing": { "role": "member", "right": "remove", "owner": person("bb"), "members": [] } });
        let told = told(
            shared,
            &Reader {
                me: "aa11",
                members: false,
            },
            0,
        );
        assert_eq!(
            (&told["canAdd"], &told["isShared"], &told["people"]),
            (&Value::Bool(false), &Value::Bool(false), &json!([]))
        );
    }
}
