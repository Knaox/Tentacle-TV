//! POURQUOI la qualité baisse en « Auto » — une seule règle pour le mobile,
//! l'iPad, le web et le bureau ; chaque lecteur ne fait que la rendre.
//!
//! Portage à l'identique de `player/qualityDrop.ts` (shared). Trois causes,
//! qu'on ne confond jamais :
//! - `network` : NOTRE plafond Auto — le débit MESURÉ ne porte pas le fichier
//!   (`cap_for_bitrate`) ; le seul cas où l'on parle du réseau ;
//! - `remoteLimit` : Jellyfin a rendu un débit plus bas que celui demandé. La
//!   seule réduction côté serveur est `RemoteClientBitrateLimit`, appliquée
//!   aux sessions hors du réseau local : la limite Internet que
//!   l'administrateur a posée, pas la connexion ;
//! - `server` : le serveur CONVERTIT l'image (format, plage HDR, sous-titres
//!   incrustés) ET la sert plus bas que la source. Une conversion à débit et
//!   définition intacts, ou de conteneur et d'audio seulement, n'est pas une
//!   « qualité réduite » : rien ne se dit.
//!
//! Rien en dehors du mode Auto : un palier choisi à la main est voulu.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::js_number_parse::js_number_from_text;
use super::js_uri::MalformedUri;
use super::source::{QualityMediaSource, QualityTranscodeReasons};
use super::url_params::filled_param;
use crate::playback::js_number::truthy;
use crate::text::js_trim;

/// Ce que le serveur convertit, dit en mots de spectateur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ServerConversion {
    VideoFormat,
    Hdr,
    Subtitles,
}

impl ServerConversion {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::VideoFormat => "videoFormat",
            Self::Hdr => "hdr",
            Self::Subtitles => "subtitles",
        }
    }
}

/// Une baisse de qualité, et ses chiffres. ⚠️ `cause` et ses valeurs traversent la porte.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "cause")]
#[ts(export)]
pub enum QualityDrop {
    #[serde(rename = "network", rename_all = "camelCase")]
    Network { measured_bps: f64, needed_bps: f64 },
    #[serde(rename = "remoteLimit", rename_all = "camelCase")]
    RemoteLimit { limit_bps: f64 },
    #[serde(rename = "server")]
    Server { conversion: ServerConversion },
}

/// Le plafond Auto posé sur ce flux, et la mesure qui l'a décidé.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct QualityDropCap {
    pub measured_bps: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct QualityDropInput {
    /// Le mode Auto est armé : « Originale », sans choix manuel pour ce titre.
    pub auto: bool,
    /// Ce que le client a demandé à Jellyfin, en b/s : le palier du plafond
    /// Auto, sinon le `MaxStreamingBitrate` du profil d'appareil. `null` :
    /// inconnu — on ne conclut alors jamais à une limite du serveur.
    pub requested_bps: Option<f64>,
    /// `null` : aucun plafond Auto.
    pub cap: Option<QualityDropCap>,
    /// Le fichier d'origine (son débit total), tel que la fiche le connaît.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub source: Option<QualityMediaSource>,
    /// Le `MediaSource` servi par `PlaybackInfo` : `TranscodingUrl`, `TranscodeReasons`.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub served: Option<QualityMediaSource>,
}

/// En deçà de 90 % de la demande, ce n'est plus un arrondi de Jellyfin : c'est une limite.
pub const LIMIT_TOLERANCE: f64 = 0.9;

/// Les raisons de Jellyfin qui disent « débit au-dessus de la limite ».
const BITRATE_REASONS: [&str; 2] = ["containerbitrateexceedslimit", "videobitratenotsupported"];

/// Jellyfin 10.9+ rend un tableau ; avant, une chaîne à virgules.
fn reason_list<'a>(reasons: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    reasons
        .into_iter()
        .map(|reason| js_trim(reason).to_lowercase())
        .filter(|reason| !reason.is_empty())
        .collect()
}

fn declared_reasons(raw: Option<&QualityTranscodeReasons>) -> Vec<String> {
    match raw {
        Some(QualityTranscodeReasons::List(list)) => reason_list(list.iter().map(String::as_str)),
        Some(QualityTranscodeReasons::Text(text)) if !text.is_empty() => reason_list(text.split(',')),
        _ => Vec::new(),
    }
}

/// `served?.TranscodingUrl`, si elle n'est pas vide.
fn transcoding_url(served: Option<&QualityMediaSource>) -> Option<&str> {
    served?.transcoding_url.as_deref().filter(|url| !url.is_empty())
}

/// Les raisons du transcodage servi. Jellyfin ne remplit pas toujours le champ
/// (mesuré vide sur 10.10), mais les recopie dans la requête de `TranscodingUrl`.
pub fn served_reasons(served: Option<&QualityMediaSource>) -> Result<Vec<String>, MalformedUri> {
    let declared = declared_reasons(served.and_then(|served| served.transcode_reasons.as_ref()));
    let Some(url) = transcoding_url(served).filter(|_| declared.is_empty()) else {
        return Ok(declared);
    };
    Ok(match filled_param(url, "TranscodeReasons")? {
        Some(reasons) => reason_list(reasons.split(',')),
        None => Vec::new(),
    })
}

