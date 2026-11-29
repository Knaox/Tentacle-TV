//! « Pour vous » EN DIRECT — calculé dans le cœur à partir de ce que Jellyfin
//! dit au compte, avec son jeton : ce qu'il a AIMÉ (cœur), ce qu'il a VU, les
//! titres que Jellyfin juge proches de chacun, et les mieux notés qu'il n'a
//! pas vus. Aucune clé TMDB : les identités TMDB sont celles que la
//! bibliothèque porte déjà (`ProviderIds.Tmdb`).
//!
//! Règles (celles du moteur du serveur qui tiennent sans lui) :
//! - **Ma liste n'est pas un goût** : un titre seulement listé (`Likes`) n'est
//!   ni une graine ni un poids — il n'est même pas demandé à Jellyfin ;
//! - un titre VU ne se recommande pas, une graine non plus ;
//! - un titre paraît UNE fois sur la page, dans la première rangée qui le
//!   porte ; une rangée restée trop courte disparaît ;
//! - seuls des faits sortent (`why`) : le client les met en mots.
//!
//! Ce module est PUR : il reçoit les réponses déjà lues (`DirectInputs`).

use crate::extensions::titles::{TitleMediaType, title_key, tmdb_id_text};
use crate::jellyfin::models::MediaItem;
use crate::watch_together::js_num::to_fixed_3;

use super::reco_page::{RecoReason, RecoRowItem, RecoSignal, RecoTitleRef, RecoWhy};

/// Au plus autant de graines interrogées : une requête « titres proches » chacune.
pub const SEED_MAX: usize = 6;
/// Ce qu'on demande à Jellyfin par graine, et par liste.
pub const SIMILAR_LIMIT: usize = 16;
pub const TASTE_LIMIT: usize = 24;
pub const BEST_LIMIT: usize = 20;
/// Ce qu'un titre aimé pèse face à un titre seulement vu.
pub(super) const WEIGHT_LOVED: f64 = 1.0;
const WEIGHT_WATCHED: f64 = 0.6;
/// Au plus autant de titres cités par raison.
const CITED_MAX: usize = 3;

/// Les réponses de Jellyfin, déjà lues.
#[derive(Clone, Debug, Default)]
pub struct DirectInputs {
    /// Les titres aimés (cœur), le plus récemment lu d'abord.
    pub loved: Vec<MediaItem>,
    /// Les titres vus, le plus récent d'abord.
    pub watched: Vec<MediaItem>,
    /// Pour chaque graine interrogée (son identifiant Jellyfin) : ses titres proches, le plus proche d'abord.
    pub similar: Vec<(String, Vec<MediaItem>)>,
    /// Les titres jamais vus, le mieux noté d'abord.
    pub best: Vec<MediaItem>,
    /// Les titres que le compte a écartés (« Ne plus me proposer ») : jamais proposés.
    pub dismissed: Vec<String>,
    /// Pour chaque personne AIMÉE : les titres de la bibliothèque où elle joue, que le compte n'a pas vus.
    pub people: Vec<PersonTitles>,
}

/// Une personne aimée et ses titres (une rangée « Avec {acteur} »).
#[derive(Clone, Debug)]
pub struct PersonTitles {
    /// La clé de la personne, telle que les écrans la manient.
    pub key: f64,
    pub name: String,
    pub titles: Vec<MediaItem>,
}

/// Un titre du compte d'où partent les recommandations.
#[derive(Clone, Debug, PartialEq)]
pub struct Seed {
    pub item_id: String,
    pub key: String,
    pub title: String,
    pub signal: RecoSignal,
}

/// La clé canonique d'un titre de la bibliothèque (« movie:603 », « tv:1399 »),
/// d'après l'identité TMDB que Jellyfin lui connaît ; rien sans elle.
pub fn library_title_key(item: &MediaItem) -> Option<(TitleMediaType, i64)> {
    let media_type = match item.r#type.as_str() {
        "Movie" => TitleMediaType::Movie,
        "Series" => TitleMediaType::Tv,
        _ => return None,
    };
    let ids = item.provider_ids.as_ref()?;
    let raw = ids.get("Tmdb").or_else(|| ids.get("tmdb"))?;
    Some((media_type, tmdb_id_text(raw)?))
}

/// Le compte a-t-il vu ce titre (une série : tous ses épisodes) ?
pub fn is_played(item: &MediaItem) -> bool {
    item.user_data.as_ref().and_then(|data| data.played) == Some(true)
}

/// Les graines : les titres aimés d'abord, puis les titres vus qui n'en sont
/// pas. Un titre sans identité TMDB ne peut pas être cité : il n'en est pas une.
pub fn seeds(loved: &[MediaItem], watched: &[MediaItem]) -> Vec<Seed> {
    let mut out: Vec<Seed> = Vec::new();
    let tagged = loved
        .iter()
        .map(|item| (item, RecoSignal::Loved))
        .chain(watched.iter().map(|item| (item, RecoSignal::Watched)));
    for (item, signal) in tagged {
        let Some((media_type, tmdb_id)) = library_title_key(item) else {
            continue;
        };
        if out.iter().any(|seed| seed.item_id == item.id) {
            continue;
        }
        out.push(Seed {
            item_id: item.id.clone(),
            key: title_key(media_type, tmdb_id),
            title: item.name.clone(),
            signal,
        });
    }
    out
}

