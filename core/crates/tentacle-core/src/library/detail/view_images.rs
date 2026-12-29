//! Les ADRESSES des images de la fiche et de ses cartes — par les règles de
//! choix portées (`images` : quel item porte l'image, quelle étiquette), puis
//! `…/Items/<id>/Images/<type>?maxWidth|maxHeight=…&quality=…&tag=…` par la
//! route de la session (Jellyfin en direct, ou le relais du serveur). Jamais de
//! jeton dans une adresse : Jellyfin sert ses images sans lui.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::images::{PosterImageMode, resolve_banner_image, resolve_logo_image, resolve_poster_image};
use super::view_meta::{FicheChip, FicheLanguages, FicheMeta, fiche_meta};
use super::watch_state::{WatchStatus, format_episode_code_padded, get_progress_percent, get_watch_status};
use crate::jellyfin::models::MediaItem;
use crate::library::cards::image_url::{halo_image_url, title_logo_url};
use crate::library::remote::card_model::{CardResumeFrame, resume_frame_of};
use crate::library::remote::fetch::Remote;
use crate::playback::tracking::{TrackingItem, resume_state};

const QUALITY: &str = "90";

fn media(item: &Value) -> Option<MediaItem> {
    serde_json::from_value(item.clone()).ok()
}

fn image(remote: &Remote, id: &str, kind: &str, bound: (&str, &str), tag: Option<&str>) -> String {
    let mut query = vec![bound, ("quality", QUALITY)];
    if let Some(tag) = tag.filter(|tag| !tag.is_empty()) {
        query.push(("tag", tag));
    }
    remote.jellyfin.url(&format!("/Items/{id}/Images/{kind}"), &query)
}

/// Le DÉCOR de la scène d'une fiche (`resolveBackdropId` du web) : celui du titre ou de son parent —
/// jamais son affiche. Un épisode prend le décor de sa SÉRIE ; une saison le sien, que Jellyfin sert
/// depuis sa série. Rend l'identifiant qui porte l'image et son étiquette ; `None` : aucun décor
/// (la scène montre alors son repli).
pub fn fiche_backdrop(item: &MediaItem) -> Option<(String, Option<String>)> {
    let first = |tags: Option<&Vec<String>>| {
        tags.and_then(|tags| tags.first())
            .filter(|tag| !tag.is_empty())
            .cloned()
    };
    let own = first(item.backdrop_image_tags.as_ref());
    let parent = first(item.parent_backdrop_image_tags.as_ref());
    if own.is_none() && parent.is_none() {
        return None;
    }
    if item.r#type == "Episode" && parent.is_some() {
        let id = item
            .parent_backdrop_item_id
            .clone()
            .or_else(|| item.series_id.clone())
            .unwrap_or_else(|| item.id.clone());
        return Some((id, parent));
    }
    Some((item.id.clone(), own.or(parent)))
}

/// Le fond plein écran de la fiche (`fiche_backdrop`).
pub fn backdrop_url(remote: &Remote, item: &Value) -> Option<String> {
    let (id, tag) = fiche_backdrop(&media(item)?)?;
    Some(image(remote, &id, "Backdrop", ("maxWidth", "1920"), tag.as_deref()))
}

/// La source de la lueur de la fiche : le MÊME décor que `backdrop_url`, réduit (`HeroAmbilight`).
pub fn halo_url(remote: &Remote, item: &Value) -> Option<String> {
    let (id, tag) = fiche_backdrop(&media(item)?)?;
    Some(halo_image_url(&remote.jellyfin, &id, "Backdrop", tag.as_deref()))
}

/// L'affiche (2:3) ; un épisode : sa propre image (16:9).
pub fn poster_url(remote: &Remote, item: &Value) -> Option<String> {
    let resolved = resolve_poster_image(&media(item)?, PosterImageMode::Auto)?;
    Some(image(
        remote,
        &resolved.id,
        resolved.r#type,
        ("maxHeight", "720"),
        resolved.tag.as_deref(),
    ))
}

/// Le logo du titre (ou de sa série).
pub fn logo_url(remote: &Remote, item: &Value) -> Option<String> {
    let logo = resolve_logo_image(&media(item)?)?;
    Some(title_logo_url(&remote.jellyfin, &logo))
}

/// La photo d'une personne ; sans étiquette, pas de photo (Jellyfin n'en a pas).
pub fn person_url(remote: &Remote, id: &str, tag: Option<&str>) -> Option<String> {
    let tag = tag.filter(|tag| !tag.is_empty())?;
    Some(image(remote, id, "Primary", ("maxHeight", "300"), Some(tag)))
}

