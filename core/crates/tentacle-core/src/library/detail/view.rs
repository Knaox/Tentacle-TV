//! LE MODÈLE DE LA FICHE, prêt à afficher (N1) : ce que l'en-tête de
//! `apps/web/src/pages/MediaDetail.tsx` montre — titre, logo, faits (année,
//! durée, classement, notes), genres, studios, accroche, résumé, la
//! distribution, les données du compte et les ADRESSES des images (fond,
//! affiche, logo, photos), par la route de la session (jamais de jeton dans
//! une adresse). L'écran Dioxus ne lit que ce modèle.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::bill::{BillLine, BillShape, bill};
use super::cast_credits::{ACTORS_MAX, CastCredits, cast_credits};
use super::fiche_words::{FactLine, facts, headline};
use super::title_play::{TitlePlay, play_itself};
use super::view_facts::{FicheFacts, fiche_facts};
use super::view_gallery::{FicheImage, fiche_gallery};
use super::view_images::{backdrop_url, halo_url, logo_url, person_url, poster_url};
use super::view_meta::{FicheMeta, fiche_meta};
use super::view_parts::{self, TitleStates};
use super::watch_state::{format_episode_code_padded, format_position};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::remote::detail::whole_title;
use crate::library::remote::fetch::Remote;
use crate::library::search::search_labels::SearchText;
use crate::playback::tracking::{ResumeState, TrackingItem, resume_state};
use crate::watch_together::title_action::is_watchable;

/// Au plus autant de personnes dans la rangée « Distribution ».
pub const CAST_MAX: usize = 30;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "LibraryFichePerson")]
pub struct FichePerson {
    pub id: String,
    pub name: String,
    /// Le rôle joué, ou le métier (`Director`, `Writer`…).
    pub role: Option<String>,
    pub kind: Option<String>,
    pub image_url: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "LibraryFicheUserData")]
pub struct FicheUserData {
    pub played: bool,
    pub favorite: bool,
    /// Ma liste (`Likes`).
    pub watchlist: bool,
    pub progress_percent: f64,
    /// « 1:02:03 » — où reprendre ; `null` : rien d'entamé.
    pub resume_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "LibraryFicheView")]
