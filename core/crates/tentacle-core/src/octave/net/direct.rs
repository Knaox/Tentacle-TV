//! La musique EN DIRECT : Jellyfin, avec le jeton de l'utilisateur — ses
//! droits (bibliothèques visibles, contrôle parental), Jellyfin les applique
//! lui-même. Les réponses prennent la forme du contrat par les règles du
//! serveur (`library/`), pour qu'un client n'y voie aucune différence.
//!
//! Ce que le direct ne fait pas comme le serveur, faute d'index et de base :
//! - toute la musique que le compte voit, pas une bibliothèque dédiée (l'état
//!   en nomme une : la première par son nom) ;
//! - « Titres likés » dans l'ordre d'entrée dans la bibliothèque (Jellyfin ne
//!   date pas un favori) ;
//! - le gain d'un titre : celui que Jellyfin a mesuré, pas ses tags ;
//! - l'accueil sans suggestions, la recherche classée par Jellyfin (`direct_home.rs`).

use serde_json::{Value, json};

use super::MusicCall;
use super::direct_home::{home, search};
use super::direct_lists;
use super::direct_media::{playback, source};
use super::direct_offline;
use super::direct_people::{artist, artists, liked, set_favorite};
use super::direct_playlists;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::JellyfinClient;
use crate::octave::js;
use crate::octave::library::mapping::{MusicRow, row_from_item};
use crate::octave::library::paging::{clamp_limit, next_cursor, parse_cursor};
use crate::octave::library::to_music::{ArtFrom, ViewContext, to_album, to_track};
use crate::octave::library::{is_jellyfin_id, normalize_id};
use crate::text::js_trim;

pub(super) const NOT_FOUND: Refusal = Refusal("octave_not_found");
pub(super) const INVALID: Refusal = Refusal("octave_invalid_input");
pub(super) const UNSUPPORTED: Refusal = Refusal("octave_direct_unsupported");

/// Les images d'une liste : la pochette seule.
pub(super) const IMAGES: [(&str, &str); 4] = [
    ("EnableUserData", "true"),
    ("EnableImages", "true"),
    ("ImageTypeLimit", "1"),
    ("EnableImageTypes", "Primary"),
];
/// Ce qu'un titre demande en plus : ses identifiants, et le format vrai de son fichier.
pub(super) const TRACK_FIELDS: &str = "ProviderIds,MediaSources";
pub(super) const ALBUM_FIELDS: &str = "ProviderIds,ChildCount";
/// Au-delà, la description d'un album est coupée (`ALBUM_DESCRIPTION_MAX`).
const ALBUM_DESCRIPTION_MAX: usize = 4_000;

pub(super) struct Direct {
    pub jellyfin: JellyfinClient,
    pub user_id: String,
    /// Les attentes entre deux écritures d'une playlist (`direct_entries.rs`).
    pub timers: crate::host::Timers,
}

