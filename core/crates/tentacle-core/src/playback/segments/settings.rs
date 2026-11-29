//! Les réglages de lecture d'un COMPTE — segments et enchaînement d'épisode.
//!
//! Portage de la part de `playbackSettings.ts` (shared) que lisent les règles
//! des passages : les TYPES, les défauts livrés, et le seuil « avant la fin »
//! (`resolveBeforeEnd`, `beforeEndPositionMs`). La normalisation d'une valeur
//! venue de l'extérieur (`normalizePlaybackSettings`) n'est pas portée ici.
//!
//! Une règle : les réglages d'« épisode suivant » sont STRICTEMENT
//! indépendants — afficher la fiche, décompter, enchaîner, afficher l'affiche
//! de fin. L'intrication historique (couper le décompte masquait la fiche)
//! est le bug que cette structure interdit.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::js_math::js_max;
use crate::playback::js_number::js_round;

/// `button` : proposer ; `auto` : décompte puis saut ; `off` : ne rien faire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum SegmentAction {
    Button,
    Auto,
    Off,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SegmentSettings {
    pub action: SegmentAction,
    /// Montrer le décompte quand `action` vaut `auto`.
    pub countdown_visible: bool,
    /// Délai avant le saut automatique, en millisecondes.
    pub auto_delay_ms: f64,
}

/// Comment se compte le « avant la fin » : en proportion, ou en secondes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum BeforeEndMode {
    Percent,
    Seconds,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BeforeEndTarget {
    pub mode: BeforeEndMode,
    /// Pourcentage de la durée, ou secondes avant la fin.
    pub value: f64,
}

/// Une règle ciblée : ce seuil-là, pour ces bibliothèques-là. Les séries d'une
/// heure et les animés de vingt minutes n'ont pas la même queue de fichier.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BeforeEndRule {
    /// Bibliothèques visées. Une règle sans cible ne s'applique à rien.
    pub library_ids: Vec<String>,
    pub mode: BeforeEndMode,
    pub value: f64,
}

