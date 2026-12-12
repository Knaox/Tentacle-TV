//! Les PERSONNES que Watch Together voit en direct. La liste des comptes du Jellyfin est celle de la
//! connexion directe (`accounts::direct::people` : `GET /Users`, repli sur `/Users/Public`, relue au
//! plus une fois par minute, jamais une erreur à l'écran) ; ici, seulement ce que Watch Together en
//! tire : qui peut être invité, qui est « en ligne », et le visage d'un participant que SyncPlay ne
//! nomme que par son nom.

use super::super::super::server::rest::InvitableUser;
use super::super::super::syncplay::parse_utc_ms;
use crate::accounts::direct::people::{self as directory, Person};
use crate::context::CoreContext;

/// Un compte vu « en ligne » : actif il y a moins que ça (Jellyfin date l'activité à la minute près).
const ONLINE_WITHIN_MS: f64 = 5.0 * 60_000.0;

/// Le compte peut rejoindre un groupe : `SyncPlayAccess` ≠ `None` et pas désactivé. Sans politique
/// lisible (`/Users/Public`), on ne sait pas : le compte reste proposé.
fn may_join(person: &Person) -> bool {
    person.sync_play_access.as_deref() != Some("None") && !person.is_disabled
}

/// Les comptes à inviter : qui peut rejoindre, hors de soi et de ceux déjà dans le groupe.
pub fn invitable(people: &[Person], self_id: &str, members: &[String], now_ms: f64) -> Vec<InvitableUser> {
    let inside = |name: &str| members.iter().any(|member| directory::same_person(member, name));
    people
        .iter()
        .filter(|person| may_join(person) && person.id != self_id && !inside(&person.name))
        .map(|person| InvitableUser {
            id: person.id.clone(),
            name: person.name.clone(),
            has_avatar: person.has_avatar(),
            avatar_tag: person.image_tag.clone(),
            is_online: person
                .last_activity_date
                .as_deref()
                .and_then(parse_utc_ms)
                .is_some_and(|at| now_ms - at < ONLINE_WITHIN_MS),
        })
        .collect()
}

/// Les comptes du Jellyfin, relus s'ils datent (sinon ceux de la dernière lecture).
pub async fn refresh(context: &CoreContext) -> Vec<Person> {
    directory::people(context).await
}

/// Le compte de ce nom (sans égard à la casse), d'après la dernière lecture.
pub fn by_name(context: &CoreContext, name: &str) -> Option<Person> {
    directory::person(context, name)
}

/// Combien de ces noms n'ont pas encore de compte connu.
pub fn unknown(context: &CoreContext, names: &[String]) -> usize {
    names.iter().filter(|name| by_name(context, name).is_none()).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn person(id: &str, name: &str, access: Option<&str>, disabled: bool, active: Option<&str>) -> Person {
        Person {
            id: id.to_owned(),
            name: name.to_owned(),
            image_tag: (id == "u1").then(|| "abc".to_owned()),
            is_disabled: disabled,
            sync_play_access: access.map(str::to_owned),
            last_activity_date: active.map(str::to_owned),
        }
    }

    #[test]
    fn only_the_accounts_that_may_join_are_offered() {
        let people = [
            person(
                "u1",
                "Chloé",
                Some("CreateAndJoinGroups"),
                false,
                Some("2026-11-24T09:36:00.0000000Z"),
            ),
            person("u2", "Alice", Some("JoinGroups"), false, Some("2026-11-24T08:00:00Z")),
            person("u3", "Enfant - invite de Chloé", Some("None"), false, None),
            person("u4", "Parti", Some("JoinGroups"), true, None),
            person("u5", "Bob", Some("CreateAndJoinGroups"), false, None),
        ];
        // 2026-11-24T09:38:00Z, deux minutes après l'activité de Chloé.
        let now = parse_utc_ms("2026-11-24T09:38:00Z").unwrap_or_default();
        let offered = invitable(&people, "u5", &["alice".to_owned()], now);
        // Ni soi (Bob), ni Alice (déjà dans le groupe), ni l'invité de la Famille (SyncPlay interdit), ni le compte désactivé.
        assert_eq!(offered.len(), 1);
        assert_eq!(
            (offered[0].name.as_str(), offered[0].has_avatar, offered[0].is_online),
            ("Chloé", true, true)
        );
        let later = invitable(&people, "u5", &[], now + 3_600_000.0);
        assert_eq!(
            later.iter().map(|user| user.name.as_str()).collect::<Vec<_>>(),
            ["Chloé", "Alice"]
        );
        assert!(later.iter().all(|user| !user.is_online));
    }

    #[test]
    fn a_list_without_policies_still_offers_its_accounts() {
        // La liste publique ne porte pas la politique : le compte reste proposé.
        let public = [person("u1", "Chloé", None, false, None)];
        let offered = invitable(&public, "u9", &[], 0.0);
        assert_eq!(offered.len(), 1);
        assert!(!offered[0].is_online);
    }
}