impl Direct {
    /// D'où se servent les pochettes : CE Jellyfin, en adresse absolue.
    pub(super) fn art(&self) -> ArtFrom<'_> {
        ArtFrom::Jellyfin {
            base: &self.jellyfin.access().base_url,
        }
    }

    /// L'habit du direct : la pochette par Jellyfin, le favori lu sur l'élément.
    pub(super) fn view(&self) -> ViewContext<'_> {
        ViewContext {
            favorites: None,
            artist_mbids: None,
            art: self.art(),
        }
    }

    pub(super) fn tracks(&self, items: &[Value]) -> Vec<Value> {
        let view = self.view();
        rows(items, "track").iter().map(|row| to_track(row, &view)).collect()
    }

    pub(super) fn new(context: &CoreContext) -> Result<Self, Refusal> {
        Ok(Self {
            jellyfin: context.jellyfin()?,
            user_id: context.session.user_id().ok_or(Refusal("no_session"))?,
            timers: context.timers.clone(),
        })
    }

    /// Une page d'éléments, au nom du compte : ses éléments, et leur nombre total.
    pub(super) async fn items(&self, path: &str, query: &[(&str, &str)]) -> Result<(Vec<Value>, usize), Refusal> {
        let mut full: Vec<(&str, &str)> = vec![("userId", self.user_id.as_str())];
        full.extend_from_slice(query);
        let page: Value = self.jellyfin.get(path, &full).await?;
        let items = page.get("Items").and_then(Value::as_array).cloned().unwrap_or_default();
        let total = page
            .get("TotalRecordCount")
            .and_then(Value::as_u64)
            .map_or(items.len(), |total| total as usize);
        Ok((items, total))
    }

    /// Un élément vu PAR ce compte ; un identifiant illisible ou un élément caché : introuvable.
    pub(super) async fn item(&self, id: &str, fields: &str) -> Result<Value, Refusal> {
        if !is_jellyfin_id(id) {
            return Err(NOT_FOUND);
        }
        let path = format!("/Items/{}", normalize_id(id));
        let found = self
            .jellyfin
            .get::<Value>(&path, &[("userId", self.user_id.as_str()), ("Fields", fields)])
            .await;
        found.map_err(|error| {
            if error.status() == Some(404) {
                NOT_FOUND
            } else {
                Refusal(error.code())
            }
        })
    }
}

pub(super) fn rows(items: &[Value], kind: &str) -> Vec<MusicRow> {
    items
        .iter()
        .filter_map(row_from_item)
        .filter(|row| row.kind == kind)
        .collect()
}

pub(super) fn with_common<'a>(query: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    query.iter().copied().chain(IMAGES).collect()
}

async fn status(direct: &Direct) -> Result<Value, Refusal> {
    let (views, _) = direct.items("/UserViews", &[]).await?;
    let mut libraries: Vec<(String, String)> = views
        .iter()
        .filter(|view| js::text(view.get("CollectionType")).is_some_and(|kind| kind.eq_ignore_ascii_case("music")))
        .filter_map(|view| {
            Some((
                js::text(view.get("Name")).unwrap_or("").to_owned(),
                normalize_id(js::text(view.get("Id")).filter(|id| !id.is_empty())?),
            ))
        })
        .collect();
    // La première par son nom (le serveur compare selon la langue de sa machine ; ici, sans casse).
    libraries.sort_by_key(|(name, id)| (name.to_lowercase(), id.clone()));
    let Some((_, library_id)) = libraries.into_iter().next() else {
        return Ok(json!({ "available": false, "libraryId": null, "indexReady": true, "trackCount": 0 }));
    };
    let counted = [
        ("IncludeItemTypes", "Audio"),
        ("Recursive", "true"),
        ("Limit", "0"),
        ("EnableTotalRecordCount", "true"),
    ];
    let (_, track_count) = direct.items("/Items", &counted).await?;
    Ok(json!({ "available": true, "libraryId": library_id, "indexReady": true, "trackCount": track_count }))
}

async fn albums(
    direct: &Direct,
    cursor: Option<&str>,
    limit: Option<&Value>,
    sort: Option<&str>,
) -> Result<Value, Refusal> {
    let (offset, limit) = (parse_cursor(cursor), clamp_limit(limit, 50, 200));
    let (sort_by, sort_order) = match sort {
        Some("recent") => ("DateCreated,SortName", "Descending,Ascending"),
        Some("year") => ("ProductionYear,SortName", "Descending,Ascending"),
        _ => ("SortName", "Ascending"),
    };
    let (start, size) = (offset.to_string(), limit.to_string());
    let query = with_common(&[
        ("IncludeItemTypes", "MusicAlbum"),
        ("Recursive", "true"),
        ("SortBy", sort_by),
        ("SortOrder", sort_order),
        ("StartIndex", &start),
        ("Limit", &size),
        ("Fields", ALBUM_FIELDS),
        ("EnableTotalRecordCount", "true"),
    ]);
    let (items, total) = direct.items("/Items", &query).await?;
    let view = direct.view();
    let albums: Vec<Value> = rows(&items, "album").iter().map(|row| to_album(row, &view)).collect();
    Ok(json!({ "items": albums, "total": total, "cursor": next_cursor(offset, limit, total) }))
}

