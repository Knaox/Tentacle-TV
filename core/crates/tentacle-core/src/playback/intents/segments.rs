//! Sur la porte : les passages (intro, résumé, générique) — leur résolution,
//! le candidat au saut, l'enchaînement, l'arbitre des habillages.
//!
//! Les réducteurs (`decideAutoNext`, `decideIntroSkip`) n'ont pas d'état
//! caché : le client garde l'état que la réponse lui rend, et le redonne au
//! tour suivant. Aucune horloge n'est lue : le temps écoulé est une entrée.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::door::Refusal;
use crate::playback::segments::{
    self, AutoNextConfig, AutoNextEffect, AutoNextEligibilityInput, AutoNextInput, AutoNextState, IntroSkipAction,
    IntroSkipInput, IntroSkipState, OverlayArbiterInput, OverlayFrameInput, PlaybackSegmentsResponse, PlaybackSettings,
    PlayerOverlay, SegmentSources, SkipCandidate, SkipCandidateInput,
};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum PlaybackSegmentsIntent {
    /// Les passages d'un titre d'après ses sources (segments de Jellyfin,
    /// greffons, chapitres, fin de média) — ce que rend le serveur Tentacle à
    /// `GET /api/playback/segments/:itemId`, calculé ici pour le mode direct.
    #[serde(rename = "resolveSegments", rename_all = "camelCase")]
    ResolveSegments {
        item_id: String,
        runtime_ms: f64,
        sources: Box<SegmentSources>,
        /// L'heure de la résolution (ISO 8601), donnée par l'appelant.
        resolved_at: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        library_id: Option<String>,
    },
    /// Une réponse venue de l'extérieur (serveur, cache), lue avec tolérance ;
    /// `null` si elle ne tient pas.
    #[serde(rename = "parseSegments")]
    ParseSegments {
        #[ts(type = "unknown")]
        raw: Value,
    },
    /// Les réglages livrés des passages et de l'épisode suivant.
    #[serde(rename = "defaultPlaybackSettings")]
    DefaultPlaybackSettings,
    /// Des réglages venus de l'extérieur (serveur, stockage, cache d'avant),
    /// rendus complets et sains : chaque champ illisible retombe sur son défaut.
    #[serde(rename = "normalizePlaybackSettings")]
    NormalizePlaybackSettings {
        #[ts(type = "unknown")]
        raw: Value,
    },
    /// Le passage à proposer (ou à sauter) à cette position ; `null` : aucun.
    /// La retenue Watch Together (`groupHold`) y est : rien avant « tous prêts ».
    #[serde(rename = "findSkipCandidate")]
    FindSkipCandidate(Box<SkipCandidateInput>),
    /// L'entrée de `findSkipCandidate` d'après ce que la coquille de lecture sait.
    #[serde(rename = "skipFrameInput")]
    SkipFrameInput {
        player: Box<OverlayFrameInput>,
        settings: Box<PlaybackSettings>,
    },
    /// L'épisode suivant peut-il s'enchaîner maintenant ?
    #[serde(rename = "autoNextEligible")]
    AutoNextEligible(Box<AutoNextEligibilityInput>),
    /// Ce qui se montre par-dessus la lecture : un seul habillage à la fois.
    #[serde(rename = "arbitrateOverlay")]
    ArbitrateOverlay(Box<OverlayArbiterInput>),
    /// Un pas du moteur de l'enchaînement : état + entrée → état + effet.
    #[serde(rename = "decideAutoNext")]
    DecideAutoNext {
        state: AutoNextState,
        input: AutoNextInput,
        config: AutoNextConfig,
    },
    /// Un pas du saut d'intro : état + entrée → état + action.
    #[serde(rename = "decideIntroSkip", rename_all = "camelCase")]
    DecideIntroSkip {
        state: IntroSkipState,
        input: IntroSkipInput,
        previous_visible: bool,
    },
}

/// Un pas de l'enchaînement : l'état à garder, et ce qu'il faut faire.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AutoNextStep {
    pub state: AutoNextState,
    pub effect: AutoNextEffect,
}

