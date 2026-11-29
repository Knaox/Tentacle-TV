//! Les RÈGLES du catalogue des bandes-annonces — portage à l'identique de
//! `packages/shared/src/trailers/trailerCatalogRank.ts` : l'ordre des portées
//! d'une fiche, la version d'une vidéo face à une langue, la version de ce
//! qu'on ENTEND, et le rang. Avec un serveur c'est lui qui les applique ; en
//! connexion directe le cœur les applique à ce que Jellyfin sait
//! (`trailer_library`). Parité : `core/parity/discovery/trailerRank*.cases.json`.

use std::collections::HashSet;

use super::trailer_catalog::{TrailerEntry, TrailerPlayback, TrailerScope};
use super::trailer_list::{LangFit, has_subtitle_mark, trailer_lang_fit, trailer_ordinal};

/// `TRAILER_CATALOG_MAX_ENTRIES`.
pub const MAX_ENTRIES: usize = 8;

/// Le titre dont on ordonne les portées (`CatalogTarget`) : un film, une
/// série, ou une saison (celle d'un épisode, ou la saison même).
#[derive(Clone, Debug, PartialEq)]
pub enum CatalogTarget {
    Movie,
    Series { seasons: Vec<f64> },
    Season { season: f64, seasons: Vec<f64> },
}

fn integer(value: f64) -> bool {
    value.is_finite() && value.fract() == 0.0
}

/// Les saisons numérotées (1 et plus), sans doublon, dans l'ordre.
fn numbered_seasons(seasons: &[f64]) -> Vec<u32> {
    let mut list: Vec<u32> = seasons
        .iter()
        .filter(|n| integer(**n) && **n >= 1.0 && **n <= f64::from(u32::MAX))
        .map(|n| *n as u32)
        .collect();
    list.sort_unstable();
    list.dedup();
    list
}

/// La règle 1 (`catalogScopes`) : la saison de l'épisode, puis les saisons
/// d'avant (la plus proche d'abord), la série, et seulement ensuite les
/// saisons suivantes — elles divulgâchent.
pub fn catalog_scopes(target: &CatalogTarget) -> Vec<TrailerScope> {
    let season_scope = |season: u32| TrailerScope::Season { season };
    let (current, seasons) = match target {
        CatalogTarget::Movie => return vec![TrailerScope::Movie],
        CatalogTarget::Series { seasons } => (None, numbered_seasons(seasons)),
        CatalogTarget::Season { season, seasons } => (
            // Un épisode des spéciaux, ou sans numéro de saison : la fiche vaut celle de la série.
            (integer(*season) && *season >= 1.0).then_some(*season as u32),
            numbered_seasons(seasons),
        ),
    };
    let Some(current) = current else {
        return std::iter::once(TrailerScope::Series)
            .chain(seasons.into_iter().map(season_scope))
            .collect();
    };
    let before = seasons.iter().copied().filter(|n| *n < current).rev();
    let after = seasons.iter().copied().filter(|n| *n > current);
    std::iter::once(season_scope(current))
        .chain(before.map(season_scope))
        .chain(std::iter::once(TrailerScope::Series))
        .chain(after.map(season_scope))
        .collect()
}

/// La règle 2 (`trailerVersionOf`) : la version d'une vidéo pour la langue
/// `lang` — le LIBELLÉ l'emporte sur le code de langue. Hors de cette langue :
/// `original` si quelque chose le dit, sinon `unknown`.
pub fn trailer_version_of(name: Option<&str>, tagged: Option<&str>, lang: Option<&str>) -> &'static str {
    match trailer_lang_fit(name, tagged, lang) {
        LangFit::Dubbed => "localized",
        LangFit::Subtitled => "subtitled",
        LangFit::Other if tagged.is_some_and(|tag| !tag.is_empty()) || has_subtitle_mark(name) => "original",
        LangFit::Other => "unknown",
    }
}

/// `"fr-FR".split("-")[0].toLowerCase()`.
fn primary(lang: &str) -> String {
    lang.split('-').next().unwrap_or("").to_lowercase()
}

