//! CE QU'UN TÉLÉPHONE MONTRE AUTOUR DU FILM : la page qui prend l'écran, les panneaux qui ont quelque chose à dire, UN avis à
//! la fois, l'image dans l'image, le rappel quand personne ne voit l'écran. L'app dessine et met les mots ; elle ne choisit
//! rien. Le bureau a son propre habillage : il n'en reçoit rien (`PlayerSessionState.screen` y vaut `null`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::advice::PlayerAdvice;
use super::report::PlayerPhase;
use super::state::Session;
use super::view::PlayerPresence;
use crate::playback::problems::{
    DescribeProblemInput, ProblemCause, ProblemContext, ProblemModel, describe_problem, wire_name,
};
use crate::playback::quality::{QualityDropNoticeView, SourceQuality};
use crate::playback::segments::PlayerOverlay;

/// La page qui prend tout l'écran, par-dessus les commandes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PlayerPage {
    /// Un échec, en mots et en gestes.
    Problem,
    /// Le film est fini, la suite se propose.
    Next,
    /// « Vous regardez encore ? »
    Presence,
    /// Aucune image encore, ou un échec qui se diagnostique.
    Opening,
}

/// Un panneau qui a quelque chose à montrer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PlayerPanel {
    Episodes,
    Tracks,
    Quality,
}

/// L'image dans l'image.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PlayerPip {
    /// Aucune image d'ici à montrer : avant la première, à la fin, sur un échec, ou elle est sur une télé.
    #[default]
    None,
    /// Le bouton se propose ; en pause, quitter l'app ne l'ouvre pas (comme AVKit).
    Offered,
    /// Quitter l'app l'ouvre d'elle-même.
    Auto,
}

/// « Vous regardez encore ? », quand l'app est derrière : une notification le dit à la place de l'écran.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum PlayerReminder {
    /// La question ; `seconds` : la durée du décompte.
    Ask { seconds: f64 },
    /// Sans réponse : la lecture s'est mise en pause.
    Paused,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlayerScreen {
    /// `null` : les commandes.
    pub page: Option<PlayerPage>,
    pub panels: Vec<PlayerPanel>,
    pub advice: Option<PlayerAdvice>,
    pub picture_in_picture: PlayerPip,
    pub reminder: Option<PlayerReminder>,
    /// Ce que vaut la source : « 4K, Dolby Vision, Atmos » ; `null` : Jellyfin n'en dit rien.
    pub source_line: Option<String>,
    /// Le débit de chaque palier de `quality.ladder`, comme on le lit : « 2,5 Mb/s ».
    pub tier_lines: Vec<Option<String>>,
}

/// Ce que l'écran d'un titre retient.
#[derive(Clone, Debug, Default)]
pub(super) struct ScreenMemory {
    /// Une image de ce titre a paru : l'attente d'ouverture est finie, même si son flux se refait ensuite.
    pub seen: bool,
    /// L'ouverture dont on a chassé l'avis de blocage : il ne revient pas pour elle.
    pub closed_stall: Option<u32>,
    /// « Qualité réduite », tant qu'on ne l'a pas chassée.
    pub quality: Option<(QualityDropNoticeView, bool)>,
    /// « Ne plus afficher » vient d'être choisi, et peut s'annuler.
    pub hidden: bool,
}

/// Un débit, comme on le lit : « 20 Mb/s », « 2,5 Mb/s ».
fn bitrate_line(bps: f64, locale: &str) -> String {
    let tenths = (bps / 100_000.0).round();
    let text = if tenths % 10.0 == 0.0 {
        format!("{:.0}", tenths / 10.0)
    } else {
        format!("{:.1}", tenths / 10.0)
    };
    let text = if locale.starts_with("fr") {
        text.replace('.', ",")
    } else {
        text
    };
    format!("{text} Mb/s")
}

fn source_line(source: &SourceQuality) -> Option<String> {
    let range = if source.is_dolby_vision {
        "Dolby Vision"
    } else if source.is_hdr {
        "HDR"
    } else {
        ""
    };
    let resolution = source
        .resolution
        .map(|resolution| wire_name(&resolution))
        .unwrap_or_default();
    let atmos = if source.is_dolby_atmos { "Atmos" } else { "" };
    let parts = [resolution.as_str(), range, atmos];
    let line = parts
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(", ");
    (!line.is_empty()).then_some(line)
}

