//! LE MUR GARDÉ : une bibliothèque rangée par couleur se rouvre dans son ordre, tout de suite, même après un
//! redémarrage de l'app. Elle se relit derrière ; seul un titre neuf, ou dont l'affiche a changé, reste à placer.
//!
//! - un téléphone garde ses TUILES (de quoi remontrer le mur entier sans réseau) ; un ordinateur, qui montre des
//!   cartes, garde seulement l'ORDRE de ses titres ;
//! - par séance (`<serveur>|<compte>`) : la déconnexion l'efface ; jamais une réponse lue hors ligne, jamais un mur
//!   filtré ;
//! - les affiches y sont sans leur hôte ni leur taille : la maison et le dehors, un écran tourné, montrent le même mur ;
//! - borné : `MAX_BYTES` par mur, `MOST` murs en tout, les derniers écrits.
use rusqlite::{OptionalExtension, params};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::order::{ShownWall, arranged, keep, reversed};
use super::page::WallPage;
use super::sort;
use super::tile::TitleTile;
use crate::context::CoreContext;
use crate::library::cards::image_url::CardImageSizes;
use crate::library::catalog::browse::BrowseState;
use crate::library::remote::platform_filter::platform_options;
use crate::session::launch_mirror;
use crate::storage::{DomainMigrations, Migration, Storage, StorageError};

pub const MIGRATIONS: DomainMigrations = DomainMigrations {
    domain: "wall",
    migrations: &[Migration {
        version: 1,
        name: "kept",
        sql: "CREATE TABLE wall_kept (
                  owner TEXT NOT NULL,
                  library TEXT NOT NULL,
                  body TEXT NOT NULL,
                  saved_at INTEGER NOT NULL,
                  PRIMARY KEY (owner, library)
              ) STRICT;",
    }],
};

/// Dix mille titres tiennent dedans ; une bibliothèque plus grande se relit à chaque lancement.
const MAX_BYTES: usize = 4 * 1024 * 1024;
/// Les murs gardés sur l'appareil, tous comptes compris.
const MOST: i64 = 24;

/// Ce qu'un téléphone garde d'un mur. Une version qui ajoute un champ relit ceux d'avant (`TitleTile` a ses défauts).
#[derive(Serialize, Deserialize)]
struct Kept {
    tiles: Vec<TitleTile>,
    time: Option<String>,
}

fn owner(context: &CoreContext) -> Option<String> {
    let view = context.session.current()?.view();
    Some(launch_mirror::owner(&view.server_url, &view.user_id))
}

fn body(storage: &Storage, owner: &str, library: &str) -> Result<Option<String>, StorageError> {
    storage.run(|db| {
        let sql = "SELECT body FROM wall_kept WHERE owner = ?1 AND library = ?2";
        db.query_row(sql, params![owner, library], |row| row.get(0)).optional()
    })
}

/// Un cache : une écriture refusée (disque plein) ne se dit pas, le mur se relira.
fn write<T: Serialize>(context: &CoreContext, library: &str, kept: &T) {
    let (Some(owner), Ok(text)) = (owner(context), serde_json::to_string(kept)) else {
        return;
    };
    // Le même qu'hier : rien à réécrire.
    if text.len() > MAX_BYTES || body(&context.storage, &owner, library).is_ok_and(|was| was.as_ref() == Some(&text)) {
        return;
    }
    let now = context.now_ms();
    let _ = context.storage.transaction(|db| {
        db.execute(
            "INSERT OR REPLACE INTO wall_kept (owner, library, body, saved_at) VALUES (?1, ?2, ?3, ?4)",
            params![owner, library, text, now],
        )?;
        db.execute(
            "DELETE FROM wall_kept WHERE rowid NOT IN (SELECT rowid FROM wall_kept ORDER BY saved_at DESC LIMIT ?1)",
            params![MOST],
        )
    });
}

fn read<T: DeserializeOwned>(context: &CoreContext, library: &str) -> Option<T> {
    // Hors ligne, le mur est celui de l'appareil : ses seuls titres gardés.
    if crate::connectivity::offline_now(context) {
        return None;
    }
    let text = body(&context.storage, &owner(context)?, library).ok().flatten()?;
    serde_json::from_str(&text).ok()
}

/// La séance se ferme : les titres qu'elle avait montrés partent avec elle.
pub fn forget(storage: &Storage, owner: &str) -> Result<(), StorageError> {
    storage.run(|db| {
        db.execute("DELETE FROM wall_kept WHERE owner = ?1", params![owner])
            .map(|_| ())
    })
}

