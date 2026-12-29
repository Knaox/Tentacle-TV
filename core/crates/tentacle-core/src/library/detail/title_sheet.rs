//! LA FEUILLE D'UN TITRE (appui long), et les gestes de sa fiche : ce que « Lire » lance, l'état de
//! Ma liste, du favori et du vu, la note du compte, le droit de supprimer — UNE réponse, prête.
//!
//! Trois règles que chaque app réécrivait :
//! - Ma liste et le favori d'un ÉPISODE visent sa série ; « vu » ne marque que ce qu'on a désigné ;
//! - la note d'un épisode se range sous la clé TMDB de sa série, sa saison et son numéro ;
//! - une série se lance par l'épisode à suivre ; vue en entier, elle se revoit depuis son premier.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::fiche_words::sheet_note;
use super::personal::{PersonalIdentity, my_ratings, personal_key, stars_of};
use super::title_identity::{rating_identity, share_url};
use super::title_play::{TitlePlay, marked, play_itself, play_series};
use super::view_images::{backdrop_url, poster_url};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::sync::both;
use crate::library::deletion::rights::{allowed_somewhere, read_rights};
use crate::library::features::{DELETE, PERSONAL_RATING};
use crate::library::remote::detail::{series_watch_state, whole_title};
use crate::library::remote::fetch::Remote;
use crate::library::search::search_labels::SearchText;
use crate::watch_together::title_action::is_watchable;

/// La note du compte sur ce titre, et l'identité sous laquelle elle s'écrit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TitleRating {
    pub identity: PersonalIdentity,
    /// 1 à 10 ; `null` : pas encore noté.
    pub score: Option<f64>,
    /// La même en étoiles entières, 0 à 5.
    pub stars: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TitleSheetView {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub series_id: Option<String>,
    pub series_name: Option<String>,
    pub season_number: Option<f64>,
    pub episode_number: Option<f64>,
    pub year: Option<f64>,
    pub runtime_minutes: Option<f64>,
    pub season_count: Option<f64>,
    pub genres: Vec<String>,
    /// Sous le nom : « 2012 », « 12 min », « Science-fiction » ; un épisode, sa place dans sa série.
    pub note: Vec<SearchText>,
    /// Il peut se regarder à plusieurs.
    pub together: bool,
    /// L'affiche ; celle de la SÉRIE pour un épisode, comme sur sa carte.
    pub poster_url: Option<String>,
    pub backdrop_url: Option<String>,
    /// `null` : rien ne se lance (une collection, une saison, une série sans épisode).
    pub play: Option<TitlePlay>,
    /// Le même, une fois « vu » touché : sa reprise s'efface ; l'épisode à suivre d'une série, lui, se relit.
    pub play_marked: Option<TitlePlay>,
    /// Le titre que Ma liste et le favori visent : la série d'un épisode.
    pub list_target_id: String,
    /// Ma liste et le favori s'écrivent ici ; hors ligne, non : l'appareil ne tient que « vu ».
    pub can_list: bool,
    pub watchlist: bool,
    pub favorite: bool,
    pub watched: bool,
    /// `null` : ce titre ne se note pas (sans clé TMDB, ou la fonction n'existe pas ici).
    pub rating: Option<TitleRating>,
    /// Ce compte peut le supprimer de la bibliothèque.
    pub can_delete: bool,
    /// La page publique du titre, à partager ; `null` sans clé TMDB.
    pub share_url: Option<String>,
}