pub struct FicheView {
    pub id: String,
    /// `Movie`, `Series`, `Episode`, `Season`, `BoxSet`…
    pub kind: String,
    pub name: String,
    pub original_title: Option<String>,
    pub series_id: Option<String>,
    pub series_name: Option<String>,
    pub season_id: Option<String>,
    /// « S01E02 » d'un épisode.
    pub episode_code: Option<String>,
    pub year: Option<f64>,
    pub end_year: Option<f64>,
    pub runtime_minutes: Option<f64>,
    pub official_rating: Option<String>,
    pub community_rating: Option<f64>,
    pub critic_rating: Option<f64>,
    pub genres: Vec<String>,
    pub studios: Vec<String>,
    pub tagline: Option<String>,
    pub overview: Option<String>,
    pub status: Option<String>,
    pub backdrop_url: Option<String>,
    /// La source de la lueur de raccord (`HeroAmbilight`) : le décor réduit à 128 de large.
    pub halo_url: Option<String>,
    pub poster_url: Option<String>,
    pub logo_url: Option<String>,
    /// L'affiche est-elle une vignette 16:9 (un épisode) ?
    pub poster_wide: bool,
    pub people: Vec<FichePerson>,
    /// Le générique, une carte par personne : l'équipe, puis la distribution (`castCredits`).
    pub cast: CastCredits,
    pub user_data: FicheUserData,
    /// La reprise (`resumeState`) : l'avancement et les minutes restantes (« Reste 1 h 14 min »).
    pub resume: Option<ResumeState>,
    /// La clé TMDB (note personnelle, titres hors bibliothèque).
    pub tmdb_id: Option<String>,
    /// Le nombre de saisons d'une série (`ChildCount`, « 3 saisons ») ; `None` ailleurs ou à 0
    /// (`DetailMetadata.tsx`, demande de `lecteur`, défaut L-2).
    #[serde(default)]
    pub season_count: Option<f64>,
    /// La durée écrite, les puces de qualité (ligne de faits, affiche) et la pastille des langues
    /// (`DetailMetadata`, `CardMetaOverlay` — bureau GPUI, vague 4).
    #[serde(default)]
    pub meta: FicheMeta,
    /// Le bloc « Informations » : la sortie écrite, les langues nommées (`DetailFacts` — bureau GPUI,
    /// vague 4 suite), dans la langue de l'interface.
    #[serde(default)]
    pub facts: FicheFacts,
    /// « Voir les images » : la galerie de la fiche, adresses comprises (`detailGallery`).
    #[serde(default)]
    pub gallery: Vec<FicheImage>,
    /// Les extras LOCAUX du titre (`LocalTrailerCount`, `SpecialFeatureCount`) : ce que la rangée
    /// « Extras » demande (`FicheRow::Extras`).
    #[serde(default)]
    pub local_trailer_count: Option<f64>,
    #[serde(default)]
    pub special_feature_count: Option<f64>,
    /// Le numéro de la saison et de l'épisode d'un épisode (« Série — S1E2 », `DetailTitle`).
    #[serde(default)]
    pub season_number: Option<f64>,
    #[serde(default)]
    pub episode_number: Option<f64>,
    /// Les versions à choisir (`mediaVersions` : « 1080p », « Director's Cut ») ; vide : une seule.
    #[serde(default)]
    pub versions: Vec<crate::playback::quality::MediaVersion>,
    /// Celle que Jellyfin lirait sans choix (sa première source) : la pastille retenue d'office.
    #[serde(default)]
    pub default_version: Option<String>,
    /// L'identifiant TMDB de la saga d'un FILM (`sagaCollectionIdOf`) : la rangée « saga ».
    #[serde(default)]
    pub saga_collection_id: Option<i64>,
    /// La licence d'un film ouvert (`useMediaLicense`) : le panneau « Licence » ; `null` : aucun.
    #[serde(default)]
    pub license: Option<super::license::ResolvedLicense>,
    /// Jellyfin n'a pas (encore) trouvé ce titre : ni identifiant, ni résumé (`missing_metadata`).
    #[serde(default)]
    pub lacks_metadata: bool,
    /// Sous le nom, dans la scène : « 2012 », « 2 h 05 », « Science-fiction, Action ».
    #[serde(default)]
    pub headline: Vec<SearchText>,
    /// INFORMATIONS, une ligne par fait connu.
    #[serde(default)]
    pub fact_lines: Vec<FactLine>,
    /// Le générique d'une page qu'on tient en main (`bill`).
    #[serde(default)]
    pub bill: Vec<BillLine>,
    /// Ce qu'elle sait déjà de Ma liste, du favori et du « vu » ; `null` : pas encore su. D'un épisode, seul « vu » : sa
    /// liste et son favori sont ceux de sa série.
    #[serde(default)]
    pub states: TitleStates,
    /// Ce que « Lire » lance, tant que ses gestes (`titleSheet`) n'ont pas répondu ; `null` : rien.
    #[serde(default)]
    pub play: Option<TitlePlay>,
    /// Une série : l'épisode à suivre vient avec ses gestes.
    #[serde(default)]
    pub play_later: bool,
    /// Il peut se regarder à plusieurs.
    #[serde(default)]
    pub together: bool,
}

fn text(value: &Value, pointer: &str) -> Option<String> {
    value
        .pointer(pointer)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

fn number(value: &Value, pointer: &str) -> Option<f64> {
    value.pointer(pointer).and_then(Value::as_f64)
}

fn names(value: &Value, field: &str) -> Vec<String> {
    value
        .get(field)
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| row.as_str().map(str::to_owned).or_else(|| text(row, "/Name")))
                .collect()
        })
        .unwrap_or_default()
}

fn year_of(date: Option<String>) -> Option<f64> {
    date.and_then(|date| date.get(..4).and_then(|year| year.parse().ok()))
}

fn user_data(item: &Value) -> FicheUserData {
    let flag = |pointer| item.pointer(pointer).and_then(Value::as_bool) == Some(true);
    let ticks = number(item, "/UserData/PlaybackPositionTicks").unwrap_or(0.0);
    FicheUserData {
        played: flag("/UserData/Played"),
        favorite: flag("/UserData/IsFavorite"),
        watchlist: flag("/UserData/Likes"),
        progress_percent: number(item, "/UserData/PlayedPercentage").unwrap_or(0.0),
        resume_at: (ticks > 0.0).then(|| format_position(ticks as i64)),
    }
}

