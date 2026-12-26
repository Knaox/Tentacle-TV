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

use super::personal::{PersonalIdentity, RatingMediaType, my_ratings, personal_key};
use super::view_images::{backdrop_url, poster_url};
use super::watch_state::{NextEpisodeResult, format_position};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::sync::both;
use crate::jellyfin::JellyfinError;
use crate::jellyfin::models::MediaItem;
use crate::library::deletion::rights::{allowed_somewhere, read_rights};
use crate::library::features::{DELETE, PERSONAL_RATING};
use crate::library::remote::detail::{MEDIA_ITEM_FIELDS, series_watch_state};
use crate::library::remote::fetch::Remote;
use crate::playback::tracking::{ResumeState, TrackingItem, resume_state};

/// Ce que dit le bouton de lecture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum TitlePlayVerb {
    Play,
    Resume,
    /// Une série vue en entier : son premier épisode.
    Rewatch,
}

/// Ce que « Lire » lance, et comment le dire.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TitlePlay {
    /// Le titre lancé : lui-même, ou l'épisode à suivre d'une série.
    pub item_id: String,
    pub verb: TitlePlayVerb,
    /// « 1:02:03 » : où la lecture reprend.
    pub at: Option<String>,
    /// L'avancement et les minutes restantes ; `null` : rien d'entamé.
    pub resume: Option<ResumeState>,
    /// L'épisode visé, quand c'est une série qu'on lance.
    pub season_number: Option<f64>,
    pub episode_number: Option<f64>,
}

/// La note du compte sur ce titre, et l'identité sous laquelle elle s'écrit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TitleRating {
    pub identity: PersonalIdentity,
    /// 1 à 10 ; `null` : pas encore noté.
    pub score: Option<f64>,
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
    /// L'affiche ; celle de la SÉRIE pour un épisode, comme sur sa carte.
    pub poster_url: Option<String>,
    pub backdrop_url: Option<String>,
    /// `null` : rien ne se lance (une collection, une saison, une série sans épisode).
    pub play: Option<TitlePlay>,
    /// Le titre que Ma liste et le favori visent : la série d'un épisode.
    pub list_target_id: String,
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

/// La clé TMDB d'un titre, telle qu'une note l'attend.
fn tmdb_of(item: &Value) -> Option<f64> {
    let raw = item.pointer("/ProviderIds/Tmdb")?.as_str()?;
    raw.trim()
        .parse::<f64>()
        .ok()
        .filter(|id| *id > 0.0 && id.fract() == 0.0)
}

/// L'identité de note d'un titre (`ratingIdentityForItem`, `episodeRatingIdentityFor`).
pub fn rating_identity(item: &Value, series: Option<&Value>) -> Option<PersonalIdentity> {
    let whole = |media_type, tmdb_id| PersonalIdentity {
        media_type,
        tmdb_id,
        season_number: None,
        episode_number: None,
    };
    match item.get("Type").and_then(Value::as_str)? {
        "Movie" => Some(whole(RatingMediaType::Movie, tmdb_of(item)?)),
        "Series" => Some(whole(RatingMediaType::Series, tmdb_of(item)?)),
        "Episode" => Some(PersonalIdentity {
            media_type: RatingMediaType::Episode,
            tmdb_id: tmdb_of(series?)?,
            season_number: Some(number(item, "ParentIndexNumber")?),
            episode_number: Some(number(item, "IndexNumber")?),
        }),
        _ => None,
    }
}

/// La page de TMDB d'un titre : elle s'ouvre partout, et ne dit rien du serveur de l'utilisateur.
pub fn share_url(item: &Value, series: Option<&Value>) -> Option<String> {
    let page = |kind: &str, id: f64| format!("https://www.themoviedb.org/{kind}/{id}");
    match item.get("Type").and_then(Value::as_str)? {
        "Movie" => Some(page("movie", tmdb_of(item)?)),
        "Series" => Some(page("tv", tmdb_of(item)?)),
        "Episode" => {
            let show = page("tv", tmdb_of(series?)?);
            Some(match (number(item, "ParentIndexNumber"), number(item, "IndexNumber")) {
                (Some(season), Some(episode)) => format!("{show}/season/{season}/episode/{episode}"),
                _ => show,
            })
        }
        _ => None,
    }
}