/// Le fichier gardé n'est plus sur l'appareil. « Réessayer » le cherche encore, puis passe par le serveur s'il répond.
pub(super) fn file_gone() -> ProblemModel {
    let model = describe_problem(&DescribeProblemInput {
        cause: ProblemCause::OfflineFileMissing,
        context: ProblemContext::OfflinePlayback,
        availability: None,
        details: None,
        values: None,
        presentation: None,
    });
    let retry = describe_problem(&DescribeProblemInput {
        cause: ProblemCause::EngineFailed,
        context: ProblemContext::OfflinePlayback,
        availability: None,
        details: None,
        values: None,
        presentation: None,
    });
    ProblemModel {
        hint_key: None,
        actions: retry.actions,
        ..model
    }
}

impl Session {
    fn page(&self, failed: bool) -> Option<PlayerPage> {
        let overlay = self.passages.view.as_ref().map(|view| &view.overlay);
        if failed {
            Some(PlayerPage::Problem)
        } else if matches!(overlay, Some(PlayerOverlay::NextCard { is_final: true, .. })) {
            Some(PlayerPage::Next)
        } else if !self.screen.seen || self.trouble.diagnosing {
            Some(PlayerPage::Opening)
        } else {
            (self.presence.shown != PlayerPresence::Quiet).then_some(PlayerPage::Presence)
        }
    }

    fn panels(&self) -> Vec<PlayerPanel> {
        let watch = self.watch();
        let kept = self.kept.is_some();
        let tracks = if kept {
            self.kept_menu.audio.len() + self.kept_menu.subtitles.len()
        } else {
            watch.map_or(0, |watch| watch.audio_tracks.len() + watch.subtitle_tracks.len())
        };
        let shown = [
            (
                PlayerPanel::Episodes,
                watch.is_some_and(|watch| watch.series_id.is_some()),
            ),
            // Aucune piste connue, aucun palier : pas de panneau vide.
            (PlayerPanel::Tracks, tracks > 0),
            (PlayerPanel::Quality, !kept && !self.ladder.is_empty()),
        ];
        shown
            .into_iter()
            .filter(|(_, has)| *has)
            .map(|(panel, _)| panel)
            .collect()
    }

    fn picture_in_picture(&self, failed: bool) -> PlayerPip {
        let elsewhere = self.engine.cast || self.engine.air_play;
        if !self.screen.seen || self.facts.phase == PlayerPhase::Ended || failed || elsewhere {
            PlayerPip::None
        } else if self.facts.paused {
            PlayerPip::Offered
        } else {
            PlayerPip::Auto
        }
    }

    /// Hors de vue, la question et la pause se notifient ; l'app revenue, elles se voient.
    fn reminder(&self, behind: bool) -> Option<PlayerReminder> {
        match self.presence.shown {
            _ if !behind => None,
            PlayerPresence::Quiet => None,
            PlayerPresence::Asking { countdown_ms, .. } => Some(PlayerReminder::Ask {
                seconds: (countdown_ms / 1_000.0).round(),
            }),
            PlayerPresence::Paused => Some(PlayerReminder::Paused),
        }
    }

    /// L'habillage d'un téléphone ; `None` au bureau. `failed` : un échec se montre. `behind` : l'app n'est pas à l'écran.
    pub(super) fn phone_screen(&self, failed: bool, behind: bool) -> Option<PlayerScreen> {
        if !self.on_a_phone() {
            return None;
        }
        let locale = self.setup.locale.as_str();
        let line = |bitrate: Option<f64>| bitrate.map(|bps| bitrate_line(bps, locale));
        Some(PlayerScreen {
            page: self.page(failed),
            panels: self.panels(),
            advice: self.advice(),
            picture_in_picture: self.picture_in_picture(failed),
            reminder: self.reminder(behind),
            source_line: self.source.as_ref().and_then(source_line),
            tier_lines: self.ladder.iter().map(|preset| line(preset.bitrate)).collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rate_is_written_as_it_is_read() {
        assert_eq!(bitrate_line(20_000_000.0, "fr"), "20 Mb/s");
        assert_eq!(bitrate_line(2_500_000.0, "fr-FR"), "2,5 Mb/s");
        assert_eq!(bitrate_line(2_500_000.0, "en"), "2.5 Mb/s");
    }

    #[test]
    fn a_vanished_file_can_be_looked_for_again() {
        let model = serde_json::to_value(file_gone()).expect("du JSON");
        assert_eq!(model["reasonKey"], "errors:reasonOfflineFileMissing");
        assert_eq!(model["titleKey"], "errors:titleOfflinePlayback");
        assert_eq!(model["hintKey"], serde_json::Value::Null);
        let keys: Vec<_> = model["actions"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|action| action["key"].clone())
            .collect();
        assert_eq!(keys, ["retry", "back"]);
        assert_eq!(model["code"], "offlinePlayback/offlineFileMissing");
    }
}