/// Combien de titres distincts font le goût du compte (aimés ou vus).
pub(super) fn signal_count(loved: &[MediaItem], watched: &[MediaItem]) -> usize {
    let mut ids: Vec<&str> = loved.iter().chain(watched).map(|item| item.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    ids.len()
}

/// Un candidat du mélange : le titre, et ce que chaque graine lui apporte.
pub(super) struct Candidate<'a> {
    item: &'a MediaItem,
    key: String,
    /// (rang de la graine, apport), dans l'ordre des graines.
    contributions: Vec<(usize, f64)>,
}

impl Candidate<'_> {
    fn score(&self) -> f64 {
        self.contributions.iter().map(|(_, value)| value).sum()
    }
}

pub(super) fn row_item(
    item: &MediaItem,
    score: f64,
    reasons: Vec<RecoReason>,
    why: Vec<RecoWhy>,
) -> Option<RecoRowItem> {
    let (media_type, tmdb_id) = library_title_key(item)?;
    Some(RecoRowItem {
        key: title_key(media_type, tmdb_id),
        media_type: media_type.as_str(),
        tmdb_id,
        title: item.name.clone(),
        year: item.production_year,
        poster_path: None,
        backdrop_path: None,
        jellyfin_item_id: Some(item.id.clone()),
        source: "library",
        score: to_fixed_3(score),
        vote_average: item.community_rating,
        reasons,
        why,
        r#match: None,
    })
}

pub(super) fn seed_reason(seed: &Seed) -> RecoReason {
    RecoReason {
        kind: "seed",
        seed_title: seed.title.clone(),
    }
}

pub(super) fn cited(seed: &Seed) -> RecoTitleRef {
    RecoTitleRef {
        key: seed.key.clone(),
        title: seed.title.clone(),
    }
}

/// Le mélange : chaque titre proche d'une graine reçoit d'elle un apport — le
/// poids de la graine (aimée, vue), fois sa place dans la liste de Jellyfin
/// (le plus proche d'abord). Les apports s'additionnent.
pub(super) fn blend<'a>(inputs: &'a DirectInputs, seeds: &[Seed]) -> Vec<Candidate<'a>> {
    let mut candidates: Vec<Candidate<'a>> = Vec::new();
    for (rank, seed) in seeds.iter().enumerate() {
        let Some((_, list)) = inputs.similar.iter().find(|(seed_id, _)| *seed_id == seed.item_id) else {
            continue;
        };
        let weight = if seed.signal == RecoSignal::Loved {
            WEIGHT_LOVED
        } else {
            WEIGHT_WATCHED
        };
        for (position, item) in list.iter().enumerate() {
            let Some((media_type, tmdb_id)) = library_title_key(item) else {
                continue;
            };
            let key = title_key(media_type, tmdb_id);
            if is_played(item) || seeds.iter().any(|seed| seed.key == key) {
                continue;
            }
            let value = weight * (1.0 - position as f64 / list.len() as f64);
            match candidates.iter_mut().find(|candidate| candidate.key == key) {
                Some(candidate) => candidate.contributions.push((rank, value)),
                None => candidates.push(Candidate {
                    item,
                    key,
                    contributions: vec![(rank, value)],
                }),
            }
        }
    }
    // Le meilleur d'abord ; à égalité, l'ordre des titres puis des clés (stable d'un appareil à l'autre).
    candidates.sort_by(|a, b| {
        b.score()
            .total_cmp(&a.score())
            .then_with(|| a.item.name.cmp(&b.item.name))
            .then_with(|| a.key.cmp(&b.key))
    });
    candidates
}

/// Les raisons d'un titre du mélange : les graines qui lui apportent le plus
/// (trois au plus), et ce qui les rend chères — aimées si l'une l'est.
pub(super) fn blend_item(candidate: &Candidate<'_>, seeds: &[Seed]) -> Option<RecoRowItem> {
    let mut by_value = candidate.contributions.clone();
    by_value.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let chosen: Vec<&Seed> = by_value
        .iter()
        .take(CITED_MAX)
        .filter_map(|(rank, _)| seeds.get(*rank))
        .collect();
    let loved = chosen.iter().any(|seed| seed.signal == RecoSignal::Loved);
    let why = RecoWhy::SimilarTo {
        titles: chosen.iter().map(|seed| cited(seed)).collect(),
        signal: if loved { RecoSignal::Loved } else { RecoSignal::Watched },
    };
    let reasons = chosen.first().map(|seed| seed_reason(seed)).into_iter().collect();
    row_item(candidate.item, candidate.score(), reasons, vec![why])
}