/// Le modèle de la fiche d'un titre, à partir de sa réponse de Jellyfin.
pub fn fiche_view_of(remote: &Remote, item: &Value) -> Option<FicheView> {
    let id = text(item, "/Id")?;
    let kind = text(item, "/Type").unwrap_or_default();
    let episode = kind == "Episode";
    let season = number(item, "/ParentIndexNumber").map(|n| n as i32);
    let index = number(item, "/IndexNumber").map(|n| n as i32);
    let ticks = number(item, "/RunTimeTicks").unwrap_or(0.0);
    let (versions, default_version) = view_parts::versions_of(item);
    Some(FicheView {
        name: text(item, "/Name").unwrap_or_default(),
        original_title: text(item, "/OriginalTitle").filter(|title| Some(title) != text(item, "/Name").as_ref()),
        series_id: text(item, "/SeriesId"),
        series_name: text(item, "/SeriesName"),
        season_id: text(item, "/SeasonId"),
        episode_code: episode.then(|| format_episode_code_padded(season, index)),
        year: number(item, "/ProductionYear").or_else(|| year_of(text(item, "/PremiereDate"))),
        end_year: (kind == "Series").then(|| year_of(text(item, "/EndDate"))).flatten(),
        runtime_minutes: (ticks > 0.0).then(|| (ticks / 600_000_000.0).round()),
        official_rating: text(item, "/OfficialRating"),
        community_rating: number(item, "/CommunityRating").filter(|rating| *rating > 0.0),
        critic_rating: number(item, "/CriticRating"),
        genres: names(item, "Genres"),
        studios: names(item, "Studios"),
        tagline: item.pointer("/Taglines/0").and_then(Value::as_str).map(str::to_owned),
        overview: text(item, "/Overview"),
        status: text(item, "/Status"),
        backdrop_url: backdrop_url(remote, item),
        halo_url: halo_url(remote, item),
        poster_url: poster_url(remote, item),
        logo_url: logo_url(remote, item),
        poster_wide: episode,
        people: view_parts::people(remote, item),
        cast: cast_credits(
            item.get("People").and_then(Value::as_array).map_or(&[], Vec::as_slice),
            ACTORS_MAX,
            &|id, tag| person_url(remote, id, tag),
        ),
        user_data: user_data(item),
        resume: serde_json::from_value::<TrackingItem>(item.clone())
            .ok()
            .and_then(|tracked| resume_state(&tracked)),
        tmdb_id: text(item, "/ProviderIds/Tmdb"),
        season_count: (kind == "Series")
            .then(|| item.get("ChildCount").and_then(Value::as_f64))
            .flatten()
            .filter(|count| *count > 0.0),
        meta: serde_json::from_value::<crate::jellyfin::models::MediaItem>(item.clone())
            .map(|item| fiche_meta(&item))
            .unwrap_or_default(),
        facts: FicheFacts::default(),
        gallery: serde_json::from_value::<crate::jellyfin::models::MediaItem>(item.clone())
            .map(|parsed| fiche_gallery(remote, &parsed))
            .unwrap_or_default(),
        local_trailer_count: item.get("LocalTrailerCount").and_then(Value::as_f64),
        special_feature_count: item.get("SpecialFeatureCount").and_then(Value::as_f64),
        season_number: episode.then(|| number(item, "/ParentIndexNumber")).flatten(),
        episode_number: episode.then(|| number(item, "/IndexNumber")).flatten(),
        versions,
        default_version,
        license: super::license::resolve_license(item),
        saga_collection_id: super::saga::saga_collection_id(item),
        lacks_metadata: super::missing_metadata::lacks_metadata(item),
        headline: Vec::new(),
        fact_lines: Vec::new(),
        bill: Vec::new(),
        states: TitleStates::default(),
        play: play_itself(item).filter(|_| !matches!(kind.as_str(), "Series" | "Season" | "BoxSet")),
        play_later: kind == "Series",
        together: is_watchable(&kind),
        kind,
        id,
    })
}

/// Le modèle de la fiche d'un titre, lu chez Jellyfin.
pub async fn fiche_view(context: &CoreContext, item_id: &str) -> Result<FicheView, Refusal> {
    let remote = Remote::open(context)?;
    let item = whole_title(context, &remote, item_id).await?;
    let mut view = fiche_view_of(&remote, &item).ok_or(Refusal("unreadable"))?;
    let locale = context.net.language().unwrap_or_else(|| "fr".to_owned());
    if let Ok(parsed) = serde_json::from_value::<crate::jellyfin::models::MediaItem>(item) {
        view.facts = fiche_facts(&parsed, &locale);
    }
    view.states = TitleStates::of(&view);
    view.headline = headline(&view);
    view.fact_lines = facts(&view);
    view.bill = bill(&view.kind, &view.cast, &view.studios, BillShape::Handheld);
    Ok(view)
}
