//! QUEL LECTEUR, avec quels droits. Au bureau, libmpv lit tout : rien à choisir. Sur un téléphone, une fois par titre et
//! avant la négociation : le lecteur du système ou l'avancé (`playback::device::mobile_engine`), d'après les flux du
//! titre et les réglages de l'appareil. Trois choses en changent ensuite : AirPlay (seul le système y diffuse), l'autre
//! lecteur après un échec, puis une conversion que tout lecteur lit.

use serde_json::Value;

use super::order::PlayerEngine;
use super::report::PlayerFault;
use super::seat::Seat;
use super::setup::{MobileSystem, PlayerDevice};
use super::state::Session;
use crate::context::CoreContext;
use crate::playback::device::{
    FULL_PLAYBACK_RIGHTS, MobileEngineInput, MobileEngineSetting, MobileEngineSettings, PlaybackRights,
    RightsQualityPreset, mobile_plays_with_mpv, native_media_plausible, offered_quality_presets,
};
use crate::playback::quality::{QualityKey, QualityPreset};
use crate::playback::watch::WatchItem;

/// Les réglages de l'appareil. ⚠️ Clés et formats du mobile livré : `mpv` / `native` ; « 1 » ; « 0 ».
const SETTING_KEY: &str = "tentacle_video_engine";
const ATMOS_KEY: &str = "tentacle_prefer_system_atmos";
const STYLED_KEY: &str = "tentacle_mpv_styled_subs";
const RIGHTS: &str = "playback.rights";

/// Le lecteur d'une séance.
#[derive(Clone, Debug)]
pub(super) struct EngineSeat {
    device: PlayerDevice,
    /// Le son sort sur AirPlay.
    air_play: bool,
    /// Ce que les flux du titre demandent.
    automatic: PlayerEngine,
    /// Imposé par un repli, pour le reste de la séance.
    forced: Option<PlayerEngine>,
    /// Les replis déjà faits.
    falls: u32,
    /// Aucune lecture directe : la prochaine négociation demande une conversion.
    pub convert: bool,
    /// Le lecteur du système a une chance de lire ce fichier tel quel.
    system_plausible: bool,
    /// Les droits de lecture du compte ; `None` : non lus, le serveur les applique de toute façon.
    pub rights: Option<PlaybackRights>,
    /// Le recul des sauts à remettre à la première image.
    pub backoff_after: Option<f64>,
}

impl EngineSeat {
    pub fn of(device: PlayerDevice) -> Self {
        let air_play = matches!(device, PlayerDevice::Mobile { air_play: true, .. });
        Self {
            device,
            air_play,
            automatic: PlayerEngine::Mpv,
            forced: None,
            falls: 0,
            convert: false,
            system_plausible: false,
            rights: None,
            backoff_after: None,
        }
    }

    pub fn chosen(&self) -> PlayerEngine {
        if self.air_play {
            return PlayerEngine::System;
        }
        self.forced.unwrap_or(self.automatic)
    }

    /// Le lecteur de ce titre, et les droits du compte ; rien au bureau.
    pub async fn decide(&mut self, context: &CoreContext, watch: &WatchItem, version: Option<&str>) {
        let PlayerDevice::Mobile {
            system,
            mpv,
            av1_hardware,
            ..
        } = self.device
        else {
            return;
        };
        let source = source_of(&watch.item, version);
        let container = source
            .and_then(|source| source.get("Container"))
            .and_then(Value::as_str);
        let streams = source
            .and_then(|source| source.get("MediaStreams"))
            .and_then(Value::as_array);
        let streams = streams.map(Vec::as_slice).unwrap_or_default();
        let ios = system == MobileSystem::Ios;
        let input = MobileEngineInput {
            ios,
            settings: settings_of(context).await,
            mpv_available: mpv,
            air_play: false,
            av1_hardware,
            container,
            streams,
            audio: watch.default_audio_index,
            subtitle: watch.default_subtitle_index.filter(|index| *index >= 0.0),
        };
        self.automatic = if mobile_plays_with_mpv(&input) {
            PlayerEngine::Mpv
        } else {
            PlayerEngine::System
        };
        self.system_plausible = native_media_plausible(ios, container, streams);
        self.rights = Some(rights_of(context).await);
    }

