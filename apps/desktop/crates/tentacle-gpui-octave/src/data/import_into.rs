//! IMPORTER UN ALBUM dans une playlist — `useImportInto.ts` › `importAlbum`, `playlistFill.ts` (`fillPlaylist`,
//! `albumFillItems`) : tous les titres de l'album, dans l'ordre de l'album, entrent dans une playlist NEUVE (au nom
//! de l'album, renommable ensuite) ou à la FIN d'une playlist existante — par lots de 500 (la création et l'ajout
//! de Jellyfin n'en prennent pas plus). L'état vit hors de la boîte : la fermer laisse travailler, et un avis dit la
//! fin (« Ouvrir »). Seuls les titres de la bibliothèque entrent : le bureau n'ajoute pas un titre d'extension à une
//! playlist (`playlistAdd`), et « Fichiers » attend l'extension qui importe des fichiers.

use gpui::{App, Global};
use serde_json::Value;
use tentacle_client::{Client, MusicCall};
use tentacle_gpui_kit::{components, engine, route, t};

use super::models::Album;
use super::music;

/// Une requête de Jellyfin n'accepte pas plus d'identifiants.
const BATCH: usize = 500;

/// Où vont les titres.
#[derive(Clone)]
pub enum Target {
    /// Une playlist neuve : au nom de l'album, sinon `fallback` (« Import du 24 novembre »).
    New {
        fallback: String,
    },
    Existing {
        playlist_id: String,
        name: String,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Filling,
    Done,
    Failed,
}

#[derive(Clone)]
pub struct Filled {
    pub playlist_id: String,
    pub name: String,
    pub added: usize,
}

/// Où en est l'import (`ImportIntoState`).
#[derive(Clone)]
pub struct IntoState {
    pub phase: Phase,
    /// Le titre de l'album.
    pub label: String,
    pub result: Option<Filled>,
    /// « empty » (aucun titre ne peut entrer) ou « network ».
    pub failure: Option<&'static str>,
}

#[derive(Default)]
struct Imports {
    state: Option<IntoState>,
    /// Les boîtes d'import ouvertes (`openRef` : une boîte rouverte pendant le travail en montre la fin).
    boxes: usize,
}

impl Global for Imports {}

pub fn state(cx: &App) -> Option<IntoState> {
    cx.try_global::<Imports>().and_then(|imports| imports.state.clone())
}

fn set(state: Option<IntoState>, cx: &mut App) {
    cx.default_global::<Imports>().state = state;
    cx.refresh_windows();
}

/// Une boîte d'import s'ouvre ; `box_closed` à sa libération.
pub fn box_opened(cx: &mut App) {
    cx.default_global::<Imports>().boxes += 1;
}

pub fn box_closed(cx: &mut App) {
    let imports = cx.default_global::<Imports>();
    imports.boxes = imports.boxes.saturating_sub(1);
}

fn box_shown(cx: &App) -> bool {
    cx.try_global::<Imports>().is_some_and(|imports| imports.boxes > 0)
}

/// Un import en cours (un seul à la fois).
pub fn busy(cx: &App) -> bool {
    state(cx).is_some_and(|state| state.phase == Phase::Filling)
}

/// Fini (réussi ou non) : on l'oublie.
pub fn reset(cx: &mut App) {
    if state(cx).is_some_and(|state| state.phase != Phase::Filling) {
        set(None, cx);
    }
}

async fn insert(client: &Client, id: &str, items: &[String], at: usize) -> Result<(), String> {
    let call = MusicCall::InsertEntries {
        id: id.to_owned(),
        item_ids: items.to_vec(),
        position: Some(at as f64),
        // À SA place : la tête imposée, jamais le réglage « nouveaux titres en bas » (vague 4L).
        place: (at == 0).then(|| "top".to_owned()),
    };
    music::music(client, call).await.map(|_| ())
}

/// `fillPlaylist` pour des titres de la bibliothèque : la première suite part avec la création.
async fn fill(client: &Client, target: Target, items: &[String], album: &str) -> Result<Filled, String> {
    let mut runs = items.chunks(BATCH);
    let (playlist_id, name, mut at) = match target {
        Target::New { fallback } => {
            let first = runs.next().unwrap_or_default();
            let name = if album.trim().is_empty() {
                fallback
            } else {
                album.to_owned()
            };
            let call = MusicCall::CreatePlaylist {
                name: name.chars().take(200).collect(),
                item_ids: first.to_vec(),
            };
            let created: Value = music::music(client, call).await?;
            let id = created["jellyfinId"].as_str().ok_or("unreadable")?.to_owned();
            let name = created["name"].as_str().map_or(name, str::to_owned);
            (id, name, first.len())
        }
        Target::Existing { playlist_id, name } => {
            let detail = music::playlist(client.clone(), playlist_id.clone()).await?;
            let name = if detail.playlist.name.is_empty() {
                name
            } else {
                detail.playlist.name
            };
            (playlist_id, name, detail.entries.len())
        }
    };
    for run in runs {
        insert(client, &playlist_id, run, at).await?;
        at += run.len();
    }
    Ok(Filled {
        playlist_id,
        name,
        added: items.len(),
    })
}

fn settle(next: IntoState, existing: Option<String>, cx: &mut App) {
    let shown = box_shown(cx);
    engine::invalidate(cx, &engine::QueryKey::new("octave.playlists", &()));
    if let Some(id) = &existing {
        engine::invalidate(cx, &engine::QueryKey::new("octave.playlist", id));
        super::offline_sync::playlist_changed(id, cx);
    }
    super::playlist_add::notify_changed(cx);
    if !shown {
        // La boîte fermée pendant le travail : un avis dit la fin, et mène à la playlist.
        match (&next.phase, &next.result) {
            (Phase::Done, Some(done)) => {
                let path = crate::paths::playlist(&done.playlist_id);
                let said = t!("musicImport:intoDone", count = done.added, name = done.name.clone());
                components::toast::show_with_action(cx, said, t!("musicImport:open"), move |cx| {
                    route::navigate(path.as_str(), cx)
                });
            }
            _ => {
                let key = format!("musicImport:intoFailure.{}", next.failure.unwrap_or("failed"));
                components::toast::show(cx, t!(&key));
            }
        }
        set(None, cx);
        return;
    }
    set(Some(next), cx);
}

/// Importe cet album ; la fin se montre dans la boîte d'import si une est ouverte, sinon dans un avis.
pub fn import_album(album: Album, target: Target, cx: &mut App) {
    if busy(cx) {
        return;
    }
    let label = album.title.clone();
    set(
        Some(IntoState {
            phase: Phase::Filling,
            label: label.clone(),
            result: None,
            failure: None,
        }),
        cx,
    );
    let existing = match &target {
        Target::Existing { playlist_id, .. } => Some(playlist_id.clone()),
        Target::New { .. } => None,
    };
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let full = match album.jellyfin_id.clone() {
            Some(id) => music::album(client.clone(), id).await.ok(),
            None => None,
        };
        // `albumFillItems` : les titres de la bibliothèque, dans l'ordre de l'album.
        let items: Vec<String> = full
            .map(|album| album.tracks)
            .unwrap_or_default()
            .into_iter()
            .filter(|track| track.availability == "library")
            .filter_map(|track| track.jellyfin_id.clone())
            .collect();
        let next = if items.is_empty() {
            IntoState {
                phase: Phase::Failed,
                label,
                result: None,
                failure: Some("empty"),
            }
        } else {
            match fill(&client, target, &items, &album.title).await {
                Ok(done) => IntoState {
                    phase: Phase::Done,
                    label,
                    result: Some(done),
                    failure: None,
                },
                Err(_) => IntoState {
                    phase: Phase::Failed,
                    label,
                    result: None,
                    failure: Some("network"),
                },
            }
        };
        cx.update(|cx| settle(next, existing, cx));
    })
    .detach();
}