fn resume_of(item: &Value) -> Option<ResumeState> {
    resume_state(&serde_json::from_value::<TrackingItem>(item.clone()).ok()?)
}

/// La lecture d'un titre qui se lit lui-même.
fn play_itself(item: &Value) -> Option<TitlePlay> {
    let resume = resume_of(item);
    let ticks = item
        .pointer("/UserData/PlaybackPositionTicks")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    Some(TitlePlay {
        item_id: text(item, "Id")?,
        verb: if resume.is_some() {
            TitlePlayVerb::Resume
        } else {
            TitlePlayVerb::Play
        },
        at: resume.is_some().then(|| format_position(ticks as i64)),
        resume,
        season_number: None,
        episode_number: None,
    })
}

/// La lecture d'une série : son épisode à suivre.
pub fn play_series(next: &NextEpisodeResult) -> Option<TitlePlay> {
    let (episode, verb): (&MediaItem, _) = match next {
        NextEpisodeResult::Continue { episode, .. } => (episode, TitlePlayVerb::Resume),
        NextEpisodeResult::Start { episode } | NextEpisodeResult::Next { episode } => (episode, TitlePlayVerb::Play),
        NextEpisodeResult::Completed { first } => (first.as_deref()?, TitlePlayVerb::Rewatch),
    };
    let own = (verb == TitlePlayVerb::Resume)
        .then(|| serde_json::to_value(episode).ok().as_ref().and_then(play_itself))
        .flatten();
    Some(TitlePlay {
        item_id: episode.id.clone(),
        verb,
        at: own.as_ref().and_then(|play| play.at.clone()),
        resume: own.and_then(|play| play.resume),
        season_number: episode.parent_index_number.map(f64::from),
        episode_number: episode.index_number.map(f64::from),
    })
}

/// Un titre avec tout ce que la feuille en dit ; `CanDelete` se demande.
async fn read(remote: &Remote, item_id: &str) -> Result<Value, JellyfinError> {
    let fields = format!("{MEDIA_ITEM_FIELDS},CanDelete");
    remote
        .get(
            &remote.user_path(&format!("Items/{item_id}")),
            &[("Fields", fields.as_str()), ("EnableUserData", "true")],
        )
        .await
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
    let item = read(&remote, item_id).await?;
    let id = text(&item, "Id").ok_or(Refusal("unreadable"))?;
    let kind = text(&item, "Type").unwrap_or_default();
    let series_id = text(&item, "SeriesId");
    let offline = crate::connectivity::offline_now(context);

    // Un épisode tient de sa série son affiche, sa note, Ma liste et le favori.
    let series = match (&*kind, &series_id) {
        ("Episode", Some(series_id)) => read(&remote, series_id).await.ok(),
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
    Ok(TitleSheetView {
        name: text(&item, "Name").unwrap_or_default(),
        series_name: text(&item, "SeriesName"),
        season_number: number(&item, "ParentIndexNumber").filter(|_| kind == "Episode"),
        episode_number: number(&item, "IndexNumber").filter(|_| kind == "Episode"),
        year: number(&item, "ProductionYear"),
        runtime_minutes: runtime.map(|ticks| (ticks / 600_000_000.0).round()),
        season_count: number(&item, "ChildCount").filter(|count| kind == "Series" && *count > 0.0),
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
        poster_url: poster_url(&remote, listed),
        backdrop_url: backdrop_url(&remote, &item),
        play,
        list_target_id: text(listed, "Id").unwrap_or_else(|| id.clone()),
        watchlist: flag(listed, "Likes"),
        favorite: flag(listed, "IsFavorite"),
        watched: flag(&item, "Played"),
        rating: identity.map(|identity| TitleRating { identity, score }),
        can_delete,
        share_url: share_url(&item, series.as_ref()),
        series_id,
        kind,
        id,
    })
}
