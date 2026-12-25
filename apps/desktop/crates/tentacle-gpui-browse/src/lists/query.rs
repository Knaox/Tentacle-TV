//! Ce que la page DEMANDE au moteur : la liste filtrée (`userListPage`) d'après le type, l'étape
//! et l'état de la barre ; et la préférence grille / liste de l'appareil.
use gpui::App;
use tentacle_client::{
    CardsAnswerRemote, CardsIntentRemote, Client, FavoritesGroupMode, LibraryAnswer, LibraryBrowseState, LibraryIntent,
    ListPresence, Refused, UserList, UserListPage,
};
use tentacle_gpui_kit::device;

use crate::ask::PAGE_IMAGES;
use crate::library::sort::wire;

/// La préférence grille / liste de Ma liste — clé de l'ancien web (`useWatchlistView.ts`), qui ne
/// se renomme pas : c'est un réglage de l'appareil.
const VIEW_STORAGE_KEY: &str = "tentacle_watchlist_view";

/// Le dernier regroupement de Mes favoris — clé de l'ancien web (`useFavoritesGroupMode.ts`),
/// valeurs du contrat (`none`, `type`, `status`, `genre`, `decade`) : elle ne se renomme pas.
const GROUP_STORAGE_KEY: &str = "tentacle_favorites_group";

/// Les regroupements, dans l'ordre du segmenté : la valeur du contrat, son libellé.
pub(super) const GROUP_MODES: [(FavoritesGroupMode, &str, &str); 5] = [
    (FavoritesGroupMode::None, "none", "favorites:groupNone"),
    (FavoritesGroupMode::Type, "type", "favorites:groupType"),
    (FavoritesGroupMode::Status, "status", "favorites:groupStatus"),
    (FavoritesGroupMode::Genre, "genre", "favorites:groupGenre"),
    (FavoritesGroupMode::Decade, "decade", "favorites:groupDecade"),
];

/// Ce que la page demande : l'état de la barre, le type (`all`, `Movie`, `Series`), l'étape, le
/// regroupement (Mes favoris).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ListQuery {
    pub state: LibraryBrowseState,
    pub kind: &'static str,
    pub stage: &'static str,
    pub group: FavoritesGroupMode,
    /// Tous, sur le serveur, à la demande.
    pub presence: ListPresence,
}

impl Default for ListQuery {
    fn default() -> Self {
        Self {
            state: LibraryBrowseState::default(),
            kind: "all",
            stage: "all",
            group: FavoritesGroupMode::None,
            presence: ListPresence::All,
        }
    }
}

impl ListQuery {
    /// Une demande qui filtre quelque chose (« Reprendre » ne se montre que sans filtre).
    pub fn is_filtered(&self) -> bool {
        self.kind != "all" || self.state != LibraryBrowseState::default() || self.presence == ListPresence::OnDemand
    }
}

pub(super) async fn load(client: Client, list: UserList, query: ListQuery) -> Result<UserListPage, Refused> {
    let intent = CardsIntentRemote::UserListPage {
        list,
        state: Box::new(wire(&query.state)),
        kind: query.kind.to_owned(),
        stage: Some(query.stage.to_owned()),
        group: Some(query.group),
        presence: Some(query.presence),
        image_sizes: Some(PAGE_IMAGES),
    };
    match client.ask(LibraryIntent::RemoteCards(intent)).await? {
        LibraryAnswer::RemoteCards(CardsAnswerRemote::UserListPage(page)) => Ok(*page),
        _ => Err(Refused::internal()),
    }
}

/// La vue LISTE, d'office ; la grille si cet appareil l'a retenue.
pub(super) fn list_view_stored(cx: &App) -> bool {
    device::get(VIEW_STORAGE_KEY, cx).as_deref() != Some("grid")
}

pub(super) fn store_list_view(list_view: bool, cx: &App) {
    device::set(VIEW_STORAGE_KEY, if list_view { "list" } else { "grid" }, cx);
}

/// La valeur du contrat d'un regroupement (« none » …).
pub(super) fn group_key(mode: FavoritesGroupMode) -> &'static str {
    GROUP_MODES
        .iter()
        .find(|(known, _, _)| *known == mode)
        .map_or("none", |(_, key, _)| key)
}

/// Le regroupement retenu sur cet appareil (« Aucun » sans choix ni valeur connue).
pub(super) fn group_stored(cx: &App) -> FavoritesGroupMode {
    let stored = device::get(GROUP_STORAGE_KEY, cx);
    GROUP_MODES
        .iter()
        .find(|(_, key, _)| stored.as_deref() == Some(*key))
        .map_or(FavoritesGroupMode::None, |(mode, _, _)| *mode)
}

pub(super) fn store_group(mode: FavoritesGroupMode, cx: &App) {
    device::set(GROUP_STORAGE_KEY, group_key(mode), cx);
}