/// Une carte simple d'une rangée de la fiche (proches, collection, épisodes,
/// filmographie, résultats) : de quoi la dessiner, adresses comprises.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "LibraryFicheCard")]
pub struct FicheCard {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub year: Option<f64>,
    /// « S01E02 » d'un épisode.
    pub episode_code: Option<String>,
    pub overview: Option<String>,
    pub image_url: Option<String>,
    /// L'image est une vignette 16:9 (épisode, extra).
    pub wide: bool,
    pub progress_percent: f64,
    pub watched: bool,
    pub community_rating: Option<f64>,
    /// La saison que la fiche ouvre d'office (`seasonSelection`) ; ailleurs, faux.
    pub selected: bool,
    /// Le nombre d'épisodes d'une saison (`RecursiveItemCount`, à défaut `ChildCount`) ; `null`
    /// quand Jellyfin ne le dit pas (l'onglet ne montre alors pas de compteur).
    pub episode_count: Option<f64>,
    /// Le numéro d'un épisode dans sa saison (la ligne d'épisode de la fiche, `EpisodeRow.tsx`).
    #[serde(default)]
    pub index_number: Option<f64>,
    /// Sa durée en minutes entières (`Math.floor(RunTimeTicks / 600_000_000)`).
    #[serde(default)]
    pub runtime_minutes: Option<f64>,
    /// Un épisode entamé : ce qu'il en reste, en minutes (`resumeState`, « Reste 8 min »).
    #[serde(default)]
    pub remaining_minutes: Option<f64>,
    /// Les mêmes, écrites : « 48 min » ; ce qu'il en reste.
    #[serde(default)]
    pub length: Option<String>,
    #[serde(default)]
    pub left: Option<String>,
    /// Sa première diffusion, telle que Jellyfin la date (ISO 8601).
    #[serde(default)]
    pub premiere_date: Option<String>,
    /// Ses puces de qualité et la pastille de ses langues, quand la rangée porte ses flux.
    #[serde(default)]
    pub chips: Vec<FicheChip>,
    #[serde(default)]
    pub languages: Option<FicheLanguages>,
    /// Un extra LOCAL (rangée « Extras ») : son titre et son genre (`extraLabels`).
    #[serde(default)]
    pub extra: Option<super::extra_labels::FicheExtra>,
    /// Un épisode entamé : l'instant où l'on s'est arrêté ; absent sans reprise, ou sans planches.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub resume_frame: Option<CardResumeFrame>,
}

/// Les cartes de titres de Jellyfin ; `wide` : vignettes 16:9 plutôt qu'affiches.
pub fn fiche_cards(remote: &Remote, items: &[Value], wide: bool) -> Vec<FicheCard> {
    items
        .iter()
        .filter_map(|raw| {
            let item = media(raw)?;
            let episode = item.r#type == "Episode";
            // La qualité et les langues d'un épisode (`QualityChips`, `LanguagePill`) : seulement
            // quand la rangée porte ses flux (`EpisodeDetail::Full`).
            let meta = if episode {
                fiche_meta(&item)
            } else {
                FicheMeta::default()
            };
            let image_url = if wide || episode {
                resolve_banner_image(&item)
                    .map(|i| image(remote, &i.id, i.r#type, ("maxWidth", "640"), i.tag.as_deref()))
            } else {
                resolve_poster_image(&item, PosterImageMode::Auto)
                    .map(|i| image(remote, &i.id, i.r#type, ("maxHeight", "480"), i.tag.as_deref()))
            };
            let runtime_minutes = episode
                .then_some(item.run_time_ticks)
                .flatten()
                .filter(|ticks| *ticks > 0)
                .map(|ticks| (ticks / 600_000_000) as f64);
            let remaining_minutes = episode
                .then(|| serde_json::from_value::<TrackingItem>(raw.clone()).ok())
                .flatten()
                .and_then(|tracked| resume_state(&tracked)?.remaining_minutes);
            Some(FicheCard {
                id: item.id.clone(),
                kind: item.r#type.clone(),
                name: item.name.clone(),
                year: raw.get("ProductionYear").and_then(Value::as_f64),
                episode_code: episode.then(|| format_episode_code_padded(item.parent_index_number, item.index_number)),
                overview: raw.get("Overview").and_then(Value::as_str).map(str::to_owned),
                image_url,
                wide: wide || episode,
                progress_percent: get_progress_percent(&item),
                watched: get_watch_status(item.user_data.as_ref()) == WatchStatus::Watched,
                community_rating: raw.get("CommunityRating").and_then(Value::as_f64).filter(|r| *r > 0.0),
                selected: false,
                episode_count: raw
                    .get("RecursiveItemCount")
                    .or_else(|| raw.get("ChildCount"))
                    .and_then(Value::as_f64)
                    .filter(|count| *count > 0.0),
                index_number: episode.then_some(item.index_number).flatten().map(f64::from),
                length: super::fiche_words::length(runtime_minutes),
                left: super::fiche_words::length(remaining_minutes),
                runtime_minutes,
                remaining_minutes,
                premiere_date: episode
                    .then(|| raw.get("PremiereDate").and_then(Value::as_str).map(str::to_owned))
                    .flatten(),
                chips: meta.poster_chips,
                languages: meta.languages,
                extra: None,
                resume_frame: episode.then(|| resume_frame_of(&item, &remote.jellyfin)).flatten(),
            })
        })
        .collect()
}
