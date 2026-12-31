//! LA QUALITÉ d'une séance : « Auto » (le plafond tiré du débit du lien, `link`), le palier choisi à la main, l'échelle
//! proposée, pourquoi elle baisse. « Auto » l'emporte tant que rien n'a été choisi pour CE titre ; un choix, même
//! « Originale », le désarme jusqu'au titre suivant.

use serde_json::Value;

use super::seat::Seat;
use super::state::{PlayerSessions, Session};
use super::view::PlayerSessionNews;
use crate::accounts::{account_hints, set_account_hint};
use crate::playback::open::PlaybackOpening;
use crate::playback::problems::wire_name;
use crate::playback::quality::{
    QUALITY_DROP_HINT, QualityDrop, QualityDropCap, QualityDropInput, QualityDropNoticeInput, QualityKey,
    QualityMediaItem, QualityMediaSource, QualityPreset, SourceQuality, build_quality_ladder, cap_for_bitrate,
    extract_source_quality, quality_drop, quality_drop_notice_view,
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

/// Ce que le compte a dit de « Qualité réduite » : lu une fois, quand la qualité baisse pour de bon.
#[derive(Default)]
pub(super) struct DropHint {
    asked: bool,
    /// Masqué pour de bon ? `None` : pas encore lu, le message attend.
    dismissed: Option<bool>,
    /// Le compte sait retenir ce rappel.
    kept: bool,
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

    /// « Automatique » : plus aucun palier choisi, le lien décide de nouveau.
    pub(super) fn auto_quality(&self) {
        let at = self.with(|session| {
            if session.auto {
                return None;
            }
            session.auto = true;
            session.tier = None;
            Some(session.resting_place())
        });
        if let Some(at) = at.flatten() {
            self.reopen(at);
        }
    }

    /// Une baisse à dire à un compte qui a pu la masquer : on lit d'abord ses rappels.
    fn ask_drop_hint(&self) {
        let ask = self.with(|session| {
            let follows = session.setup.account_passages && session.drop.is_some() && session.facts.started;
            follows && !std::mem::replace(&mut session.drop_hint.asked, true)
        });
        if ask != Some(true) {
            return;
        }
        let seat = self.clone();
        self.spawn(async move {
            let hints = account_hints(&seat.context).await.ok();
            let has = |names: &[&str]| names.contains(&QUALITY_DROP_HINT);
            seat.with(|session| {
                // Un compte qui ne répond pas n'a rien masqué ; il ne retiendra rien non plus.
                session.drop_hint.dismissed = Some(hints.as_ref().is_some_and(|hints| has(&hints.dismissed)));
                session.drop_hint.kept = hints.as_ref().is_some_and(|hints| has(&hints.known));
            });
            seat.check_drop();
        });
    }

    /// « Ne plus afficher », ou « Annuler » juste après.
    pub(super) fn quality_notice_seen(&self, forever: bool) {
        self.with(|session| session.drop_hint.dismissed = Some(forever));
        let context = self.context.clone();
        self.spawn(async move {
            // Refusé : le message reviendra, rien de plus à dire.
            let _ = set_account_hint(&context, QUALITY_DROP_HINT, forever, None).await;
        });
    }

    /// « Qualité réduite » : dite une fois par baisse et par lancement, le film parti.
    pub(super) fn check_drop(&self) {
        self.ask_drop_hint();
        let notice = self.context.with_state(|sessions: &mut PlayerSessions| {
            let session = sessions.open.get_mut(&self.id).filter(|session| !session.closed)?;
            let drop = session.drop.filter(|_| session.facts.started)?;
            // Au bureau, « Ne plus afficher » n'est proposé nulle part : jamais masqué.
            let dismissed = if session.setup.account_passages {
                Some(session.drop_hint.dismissed?)
            } else {
                Some(false)
            };
            if session.drop_seen.replace(drop) == Some(drop) {
                return None;
            }
            let input = QualityDropNoticeInput {
                drop: Some(drop),
                started: true,
                dismissed,
                shown: sessions.drops_told.clone(),
            };
            let notice = quality_drop_notice_view(&input, Some(&session.setup.locale))?;
            sessions.drops_told.push(notice.key.clone());
            Some((notice, session.drop_hint.kept))
        });
        if let Some((notice, forgettable)) = notice {
            self.with(|session| session.screen.quality = Some((notice.clone(), forgettable)));
            self.say(PlayerSessionNews::QualityNotice { notice, forgettable });
        }
    }
}
