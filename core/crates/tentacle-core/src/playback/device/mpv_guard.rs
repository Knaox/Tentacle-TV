//! La GARDE du décodeur de mpv sur une Android TV faible — jamais de décodage
//! logiciel silencieux sur des Cortex-A53.
//!
//! Portage à l'identique de `mpvDecoderGuard.ts` (tv-core). Sur Android TV,
//! ExoPlayer lit d'abord ; mpv ne prend la main qu'après une erreur d'Exo, sur
//! un flux SERVI. mpv essaie `mediacodec` puis `mediacodec-copy`, et retombe
//! EN SILENCE sur le décodage logiciel quand aucun ne s'ouvre : sur une box,
//! la vidéo saccade puis s'arrête. Ce qu'il fait vraiment se lit dans sa
//! propriété `hwdec-current` (`mediacodec`, `mediacodec-copy`, ou `no`).
//!
//! La règle, en mode Lite :
//! - `mediacodec` (zéro copie) : il garde la main ;
//! - `mediacodec-copy` : il la garde jusqu'à la définition de l'écran d'une
//!   box (1080p) — au-delà, la recopie de chaque image par le processeur ne
//!   tient pas (4K : ~12 Mo par image) ;
//! - logiciel (`no`, vide) : il REND LA MAIN à ExoPlayer, qui lit le MÊME flux
//!   servi par MediaCodec — jamais une conversion de plus, jamais un arrêt.
//!
//! En mode normal (Shield, Apple TV), rien ne change : mpv garde la main quoi
//! qu'il décode, comme avant (un A57 tient un 1080p logiciel).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::text::js_trim;

/// Ce que dit `hwdec-current` de mpv, ramené à trois cas. ⚠️ Les deux
/// premiers sont des valeurs de propriété mpv : elles ne se renomment pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export)]
pub enum MpvHwdec {
    Mediacodec,
    MediacodecCopy,
    Software,
}

/// Ce que dit `hwdec-current` de mpv, ramené à trois cas. Vide / `no` / inconnu : logiciel.
pub fn parse_mpv_hwdec(value: Option<&str>) -> MpvHwdec {
    match js_trim(value.unwrap_or_default()).to_lowercase().as_str() {
        "mediacodec" => MpvHwdec::Mediacodec,
        "mediacodec-copy" => MpvHwdec::MediacodecCopy,
        _ => MpvHwdec::Software,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum MpvDecoderVerdict {
    Keep,
    ToExo,
}

/// La plus grande image que `mediacodec-copy` recopie sur une box (1080p).
pub const MPV_COPY_MAX_HEIGHT: f64 = 1088.0;

/// L'erreur que la garde rend au lecteur (comme une erreur du moteur) : « rendre la main à Exo ».
pub const MPV_SOFTWARE_DECODE: &str = "MPV_SOFTWARE_DECODE";

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct MpvDecoderInput {
    pub lite: bool,
    pub hwdec: MpvHwdec,
    /// Hauteur de l'image décodée (`video-params/h`) ; 0 : pas encore connue.
    pub video_height: f64,
}

pub fn mpv_decoder_verdict(input: &MpvDecoderInput) -> MpvDecoderVerdict {
    if !input.lite {
        return MpvDecoderVerdict::Keep;
    }
    match input.hwdec {
        MpvHwdec::Mediacodec => MpvDecoderVerdict::Keep,
        MpvHwdec::MediacodecCopy if input.video_height > MPV_COPY_MAX_HEIGHT => MpvDecoderVerdict::ToExo,
        MpvHwdec::MediacodecCopy => MpvDecoderVerdict::Keep,
        MpvHwdec::Software => MpvDecoderVerdict::ToExo,
    }
}
