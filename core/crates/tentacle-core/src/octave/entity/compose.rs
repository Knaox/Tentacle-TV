//! LA VUE D'UNE PAGE, tirée de la réponse du contrat. PURE.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::album::{NotePart, disc_of, in_disc_order, long_date, notes};
use super::mix::{EntityMix, mix_of};
use super::{EntityAsk, EntityKind};
use crate::octave::js;
use crate::octave::mode::paths::entity_target;
use crate::octave::pages::releases::{ReleaseFacts, group_releases};

/// Titres phares d'un artiste : cinq montrés, dix au plus (`artistModel.ts`).
const ARTIST_TOP_FOLDED: usize = 5;
const ARTIST_TOP_MAX: usize = 10;

/// Un disque d'un album qui en a plusieurs, et le rang de son premier titre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveDiscStart")]
pub struct DiscStart {
    pub disc: u32,
    pub at: usize,
}

/// Une durée arrondie à la minute (« 47 min », « 1 h 12 min »).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveEntityLength")]
pub struct EntityLength {
    #[ts(type = "number")]
    pub hours: i64,
    #[ts(type = "number")]
    pub minutes: i64,
}

/// Les parutions d'un artiste d'une même sorte : « albums », « singles », « compilations », « live », « other ».
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveReleaseShelf")]
pub struct ReleaseShelf {
    pub group: String,
    #[ts(type = "Array<Record<string, unknown>>")]
    pub albums: Vec<Value>,
}

/// Une page. `item` et ses rangées ont la forme du contrat de musique (`MusicAlbum`, `MusicArtist`, `ExternalMusicPlaylist`,
/// `ExternalMusicMoodMix`, `MusicHomeMix`) ; ses titres et ses parutions en sortent, rangés.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveEntityView")]
pub struct EntityView {
    #[ts(type = "Record<string, unknown>")]
    pub item: Value,
    pub title: String,
    pub artwork_url: Option<String>,
    /// L'image dont la page prend les couleurs.
    pub face: Option<String>,
    /// D'où joue sa liste.
    pub context_id: String,
    /// Dans l'ordre où ils se montrent et se jouent.
    #[ts(type = "Array<Record<string, unknown>>")]
    pub tracks: Vec<Value>,
    /// Combien s'en montrent d'abord ; `null` : tous.
    pub folded: Option<usize>,
    /// Vide : un seul disque.
    pub discs: Vec<DiscStart>,
    /// « 12 titres ».
    pub count: i64,
    /// « 48 min » ; `null` : elle ne se sait pas.
    pub length: Option<EntityLength>,
    /// Combien de ces titres la bibliothèque a, sur une page d'ailleurs.
    pub owned: usize,
    /// L'album de la bibliothèque qui EST celui-ci, en entier : la page s'y rend.
    pub library_album: Option<String>,
    /// Ses artistes, et la page du premier qui en a une.
    pub byline: String,
    pub artist_target: Option<String>,
    pub year: Option<String>,
    /// Sa sortie, en toutes lettres.
    pub released: Option<String>,
    pub notes: Vec<Vec<NotePart>>,
    pub releases: Vec<ReleaseShelf>,
    pub release_count: usize,
    pub mix: Option<EntityMix>,
}

fn text(value: &Value) -> Option<String> {
    value.as_str().filter(|text| !text.is_empty()).map(str::to_owned)
}

/// Une liste sortie de la réponse.
fn take(item: &mut Value, name: &str) -> Vec<Value> {
    let list = item.as_object_mut().and_then(|fields| fields.remove(name));
    match list {
        Some(Value::Array(list)) => list,
        _ => Vec::new(),
    }
}

/// La page d'un album ou d'un artiste (`entityTarget`) : celle de la bibliothèque, sinon celle de l'extension.
pub(crate) fn target_of(item: &Value) -> Option<String> {
    let external = &item["external"];
    let external = external["pluginId"].as_str().zip(external["id"].as_str());
    entity_target(item["jellyfinId"].as_str(), external)
}

/// `totalDurationParts` ; rien pour une durée nulle ou inconnue.
pub(in crate::octave) fn length_of(ms: f64) -> Option<EntityLength> {
    #[allow(clippy::cast_possible_truncation)]
    let minutes = js::js_round(ms / 60_000.0) as i64;
    (ms > 0.0).then_some(EntityLength {
        hours: minutes / 60,
        minutes: minutes % 60,
    })
}

fn discs_of(tracks: &[Value]) -> Vec<DiscStart> {
    let mut discs: Vec<DiscStart> = Vec::new();
    let mut last = None;
    for (at, track) in tracks.iter().enumerate() {
        let disc = disc_of(track);
        if last != Some(disc) {
            last = Some(disc);
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            discs.push(DiscStart { disc: disc as u32, at });
        }
    }
    if discs.len() > 1 { discs } else { Vec::new() }
}