/// La version de ce qu'on ENTEND (`playedTrailerVersion`) : la piste jouée dit
/// la vérité — dans la langue visée → `localized` ; sinon `subtitled` reste
/// (ses sous-titres sont dans l'image), tout le reste est `original`. Sans
/// piste connue ou sans langue : la version annoncée.
pub fn played_trailer_version(claimed: &str, audio_lang: Option<&str>, lang: Option<&str>) -> String {
    let wanted = primary(lang.unwrap_or(""));
    let Some(audio) = audio_lang.filter(|_| !wanted.is_empty()) else {
        return claimed.to_owned();
    };
    if primary(audio) == wanted {
        "localized".to_owned()
    } else if claimed == "subtitled" {
        "subtitled".to_owned()
    } else {
        "original".to_owned()
    }
}

fn scope_key(scope: &TrailerScope) -> String {
    match scope {
        TrailerScope::Movie => "movie".to_owned(),
        TrailerScope::Series => "series".to_owned(),
        TrailerScope::Season { season } => format!("s{season}"),
    }
}

/// `trailerPlaybackKey` : deux sources qui rendent la même vidéo n'en font qu'une.
pub fn playback_key(playback: &TrailerPlayback) -> String {
    match playback {
        TrailerPlayback::Jellyfin { item_id } => format!("jf:{item_id}"),
        TrailerPlayback::Youtube { yt_id } => format!("yt:{yt_id}"),
        TrailerPlayback::Dailymotion { video_id } => format!("dm:{video_id}"),
    }
}

/// Dans la langue visée (locale, sa langue, sous-titrée dans elle) : servie avant le reste.
fn in_language(entry: &TrailerEntry) -> bool {
    entry.source == "local" || entry.version == "localized" || entry.version == "subtitled"
}

fn version_rank(version: &str) -> u32 {
    match version {
        "localized" => 0,
        "subtitled" => 1,
        "original" => 2,
        _ => 3,
    }
}

/// Le palier d'une entrée dans sa portée et son groupe de langue (`tierOf`).
fn tier_of(entry: &TrailerEntry) -> u32 {
    if entry.source == "local" {
        return 0;
    }
    let allocine = entry.source == "allocine";
    let version = version_rank(&entry.version);
    if in_language(entry) {
        1 + version * 2 + u32::from(!allocine)
    } else if allocine {
        20
    } else {
        10 + version
    }
}

/// La règle 3 (`rankCatalogEntries`) : seulement les portées de la fiche ; les
/// saisons suivantes en dernier ; avant elles, d'abord ce qui est dans la
/// langue visée, portée par portée, puis le reste ; dans une portée, la
/// locale, la bande-annonce avant le teaser, le palier, le rang (1 avant 2),
/// puis l'ordre d'arrivée. Une même vidéo ne compte qu'une fois.
pub fn rank_catalog_entries(entries: &[TrailerEntry], scopes: &[TrailerScope], limit: usize) -> Vec<TrailerEntry> {
    let scope_rank = |entry: &TrailerEntry| {
        let key = scope_key(&entry.scope);
        // `new Map(paires)` : la DERNIÈRE portée de même clé l'emporte.
        scopes.iter().rposition(|scope| scope_key(scope) == key)
    };
    // Une fiche de saison (ou d'épisode) : ce qui suit la série, ce sont les saisons suivantes.
    let series_at = matches!(scopes.first(), Some(TrailerScope::Season { .. }))
        .then(|| scopes.iter().position(|scope| *scope == TrailerScope::Series))
        .flatten();
    let later = |scope: usize| series_at.is_some_and(|at| scope > at);
    let mut ranked: Vec<_> = entries
        .iter()
        .enumerate()
        .filter_map(|(index, entry)| scope_rank(entry).map(|scope| (entry, index, scope)))
        .map(|(entry, index, scope)| {
            let key = (
                later(scope),
                !in_language(entry),
                scope,
                entry.source != "local",
                entry.r#type != "trailer",
                tier_of(entry),
            );
            (key, trailer_ordinal(Some(&entry.name)), index, entry)
        })
        .collect();
    ranked.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
    let mut seen = HashSet::new();
    ranked
        .into_iter()
        .filter(|row| seen.insert(playback_key(&row.3.playback)))
        .map(|row| row.3.clone())
        .take(limit)
        .collect()
}