/// Une adresse sans son hôte ; une image d'ailleurs (TMDB) reste entière. PUR.
fn without_host(url: Option<String>, base: &str) -> Option<String> {
    url.map(|url| match url.strip_prefix(base) {
        Some(path) if path.starts_with('/') => path.to_owned(),
        _ => url,
    })
}

/// La même, chez l'hôte d'aujourd'hui, à la taille de l'écran d'aujourd'hui. PUR.
fn with_host(path: Option<String>, base: &str, height: u32, quality: Option<u32>) -> Option<String> {
    let path = path?;
    if !path.starts_with('/') {
        return Some(path);
    }
    let Some((address, query)) = path.split_once('?') else {
        return Some(format!("{base}{path}"));
    };
    let sized = |part: &str| match (part.split_once('=').map(|(name, _)| name), quality) {
        (Some("maxHeight"), _) => format!("maxHeight={height}"),
        (Some("quality"), Some(quality)) => format!("quality={quality}"),
        _ => part.to_owned(),
    };
    let query: Vec<String> = query.split('&').map(sized).collect();
    Some(format!("{base}{address}?{}", query.join("&")))
}

fn base(context: &CoreContext) -> Option<String> {
    Some(context.jellyfin().ok()?.url::<&str, &str>("", &[]))
}

/// Garde un mur lu en ENTIER et sans filtre.
pub(super) fn keep_page(context: &CoreContext, library: &str, page: &WallPage) {
    let Some(base) = base(context).filter(|_| !crate::connectivity::offline_now(context)) else {
        return;
    };
    let bare = |tile: &TitleTile| TitleTile {
        poster: without_host(tile.poster.clone(), &base),
        wide: without_host(tile.wide.clone(), &base),
        ..tile.clone()
    };
    let kept = Kept {
        tiles: page.tiles.iter().map(bare).collect(),
        time: page.time.clone(),
    };
    write(context, library, &kept);
}

/// Le mur entier tel qu'on l'a vu la dernière fois, rangé avec ce qu'on sait maintenant ; `None` : rien de gardé.
pub fn page(context: &CoreContext, library: &str, state: &BrowseState, sizes: CardImageSizes) -> Option<WallPage> {
    if !sort::by_color(state) || sort::narrowed(state) {
        return None;
    }
    let (kept, base): (Kept, String) = (read(context, library)?, base(context)?);
    if kept.tiles.is_empty() {
        return None;
    }
    let here = |tile: TitleTile| TitleTile {
        poster: with_host(tile.poster, &base, sizes.poster_height, sizes.quality),
        wide: (tile.wide.filter(|_| sizes.banner_height > 0))
            .and_then(|wide| with_host(Some(wide), &base, sizes.banner_height, sizes.quality)),
        ..tile
    };
    let tiles: Vec<TitleTile> = kept.tiles.into_iter().map(here).collect();
    let wall = ShownWall::of(&tiles, context.session.user_id()?, library, sort::wire(state), None);
    let order = arranged(context, &wall, reversed(state));
    keep(context, wall);
    Some(WallPage {
        total: tiles.len() as i64,
        tiles,
        next_start: None,
        order: Some(order),
        marks: Vec::new(),
        time: kept.time,
        platforms: platform_options(),
    })
}

/// Le nom d'un ordre gardé : chaque sens a le sien (à l'envers, les affiches grises restent à la fin). `None` : un
/// mur filtré, ou un autre tri que la couleur, ne se garde pas. PUR.
fn order_name(library: &str, state: &BrowseState) -> Option<String> {
    (sort::by_color(state) && !sort::narrowed(state)).then(|| format!("{library}:{}", state.sort_order))
}

/// L'ordre que montre un ordinateur : les identifiants de ses titres, de haut en bas.
pub fn keep_order(context: &CoreContext, library: &str, state: &BrowseState, ids: &[String]) {
    let name = order_name(library, state).filter(|_| !ids.is_empty());
    if let Some(name) = name.filter(|_| !crate::connectivity::offline_now(context)) {
        write(context, &name, &ids);
    }
}

/// Le même, au lancement suivant ; vide : rien de gardé.
pub fn order_of(context: &CoreContext, library: &str, state: &BrowseState) -> Vec<String> {
    let name = order_name(library, state);
    name.and_then(|name| read(context, &name)).unwrap_or_default()
}

#[cfg(test)]
#[path = "kept_tests.rs"]
mod tests;