fn text(item: &Value, field: &str) -> Option<String> {
    let text = item.get(field).and_then(Value::as_str)?.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

fn number(item: &Value, field: &str) -> Option<f64> {
    item.get(field).and_then(Value::as_f64)
}

fn flag(item: &Value, field: &str) -> bool {
    item.pointer(&format!("/UserData/{field}")).and_then(Value::as_bool) == Some(true)
}

/// La note déjà posée. Une liste de notes en panne n'emporte pas la feuille : le titre se dit « pas noté ».
pub(crate) async fn score_of(context: &CoreContext, identity: Option<&PersonalIdentity>) -> Option<f64> {
    let key = personal_key(identity?);
    let same = |entry: &super::personal::RatingEntry| {
        personal_key(&PersonalIdentity {
            media_type: entry.media_type,
            tmdb_id: entry.tmdb_id,
            season_number: Some(entry.season_number),
            episode_number: Some(entry.episode_number),
        }) == key
    };
    my_ratings(context)
        .await
        .ok()?
        .into_iter()
        .find(same)
        .map(|entry| entry.score)
}

pub async fn title_sheet(context: &CoreContext, item_id: &str) -> Result<TitleSheetView, Refusal> {
    let remote = Remote::open(context)?;
    let item = whole_title(context, &remote, item_id).await?;
    let id = text(&item, "Id").ok_or(Refusal("unreadable"))?;
    let kind = text(&item, "Type").unwrap_or_default();
    let series_id = text(&item, "SeriesId");
    let offline = crate::connectivity::offline_now(context);

    // Un épisode tient de sa série son affiche, sa note, Ma liste et le favori.
    let series = match (&*kind, &series_id) {
        ("Episode", Some(series_id)) => whole_title(context, &remote, series_id).await.ok(),
        _ => None,
    };
    let rateable = !offline && context.capabilities.provider_of(&PERSONAL_RATING, context).is_some();
    let identity = rating_identity(&item, series.as_ref()).filter(|_| rateable);
    let asks_delete = !offline && item.get("CanDelete").and_then(Value::as_bool) == Some(true);
    let play = async {
        match &*kind {
            "Series" => series_watch_state(&remote, &id)
                .await
                .ok()
                .as_ref()
                .and_then(play_series),
            "Movie" | "Episode" | "Video" | "MusicVideo" => play_itself(&item),
            _ => None,
        }
    };
    let can_delete = async {
        asks_delete
            && read_rights(context, &DELETE)
                .await
                .is_ok_and(|rights| allowed_somewhere(&rights))
    };
    let ((play, score), can_delete) = both(both(play, score_of(context, identity.as_ref())), can_delete).await;

    let listed = series.as_ref().unwrap_or(&item);
    let runtime = number(&item, "RunTimeTicks").filter(|ticks| *ticks > 0.0);
    let season_count = number(&item, "ChildCount").filter(|count| kind == "Series" && *count > 0.0);
    let mut view = TitleSheetView {
        name: text(&item, "Name").unwrap_or_default(),
        series_name: text(&item, "SeriesName"),
        season_number: number(&item, "ParentIndexNumber").filter(|_| kind == "Episode"),
        episode_number: number(&item, "IndexNumber").filter(|_| kind == "Episode"),
        year: number(&item, "ProductionYear"),
        runtime_minutes: runtime.map(|ticks| (ticks / 600_000_000.0).round()),
        season_count,
        note: Vec::new(),
        play_marked: None,
        together: is_watchable(&kind),
        genres: item
            .get("Genres")
            .and_then(Value::as_array)
            .map(|genres| {
                genres
                    .iter()
                    .filter_map(|genre| genre.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default(),
        // Hors ligne, une image que l'appareil n'a pas rend une adresse vide : pas d'image.
        poster_url: poster_url(&remote, listed).filter(|url| !url.is_empty()),
        backdrop_url: backdrop_url(&remote, &item).filter(|url| !url.is_empty()),
        play: play.map(|play| play.said(season_count)),
        list_target_id: text(listed, "Id").unwrap_or_else(|| id.clone()),
        can_list: !offline,
        watchlist: flag(listed, "Likes"),
        favorite: flag(listed, "IsFavorite"),
        watched: flag(&item, "Played"),
        rating: identity.map(|identity| TitleRating {
            identity,
            score,
            stars: stars_of(score),
        }),
        can_delete,
        share_url: share_url(&item, series.as_ref()),
        series_id,
        kind,
        id,
    };
    view.note = sheet_note(&view);
    view.play_marked = view.play.clone().map(|play| marked(play, &view.id, season_count));
    Ok(view)
}