/// Un pas du saut d'intro : l'état à garder, et ce qu'il faut faire.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IntroSkipStep {
    pub state: IntroSkipState,
    pub action: IntroSkipAction,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum PlaybackSegmentsAnswer {
    #[serde(rename = "resolveSegments")]
    ResolveSegments(Box<PlaybackSegmentsResponse>),
    #[serde(rename = "parseSegments")]
    ParseSegments(Option<Box<PlaybackSegmentsResponse>>),
    #[serde(rename = "defaultPlaybackSettings")]
    DefaultPlaybackSettings(Box<PlaybackSettings>),
    #[serde(rename = "normalizePlaybackSettings")]
    NormalizePlaybackSettings(Box<PlaybackSettings>),
    #[serde(rename = "findSkipCandidate")]
    FindSkipCandidate(Option<Box<SkipCandidate>>),
    #[serde(rename = "skipFrameInput")]
    SkipFrameInput(Box<SkipCandidateInput>),
    #[serde(rename = "autoNextEligible")]
    AutoNextEligible(bool),
    #[serde(rename = "arbitrateOverlay")]
    ArbitrateOverlay(Box<PlayerOverlay>),
    #[serde(rename = "decideAutoNext")]
    DecideAutoNext(Box<AutoNextStep>),
    #[serde(rename = "decideIntroSkip")]
    DecideIntroSkip(Box<IntroSkipStep>),
}

pub fn handle(intent: PlaybackSegmentsIntent) -> Result<PlaybackSegmentsAnswer, Refusal> {
    Ok(match intent {
        PlaybackSegmentsIntent::ResolveSegments {
            item_id,
            runtime_ms,
            sources,
            resolved_at,
            library_id,
        } => PlaybackSegmentsAnswer::ResolveSegments(Box::new(segments::resolve_playback_segments(
            &item_id,
            runtime_ms,
            &sources,
            &resolved_at,
            library_id.as_deref(),
        ))),
        PlaybackSegmentsIntent::ParseSegments { raw } => {
            PlaybackSegmentsAnswer::ParseSegments(segments::parse_playback_segments_response(&raw).map(Box::new))
        }
        PlaybackSegmentsIntent::DefaultPlaybackSettings => {
            PlaybackSegmentsAnswer::DefaultPlaybackSettings(Box::new(segments::default_playback_settings()))
        }
        PlaybackSegmentsIntent::NormalizePlaybackSettings { raw } => {
            PlaybackSegmentsAnswer::NormalizePlaybackSettings(Box::new(segments::normalize_playback_settings(&raw)))
        }
        PlaybackSegmentsIntent::FindSkipCandidate(input) => {
            PlaybackSegmentsAnswer::FindSkipCandidate(segments::find_skip_candidate(&input).map(Box::new))
        }
        PlaybackSegmentsIntent::SkipFrameInput { player, settings } => {
            PlaybackSegmentsAnswer::SkipFrameInput(Box::new(segments::build_frame_input(&player, &settings)))
        }
        PlaybackSegmentsIntent::AutoNextEligible(input) => {
            PlaybackSegmentsAnswer::AutoNextEligible(segments::auto_next_eligible(&input))
        }
        PlaybackSegmentsIntent::ArbitrateOverlay(input) => {
            PlaybackSegmentsAnswer::ArbitrateOverlay(Box::new(segments::arbitrate_overlay(&input)))
        }
        PlaybackSegmentsIntent::DecideAutoNext { state, input, config } => {
            let (state, effect) = segments::decide_auto_next(&state, &input, &config);
            PlaybackSegmentsAnswer::DecideAutoNext(Box::new(AutoNextStep { state, effect }))
        }
        PlaybackSegmentsIntent::DecideIntroSkip {
            state,
            input,
            previous_visible,
        } => {
            let (state, action) = segments::decide_intro_skip(state, input, previous_visible);
            PlaybackSegmentsAnswer::DecideIntroSkip(Box::new(IntroSkipStep { state, action }))
        }
    })
}
