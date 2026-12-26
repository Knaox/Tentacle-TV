//! LEUR PLACE PARMI LES AUTRES : les titres à la demande rejoignent ceux de Jellyfin dans la liste, avant tout filtre
//! et tout tri — une seule liste, où chacun se cherche, se range et se compte pareil.
//!
//! Un titre que Jellyfin a déjà dans la liste n'y paraît pas deux fois : il vient d'arriver, c'est lui qui reste.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::face::AbsentTitle;
use crate::extensions::titles::parse_title_key;
use crate::jellyfin::models::MediaItem;
use crate::library::detail::iso_date::parse_iso_ms;

/// Le filtre d'une liste : ce qui est sur le serveur, ce qui ne l'est pas encore.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "LibraryListPresence")]
pub enum ListPresence {
    #[default]
    All,
    Server,
    OnDemand,
}

/// Combien de titres de chaque côté.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, rename = "LibraryPresenceCounts")]
pub struct PresenceCounts {
    /// Parmi ce que la barre retient (type, recherche, genres…), avant ce filtre-ci.
    pub server: usize,
    pub on_demand: usize,
    /// Les titres à la demande de la liste ENTIÈRE : sans eux, le filtre n'a pas lieu d'être.
    pub on_demand_total: usize,
    /// Le serveur n'a pas dit lesquels : zéro ne veut alors rien dire.
    pub unread: bool,
}

/// Un titre à la demande : son identifiant est une clé TMDB, jamais celui d'un titre de Jellyfin.
pub fn is_absent(item: &MediaItem) -> bool {
    parse_title_key(&item.id).is_some()
}

impl ListPresence {
    pub fn keeps(self, item: &MediaItem) -> bool {
        match self {
            Self::All => true,
            Self::Server => !is_absent(item),
            Self::OnDemand => is_absent(item),
        }
    }
}

pub fn count(kept: &[MediaItem], on_demand_total: usize, unread: bool) -> PresenceCounts {
    let on_demand = kept.iter().filter(|item| is_absent(item)).count();
    PresenceCounts {
        server: kept.len() - on_demand,
        on_demand,
        on_demand_total,
        unread,
    }
}

/// La clé TMDB d'un titre de Jellyfin.
pub fn key_of(item: &MediaItem) -> Option<String> {
    let kind = match item.r#type.as_str() {
        "Movie" => "movie",
        "Series" => "tv",
        _ => return None,
    };
    let id = item.provider_id("Tmdb").or_else(|| item.provider_id("tmdb"))?;
    Some(format!("{kind}:{id}"))
}

/// Les deux listes n'en font qu'une, du plus récent au plus ancien : l'arrivée d'un titre dans la bibliothèque, le jour
/// où un absent a été gardé. Un absent sans date suit celui d'avant ; les premiers sans date ouvrent la liste.
pub fn merged(items: Vec<MediaItem>, absents: Vec<AbsentTitle>) -> Vec<MediaItem> {
    if absents.is_empty() {
        return items;
    }
    let here: HashSet<String> = items.iter().filter_map(key_of).collect();
    let mut out = Vec::with_capacity(items.len() + absents.len());
    let mut items = items.into_iter().peekable();
    let mut last = None;
    for absent in absents {
        if here.contains(&absent.face.key) {
            continue;
        }
        last = absent.added_at.or(last);
        while let (Some(at), Some(item)) = (last, items.peek()) {
            let newer = item.date_created.as_deref().and_then(parse_iso_ms) > Some(at);
            if !newer {
                break;
            }
            out.extend(items.next());
        }
        out.push(absent.face.item());
    }
    out.extend(items);
    out
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::super::face::AbsentFace;
    use super::*;

    fn item(id: &str, tmdb: &str, created: &str) -> MediaItem {
        MediaItem {
            id: id.into(),
            r#type: "Movie".into(),
            provider_ids: Some(BTreeMap::from([("Tmdb".to_owned(), tmdb.to_owned())])),
            date_created: Some(created.into()),
            ..MediaItem::default()
        }
    }

    fn absent(key: &str, added_at: Option<i64>) -> AbsentTitle {
        AbsentTitle {
            face: AbsentFace {
                key: key.into(),
                title: key.into(),
                ..AbsentFace::default()
            },
            added_at,
        }
    }

    fn ids(items: &[MediaItem]) -> Vec<&str> {
        items.iter().map(|item| item.id.as_str()).collect()
    }

    fn library() -> Vec<MediaItem> {
        vec![
            item("neuf", "1", "2026-12-20T00:00:00Z"),
            item("vieux", "2", "2020-01-01T00:00:00Z"),
        ]
    }

    #[test]
    fn a_title_kept_today_comes_first_and_an_old_one_takes_its_place() {
        let at = parse_iso_ms("2026-12-24T00:00:00Z");
        let between = parse_iso_ms("2024-06-01T00:00:00Z");
        let list = merged(library(), vec![absent("movie:9", at), absent("tv:8", between)]);
        assert_eq!(ids(&list), ["movie:9", "neuf", "tv:8", "vieux"]);
    }

    #[test]
    fn without_a_date_they_keep_the_order_the_server_gave() {
        let list = merged(library(), vec![absent("movie:9", None), absent("movie:8", None)]);
        assert_eq!(ids(&list), ["movie:9", "movie:8", "neuf", "vieux"]);
    }

    #[test]
    fn a_title_that_has_arrived_is_there_once() {
        let list = merged(library(), vec![absent("movie:2", None), absent("tv:2", None)]);
        assert_eq!(ids(&list), ["tv:2", "neuf", "vieux"], "la série 2 n'est pas le film 2");
        assert_eq!(ids(&merged(library(), Vec::new())), ["neuf", "vieux"]);
    }

    #[test]
    fn the_filter_splits_the_list_in_two() {
        let list = merged(library(), vec![absent("movie:9", None)]);
        assert_eq!(
            count(&list, 1, false),
            PresenceCounts {
                server: 2,
                on_demand: 1,
                on_demand_total: 1,
                unread: false
            }
        );
        let kept = |presence: ListPresence| list.iter().filter(|item| presence.keeps(item)).count();
        assert_eq!(
            (
                kept(ListPresence::All),
                kept(ListPresence::Server),
                kept(ListPresence::OnDemand)
            ),
            (3, 2, 1)
        );
    }
}