/// `Number(urlParam(url, name))` : 0 quand le paramètre manque, NaN s'il n'est pas un nombre.
fn number_param(url: &str, name: &str) -> Result<f64, MalformedUri> {
    Ok(js_number_from_text(filled_param(url, name)?.as_deref()))
}

/// `Number.isFinite(value) && value > 0`.
fn is_positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

/// Le débit servi (vidéo + audio), lu dans la `TranscodingUrl` ; `None` s'il n'y figure pas.
pub fn served_bitrate(served: Option<&QualityMediaSource>) -> Result<Option<f64>, MalformedUri> {
    let Some(url) = transcoding_url(served) else {
        return Ok(None);
    };
    let video = number_param(url, "VideoBitrate")?;
    if !is_positive(video) {
        return Ok(None);
    }
    let audio = number_param(url, "AudioBitrate")?;
    Ok(Some(video + if is_positive(audio) { audio } else { 0.0 }))
}

/// Le flux converti est-il plus pauvre que la source : débit vidéo ou définition plus bas ?
pub fn conversion_lowers_quality(
    source: Option<&QualityMediaSource>,
    served: Option<&QualityMediaSource>,
) -> Result<bool, MalformedUri> {
    let (Some(url), Some(video)) = (transcoding_url(served), source.and_then(QualityMediaSource::video)) else {
        return Ok(false);
    };
    let served_video = number_param(url, "VideoBitrate")?;
    if let Some(bitrate) = truthy(video.bit_rate)
        && is_positive(served_video)
        && served_video < bitrate * LIMIT_TOLERANCE
    {
        return Ok(true);
    }
    let max_height = number_param(url, "MaxHeight")?;
    let max_width = number_param(url, "MaxWidth")?;
    if let Some(height) = truthy(video.height)
        && is_positive(max_height)
        && max_height < height
    {
        return Ok(true);
    }
    Ok(truthy(video.width).is_some_and(|width| is_positive(max_width) && max_width < width))
}

/// Les raisons qui RECOMPRESSENT l'image hors débit — l'audio, le conteneur
/// (remux, image copiée) et l'étiquette HEVC ne la touchent pas.
fn conversion_of(reasons: &[String]) -> Option<ServerConversion> {
    // `^(video(?!codectagnotsupported|bitratenotsupported)|refframes|anamorphic|interlaced)`.
    let recompresses = |reason: &String| match reason.strip_prefix("video") {
        Some(rest) => !rest.starts_with("codectagnotsupported") && !rest.starts_with("bitratenotsupported"),
        None => ["refframes", "anamorphic", "interlaced"]
            .iter()
            .any(|prefix| reason.starts_with(prefix)),
    };
    if reasons.iter().any(|reason| reason == "subtitlecodecnotsupported") {
        Some(ServerConversion::Subtitles)
    } else if reasons.iter().any(|reason| reason == "videorangetypenotsupported") {
        Some(ServerConversion::Hdr)
    } else if reasons.iter().any(recompresses) {
        Some(ServerConversion::VideoFormat)
    } else {
        None
    }
}

pub fn quality_drop(input: &QualityDropInput) -> Result<Option<QualityDrop>, MalformedUri> {
    if !input.auto {
        return Ok(None);
    }
    let served = input.served.as_ref();
    let transcoding = transcoding_url(served).is_some();
    let reasons = if transcoding {
        served_reasons(served)?
    } else {
        Vec::new()
    };

    // La limite du serveur d'abord : c'est elle qui tient le débit, même sous
    // notre plafond (une limite Internet plus basse que la mesure).
    let served_bps = served_bitrate(served)?;
    let limited = reasons.iter().any(|reason| BITRATE_REASONS.contains(&reason.as_str()));
    if let (true, Some(limit_bps), Some(requested)) = (limited, served_bps, input.requested_bps)
        && limit_bps < requested * LIMIT_TOLERANCE
    {
        return Ok(Some(QualityDrop::RemoteLimit { limit_bps }));
    }

    let measured = input.cap.and_then(|cap| cap.measured_bps);
    let needed = input.source.as_ref().and_then(|source| source.bitrate);
    if let (Some(measured_bps), Some(needed_bps)) = (measured, needed)
        && measured_bps > 0.0
        && needed_bps > 0.0
    {
        return Ok(Some(QualityDrop::Network {
            measured_bps,
            needed_bps,
        }));
    }

    if !transcoding || !conversion_lowers_quality(input.source.as_ref(), served)? {
        return Ok(None);
    }
    Ok(conversion_of(&reasons).map(|conversion| QualityDrop::Server { conversion }))
}
