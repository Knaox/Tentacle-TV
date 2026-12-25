//! LE FILTRE « Tous / Sur le serveur / À la demande » d'une liste, avec ses nombres. Il ne paraît que si la liste a un
//! titre à la demande ; choisi, il se retient sur l'appareil, liste par liste. Les nombres suivent les autres
//! filtres (films ou séries, une recherche, un genre), jamais celui-ci.
//!
//! Sans choix : Ma liste montre tout ; Mes favoris, ce qui est sur le serveur — les coups de cœur donnés dans
//! « Affiner » à des titres absents s'y comptent par dizaines, et noieraient ceux qu'on peut regarder.
use gpui::App;
use tentacle_client::{ListPresence, PresenceCounts, UserList};
use tentacle_gpui_kit::{device, i18n};

use super::controls::Segment;

/// Les choix : la valeur du contrat, son libellé.
const PRESENCES: [(ListPresence, &str, &str); 3] = [
    (ListPresence::All, "all", "mue:library.presenceAll"),
    (ListPresence::Server, "server", "mue:library.presenceServer"),
    (ListPresence::OnDemand, "onDemand", "mue:library.presenceOnDemand"),
];

/// Réglages de l'appareil : ces clés ne se renomment pas.
fn storage_key(list: UserList) -> &'static str {
    match list {
        UserList::Watchlist => "tentacle_watchlist_presence",
        UserList::Favorites => "tentacle_favorites_presence",
    }
}

pub(super) fn key_of(presence: ListPresence) -> &'static str {
    PRESENCES
        .iter()
        .find(|(known, ..)| *known == presence)
        .map_or("all", |(_, key, _)| key)
}

pub(super) fn of_key(key: &str) -> Option<ListPresence> {
    PRESENCES
        .iter()
        .find(|(_, known, _)| *known == key)
        .map(|(presence, ..)| *presence)
}

/// Le choix d'une liste, ou celui d'office. PUR.
fn chosen(list: UserList, stored: Option<&str>) -> ListPresence {
    stored.and_then(of_key).unwrap_or(match list {
        UserList::Watchlist => ListPresence::All,
        UserList::Favorites => ListPresence::Server,
    })
}

pub(super) fn stored(list: UserList, cx: &App) -> ListPresence {
    chosen(list, device::get(storage_key(list), cx).as_deref())
}

pub(super) fn store(list: UserList, presence: ListPresence, cx: &App) {
    device::set(storage_key(list), key_of(presence), cx);
}

/// Les segments ; aucun quand la liste n'a rien à la demande — sauf si l'on est justement de ce côté : on doit pouvoir
/// en sortir. PUR.
pub(super) fn segments(presence: ListPresence, counts: &PresenceCounts) -> Vec<Segment> {
    if counts.on_demand_total == 0 && presence != ListPresence::OnDemand {
        return Vec::new();
    }
    let count = |presence| match presence {
        ListPresence::All => counts.server + counts.on_demand,
        ListPresence::Server => counts.server,
        ListPresence::OnDemand => counts.on_demand,
    };
    PRESENCES
        .into_iter()
        .map(|(presence, key, label)| Segment {
            key,
            label: i18n::tr(label),
            count: Some(count(presence)),
            icon: None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counts(server: usize, on_demand: usize, on_demand_total: usize) -> PresenceCounts {
        PresenceCounts {
            server,
            on_demand,
            on_demand_total,
            unread: false,
        }
    }

    fn said(presence: ListPresence, counts: PresenceCounts) -> Vec<(&'static str, Option<usize>)> {
        let segments = segments(presence, &counts);
        segments.iter().map(|segment| (segment.key, segment.count)).collect()
    }

    #[test]
    fn the_filter_counts_each_side() {
        let all = [("all", Some(9)), ("server", Some(7)), ("onDemand", Some(2))];
        assert_eq!(said(ListPresence::All, counts(7, 2, 2)), all);
        assert_eq!(said(ListPresence::OnDemand, counts(7, 2, 2)), all);
        // Une recherche qui ne garde rien à la demande ne fait pas partir le filtre.
        assert_eq!(said(ListPresence::All, counts(3, 0, 2)).len(), 3);
    }

    #[test]
    fn a_list_with_nothing_on_demand_is_the_one_of_before() {
        assert!(said(ListPresence::All, counts(7, 0, 0)).is_empty());
        assert!(said(ListPresence::Server, counts(7, 0, 0)).is_empty());
        // Le dernier vient d'arriver sous le filtre : on peut le quitter.
        assert_eq!(said(ListPresence::OnDemand, counts(7, 0, 0)).len(), 3);
    }

    #[test]
    fn each_list_keeps_its_own_choice() {
        assert_eq!(chosen(UserList::Watchlist, None), ListPresence::All);
        assert_eq!(chosen(UserList::Favorites, None), ListPresence::Server);
        assert_eq!(chosen(UserList::Favorites, Some("all")), ListPresence::All);
        assert_eq!(chosen(UserList::Watchlist, Some("onDemand")), ListPresence::OnDemand);
        assert_eq!(chosen(UserList::Watchlist, Some("autre")), ListPresence::All);
        assert_ne!(storage_key(UserList::Watchlist), storage_key(UserList::Favorites));
    }
}
