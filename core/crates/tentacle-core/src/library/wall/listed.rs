//! METTRE DES TITRES dans Ma liste ou Mes favoris, ou les en RETIRER : chez Jellyfin, ou — un titre à la demande — sur
//! le serveur, qui le garde en attendant. Un seul titre ou toute une sélection.
use std::future::Future;
use std::pin::Pin;

use super::tile::TitleTile;
use crate::context::CoreContext;
use crate::extensions::pages::marks::MarkKind;
use crate::library::absent::door::{self as absent, AbsentAnswer, AbsentIntent};
use crate::library::absent::face::AbsentFace;
use crate::library::remote::account::{UserDataToggle, UserList};
use crate::library::remote::data_door::{self, RemoteDataIntent};
use crate::library::remote::fetch::join_all;

/// Les écritures menées de front.
const TOGETHER: usize = 4;

/// Le visage d'un titre à la demande, pour que le serveur sache le redessiner. PUR.
fn face_of(tile: &TitleTile) -> AbsentFace {
    AbsentFace {
        key: tile.id.clone(),
        title: tile.title.clone(),
        year: tile.year,
        poster_url: tile.poster.clone(),
        backdrop_url: tile.wide.clone(),
        vote: tile.rating,
        genres: tile.genre.clone().into_iter().collect(),
        runtime_minutes: tile.minutes,
    }
}

async fn write(context: &CoreContext, list: UserList, tile: &TitleTile, on: bool) -> bool {
    let (toggle, kind) = match list {
        UserList::Watchlist => (UserDataToggle::Watchlist, MarkKind::Watchlist),
        UserList::Favorites => (UserDataToggle::Favorite, MarkKind::Like),
    };
    if tile.on_demand {
        let intent = AbsentIntent::AbsentMark {
            face: Box::new(face_of(tile)),
            kind,
            on: Some(on),
        };
        return matches!(absent::handle(context, intent).await, Ok(AbsentAnswer::AbsentMark(done)) if done.on == on);
    }
    let intent = RemoteDataIntent::SetUserData {
        toggle,
        item_id: tile.target.clone(),
        on,
    };
    data_door::handle(context, intent).await.is_ok()
}

/// Écrit tout, quelques-uns à la fois ; rend les clés des tuiles REFUSÉES (vide : tout est fait).
pub async fn set(context: &CoreContext, list: UserList, tiles: &[TitleTile], on: bool) -> Vec<String> {
    type Writing<'a> = Pin<Box<dyn Future<Output = bool> + 'a>>;
    let mut refused = Vec::new();
    for lot in tiles.chunks(TOGETHER) {
        let writing = lot
            .iter()
            .map(|tile| Box::pin(write(context, list, tile, on)) as Writing<'_>);
        let done = join_all(writing.collect()).await;
        refused.extend(
            (lot.iter().zip(done))
                .filter(|(_, done)| !done)
                .map(|(tile, _)| tile.key.clone()),
        );
    }
    refused
}