/// La description d'un album (`descriptionOf`) : fins de ligne unifiées, bords retirés, bornée.
fn description_of(overview: Option<&str>) -> Option<String> {
    let unified = overview.unwrap_or("").replace("\r\n", "\n").replace('\r', "\n");
    let text = js_trim(&unified);
    if text.is_empty() {
        return None;
    }
    if js::utf16_len(text) <= ALBUM_DESCRIPTION_MAX {
        return Some(text.to_owned());
    }
    let cut = js::utf16_prefix(text, ALBUM_DESCRIPTION_MAX - 1);
    Some(format!("{}…", cut.trim_end_matches(crate::text::is_js_whitespace)))
}

async fn album(direct: &Direct, id: &str) -> Result<Value, Refusal> {
    let item = direct.item(id, "ProviderIds,ChildCount,Overview").await?;
    let row = row_from_item(&item)
        .filter(|row| row.kind == "album")
        .ok_or(NOT_FOUND)?;
    let query = with_common(&[
        ("ParentId", row.id.as_str()),
        ("IncludeItemTypes", "Audio"),
        ("Recursive", "true"),
        ("SortBy", "ParentIndexNumber,IndexNumber,SortName"),
        ("Fields", TRACK_FIELDS),
    ]);
    let (items, _) = direct.items("/Items", &query).await?;
    let tracks = direct.tracks(&items);
    let total_ms: i64 = tracks.iter().filter_map(|track| track["durationMs"].as_i64()).sum();
    let mut album = to_album(&row, &direct.view());
    album["trackCount"] = json!(tracks.len());
    // `somme || durée de l'album` : zéro vaut « rien ».
    album["durationMs"] = if total_ms != 0 {
        json!(total_ms)
    } else {
        json!(row.duration_ms)
    };
    album["description"] = json!(description_of(js::text(item.get("Overview"))));
    album["tracks"] = Value::Array(tracks);
    Ok(album)
}

pub(super) async fn run(context: &CoreContext, call: MusicCall) -> Result<Value, Refusal> {
    let direct = Direct::new(context)?;
    match call {
        MusicCall::Status => status(&direct).await,
        MusicCall::Albums { cursor, limit, sort } => {
            albums(&direct, cursor.as_deref(), limit.as_ref(), sort.as_deref()).await
        }
        MusicCall::Album { id } => album(&direct, &id).await,
        MusicCall::Artists { cursor, limit } => artists(&direct, cursor.as_deref(), limit.as_ref()).await,
        MusicCall::Artist { id } => artist(&direct, &id).await,
        MusicCall::Home => home(&direct).await,
        MusicCall::Search { q, limit } => {
            let started = context.now_ms();
            let mut found = search(&direct, &q, &limit).await?;
            found["tookMs"] = json!(context.now_ms() - started);
            Ok(found)
        }
        MusicCall::Liked { cursor, limit } => liked(&direct, cursor.as_deref(), limit.as_ref()).await,
        MusicCall::SetFavorite { id, favorite } => set_favorite(&direct, &id, favorite).await,
        MusicCall::Source { id } => source(&direct, &id).await,
        MusicCall::Playback {
            item_id,
            position_ms,
            event,
            ..
        } => playback(&direct, &item_id, position_ms, &event).await,
        MusicCall::ListPrefs { key } => direct_lists::list_prefs(context, &key).await,
        MusicCall::SaveListPrefs { key, prefs } => direct_lists::save_list_prefs(context, &direct, &key, &prefs).await,
        MusicCall::Shelves => direct_lists::shelves(context, &direct).await,
        MusicCall::ShelfFavorite { request } => direct_lists::shelf_favorite(&direct, &request).await,
        MusicCall::ShelfOrder { section, keys } => direct_lists::shelf_order(context, &section, &json!(keys)).await,
        MusicCall::OfflinePlan { ids } => direct_offline::offline_plan(&direct, &ids).await,
        playlist_call => direct_playlists::run(&direct, playlist_call).await,
    }
}
