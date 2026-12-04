//! Un FAUX Jellyfin qui tient une playlist comme le vrai : il n'ajoute qu'à la
//! fin, ne double jamais un élément, sert ses entrées par pages.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::tests::{ok, param};
use crate::host::testing::{FakeAnswer, TestHost, json_response, path_and_query};
use crate::host::{HttpMethod, HttpRequest};

pub(super) const PLAYLIST: &str = "ffffffffffffffffffffffffffffffff";

pub(super) fn item_id(n: usize) -> String {
    format!("{n:032x}")
}

#[derive(Default)]
pub(super) struct Shelf {
    pub name: String,
    /// (entrée, élément), dans l'ordre de Jellyfin.
    pub entries: Vec<(String, String)>,
    pub next_entry: usize,
    pub deletes: usize,
    pub appends: usize,
    /// Le n-ième retrait échoue (une panne en route).
    pub fail_delete: Option<usize>,
    /// Jellyfin refuse l'écriture (la playlist d'un autre).
    pub forbidden: bool,
    /// Jellyfin 10.11 (vague 4L) : un retrait RÉPOND avant d'être appliqué — la prochaine lecture l'applique.
    pub lazy: bool,
    pub pending: Vec<String>,
    pub asked_fields: Vec<String>,
}

pub(super) type Fake = Rc<RefCell<Shelf>>;

pub(super) fn fake(host: &TestHost, count: usize) -> Fake {
    let shelf: Fake = Rc::new(RefCell::new(Shelf {
        name: "Route".to_owned(),
        entries: (0..count).map(|n| (format!("e{n}"), item_id(n))).collect(),
        next_entry: count,
        ..Shelf::default()
    }));
    let state = shelf.clone();
    host.http
        .handle(move |request| answer(&mut state.borrow_mut(), request));
    shelf
}

fn answer(shelf: &mut Shelf, request: &HttpRequest) -> Option<FakeAnswer> {
    let full = path_and_query(&request.url);
    let path = full.split('?').next().unwrap_or("");
    let entries_path = format!("/Playlists/{PLAYLIST}/Items");
    let no_content = Some(Ok(json_response(204, "")));
    match request.method {
        HttpMethod::Get if path == format!("/Items/{PLAYLIST}") => ok(json!({
            "Id": PLAYLIST, "Type": "Playlist", "Name": shelf.name, "ChildCount": shelf.entries.len(), "CanDelete": true,
            "Overview": " Pour la route ", "UserData": { "IsFavorite": true },
        })),
        HttpMethod::Get if path == entries_path => {
            let pending = std::mem::take(&mut shelf.pending);
            shelf.entries.retain(|(entry, _)| !pending.contains(entry));
            let start: usize = param(request, "StartIndex")?.parse().ok()?;
            let limit: usize = param(request, "Limit")?.parse().ok()?;
            let fields = param(request, "Fields").unwrap_or_default();
            shelf.asked_fields.push(fields.clone());
            let page: Vec<Value> = shelf
                .entries
                .iter()
                .skip(start)
                .take(limit)
                .map(|(entry, item)| {
                    let mut track = json!({ "Id": item, "PlaylistItemId": entry, "Type": "Audio", "MediaType": "Audio", "Name": format!("Titre {item}") });
                    if fields.contains("MediaSources") {
                        track["MediaSources"] = json!([{ "Container": "flac", "MediaStreams": [{ "Type": "Audio", "Codec": "flac" }] }]);
                    }
                    track
                })
                .collect();
            ok(json!({ "Items": page, "TotalRecordCount": shelf.entries.len(), "StartIndex": start }))
        }
        HttpMethod::Post if path == entries_path => {
            if shelf.forbidden {
                return Some(Ok(json_response(403, "")));
            }
            shelf.appends += 1;
            for item in param(request, "ids")?.split(',') {
                // Un élément déjà présent n'est jamais ajouté deux fois.
                if !shelf.entries.iter().any(|(_, known)| known == item) {
                    shelf.entries.push((format!("e{}", shelf.next_entry), item.to_owned()));
                    shelf.next_entry += 1;
                }
            }
            no_content
        }
        HttpMethod::Delete if path == entries_path => {
            shelf.deletes += 1;
            if shelf.fail_delete == Some(shelf.deletes) {
                return Some(Ok(json_response(500, "")));
            }
            let gone: Vec<String> = param(request, "entryIds")?.split(',').map(str::to_owned).collect();
            if shelf.lazy {
                shelf.pending.extend(gone);
            } else {
                shelf.entries.retain(|(entry, _)| !gone.contains(entry));
            }
            no_content
        }
        HttpMethod::Post if path == "/Playlists" => ok(json!({ "Id": PLAYLIST })),
        HttpMethod::Post if path == format!("/Playlists/{PLAYLIST}") => {
            let body: Value = serde_json::from_slice(request.body.as_deref()?).ok()?;
            shelf.name = body["Name"].as_str()?.to_owned();
            no_content
        }
        HttpMethod::Delete if path == format!("/Items/{PLAYLIST}") => no_content,
        _ => None,
    }
}
