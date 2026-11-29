//! LA résolution des segments de lecture — une fonction pure, une seule.
//!
//! Portage à l'identique de `resolveSegments.ts` (shared). Ordre de
//! résolution, décidé et validé :
//!   1. l'API Media Segments de Jellyfin 10.10+ (les CINQ types) ;
//!   2. sinon le greffon intro-skipper, format dictionnaire ;
//!   3. sinon le greffon intro-skipper, format propriétés nommées ;
//!   4. les chapitres nommés COMBLENT les types manquants (Intro/Outro
//!      seulement) — aucun repli statistique ;
//!   5. les chapitres AFFINENT la fin d'un Outro (`chapters.rs`) ;
//!   6. EN DERNIER, l'analyse de FIN DE MÉDIA (`tail_verdict.rs`) redessine
//!      les génériques autour des scènes qu'elle a trouvées.
//!
//! L'API native rend une UNION : plusieurs greffons écrivent leurs segments
//! côte à côte, et le même passage y figure deux fois à une seconde près
//! (mesuré sur Endgame et la plupart des animés). `pick_bounds` tranche, et
//! surtout pour l'Outro — un « générique » de dix-sept secondes collé à la
//! fin du fichier n'en est pas un, et le proposer revient à terminer le film.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::bounds::{RawSegmentBounds, SegmentBoundsByType};
use super::chapters::{ChapterMarker, fill_from_chapters, refine_outro_with_chapters};
use super::claim_guards::apply_claim_guards;
use super::js_math::{js_max, js_max_of, js_min, js_min_of, js_sort_by_number};
use super::plugins::{IntroSkipperDictPayload, IntroSkipperTimestampsPayload, collect_dict, collect_timestamps};
use super::tail_verdict::{TailVerdict, apply_tail_verdict};
use super::types::{
    PLAYBACK_SEGMENTS_VERSION, POST_CREDITS_MIN_MS, POST_CREDITS_THRESHOLD_MS, PlaybackSegmentsResponse,
    ResolvedSegment, SegmentSource, SegmentType, TICKS_PER_MS, min_credible_outro_ms,
};
use crate::playback::js_number::js_round;

/// API native : un élément de `GET /MediaSegments/{itemId}`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase", default)]
#[ts(export)]
pub struct JellyfinMediaSegmentDto {
    #[serde(rename = "Type")]
    #[ts(optional = nullable)]
    pub segment_type: Option<String>,
    #[ts(optional = nullable)]
    pub start_ticks: Option<f64>,
    #[ts(optional = nullable)]
    pub end_ticks: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase", default)]
#[ts(export)]
pub struct MediaSegmentsPayload {
    #[ts(optional = nullable)]
    pub items: Option<Vec<JellyfinMediaSegmentDto>>,
}

/// Les payloads BRUTS des sources, tels que Jellyfin et ses greffons les rendent.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct SegmentSources {
    #[ts(optional = nullable)]
    pub media_segments: Option<MediaSegmentsPayload>,
    #[ts(optional = nullable)]
    pub plugin_dict: Option<IntroSkipperDictPayload>,
    #[ts(optional = nullable)]
    pub plugin_timestamps: Option<IntroSkipperTimestampsPayload>,
    #[ts(optional = nullable)]
    pub chapters: Option<Vec<ChapterMarker>>,
    /// Ce que l'analyse de fin de média a lu, déjà jugé côté serveur : ici, on
    /// ne fait que dessiner les génériques autour.
    #[ts(optional = nullable)]
    pub tail: Option<TailVerdict>,
}

/// Groupe les candidats qui se CHEVAUCHENT : deux fournisseurs disant la même
/// chose à une seconde près, contre deux marqueurs vraiment distincts (le
/// générique, puis le générique FINAL d'après une scène post-générique).
fn group_overlapping(candidates: &[RawSegmentBounds]) -> Vec<Vec<RawSegmentBounds>> {
    let mut sorted = candidates.to_vec();
    js_sort_by_number(&mut sorted, |bound| bound.start_ms);
    let mut groups: Vec<Vec<RawSegmentBounds>> = Vec::new();
    for bound in sorted {
        match groups.last_mut() {
            Some(last) if bound.start_ms < js_max_of(last.iter().map(|known| known.end_ms)) => last.push(bound),
            _ => groups.push(vec![bound]),
        }
    }
    groups
}

