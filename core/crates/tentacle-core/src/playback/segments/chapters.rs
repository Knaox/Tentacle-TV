//! Ce que les CHAPITRES d'un fichier savent des passages — et ce qu'ils ne savent pas.
//!
//! Portage à l'identique de `segmentChapters.ts` (shared). Deux services :
//! 1. **combler** un Intro ou un Outro qu'aucun fournisseur n'a signalé, à
//!    partir d'un chapitre NOMMÉ (« End Credits », « Générique de fin ») ;
//! 2. **affiner la fin d'un Outro** — le service qui sauve les scènes
//!    post-génériques. Aucun fournisseur ne sait où le générique s'ARRÊTE
//!    (mesuré le 29.08 sur 10.11.8, quatre greffons : `EndTicks` valait
//!    `RunTimeTicks` sur tous les films) ; les chapitres d'un vrai disque, si
//!    (« Deadpool & Wolverine » : Outro 119:49 → 127:55, chapitre à 126:47).
//!
//! Le garde-fou : des chapitres AUTO-GÉNÉRÉS, posés toutes les cinq ou dix
//! minutes, tombent forcément au milieu du générique. On rejette donc tout
//! jeu régulièrement espacé : un découpage de disque ne l'est jamais.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::bounds::{RawSegmentBounds, SegmentBoundsByType};
use super::chapter_names::{names_intro, names_outro};
use super::js_math::{js_max_of, js_min_of, js_sort_by_number};
use super::types::{POST_CREDITS_MIN_MS, SegmentSource, SegmentType, TICKS_PER_MS};

/// Chapitre Jellyfin — le champ `Chapters` du DTO de l'item.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase")]
#[ts(export)]
pub struct ChapterMarker {
    pub start_position_ticks: f64,
    /// Jellyfin rend `null` pour un chapitre sans titre : il ne nomme rien.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub name: Option<String>,
}

impl ChapterMarker {
    fn start_ms(&self) -> f64 {
        self.start_position_ticks / TICKS_PER_MS
    }

    fn name(&self) -> &str {
        self.name.as_deref().unwrap_or_default()
    }
}

/// Un chapitre qui commence si près du début du générique n'est pas une scène :
/// c'est le chapitre DU générique, décalé de quelques secondes.
const STINGER_MARGIN_MS: f64 = 60_000.0;

/// En deçà, deux jeux de chapitres ne se distinguent pas — on ne conclut rien.
const MIN_CHAPTERS_FOR_SPACING_TEST: usize = 4;

/// Écart toléré entre le plus grand et le plus petit intervalle, en proportion.
const REGULAR_SPACING_TOLERANCE: f64 = 0.05;

/// Comble Intro et Outro manquants depuis les chapitres nommés. Fin d'un
/// chapitre = début du suivant ; pour un générique en dernier chapitre, la fin
/// est la durée du média. Sans durée connue, aucun Outro de chapitre n'est
/// posé (trop d'heuristique empilée pour oser un bouton).
pub fn fill_from_chapters(bounds: &mut SegmentBoundsByType, chapters: Option<&[ChapterMarker]>, runtime_ms: f64) {
    let Some(chapters) = chapters.filter(|chapters| chapters.len() >= 2) else {
        return;
    };

    let mut outro: Option<RawSegmentBounds> = None;
    for (index, chapter) in chapters.iter().enumerate() {
        let start_ms = chapter.start_ms();
        let next_start_ms = chapters.get(index + 1).map(ChapterMarker::start_ms);

        if names_intro(chapter.name()) {
            if let Some(end_ms) = next_start_ms.filter(|_| !bounds.has(SegmentType::Intro)) {
                let intro = RawSegmentBounds {
                    start_ms,
                    end_ms,
                    source: SegmentSource::Chapters,
                };
                bounds.set(SegmentType::Intro, vec![intro]);
            }
            continue;
        }
        if runtime_ms > 0.0 && names_outro(chapter.name()) {
            // Le DERNIER chapitre correspondant l'emporte — c'est lui, le
            // générique de fin (comportement historique conservé).
            outro = Some(RawSegmentBounds {
                start_ms,
                end_ms: next_start_ms.unwrap_or(runtime_ms),
                source: SegmentSource::Chapters,
            });
        }
    }
    if let Some(outro) = outro.filter(|_| !bounds.has(SegmentType::Outro)) {
        bounds.set(SegmentType::Outro, vec![outro]);
    }
}

/// Les débuts de chapitre exploitables, en ms — rien quand le découpage est
/// régulier, donc auto-généré, donc muet sur le contenu.
pub fn meaningful_chapter_starts(chapters: Option<&[ChapterMarker]>) -> Option<Vec<f64>> {
    let chapters = chapters.filter(|chapters| chapters.len() >= 2)?;
    let mut starts: Vec<f64> = chapters
        .iter()
        .map(ChapterMarker::start_ms)
        .filter(|ms| ms.is_finite() && *ms >= 0.0)
        .collect();
    js_sort_by_number(&mut starts, |ms| *ms);
    if starts.len() < 2 {
        return None;
    }

    let gaps: Vec<f64> = starts.windows(2).map(|pair| pair[1] - pair[0]).collect();
    if gaps.len() >= MIN_CHAPTERS_FOR_SPACING_TEST - 1 {
        let shortest = js_min_of(gaps.iter().copied());
        let longest = js_max_of(gaps.iter().copied());
        // Des intervalles quasi identiques = une découpe posée à la machine.
        if longest > 0.0 && (longest - shortest) / longest <= REGULAR_SPACING_TOLERANCE {
            return None;
        }
    }
    Some(starts)
}

/// Ramène la fin d'un Outro au début de la scène qui le suit, quand un chapitre
/// la désigne. Ne fait RIEN si le segment laisse déjà de la place après lui
/// (un fournisseur a déjà tranché) ou si les chapitres ne prouvent rien.
pub fn refine_outro_with_chapters(
    bounds: &mut SegmentBoundsByType,
    chapters: Option<&[ChapterMarker]>,
    runtime_ms: f64,
) {
    // On n'affine que le générique PRINCIPAL : si un second marqueur existe, la
    // scène est déjà bornée par lui, et bien mieux qu'un chapitre ne le ferait.
    let Some(outros) = bounds.get_mut(SegmentType::Outro) else {
        return;
    };
    if outros.len() != 1 || runtime_ms <= 0.0 {
        return;
    }
    let outro = &mut outros[0];
    if runtime_ms - outro.end_ms >= POST_CREDITS_MIN_MS {
        return;
    }

    let Some(starts) = meaningful_chapter_starts(chapters) else {
        return;
    };

    // La PREMIÈRE marque à l'intérieur : sur un film à deux scènes (mi-générique
    // puis post-générique), c'est celle-là qu'on veut rejoindre.
    let stinger = starts
        .into_iter()
        .find(|ms| *ms >= outro.start_ms + STINGER_MARGIN_MS && *ms <= runtime_ms - POST_CREDITS_MIN_MS);
    if let Some(stinger) = stinger {
        outro.end_ms = stinger;
    }
}