/// Quand proposer la suite : au début du générique, ou peu avant la fin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum NextEpisodeTrigger {
    OutroStart,
    BeforeEnd,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct NextEpisodeSettings {
    /// Afficher la fiche « à suivre ».
    pub next_card: bool,
    /// Afficher un compte à rebours sur la fiche et l'écran de fin.
    pub next_countdown: bool,
    /// Durée de ce compte à rebours, en ms. ⚠️ Un PLAFOND : le moteur ne la
    /// retient que si le média a encore ce temps-là devant lui (`auto_next.rs`).
    pub next_countdown_ms: f64,
    /// Lancer l'épisode suivant à l'expiration du décompte.
    pub next_auto_play: bool,
    /// Afficher l'affiche PLEIN ÉCRAN à la toute fin de l'épisode —
    /// indépendante de `nextCard` : refuser la fiche du générique n'a jamais
    /// voulu dire renoncer à la suite.
    pub next_final_card: bool,
    pub next_trigger: NextEpisodeTrigger,
    /// Le repli temporel est-il actif ? Sans générique signalé et sans ce
    /// repli, la fin d'un épisode reste nue : seul l'écran de fin subsiste.
    pub before_end_enabled: bool,
    /// Ce qui s'applique aux bibliothèques qu'aucune règle ne vise.
    pub before_end_default: BeforeEndTarget,
    /// Les règles ciblées, dans l'ordre : la PREMIÈRE qui vise gagne.
    pub before_end_rules: Vec<BeforeEndRule>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlaybackSettings {
    pub intro: SegmentSettings,
    /// Générique de fin d'un ÉPISODE.
    pub outro: SegmentSettings,
    /// Générique de fin d'un FILM — un réglage à lui : sur un épisode, le
    /// générique est occupé par la fiche « à suivre » ; sur un film, « passer »
    /// veut dire rejoindre la scène post-générique, ou terminer.
    pub outro_film: SegmentSettings,
    pub recap: SegmentSettings,
    pub preview: SegmentSettings,
    pub next: NextEpisodeSettings,
}

/// Cinq secondes : le temps de voir la pilule et de s'y opposer.
pub const SEGMENT_AUTO_DELAY_DEFAULT_MS: f64 = 5_000.0;
pub const SEGMENT_AUTO_DELAY_MAX_MS: f64 = 30_000.0;

/// Le compte à rebours livré : le temps de lire le titre suivant et de dire non.
pub const NEXT_COUNTDOWN_DEFAULT_MS: f64 = 10_000.0;
/// En deçà, la fiche n'aurait pas le temps d'être lue.
pub const NEXT_COUNTDOWN_MIN_MS: f64 = 1_000.0;
pub const NEXT_COUNTDOWN_MAX_MS: f64 = 60_000.0;

pub const NEXT_BEFORE_END_SECONDS_MIN: f64 = 5.0;
pub const NEXT_BEFORE_END_SECONDS_MAX: f64 = 300.0;
/// Sous 50 %, ce n'est plus « avant la fin » — c'est le milieu du média.
pub const NEXT_BEFORE_END_PERCENT_MIN: f64 = 50.0;
pub const NEXT_BEFORE_END_PERCENT_MAX: f64 = 100.0;

/// Quatre-vingt-dix-huit pour cent : le seuil global livré. Une proportion,
/// parce qu'elle vaut pour les deux formats du foyer sans réglage.
pub const BEFORE_END_DEFAULT: BeforeEndTarget = BeforeEndTarget {
    mode: BeforeEndMode::Percent,
    value: 98.0,
};

/// Au-delà, la liste de règles devient un formulaire, plus un réglage.
pub const BEFORE_END_MAX_RULES: usize = 12;

const fn segment_default(action: SegmentAction) -> SegmentSettings {
    SegmentSettings {
        action,
        countdown_visible: true,
        auto_delay_ms: SEGMENT_AUTO_DELAY_DEFAULT_MS,
    }
}

/// Les défauts LIVRÉS (`DEFAULT_PLAYBACK_SETTINGS`) : le début d'épisode et
/// l'aperçu du suivant se passent seuls après cinq secondes ; le résumé et le
/// générique de fin se PROPOSENT ; l'épisode suivant s'enchaîne. Le film passe
/// son générique tout seul, sans danger : quand rien ne suit, le bouton
/// s'impose quel que soit ce réglage (`skip_candidate.rs`).
pub fn default_playback_settings() -> PlaybackSettings {
    PlaybackSettings {
        intro: segment_default(SegmentAction::Auto),
        outro: segment_default(SegmentAction::Button),
        outro_film: segment_default(SegmentAction::Auto),
        recap: segment_default(SegmentAction::Button),
        preview: segment_default(SegmentAction::Auto),
        next: NextEpisodeSettings {
            next_card: true,
            next_countdown: true,
            next_countdown_ms: NEXT_COUNTDOWN_DEFAULT_MS,
            next_auto_play: true,
            next_final_card: true,
            next_trigger: NextEpisodeTrigger::OutroStart,
            before_end_enabled: true,
            before_end_default: BEFORE_END_DEFAULT,
            before_end_rules: Vec::new(),
        },
    }
}

/// Le seuil qui s'applique à CETTE bibliothèque — rien quand le repli est
/// éteint. La PREMIÈRE règle qui vise l'emporte : l'ordre de la liste est le
/// seul arbitre, et il est sous les yeux de l'utilisateur.
pub fn resolve_before_end(next: &NextEpisodeSettings, library_id: Option<&str>) -> Option<BeforeEndTarget> {
    if !next.before_end_enabled {
        return None;
    }
    let rule = library_id.and_then(|library_id| {
        next.before_end_rules
            .iter()
            .find(|rule| rule.library_ids.iter().any(|id| id == library_id))
    });
    Some(match rule {
        Some(rule) => BeforeEndTarget {
            mode: rule.mode,
            value: rule.value,
        },
        None => next.before_end_default,
    })
}

/// La position, en ms, à partir de laquelle la suite se propose. Rien quand
/// la durée est inconnue — on ne devine pas une fin qu'on ne connaît pas.
pub fn before_end_position_ms(target: &BeforeEndTarget, runtime_ms: f64) -> Option<f64> {
    if runtime_ms <= 0.0 {
        return None;
    }
    Some(match target.mode {
        BeforeEndMode::Percent => js_round((runtime_ms * target.value) / 100.0),
        BeforeEndMode::Seconds => js_max(0.0, runtime_ms - target.value * 1000.0),
    })
}