/// Au-delà de cet écart entre les FINS d'un même groupe, les fournisseurs ne
/// décrivent plus le même générique — le désaccord porte sur « où finit-il »,
/// c'est-à-dire sur la scène qu'un candidat prétend révéler.
const END_AGREEMENT_MS: f64 = 15_000.0;

fn duration(bound: &RawSegmentBounds) -> f64 {
    bound.end_ms - bound.start_ms
}

/// Le plus long ; à durée égale, le premier venu.
fn longest(list: &[RawSegmentBounds]) -> Option<RawSegmentBounds> {
    list.iter().copied().reduce(|best, bound| {
        if duration(&bound) > duration(&best) {
            bound
        } else {
            best
        }
    })
}

/// Le meilleur candidat d'un type, parmi ceux qu'ont écrits les fournisseurs.
///
/// Pour un OUTRO, deux règles, dans cet ordre :
///  1. **écarter l'incrédible** : plus court que `min_credible_outro_ms` ET
///     collé à la fin — la signature d'un détecteur d'images noires qui a
///     trouvé la queue du média. Tous incrédibles = pas d'Outro ;
///  2. **préférer celui qui laisse une scène après lui**, s'il est plausible
///     (un générique ne commence pas dans la première moitié). À défaut, le
///     plus long.
///
/// Pour les autres types, le plus long englobe les autres.
fn pick_bounds(kind: SegmentType, candidates: &[RawSegmentBounds], runtime_ms: f64) -> Option<RawSegmentBounds> {
    if candidates.is_empty() {
        return None;
    }
    if kind != SegmentType::Outro || runtime_ms <= 0.0 {
        return longest(candidates);
    }

    let floor = min_credible_outro_ms(runtime_ms);
    let credible: Vec<RawSegmentBounds> = candidates
        .iter()
        .filter(|bound| duration(bound) >= floor || bound.end_ms < runtime_ms - POST_CREDITS_THRESHOLD_MS)
        .copied()
        .collect();
    if credible.is_empty() {
        return None;
    }

    // Préférer le « révélateur » suppose que les fournisseurs sont d'ACCORD sur
    // la fin. Quand leurs fins divergent, la « scène » révélée est exactement
    // ce qui est contesté (Re:Zero S4E2 : fins à 42 s d'écart, l'épisode
    // continue SOUS les crédits). Le plus long l'emporte alors.
    let ends = || credible.iter().map(|bound| bound.end_ms);
    if js_max_of(ends()) - js_min_of(ends()) > END_AGREEMENT_MS {
        return longest(&credible);
    }

    let revealing: Vec<RawSegmentBounds> = credible
        .iter()
        .filter(|bound| runtime_ms - bound.end_ms >= POST_CREDITS_MIN_MS && bound.start_ms >= runtime_ms / 2.0)
        .copied()
        .collect();
    longest(if revealing.is_empty() { &credible } else { &revealing })
}

fn collect_native(payload: Option<&MediaSegmentsPayload>, runtime_ms: f64) -> Option<SegmentBoundsByType> {
    let items = payload?.items.as_ref().filter(|items| !items.is_empty())?;

    let mut candidates = SegmentBoundsByType::default();
    for item in items {
        let Some(kind) = item.segment_type.as_deref().and_then(SegmentType::parse) else {
            continue;
        };
        let mut list = candidates.get(kind).map(<[_]>::to_vec).unwrap_or_default();
        list.push(RawSegmentBounds {
            start_ms: item.start_ticks.unwrap_or(0.0) / TICKS_PER_MS,
            end_ms: item.end_ticks.unwrap_or(0.0) / TICKS_PER_MS,
            source: SegmentSource::Jellyfin,
        });
        candidates.set(kind, list);
    }

    let mut bounds = SegmentBoundsByType::default();
    for (kind, list) in candidates.entries() {
        if *kind != SegmentType::Outro {
            if let Some(picked) = pick_bounds(*kind, list, runtime_ms) {
                bounds.set(*kind, vec![picked]);
            }
            continue;
        }
        // Générique : au plus DEUX marqueurs disjoints — le principal et le
        // final. Le filtre de crédibilité ne vaut que pour le marqueur
        // SOLITAIRE : un générique final court, après une scène, est légitime,
        // alors qu'un marqueur unique et court n'est que la queue du fichier.
        // (Hors solitaire, le TypeScript passe « Recap » : « pas un Outro ».)
        let groups = group_overlapping(list);
        let judged_as = if groups.len() == 1 {
            SegmentType::Outro
        } else {
            SegmentType::Recap
        };
        let outer = match (groups.first(), groups.last()) {
            (Some(first), Some(last)) if groups.len() > 2 => vec![first, last],
            _ => groups.iter().collect(),
        };
        let kept: Vec<RawSegmentBounds> = outer
            .into_iter()
            .filter_map(|group| pick_bounds(judged_as, group, runtime_ms))
            .collect();
        if !kept.is_empty() {
            bounds.set(SegmentType::Outro, kept);
        }
    }
    // Des Items présents = la source native fait foi, même vidée par le filtrage
    // (comportement historique : les greffons ne sont pas re-consultés).
    Some(bounds)
}

