//! PRÉPARER une liste qu'on vise (`route::prepare`) : la demande de son arrivée, sous la clé que la page relira.
use gpui::App;
use tentacle_client::UserList;
use tentacle_gpui_kit::engine::{self, QueryKey};
use tentacle_gpui_kit::route::Route;

use super::query::{ListQuery, group_key, load};
use super::{FRESH, address, key_of, presence};

/// La demande d'arrivée, et sa clé : l'étape et le regroupement de l'adresse (Mes favoris, sinon le dernier
/// de l'appareil).
pub(super) fn arrival_of(list: UserList, arrived: &Route, cx: &App) -> (ListQuery, QueryKey) {
    let (stage, group) = address::wanted(list, arrived, cx);
    let query = ListQuery {
        stage,
        group,
        presence: presence::stored(list, cx),
        ..ListQuery::default()
    };
    let side = presence::key_of(query.presence);
    let key = QueryKey::new("list.page", &(key_of(list), group_key(query.group), stage, side));
    (query, key)
}

/// La liste qu'on vise, demandée d'avance.
pub(crate) fn prepare(list: UserList, wanted: &Route, cx: &mut App) {
    let (query, key) = arrival_of(list, wanted, cx);
    engine::prefetch(cx, key, FRESH, move |client| load(client, list, query));
}
