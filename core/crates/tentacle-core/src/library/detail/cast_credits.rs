//! LE GÉNÉRIQUE de la fiche, prêt à afficher — `castCredits` et `initials` de `@tentacle-tv/shared`.
//!
//! Jellyfin rend `People` à plat : une ligne par crédit. Une réalisatrice qui a aussi écrit le
//! film y figure deux fois, un acteur aux deux rôles aussi. La fiche montre UNE carte par
//! personne : l'équipe d'abord (ses métiers réunis, chaque métier borné), puis la distribution
//! (ses personnages réunis, `GuestStar` compris).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::person_page::normalize_credit_role;

/// Les métiers montrés, et combien de personnes au plus pour chacun (`CREW_LIMITS`).
const CREW_LIMITS: [(&str, usize); 5] = [
    ("Director", 4),
    ("Creator", 3),
    ("Writer", 3),
    ("Producer", 2),
    ("Composer", 2),
];
/// La distribution montrée au plus (`maxActors`).
pub const ACTORS_MAX: usize = 30;

/// Une personne du générique.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "LibraryCastCredit")]
pub struct CastCredit {
    pub id: String,
    pub name: String,
    /// Ses initiales, peintes sous la photo (ou à sa place).
    pub initials: String,
    /// Sa photo ; `null` : pas de photo (Jellyfin n'a pas d'étiquette).
    pub image_url: Option<String>,
    /// Le crédit par lequel la carte ouvre la personne (`?role=`).
    pub link_role: String,
    /// Équipe : ses métiers sur ce titre, dans l'ordre du générique (`Director`, `Writer`…).
    pub crew_roles: Vec<String>,
    /// Distribution : le ou les personnages (« Red / Narrateur »).
    pub character: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "LibraryCastCredits")]
pub struct CastCredits {
    pub crew: Vec<CastCredit>,
    pub actors: Vec<CastCredit>,
}

/// Les initiales d'un nom : la première lettre du premier mot et du dernier (`initials`).
pub fn initials(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    let first = words.first().and_then(|word| word.chars().next());
    let last = (words.len() > 1)
        .then(|| words.last().and_then(|word| word.chars().next()))
        .flatten();
    first.into_iter().chain(last).flat_map(char::to_uppercase).collect()
}

fn text(person: &Value, key: &str) -> Option<String> {
    person.get(key).and_then(Value::as_str).map(str::to_owned)
}

/// L'adresse de la photo d'une personne, d'après son id et son étiquette.
pub type PhotoOf<'a> = &'a dyn Fn(&str, Option<&str>) -> Option<String>;

fn credit(person: &Value, link_role: String, photo: PhotoOf<'_>) -> Option<CastCredit> {
    let id = text(person, "Id")?;
    let name = text(person, "Name").unwrap_or_default();
    Some(CastCredit {
        initials: initials(&name),
        image_url: photo(&id, text(person, "PrimaryImageTag").as_deref()),
        id,
        name,
        link_role,
        crew_roles: Vec::new(),
        character: None,
    })
}

/// Le générique d'une liste `People` de Jellyfin.
pub fn cast_credits(people: &[Value], max_actors: usize, photo: PhotoOf<'_>) -> CastCredits {
    let mut crew: Vec<CastCredit> = Vec::new();
    for (role, limit) in CREW_LIMITS {
        let mut taken = 0;
        for person in people {
            if taken >= limit {
                break;
            }
            if normalize_credit_role(person.get("Type")) != Some(role) {
                continue;
            }
            taken += 1;
            let id = text(person, "Id").unwrap_or_default();
            if let Some(known) = crew.iter_mut().find(|known| known.id == id) {
                if !known.crew_roles.iter().any(|known| known == role) {
                    known.crew_roles.push(role.to_owned());
                }
                continue;
            }
            if let Some(mut entry) = credit(person, text(person, "Type").unwrap_or_default(), photo) {
                entry.crew_roles.push(role.to_owned());
                crew.push(entry);
            }
        }
    }
    let mut actors: Vec<CastCredit> = Vec::new();
    for person in people {
        if normalize_credit_role(person.get("Type")) != Some("Actor") {
            continue;
        }
        let character = text(person, "Role")
            .map(|role| role.trim().to_owned())
            .filter(|role| !role.is_empty());
        let id = text(person, "Id").unwrap_or_default();
        if let Some(known) = actors.iter_mut().find(|known| known.id == id) {
            if let Some(character) = character {
                let already = known
                    .character
                    .as_deref()
                    .is_some_and(|known| known.split(" / ").any(|part| part == character));
                if !already {
                    known.character = Some(match known.character.take() {
                        Some(known) => format!("{known} / {character}"),
                        None => character,
                    });
                }
            }
            continue;
        }
        if actors.len() >= max_actors {
            continue;
        }
        if let Some(mut entry) = credit(person, "Actor".to_owned(), photo) {
            entry.character = character;
            actors.push(entry);
        }
    }
    CastCredits { crew, actors }
}
