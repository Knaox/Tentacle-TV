//! LES PERSONNES en direct : les comptes du Jellyfin, lus avec le jeton du compte de l'appareil
//! (`GET /Users` rend à un compte ORDINAIRE tous les comptes : identifiant, nom, étiquette de la
//! photo — relevé sur un Jellyfin 10.11). C'est ainsi que la photo d'une personne se résout sans
//! serveur Tentacle : un membre de la Famille, un participant d'un groupe SyncPlay (qui n'est
//! nommé que par son nom), quelqu'un à inviter. Relus de loin en loin, jamais gardés sur le disque.

use serde_json::Value;

use crate::context::CoreContext;

/// Les comptes du Jellyfin se relisent au plus une fois par minute.
const PEOPLE_MAX_AGE_MS: i64 = 60_000;

/// Un compte du Jellyfin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub id: String,
    pub name: String,
    /// L'étiquette de sa photo (`PrimaryImageTag`) ; `None` : pas de photo, l'initiale.
    pub image_tag: Option<String>,
    /// Désactivé chez Jellyfin (`Policy.IsDisabled`) : il ne se connecte plus nulle part.
    pub is_disabled: bool,
    /// Son accès à SyncPlay (`Policy.SyncPlayAccess` : `CreateAndJoinGroups`, `JoinGroups`, `None`) ;
    /// `None` : Jellyfin ne l'a pas dit (la liste publique ne porte pas la politique).
    pub sync_play_access: Option<String>,
    /// Sa dernière activité (`LastActivityDate`, ISO), si Jellyfin la dit.
    pub last_activity_date: Option<String>,
}

impl Person {
    pub fn has_avatar(&self) -> bool {
        self.image_tag.is_some()
    }
}

