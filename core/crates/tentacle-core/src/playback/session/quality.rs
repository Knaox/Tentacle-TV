//! LA QUALITÉ d'une séance : « Auto » (le plafond tiré du débit du lien, `link`), le palier choisi à la main, l'échelle
//! proposée, pourquoi elle baisse. « Auto » l'emporte tant que rien n'a été choisi pour CE titre ; un choix, même
//! « Originale », le désarme jusqu'au titre suivant.

use serde_json::Value;

use super::seat::Seat;
use super::state::{PlayerSessions, Session};
use super::view::PlayerSessionNews;
use crate::playback::open::PlaybackOpening;
use crate::playback::problems::wire_name;
use crate::playback::quality::{
    QualityDrop, QualityDropCap, QualityDropInput, QualityDropNoticeInput, QualityKey, QualityMediaItem,
    QualityMediaSource, QualityPreset, SourceQuality, build_quality_ladder, cap_for_bitrate, extract_source_quality,
    quality_drop, quality_drop_notice_view,
};
use crate::playback::recovery::{DiagnosisQualityPreset, lower_quality_tier};

/// Un palier demandé à Jellyfin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Tier {
    pub bitrate: f64,
    pub height: Option<f64>,
}

impl Tier {
    /// « Originale » n'en est pas un.
    pub fn of(preset: &QualityPreset) -> Option<Self> {
        preset.bitrate.map(|bitrate| Self {
            bitrate,
            height: preset.height,
        })
    }
}

/// Le plafond « Auto » d'une ouverture, et la mesure qui l'a décidé.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct AutoCap {
    pub preset: QualityPreset,
    pub measured_bps: f64,
}

/// La source d'un titre (sa première), telle que les règles de qualité la lisent.
fn source_of(item: &Value) -> Option<QualityMediaSource> {
    serde_json::from_value(item.get("MediaSources")?.get(0)?.clone()).ok()
}

/// Le plafond de ce titre sur un lien de ce débit ; `None` : lien inconnu, ou qui porte le fichier.
pub(super) fn cap_for(measured_bps: Option<f64>, item: &Value) -> Option<AutoCap> {
    let measured_bps = measured_bps?;
    let preset = cap_for_bitrate(source_of(item).as_ref(), Some(measured_bps))?;
    Some(AutoCap { preset, measured_bps })
}

/// Les paliers de la source ouverte, « Originale » en tête.
pub(super) fn ladder_of(media_source: &Value) -> Vec<QualityPreset> {
    let source: Option<QualityMediaSource> = serde_json::from_value(media_source.clone()).ok();
    build_quality_ladder(source.as_ref())
}

/// La définition et les plages de la source, pour le menu.
pub(super) fn source_quality(item: &Value) -> Option<SourceQuality> {
    let item: QualityMediaItem = serde_json::from_value(item.clone()).ok()?;
    Some(extract_source_quality(Some(&item)))
}

/// Pourquoi la qualité a baissé pour cette ouverture.
pub(super) fn drop_of(
    auto: bool,
    cap: Option<AutoCap>,
    item: &Value,
    opening: &PlaybackOpening,
) -> Option<QualityDrop> {
    let input = QualityDropInput {
        auto,
        requested_bps: opening.requested_bps,
        cap: cap.map(|cap| QualityDropCap {
            measured_bps: Some(cap.measured_bps),
        }),
        source: source_of(item),
        served: serde_json::from_value(opening.media_source.clone()).ok(),
    };
    quality_drop(&input).ok().flatten()
}

impl Session {
    /// Le palier sous celui servi : de « Originale » à la conversion, puis palier par palier ; un palier courant
    /// inconnu : le premier qui impose un débit.
    pub fn lighter(&self) -> Option<QualityPreset> {
        let presets: Vec<DiagnosisQualityPreset> = self
            .ladder
            .iter()
            .map(|preset| DiagnosisQualityPreset {
                key: wire_name(&preset.key),
                bitrate: preset.bitrate,
            })
            .collect();
        let shown = self.shown_bitrate();
        let current = self.ladder.iter().find(|preset| preset.bitrate == shown);
        let current = current.map(|preset| wire_name(&preset.key)).unwrap_or_default();
        let lower = lower_quality_tier(&presets, &current)?;
        self.ladder.iter().find(|preset| preset.key.as_str() == lower).copied()
    }

    /// L'utilisateur reprend la main sur la qualité.
    pub fn pick_quality(&mut self, preset: &QualityPreset) {
        self.auto = false;
        self.tier = Tier::of(preset);
    }
}

impl Seat {
    /// Un autre palier : le flux se renégocie à la position courante.
    pub(super) fn choose_quality(&self, key: QualityKey) {
        let at = self.with(|session| {
            let preset = session.ladder.iter().find(|preset| preset.key == key).copied()?;
            session.pick_quality(&preset);
            Some(session.resting_place())
        });
        if let Some(at) = at.flatten() {
            self.reopen(at);
        }
    }

    /// « Qualité réduite » : dite une fois par baisse et par lancement, le film parti.
    pub(super) fn check_drop(&self) {
        let notice = self.context.with_state(|sessions: &mut PlayerSessions| {
            let session = sessions.open.get_mut(&self.id).filter(|session| !session.closed)?;
            let drop = session.drop.filter(|_| session.facts.started)?;
            if session.drop_seen.replace(drop) == Some(drop) {
                return None;
            }
            let input = QualityDropNoticeInput {
                drop: Some(drop),
                started: true,
                // « Ne plus afficher » n'est proposé nulle part : jamais masqué pour de bon.
                dismissed: Some(false),
                shown: sessions.drops_told.clone(),
            };
            let notice = quality_drop_notice_view(&input, Some(&session.setup.locale))?;
            sessions.drops_told.push(notice.key.clone());
            Some(notice)
        });
        if let Some(notice) = notice {
            self.say(PlayerSessionNews::QualityNotice { notice });
        }
    }
}