fn owned_count(tracks: &[Value]) -> usize {
    tracks.iter().filter(|track| track["availability"] == "library").count()
}

/// Les parutions rangées par type, de la plus récente à la plus ancienne.
fn shelves_of(albums: &[Value]) -> Vec<ReleaseShelf> {
    let facts: Vec<ReleaseFacts> = albums
        .iter()
        .map(|album| ReleaseFacts {
            kind: album["kind"].as_str().map(str::to_owned),
            release_date: album["releaseDate"].as_str().map(str::to_owned),
            year: album["year"].as_f64(),
        })
        .collect();
    group_releases(&facts)
        .into_iter()
        .map(|group| ReleaseShelf {
            group: group.group,
            albums: group
                .indices
                .into_iter()
                .filter_map(|index| albums.get(index).cloned())
                .collect(),
        })
        .collect()
}

fn artists_of(item: &Value) -> &[Value] {
    item["artists"].as_array().map_or(&[], Vec::as_slice)
}

/// Le nom, l'image, et d'où joue sa liste.
fn head_of(ask: &EntityAsk, item: &Value, mix: Option<&EntityMix>) -> (Option<String>, Option<String>, String) {
    let id = &ask.id;
    match ask.kind {
        EntityKind::Album => (text(&item["title"]), text(&item["artworkUrl"]), format!("album:{id}")),
        EntityKind::Artist => (text(&item["name"]), text(&item["imageUrl"]), format!("artist:{id}")),
        EntityKind::Playlist => (
            text(&item["title"]),
            text(&item["artworkUrl"]),
            format!("playlist:{id}"),
        ),
        EntityKind::Mood => {
            let mood = &item["mood"];
            let artwork = text(&item["artworkUrl"]).or_else(|| text(&mood["artworkUrl"]));
            (text(&mood["name"]), artwork, format!("mood:{id}"))
        }
        EntityKind::HomeMix => (
            None,
            mix.and_then(|mix| mix.covers.first().map(|cover| cover.url.clone())),
            format!("home:mix:{id}"),
        ),
    }
}

pub(super) fn compose(ask: &EntityAsk, mut item: Value) -> EntityView {
    let lang = ask.lang.as_str();
    let mut tracks = match ask.kind {
        EntityKind::Album => in_disc_order(take(&mut item, "tracks")),
        EntityKind::Artist => take(&mut item, "topTracks"),
        _ => take(&mut item, "tracks"),
    };
    let albums = take(&mut item, "albums");
    let is_album = ask.kind == EntityKind::Album;
    if ask.kind == EntityKind::Artist {
        tracks.truncate(ARTIST_TOP_MAX);
    }
    let mix = (ask.kind == EntityKind::HomeMix).then(|| mix_of(&item, &tracks));
    let (title, artwork_url, context_id) = head_of(ask, &item, mix.as_ref());
    let summed = || {
        tracks
            .iter()
            .filter_map(|track| track["durationMs"].as_f64())
            .sum::<f64>()
    };
    let counted = item["trackCount"].as_i64().filter(|_| is_album);
    let long = item["durationMs"].as_f64().filter(|_| is_album);
    let first_cover = albums.first().and_then(|album| text(&album["artworkUrl"]));
    // Un album de la bibliothèque est à elle en entier : rien à en dire.
    let from_elsewhere = !is_album || item["jellyfinId"].is_null();
    let artists = artists_of(&item);
    let released = item["releaseDate"].as_str();
    EntityView {
        title: title.unwrap_or_default(),
        face: artwork_url.clone().or(first_cover),
        artwork_url,
        context_id,
        folded: (ask.kind == EntityKind::Artist).then_some(ARTIST_TOP_FOLDED),
        discs: if is_album { discs_of(&tracks) } else { Vec::new() },
        count: counted.unwrap_or(tracks.len() as i64),
        length: length_of(long.unwrap_or_else(summed)),
        owned: if from_elsewhere { owned_count(&tracks) } else { 0 },
        library_album: text(&item["libraryAlbumId"]),
        byline: artists
            .iter()
            .filter_map(|artist| artist["name"].as_str())
            .collect::<Vec<_>>()
            .join(", "),
        artist_target: artists.iter().find_map(target_of),
        year: item["year"]
            .as_i64()
            .map(|year| year.to_string())
            .or_else(|| released.map(|date| js::utf16_prefix(date, 4).to_owned())),
        released: long_date(released, lang).filter(|_| is_album),
        notes: if is_album {
            notes(item["description"].as_str())
        } else {
            Vec::new()
        },
        release_count: albums.len(),
        releases: shelves_of(&albums),
        mix,
        tracks,
        item,
    }
}
