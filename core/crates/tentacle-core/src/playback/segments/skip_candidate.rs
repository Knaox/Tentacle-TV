//! LE candidat de saut — quel bouton, à quelle position, et pour quel geste.
//!
//! Portage à l'identique de `skipCandidate.ts` (shared). Séparé de l'arbitre :
//! la règle d'ÉLIGIBILITÉ de l'enchaînement en a besoin (un passage refusé
//! doit faire taire la carte ET son minuteur).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::settings::{PlaybackSettings, SegmentAction, SegmentSettings};
use super::types::{ResolvedSegment, SegmentType};
use super::window::find_active_segment;

/// ⚠️ Des clés i18n : elles ne se renomment pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum SkipLabelKey {
    SkipIntro,
    SkipRecap,
    SkipPreview,
    SkipCredits,
    SkipToPostCredits,
    EndPlayback,
    GoToNextEpisode,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum SkipAction {
    Seek { to_ms: f64 },
    NextEpisode,
    EndOfPlayback,
}

fn skip_label(kind: SegmentType) -> Option<SkipLabelKey> {
    match kind {
        SegmentType::Intro => Some(SkipLabelKey::SkipIntro),
        SegmentType::Recap => Some(SkipLabelKey::SkipRecap),
        SegmentType::Preview => Some(SkipLabelKey::SkipPreview),
        SegmentType::Outro | SegmentType::Commercial => None,
    }
}

/// Le réglage qui gouverne ce passage.
///
/// ⚠️ Le générique de fin en a DEUX — un pour les épisodes, un pour les films.
/// L'appelant dit lequel : sur un épisode, la fiche « à suivre » occupe déjà
/// le générique ; sur un film il n'y a rien d'autre, et « passer » veut dire
/// rejoindre une scène ou terminer.
pub fn segment_settings_for(
    settings: &PlaybackSettings,
    kind: SegmentType,
    is_episode: bool,
) -> Option<&SegmentSettings> {
    match kind {
        SegmentType::Intro => Some(&settings.intro),
        SegmentType::Outro if is_episode => Some(&settings.outro),
        SegmentType::Outro => Some(&settings.outro_film),
        SegmentType::Recap => Some(&settings.recap),
        SegmentType::Preview => Some(&settings.preview),
        // Commercial : pas de réglage, pas d'overlay.
        SegmentType::Commercial => None,
    }
}

/// Un bouton de saut candidat — AVANT refus et décompte (la coquille de
/// lecture s'en sert pour piloter le réducteur sans redire ces règles).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SkipCandidate {
    pub segment: ResolvedSegment,
    pub label_key: SkipLabelKey,
    pub action: SkipAction,
    pub settings: SegmentSettings,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SkipCandidateInput {
    pub segments: Vec<ResolvedSegment>,
    pub position_ms: f64,
    /// La lecture a réellement commencé (première image rendue).
    pub has_started: bool,
    pub is_episode: bool,
    pub has_next_episode: bool,
    pub settings: PlaybackSettings,
    /// Watch Together : la salle n'est pas « tous prêts ». Aucun saut de
    /// passage — ni bouton, ni décompte, ni proposition à la salle — tant que
    /// tous les membres attendus ne sont pas posés : sinon le premier arrivé
    /// sautait l'intro seul (bug du 20/10). Absent : hors séance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub group_hold: Option<bool>,
}

pub fn find_skip_candidate(input: &SkipCandidateInput) -> Option<SkipCandidate> {
    if input.group_hold == Some(true) {
        return None;
    }
    let active = find_active_segment(&input.segments, input.position_ms, input.has_started)?;
    let settings = segment_settings_for(&input.settings, active.segment_type, input.is_episode)
        .filter(|settings| settings.action != SegmentAction::Off)?;
    let candidate = |label_key, action, settings| SkipCandidate {
        segment: active.clone(),
        label_key,
        action,
        settings,
    };
    let seek = SkipAction::Seek { to_ms: active.end_ms };

    if active.segment_type != SegmentType::Outro {
        return Some(candidate(skip_label(active.segment_type)?, seek, *settings));
    }
    if active.has_content_after {
        // « Passer » = rejoindre la scène post-générique, on reste sur le média.
        return Some(candidate(SkipLabelKey::SkipToPostCredits, seek, *settings));
    }
    if !input.is_episode {
        // Film au générique SANS scène derrière : plus rien du tout. « Terminer
        // la lecture » n'apportait rien qu'attendre ne donne pas, et en Watch
        // Together il fermait la lecture d'un membre au milieu de la séance
        // (demandé le 30.08) : un film n'affiche un bouton QUE s'il y a une
        // scène post-générique à rejoindre.
        return None;
    }
    if !input.has_next_episode {
        // Dernier épisode : il n'y a RIEN à passer — « passer » voudrait dire
        // quitter la lecture, et le libellé le dit. Le décompte n'est autorisé
        // que sur le générique FINAL (celui qui reprend après une scène
        // post-générique : tout a été vu). Sur le générique PRINCIPAL, le
        // bouton reste imposé quel que soit le réglage : un décompte qui ferme
        // la lecture au bout de cinq secondes de générique ne se rattrape pas.
        let settings = if is_final_credits(&input.segments, active) {
            *settings
        } else {
            SegmentSettings {
                action: SegmentAction::Button,
                ..*settings
            }
        };
        return Some(candidate(
            SkipLabelKey::EndPlayback,
            SkipAction::EndOfPlayback,
            settings,
        ));
    }
    // Épisode + suivant + générique jusqu'au bout : la carte parle.
    None
}

/// Ce générique est-il celui qui REPREND après une scène post-générique ?
///
/// Le témoin est qu'un autre générique s'est terminé avant lui : la scène a
/// donc déjà été proposée, et vue. Aucune position n'entre en jeu — c'est la
/// structure du média qui répond. « Un autre » se juge par IDENTITÉ, comme le
/// TypeScript (`s !== active`) : `active` est un élément de `segments`.
fn is_final_credits(segments: &[ResolvedSegment], active: &ResolvedSegment) -> bool {
    segments.iter().any(|segment| {
        segment.segment_type == SegmentType::Outro
            && !std::ptr::eq(segment, active)
            && segment.end_ms <= active.start_ms
    })
}
