//! Les invitations REÇUES en direct, lues dans la liste des groupes SyncPlay :
//! un groupe porteur (`name`) qui nomme ce compte, dont le groupe visé existe
//! toujours, où l'INVITEUR est encore et où le compte n'est pas déjà. Aucune
//! heure : c'est l'inviteur qui retire son invitation (ou qui s'en va — son
//! porteur tombe alors avec lui). Règle PURE.

use std::collections::BTreeSet;

use super::super::super::model::WtInvite;
use super::super::session::SyncPlayGroup;
use super::name::{Invitation, bare_id};

fn same_account(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// Les invitations de `account` dans cette liste ; `declined` : celles qu'il a
/// refusées (par leur identifiant). Une seule par groupe visé, dans l'ordre de Jellyfin.
pub fn received(groups: &[SyncPlayGroup], account: &str, declined: &BTreeSet<String>) -> Vec<WtInvite> {
    let mut out: Vec<WtInvite> = Vec::new();
    for carrier in groups {
        let Some(invitation) = Invitation::parse(&carrier.group_name) else {
            continue;
        };
        let invite_id = bare_id(&carrier.group_id);
        // Le porteur est une session de l'INVITEUR : son nom est celui du premier participant.
        let Some(from) = carrier.participants.first() else {
            continue;
        };
        if !invitation.names(account) || declined.contains(&invite_id) || same_account(from, account) {
            continue;
        }
        // Le groupe visé : toujours là, pas un porteur lui-même, l'inviteur dedans, le compte pas encore.
        let Some(target) = groups
            .iter()
            .find(|group| bare_id(&group.group_id) == invitation.group_id)
        else {
            continue;
        };
        if Invitation::parse(&target.group_name).is_some()
            || !target.participants.iter().any(|name| same_account(name, from))
            || target.participants.iter().any(|name| same_account(name, account))
            || out.iter().any(|known| known.group_id == target.group_id)
        {
            continue;
        }
        out.push(WtInvite {
            invite_id,
            group_id: target.group_id.clone(),
            // SyncPlay ne nomme que par le nom : il tient lieu d'identifiant, comme pour les membres.
            from_user_id: from.clone(),
            from_username: from.clone(),
            item_id: invitation.item_id,
            item_name: None,
        });
    }
    out
}

/// Les groupes à MONTRER dans le salon : les porteurs d'invitation n'en sont pas.
pub fn without_carriers(groups: Vec<SyncPlayGroup>) -> Vec<SyncPlayGroup> {
    groups
        .into_iter()
        .filter(|group| Invitation::parse(&group.group_name).is_none())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: &str = "0d3c1b5400004000800000000000a1b2";

    fn group(id: &str, name: &str, participants: &[&str]) -> SyncPlayGroup {
        SyncPlayGroup {
            group_id: id.to_owned(),
            group_name: name.to_owned(),
            state: "Idle".to_owned(),
            participants: participants.iter().map(|name| (*name).to_owned()).collect(),
        }
    }

    fn carrier(id: &str, invitees: &[&str]) -> SyncPlayGroup {
        let name = Invitation {
            invitees: invitees.iter().map(|name| (*name).to_owned()).collect(),
            group_name: "Groupe de Chloé".to_owned(),
            group_id: ROOM.to_owned(),
            item_id: None,
        }
        .write();
        group(id, &name, &["Chloé"])
    }

    fn listing() -> Vec<SyncPlayGroup> {
        vec![
            group(ROOM, "Groupe de Chloé", &["Chloé"]),
            carrier("aa000000000000000000000000000001", &["Alice", "Bob"]),
        ]
    }

    #[test]
    fn a_named_account_receives_the_invitation_and_nobody_else() {
        let none = BTreeSet::new();
        let invites = received(&listing(), "alice", &none);
        assert_eq!(invites.len(), 1);
        assert_eq!(invites[0].group_id, ROOM);
        assert_eq!(invites[0].from_username, "Chloé");
        assert_eq!(invites[0].invite_id, "aa000000000000000000000000000001");
        assert!(received(&listing(), "Dan", &none).is_empty());
        // L'inviteur ne s'invite pas lui-même, même s'il se nomme.
        let own = vec![listing()[0].clone(), carrier("aa01", &["Chloé"])];
        assert!(received(&own, "Chloé", &none).is_empty());
    }

    #[test]
    fn an_invitation_ends_with_its_group_its_inviter_a_refusal_or_the_arrival() {
        let none = BTreeSet::new();
        // L'inviteur a quitté le groupe visé (son porteur traîne) : l'invitation ne vaut plus.
        let gone = vec![group(ROOM, "Groupe de Chloé", &["Dan"]), listing()[1].clone()];
        assert!(received(&gone, "Alice", &none).is_empty());
        // Le groupe visé n'est plus.
        assert!(received(&listing()[1..], "Alice", &none).is_empty());
        // Refusée.
        let declined = BTreeSet::from(["aa000000000000000000000000000001".to_owned()]);
        assert!(received(&listing(), "Alice", &declined).is_empty());
        // Déjà dans le groupe.
        let inside = vec![
            group(ROOM, "Groupe de Chloé", &["Chloé", "Alice"]),
            listing()[1].clone(),
        ];
        assert!(received(&inside, "Alice", &none).is_empty());
    }

    #[test]
    fn two_carriers_for_the_same_group_make_one_invitation_and_the_lobby_hides_them() {
        let mut groups = listing();
        groups.push(carrier("aa000000000000000000000000000003", &["Alice"]));
        assert_eq!(received(&groups, "Alice", &BTreeSet::new()).len(), 1);
        let shown = without_carriers(groups);
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].group_name, "Groupe de Chloé");
    }
}