    /// Les paliers que le compte peut demander.
    pub fn offered(&self, ladder: Vec<QualityPreset>) -> Vec<QualityPreset> {
        let Some(rights) = &self.rights else { return ladder };
        let presets: Vec<RightsQualityPreset> = ladder
            .iter()
            .map(|preset| RightsQualityPreset {
                key: preset.key.as_str().to_owned(),
                bitrate: preset.bitrate,
                width: preset.width,
                height: preset.height,
            })
            .collect();
        let kept = offered_quality_presets(&presets, rights);
        let kept: Vec<QualityKey> = kept
            .iter()
            .filter_map(|preset| QualityKey::from_key(&preset.key))
            .collect();
        ladder.into_iter().filter(|preset| kept.contains(&preset.key)).collect()
    }

    /// Une lecture directe a échoué : l'autre lecteur, s'il a une chance.
    fn other(&self) -> Option<PlayerEngine> {
        let PlayerDevice::Mobile { mpv, .. } = self.device else {
            return None;
        };
        if self.air_play || self.forced.is_some() {
            return None;
        }
        match self.automatic {
            PlayerEngine::Mpv => self.system_plausible.then_some(PlayerEngine::System),
            PlayerEngine::System => mpv.then_some(PlayerEngine::Mpv),
        }
    }
}

/// La version lue, sinon la première.
fn source_of<'a>(item: &'a Value, version: Option<&str>) -> Option<&'a Value> {
    let sources = item.get("MediaSources")?.as_array()?;
    let chosen = sources
        .iter()
        .find(|source| version.is_some() && source.get("Id").and_then(Value::as_str) == version);
    chosen.or(sources.first())
}

async fn settings_of(context: &CoreContext) -> MobileEngineSettings {
    let store = &context.services.store;
    let read = |key: &'static str| async move { store.get(key).await.ok().flatten() };
    MobileEngineSettings {
        setting: match read(SETTING_KEY).await.as_deref() {
            Some("native") => MobileEngineSetting::Native,
            Some("mpv") => MobileEngineSetting::Mpv,
            _ => MobileEngineSetting::Auto,
        },
        prefer_system_atmos: read(ATMOS_KEY).await.as_deref() == Some("1"),
        styled_subtitles_via_mpv: read(STYLED_KEY).await.as_deref() != Some("0"),
    }
}

/// Une réponse du serveur, défendue champ par champ : un champ absent vaut le droit d'avant.
fn parse_rights(raw: &Value) -> PlaybackRights {
    let flag = |key: &str| raw.get(key) != Some(&Value::Bool(false));
    PlaybackRights {
        media_playback: flag("mediaPlayback"),
        video_transcoding: flag("videoTranscoding"),
        audio_transcoding: flag("audioTranscoding"),
        remuxing: flag("remuxing"),
        max_bitrate: raw
            .get("maxBitrate")
            .and_then(Value::as_f64)
            .filter(|limit| limit.is_finite() && *limit > 0.0),
    }
}

/// Les droits de lecture du compte pour cet appareil. Un serveur qui ne les déclare pas, ou ne répond pas : tous — il
/// les applique de toute façon, et le lecteur dira son refus.
async fn rights_of(context: &CoreContext) -> PlaybackRights {
    if !context.capabilities.server_has(RIGHTS) {
        return FULL_PLAYBACK_RIGHTS;
    }
    let Ok(server) = context.tentacle() else {
        return FULL_PLAYBACK_RIGHTS;
    };
    match server.get::<Value>("/api/playback/rights").await {
        Ok(raw) => parse_rights(&raw),
        Err(_) => FULL_PLAYBACK_RIGHTS,
    }
}