/// Assainissement et verdict de fin.
fn finalize(kind: SegmentType, bound: &RawSegmentBounds, runtime_ms: f64) -> Option<ResolvedSegment> {
    if !bound.start_ms.is_finite() || !bound.end_ms.is_finite() {
        return None;
    }
    let start_ms = js_max(0.0, bound.start_ms);
    let end_ms = if runtime_ms > 0.0 {
        js_min(bound.end_ms, runtime_ms)
    } else {
        bound.end_ms
    };
    if end_ms <= start_ms {
        return None;
    }

    let ends_at_media_end = runtime_ms > 0.0 && end_ms >= runtime_ms - POST_CREDITS_THRESHOLD_MS;
    // Deux seuils, pas un : « le segment touche la fin » et « il reste une SCÈNE
    // à voir » ne se répondent pas. Durée inconnue : verdict CONSERVATEUR
    // (carte, jamais un bouton de seek trompeur).
    let has_content_after = if runtime_ms > 0.0 {
        runtime_ms - end_ms >= POST_CREDITS_MIN_MS
    } else {
        kind != SegmentType::Outro
    };

    Some(ResolvedSegment {
        segment_type: kind,
        start_ms: js_round(start_ms),
        end_ms: js_round(end_ms),
        source: bound.source,
        ends_at_media_end,
        has_content_after,
    })
}

pub fn resolve_playback_segments(
    item_id: &str,
    runtime_ms: f64,
    sources: &SegmentSources,
    resolved_at: &str,
    library_id: Option<&str>,
) -> PlaybackSegmentsResponse {
    let runtime = if runtime_ms.is_finite() && runtime_ms > 0.0 {
        js_round(runtime_ms)
    } else {
        0.0
    };

    let mut bounds = collect_native(sources.media_segments.as_ref(), runtime)
        .or_else(|| collect_dict(sources.plugin_dict.as_ref()))
        .or_else(|| collect_timestamps(sources.plugin_timestamps.as_ref()))
        .unwrap_or_default();
    let chapters = sources.chapters.as_deref();
    fill_from_chapters(&mut bounds, chapters, runtime);
    refine_outro_with_chapters(&mut bounds, chapters, runtime);
    // Les gardes de vraisemblance écartent les réclamations absurdes (intro en
    // fin de fichier) quelle que soit leur source.
    apply_claim_guards(&mut bounds, runtime);
    // EN DERNIER : l'analyse de fin de média a vu la vidéo, là où les
    // fournisseurs n'ont vu qu'un début de générique.
    apply_tail_verdict(&mut bounds, sources.tail.as_ref(), runtime);

    let mut segments: Vec<ResolvedSegment> = bounds
        .entries()
        .iter()
        .flat_map(|(kind, list)| list.iter().filter_map(|bound| finalize(*kind, bound, runtime)))
        .collect();
    js_sort_by_number(&mut segments, |segment| segment.start_ms);

    PlaybackSegmentsResponse {
        version: PLAYBACK_SEGMENTS_VERSION,
        item_id: item_id.to_owned(),
        runtime_ms: runtime,
        segments,
        library_id: library_id.map(str::to_owned),
        resolved_at: resolved_at.to_owned(),
        analysis_pending: None,
    }
}
