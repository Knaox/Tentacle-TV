//! LE « JELLYFIN LOCAL » du hors ligne (contrat de la vague 4I, `vague4i/hl-moteur/CONTRAT.md`).
//!
//! Quand le moteur est hors ligne (`connectivity::offline_now` : mode manuel, ou serveur confirmé
//! injoignable), les deux points de passage vers le serveur — `JellyfinClient::send` et
//! `TentacleClient::send` — ne touchent plus le réseau. Les LECTURES que les écrans font en ligne
//! (fiche, saisons, épisodes, séance de lecture, reprise d'une série, personne) sont servies depuis
//! ce que l'appareil garde, dans la FORME de Jellyfin ; tout le reste est refusé aussitôt
//! (`Unreachable`, sans délai). Les constructeurs de modèles ne savent pas d'où vient leur JSON.
//!
//! - `index` : les titres gardés du compte qui voit le hors ligne (jamais un profil) ;
//! - `items` : les DTO et leurs données du compte, LOCALES ;
//! - `images` : l'adresse `file://` d'une image gardée ;
//! - `writes` : la SEULE écriture servie, « vu / non vu » d'un titre gardé (J-5), tenue par
//!   l'appareil et renvoyée au serveur au retour en ligne.

mod images;
mod index;
mod items;
#[cfg(test)]
mod tests;
mod writes;

use serde_json::Value;

pub use images::file_url;
pub use index::{Kept, kept_items};
pub use items::Local;

use crate::context::CoreContext;
use crate::host::{HttpResponse, TransportError};
use crate::jellyfin::{JellyfinError, JellyfinRequest};
use crate::offline::runtime::local::{viewer, with_base};

/// Ce que l'appareil garde pour le compte qui voit le hors ligne ; `None` : moteur fermé, profil
/// ouvert, ou base illisible — rien n'est servi.
pub fn open(context: &CoreContext) -> Option<Local> {
    let user_id = viewer(context).ok().flatten()?;
    with_base(context, |opened| {
        let kept = kept_items(opened.engine.db(), &user_id).unwrap_or_default();
        Ok(Local {
            volume: opened.volume.clone(),
            kept,
        })
    })
    .ok()
}

/// Le refus du hors ligne : celui d'un serveur injoignable, mais IMMÉDIAT.
pub const REFUSED: JellyfinError = JellyfinError::Transport(TransportError::Unreachable);

fn query_value<'a>(query: &'a [(String, String)], name: &str) -> Option<&'a str> {
    query
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.as_str())
        .filter(|value| !value.is_empty())
}

/// La réponse locale à une lecture Jellyfin, ou `None` (rien de gardé ne répond).
pub fn answer(local: &Local, path: &str, query: &[(String, String)]) -> Option<Value> {
    let parts: Vec<&str> = path.trim_matches('/').split('/').collect();
    match parts.as_slice() {
        ["Users", _, "Items"] | ["Items"] => {
            if let Some(ids) = query_value(query, "Ids") {
                return Some(items::page(ids.split(',').filter_map(|id| local.any_dto(id)).collect()));
            }
            query_value(query, "PersonIds").map(|person| items::page(local.with_person(person)))
        }
        ["Users", _, "Items", id] | ["Items", id] => local.any_dto(id),
        ["Shows", series, "Seasons"] => Some(items::page(local.seasons_of(series))),
        ["Shows", series, "Episodes"] => {
            let season = query_value(query, "SeasonId");
            let episodes = local.episodes_of(series, season);
            Some(items::page(
                episodes.into_iter().map(|kept| local.item_dto(kept)).collect(),
            ))
        }
        _ => None,
    }
}

/// `JellyfinClient::send` hors ligne : la réponse locale (200, JSON), sinon le refus immédiat.
/// Une écriture n'est servie que pour « vu / non vu » (`writes`).
pub fn serve_jellyfin(context: &CoreContext, request: &JellyfinRequest) -> Result<HttpResponse, JellyfinError> {
    if !request.method.is_read() {
        // « Vu / non vu » d'un titre gardé : tenu par l'appareil, renvoyé au retour (J-5).
        return writes::serve(context, request);
    }
    let body = open(context)
        .and_then(|local| answer(&local, &request.path, &request.query))
        .and_then(|body| serde_json::to_vec(&body).ok())
        .ok_or(REFUSED)?;
    Ok(HttpResponse {
        status: 200,
        headers: vec![("Content-Type".to_owned(), "application/json".to_owned())],
        body,
    })
}

/// L'adresse d'image que `JellyfinClient::url` rend HORS LIGNE : `file://` si l'appareil la garde,
/// sinon VIDE (l'écran montre son repli ; jamais une adresse du serveur, qui partirait au réseau).
/// `None` : en ligne, ou ce n'est pas une image.
pub fn offline_image_url(context: &CoreContext, path: &str) -> Option<String> {
    if !crate::connectivity::offline_now(context) {
        return None;
    }
    let (owner, kind) = images::image_path_parts(path)?;
    let local = open(context);
    Some(
        local
            .and_then(|local| images::image_file(&local, owner, kind))
            .map(|file| file_url(&file))
            .unwrap_or_default(),
    )
}

/// L'adresse `file://` d'une image gardée (`kind` : `Primary`, `Backdrop`, `Logo`, `Thumb`).
pub fn local_image(context: &CoreContext, owner: &str, kind: &str) -> Option<String> {
    let local = open(context)?;
    images::image_file(&local, owner, kind).map(|file| file_url(&file))
}

/// La planche trickplay gardée (`meta/<id>/trickplay/<largeur>/<n>.jpg`), en `file://` — rendue même
/// absente (la case reste vide, sans réseau).
pub fn trickplay_tile(context: &CoreContext, item_id: &str, width: f64, tile_index: f64) -> Option<String> {
    let local = open(context)?;
    let rel = format!("meta/{item_id}/trickplay/{}/{}.jpg", width.trunc(), tile_index.trunc());
    crate::offline::engine::paths::safe_join(&local.volume, &rel)
        .ok()
        .map(|file| file_url(&file))
}