impl Session {
    /// Un repli, s'il en reste un pour cet échec : l'autre lecteur après une lecture directe, puis une conversion.
    /// Une conversion qui échoue à son tour descend d'un palier : redemandée telle quelle, Jellyfin rendrait la même.
    fn next_fall(&mut self) -> bool {
        if !matches!(self.setup.device, PlayerDevice::Mobile { .. }) || self.engine.falls >= 2 {
            return false;
        }
        self.engine.falls += 1;
        let direct = self.stream.as_ref().is_some_and(|stream| stream.is_direct_play);
        if direct && let Some(other) = self.engine.other() {
            self.engine.forced = Some(other);
            return true;
        }
        if !direct && let Some(lighter) = self.lighter() {
            self.pick_quality(&lighter);
        }
        self.engine.convert = true;
        // Une conversion se lit partout : par le lecteur du système.
        self.engine.forced = Some(PlayerEngine::System);
        true
    }
}

impl Seat {
    pub(super) async fn decide_engine(&self, watch: &WatchItem) -> Option<EngineSeat> {
        let (mut engine, version) = self.with(|session| (session.engine.clone(), session.version.clone()))?;
        engine.decide(&self.context, watch, version.as_deref()).await;
        Some(engine)
    }

    /// Un échec du lecteur que l'on peut contourner, sans rien demander à personne. Jamais pour un titre gardé, ni pour
    /// une ouverture remplacée ; jamais au bureau, où l'échec se dit.
    pub(super) fn fall_back(&self, fault: &PlayerFault) -> bool {
        let at = self.with(|session| {
            let told = matches!(fault, PlayerFault::Replaced | PlayerFault::MissingFile);
            if told || session.kept.is_some() || session.outage_silences() || !session.next_fall() {
                return None;
            }
            Some(session.resting_place())
        });
        let Some(at) = at.flatten() else { return false };
        log::info!("[lecteur] lecture en échec : un autre chemin est essayé");
        self.reopen(at);
        true
    }

    /// Le son part sur AirPlay, ou en revient : le lecteur change s'il le faut, à la même position.
    pub(super) fn air_play(&self, active: bool) {
        let at = self.with(|session| {
            let before = session.engine.chosen();
            session.engine.air_play = active;
            let changes = session.engine.chosen() != before && session.load.is_some() && session.kept.is_none();
            changes.then(|| session.resting_place())
        });
        if let Some(at) = at.flatten() {
            self.reopen(at);
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_right_that_is_not_told_is_the_one_of_before() {
        assert_eq!(parse_rights(&json!({})), FULL_PLAYBACK_RIGHTS);
        let limited = parse_rights(&json!({ "videoTranscoding": false, "maxBitrate": 8_000_000 }));
        assert!(!limited.video_transcoding && limited.media_playback);
        assert_eq!(limited.max_bitrate, Some(8e6));
        assert_eq!(parse_rights(&json!({ "maxBitrate": 0 })).max_bitrate, None);
    }

    #[test]
    fn the_desktop_always_plays_with_mpv() {
        let desk = EngineSeat::of(PlayerDevice::Desktop);
        assert_eq!((desk.chosen(), desk.other()), (PlayerEngine::Mpv, None));
    }

    #[test]
    fn air_play_wins_over_a_fall_and_gives_way_after() {
        let mut seat = EngineSeat::of(PlayerDevice::Mobile {
            system: MobileSystem::Ios,
            mpv: true,
            av1_hardware: false,
            air_play: true,
        });
        seat.forced = Some(PlayerEngine::Mpv);
        assert_eq!((seat.chosen(), seat.other()), (PlayerEngine::System, None));
        seat.air_play = false;
        assert_eq!(seat.chosen(), PlayerEngine::Mpv);
    }
}