/// Deux noms de compte désignent-ils la même personne ? (Jellyfin ne distingue pas la casse.)
pub fn same_person(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// Un identifiant Jellyfin, avec ou sans tirets, en minuscules.
fn fold_id(id: &str) -> String {
    id.chars().filter(|c| *c != '-').collect::<String>().to_lowercase()
}

#[derive(Default)]
struct DirectPeople {
    /// Le compte qui a lu : un autre compte relit (ce n'est peut-être pas le même Jellyfin).
    owner: String,
    people: Vec<Person>,
    read_at: Option<i64>,
}

fn notes<R>(context: &CoreContext, read: impl FnOnce(&mut DirectPeople) -> R) -> R {
    let owner = context.session.user_id().unwrap_or_default();
    context.with_state(|notes: &mut DirectPeople| {
        if notes.owner != owner {
            *notes = DirectPeople {
                owner,
                ..DirectPeople::default()
            };
        }
        read(notes)
    })
}

/// Un compte du Jellyfin par son nom, d'après la dernière lecture.
pub fn person(context: &CoreContext, name: &str) -> Option<Person> {
    notes(context, |notes| {
        notes
            .people
            .iter()
            .find(|person| same_person(&person.name, name))
            .cloned()
    })
}

fn person_of(user: &Value) -> Option<Person> {
    let text = |value: &Value| value.as_str().filter(|text| !text.is_empty()).map(str::to_owned);
    Some(Person {
        id: user["Id"].as_str()?.to_owned(),
        name: user["Name"].as_str()?.to_owned(),
        image_tag: text(&user["PrimaryImageTag"]),
        is_disabled: user["Policy"]["IsDisabled"] == Value::Bool(true),
        sync_play_access: text(&user["Policy"]["SyncPlayAccess"]),
        last_activity_date: text(&user["LastActivityDate"]),
    })
}

/// Les comptes du Jellyfin, relus s'ils datent : `GET /Users` (tous les comptes, leur politique),
/// sinon la liste publique (`/Users/Public` : ceux que Jellyfin montre à l'écran de connexion,
/// sans politique). Illisibles : ceux d'avant.
pub async fn people(context: &CoreContext) -> Vec<Person> {
    let now = context.now_ms();
    let fresh = notes(context, |notes| {
        notes
            .read_at
            .is_some_and(|at| now - at < PEOPLE_MAX_AGE_MS)
            .then(|| notes.people.clone())
    });
    if let Some(people) = fresh {
        return people;
    }
    let read = match context.jellyfin() {
        Ok(jellyfin) => match jellyfin.get::<Vec<Value>>("/Users", &[]).await {
            Ok(users) => Some(users),
            Err(_) => jellyfin.get::<Vec<Value>>("/Users/Public", &[]).await.ok(),
        },
        Err(_) => None,
    };
    notes(context, |notes| {
        if let Some(users) = read {
            notes.people = users.iter().filter_map(person_of).collect();
            notes.read_at = Some(now);
        }
        notes.people.clone()
    })
}

/// Un compte du Jellyfin par son identifiant (avec ou sans tirets), d'après la dernière lecture.
pub fn person_by_id(context: &CoreContext, id: &str) -> Option<Person> {
    let wanted = fold_id(id);
    notes(context, |notes| {
        notes
            .people
            .iter()
            .find(|person| fold_id(&person.id) == wanted)
            .cloned()
    })
}

/// L'adresse de la photo d'une personne (`profile_photo_url` : étiquette comprise) ; rien sans photo.
pub fn photo_url(context: &CoreContext, person: &Person) -> Option<String> {
    let jellyfin = context.jellyfin().ok()?;
    super::picker::profile_photo_url(&jellyfin.access().base_url, &person.id, person.image_tag.as_deref())
}

/// Les photos d'AUJOURD'HUI sur les tuiles des AUTRES comptes de ce Jellyfin — un compte connecté
/// ici mais pas ouvert, un compte déconnecté d'ici, un profil de la Famille jamais connecté ici.
/// Leur étiquette mémorisée date de leur dernière ouverture (ou de la composition de la famille) :
/// une photo posée depuis ne se voyait jamais (F-17). Le compte OUVERT a déjà la sienne
/// (`directRefresh`), et l'annuaire dit la même. `server_id` : le Jellyfin de la session, celui
/// que `people` décrit.
pub fn refresh_photos(profiles: &mut [super::picker::DirectProfile], people: &[Person], server_id: &str) {
    for profile in profiles.iter_mut() {
        if !profile.account.server_id.eq_ignore_ascii_case(server_id) {
            continue;
        }
        let wanted = fold_id(&profile.account.user_id);
        let Some(person) = people.iter().find(|person| fold_id(&person.id) == wanted) else {
            continue;
        };
        profile.image_tag.clone_from(&person.image_tag);
        profile.photo_url = super::picker::profile_photo_url(
            &profile.server_url,
            &profile.account.user_id,
            person.image_tag.as_deref(),
        );
    }
}

/// La photo que CET appareil vient de poser (`accounts::avatars::posted`), tant qu'elle vaut, en
/// personne de l'annuaire : `refresh_photos` la pose sur sa tuile.
pub fn posted_person(context: &CoreContext) -> Option<Person> {
    let posted = crate::accounts::avatars::fresh_posted(context)?;
    Some(Person {
        name: String::new(),
        id: posted.user_id,
        image_tag: posted.image_tag,
        is_disabled: false,
        sync_play_access: None,
        last_activity_date: None,
    })
}

/// D'autres tuiles que celle du compte ouvert sont de ce Jellyfin (rien à relire sinon).
pub fn photos_to_refresh(profiles: &[super::picker::DirectProfile], server_id: &str) -> bool {
    let here = profiles
        .iter()
        .filter(|profile| profile.account.server_id.eq_ignore_ascii_case(server_id));
    here.count() > 1
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn un_compte_se_lit_avec_sa_photo_et_sa_politique() {
        let on = json!({ "Id": "a1", "Name": "Ada", "PrimaryImageTag": "t", "LastActivityDate": "2026-11-24T09:00:00Z",
            "Policy": { "IsDisabled": false, "SyncPlayAccess": "JoinGroups" } });
        let off = json!({ "Id": "b2", "Name": "Bob", "Policy": { "IsDisabled": true } });
        let ada = person_of(&on).expect("un compte actif");
        assert!(ada.has_avatar() && ada.name == "Ada" && !ada.is_disabled);
        assert_eq!(ada.sync_play_access.as_deref(), Some("JoinGroups"));
        assert_eq!(ada.last_activity_date.as_deref(), Some("2026-11-24T09:00:00Z"));
        // Un compte désactivé reste une personne (sa photo, son nom) : qui s'en sert l'écarte.
        let bob = person_of(&off).expect("un compte désactivé");
        assert!(bob.is_disabled && bob.sync_play_access.is_none());
        // Sans photo : l'initiale ; sans identifiant : rien.
        assert!(
            !person_of(&json!({ "Id": "c3", "Name": "Chloé" }))
                .expect("un compte")
                .has_avatar()
        );
        assert_eq!(person_of(&json!({ "Name": "Dan" })), None);
    }

    #[test]
    fn la_photo_d_un_compte_absent_de_l_appareil_est_celle_d_aujourd_hui() {
        use super::super::model::AccountRef;
        use super::super::picker::DirectProfile;
        let tile = |user: &str, signed_in: bool, tag: Option<&str>| DirectProfile {
            key: format!("srv:{user}"),
            account: AccountRef {
                server_id: "SRV".to_owned(),
                user_id: user.to_owned(),
            },
            server_url: "http://jellyfin.test:8096".to_owned(),
            name: user.to_owned(),
            color: "violet",
            color_stops: ["#000000", "#ffffff"],
            has_pin: false,
            image_tag: tag.map(str::to_owned),
            photo_url: None,
            locked_until: None,
            current: signed_in,
            signed_in,
            last_used_at: 0,
            family_kind: None,
        };
        let person = |id: &str, tag: Option<&str>| Person {
            id: id.to_owned(),
            name: id.to_owned(),
            image_tag: tag.map(str::to_owned),
            is_disabled: false,
            sync_play_access: None,
            last_activity_date: None,
        };
        let mut tiles = vec![
            tile("ada", true, Some("ancienne")),
            tile("b0b0-b0b0", false, None),
            tile("chloe", false, Some("perimee")),
            tile("inconnu", false, Some("gardee")),
        ];
        let people = [
            person("ada", Some("neuve")),
            person("B0B0B0B0", Some("photo")),
            person("chloe", None),
        ];
        assert!(photos_to_refresh(&tiles, "srv"));
        refresh_photos(&mut tiles, &people, "srv");
        // Un compte connecté ici reçoit lui aussi celle d'aujourd'hui (sa mémoire date de sa dernière ouverture).
        assert_eq!(tiles[0].image_tag.as_deref(), Some("neuve"));
        // L'absent reçoit sa photo d'aujourd'hui (identifiant avec ou sans tirets).
        assert_eq!(tiles[1].image_tag.as_deref(), Some("photo"));
        assert!(
            tiles[1]
                .photo_url
                .as_deref()
                .is_some_and(|url| url.contains("tag=photo"))
        );
        // Une photo retirée depuis ne laisse pas une adresse vouée au 404.
        assert_eq!((tiles[2].image_tag.clone(), tiles[2].photo_url.clone()), (None, None));
        // Un compte que Jellyfin ne liste pas garde ce qu'on en savait.
        assert_eq!(tiles[3].image_tag.as_deref(), Some("gardee"));
        // Un autre Jellyfin : rien à relire.
        refresh_photos(&mut tiles, &[person("inconnu", None)], "autre");
        assert_eq!(tiles[3].image_tag.as_deref(), Some("gardee"));
        assert!(!photos_to_refresh(&tiles[..1], "srv"));
    }
}
