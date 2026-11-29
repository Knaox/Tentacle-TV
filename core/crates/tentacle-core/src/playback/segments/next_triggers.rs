//! QUAND l'épisode suivant peut se proposer — deux questions, pas une.
//!
//! Portage à l'identique de `nextTriggers.ts` (shared).
//! `next_card_trigger_reached` répond pour la FICHE, qui a une fenêtre : elle
//! se retire pour ne pas couvrir une scène post-générique.
//! `next_episode_reachable` répond pour l'ACCÈS, qui ne doit plus disparaître
//! une fois offert. Les confondre est le défaut corrigé ici : sauter le
//! générique d'un média à scène finale faisait disparaître la suite jusqu'au
//! bout du fichier.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::settings::{NextEpisodeSettings, NextEpisodeTrigger, before_end_position_ms, resolve_before_end};
use super::skip_candidate::{SkipCandidateInput, find_skip_candidate};
use super::types::{ResolvedSegment, SegmentType, find_segments};
use super::window::WINDOW_TAIL_MS;

/// Le repli temporel de la bibliothèque : le seuil « avant la fin » est-il franchi ?
fn before_end_reached(position_ms: f64, runtime_ms: f64, next: &NextEpisodeSettings, library_id: Option<&str>) -> bool {
    let Some(target) = resolve_before_end(next, library_id) else {
        return false;
    };
    before_end_position_ms(&target, runtime_ms).is_some_and(|threshold| position_ms >= threshold)
}

/// Le déclencheur de la carte est-il franchi ? Sert aussi d'« éligibilité » au
/// moteur d'enchaînement — même sélecteur, aucune divergence possible.
///
/// L'ordre de confiance :
/// 1. un SECOND générique après la scène post-générique (le modèle Plex :
///    générique → scène → générique final) — la donnée la plus sûre ;
/// 2. le générique principal. S'il porte une scène derrière lui, la fenêtre
///    s'arrête à sa fin : la carte ne se pose JAMAIS par-dessus une scène que
///    l'utilisateur a choisi de garder ;
/// 3. à défaut de tout générique, le repli temporel de la bibliothèque.
///
/// Le repli ne s'applique donc JAMAIS quand un générique est connu — sauf
/// `nextTrigger: "beforeEnd"`, par lequel l'utilisateur passe outre.
pub fn next_card_trigger_reached(
    position_ms: f64,
    runtime_ms: f64,
    segments: &[ResolvedSegment],
    next: &NextEpisodeSettings,
    library_id: Option<&str>,
) -> bool {
    let outros = find_segments(segments, SegmentType::Outro);

    if let Some(main) = outros
        .first()
        .filter(|_| next.next_trigger == NextEpisodeTrigger::OutroStart)
    {
        let last = outros.last().filter(|_| outros.len() > 1);
        if last.is_some_and(|last| position_ms >= last.start_ms) {
            return true;
        }
        // La fenêtre se ferme au MÊME endroit que celle du bouton de saut
        // (`WINDOW_TAIL_MS`) : le saut « aller à la scène » vise `endMs` — le
        // bord même de la fenêtre — et tout atterrissage imprécis reposait la
        // position DEDANS, bouton effacé : la carte paraissait par-dessus la
        // scène qu'on venait justement de choisir de regarder.
        if main.has_content_after {
            return position_ms >= main.start_ms && position_ms < main.end_ms - WINDOW_TAIL_MS;
        }
        return position_ms >= main.start_ms;
    }

    before_end_reached(position_ms, runtime_ms, next, library_id)
}

/// L'épisode suivant est-il ATTEIGNABLE à cette position ?
///
/// Plus large que le déclencheur de la fiche, et c'est voulu : l'accès à la
/// suite ne doit plus disparaître une fois offert. Du début du générique (ou
/// du seuil « avant la fin », faute de générique) jusqu'au bout du fichier.
pub fn next_episode_reachable(
    position_ms: f64,
    runtime_ms: f64,
    segments: &[ResolvedSegment],
    next: &NextEpisodeSettings,
    library_id: Option<&str>,
) -> bool {
    let outro = find_segments(segments, SegmentType::Outro).into_iter().next();
    if let Some(outro) = outro.filter(|_| next.next_trigger == NextEpisodeTrigger::OutroStart) {
        return position_ms >= outro.start_ms;
    }
    before_end_reached(position_ms, runtime_ms, next, library_id)
}

/// Ce que l'éligibilité de l'enchaînement lit : le cadre du candidat de saut,
/// la durée, la bibliothèque et la revendication de la scène post-générique.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AutoNextEligibilityInput {
    #[serde(flatten)]
    pub frame: SkipCandidateInput,
    pub runtime_ms: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub library_id: Option<String>,
    /// La scène post-générique a été revendiquée (cf. `overlay_arbiter.rs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub post_credits_claimed: Option<bool>,
}

/// L'enchaînement d'épisode est-il ÉLIGIBLE ici et maintenant ?
///
/// UN SEUL sélecteur, pour la carte ET pour le minuteur : le moteur
/// d'enchaînement ne connaît ni position ni segments — si les deux ne disent
/// pas la même chose, l'épisode part sans qu'aucune surface l'ait annoncé
/// (c'est arrivé trois fois). Trois conditions :
/// 1. la fenêtre est franchie (`next_card_trigger_reached`) ;
/// 2. la scène post-générique n'a pas été revendiquée — cette porte tient
///    au-delà du candidat : dans le générique FINAL il n'y a plus de bouton ;
/// 3. AUCUN candidat de saut. Un bouton présent occupe la surface, et un
///    minuteur sans surface est le fantôme qu'on interdit (« aller à la scène
///    post-générique » affiché sans décompte, et l'épisode partait dix
///    secondes plus tard). Le candidat en sourdine est couvert par la même
///    porte : refuser un saut, c'est vouloir REGARDER ce qui passe.
///
/// L'écran de FIN n'en dépend pas : le média est terminé.
pub fn auto_next_eligible(input: &AutoNextEligibilityInput) -> bool {
    if input.post_credits_claimed == Some(true) {
        return false;
    }
    // Watch Together, salle pas « tous prêts » : le générique ne se passe pas
    // plus que l'intro — ni carte ni minuteur d'enchaînement.
    if input.frame.group_hold == Some(true) {
        return false;
    }
    // Un bouton occupe la surface — ni carte ni minuteur sous lui.
    if find_skip_candidate(&input.frame).is_some() {
        return false;
    }
    next_card_trigger_reached(
        input.frame.position_ms,
        input.runtime_ms,
        &input.frame.segments,
        &input.frame.settings.next,
        input.library_id.as_deref(),
    )
}
