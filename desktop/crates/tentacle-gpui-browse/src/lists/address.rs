//! L'ADRESSE de la page — `useWatchlistPage.ts` et `useFavoritesGroupMode.ts` du web : l'étape de
//! Ma liste (`?progress=new|inProgress|watched`) et le regroupement de Mes favoris
//! (`?group=type|status|genre|decade`) rejoignent l'adresse. Revenir d'une fiche retrouve donc
//! l'étape et les sections ; l'adresse se REMPLACE (pas d'entrée d'historique par clic), la page
//! reste en place (`route::keep_in_place`). Sans `?group=`, le dernier regroupement de l'appareil.
use gpui::{App, Context};
use tentacle_client::{FavoritesGroupMode, UserList};
use tentacle_gpui_kit::route::{self, Route};

use super::ListPage;
use super::controls::STAGES;
use super::query::{GROUP_MODES, ListQuery, group_key, group_stored};

/// Le chemin de la page.
pub fn path_of(list: UserList) -> &'static str {
    match list {
        UserList::Watchlist => "/watchlist",
        UserList::Favorites => "/favorites",
    }
}

/// Ce que l'adresse demande : l'étape (Ma liste), le regroupement (Mes favoris).
pub(super) fn wanted(list: UserList, route: &Route, cx: &App) -> (&'static str, FavoritesGroupMode) {
    let stage = match list {
        UserList::Watchlist => route
            .query_value("progress")
            .and_then(|value| STAGES.iter().find(|(key, _)| *key == value))
            .map_or("all", |(key, _)| key),
        UserList::Favorites => "all",
    };
    let group = match list {
        UserList::Favorites => route
            .query_value("group")
            .and_then(|value| GROUP_MODES.iter().find(|(_, key, _)| *key == value))
            .map_or_else(|| group_stored(cx), |(mode, _, _)| *mode),
        UserList::Watchlist => FavoritesGroupMode::None,
    };
    (stage, group)
}

/// L'adresse de cette demande : le chemin, puis l'étape ou le regroupement s'ils ne sont pas ceux
/// par défaut.
fn address_of(list: UserList, query: &ListQuery) -> Route {
    let mut wanted = Route::parse(path_of(list));
    if query.stage != "all" {
        wanted.query.push(("progress".to_owned(), query.stage.to_owned()));
    }
    if list == UserList::Favorites && query.group != FavoritesGroupMode::None {
        wanted
            .query
            .push(("group".to_owned(), group_key(query.group).to_owned()));
    }
    wanted
}

impl ListPage {
    /// La demande a changé : l'adresse la suit (si la page est bien celle de l'adresse).
    pub(super) fn follow_address(&self, cx: &mut Context<Self>) {
        let current = route::current(cx);
        if current.path != path_of(self.list) {
            return;
        }
        let wanted = address_of(self.list, &self.query);
        if wanted.query != current.query {
            route::replace(wanted, cx);
        }
    }

    /// L'adresse a changé, la page restant en place (un lien vers une étape) : on la suit.
    pub(super) fn route_changed(&mut self, cx: &mut Context<Self>) {
        let current = route::current(cx);
        if current.path != path_of(self.list) {
            return;
        }
        let (stage, group) = wanted(self.list, &current, cx);
        self.set_query(
            |query| {
                query.stage = stage;
                query.group = group;
            },
            cx,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn address(list: UserList, stage: &'static str, group: FavoritesGroupMode) -> String {
        let query = ListQuery {
            stage,
            group,
            ..ListQuery::default()
        };
        address_of(list, &query).address()
    }

    #[test]
    fn the_address_says_the_stage_and_the_grouping_only_when_they_are_not_the_default() {
        assert_eq!(
            address(UserList::Watchlist, "all", FavoritesGroupMode::None),
            "/watchlist"
        );
        assert_eq!(
            address(UserList::Watchlist, "inProgress", FavoritesGroupMode::None),
            "/watchlist?progress=inProgress"
        );
        // Ma liste ne se regroupe pas : l'adresse n'en dit rien.
        assert_eq!(
            address(UserList::Watchlist, "all", FavoritesGroupMode::Genre),
            "/watchlist"
        );
        assert_eq!(
            address(UserList::Favorites, "all", FavoritesGroupMode::Decade),
            "/favorites?group=decade"
        );
        assert_eq!(
            address(UserList::Favorites, "all", FavoritesGroupMode::None),
            "/favorites"
        );
    }
}
