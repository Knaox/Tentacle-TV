//! Sur la porte : la qualité — l'échelle des paliers d'un titre, le plafond
//! « Auto », pourquoi la qualité baisse — et le palier posé sur une URL de
//! transcodage que Jellyfin a rendue.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::door::Refusal;
use crate::playback::plan::StreamTier;
use crate::playback::quality::{
    self, MediaVersion, MediaVersionSource, QualityDrop, QualityDropInput, QualityDropNoticeInput,
    QualityDropNoticeView, QualityDropText, QualityMediaItem, QualityMediaSource, QualityPreset, SourceQuality,
};
use crate::playback::url::{self, StreamUrlContext, StreamUrlOptions};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum PlaybackQualityIntent {
    /// Les paliers à proposer pour cette source (du plus lourd au plus léger).
    #[serde(rename = "qualityLadder")]
    QualityLadder {
        #[serde(default)]
        #[ts(optional = nullable)]
        source: Option<Box<QualityMediaSource>>,
    },
    /// Le plafond « Auto » d'après le débit mesuré ; `null` : aucun plafond.
    #[serde(rename = "qualityCap", rename_all = "camelCase")]
    QualityCap {
        #[serde(default)]
        #[ts(optional = nullable)]
        source: Option<Box<QualityMediaSource>>,
        #[serde(default)]
        #[ts(optional = nullable)]
        measured_bps: Option<f64>,
    },
    /// Le meilleur palier qui tient dans ce budget ; `null` : aucun.
    #[serde(rename = "bestTierForBudget", rename_all = "camelCase")]
    BestTierForBudget {
        #[serde(default)]
        #[ts(optional = nullable)]
        source: Option<Box<QualityMediaSource>>,
        budget_bps: f64,
    },
    /// La qualité de la source, pour le sélecteur du lecteur.
    #[serde(rename = "sourceQuality")]
    SourceQuality {
        #[serde(default)]
        #[ts(optional = nullable)]
        item: Option<Box<QualityMediaItem>>,
    },
    /// Pourquoi la qualité a baissé en « Auto » ; `null` : elle n'a pas baissé.
    #[serde(rename = "qualityDrop")]
    QualityDrop(Box<QualityDropInput>),
    /// Les mots d'une baisse (le message, et la ligne du menu Qualité), débits écrits dans `locale`.
    #[serde(rename = "qualityDropText")]
    QualityDropText {
        drop: QualityDrop,
        #[serde(default)]
        #[ts(optional = nullable)]
        locale: Option<String>,
    },
    /// Le message « Qualité réduite » à dire MAINTENANT, en mots (clés i18n et
    /// débits écrits dans `locale`) ; `null` : pas de baisse, pas encore d'image,
    /// masqué par le compte, ou déjà dit pendant cette lecture.
    #[serde(rename = "qualityDropNotice")]
    QualityDropNotice {
        input: Box<QualityDropNoticeInput>,
        #[serde(default)]
        #[ts(optional = nullable)]
        locale: Option<String>,
    },
    /// Le palier posé sur une `TranscodingUrl` de Jellyfin (web, mobile).
    #[serde(rename = "applyTranscodeTarget")]
    ApplyTranscodeTarget {
        url: String,
        tier: StreamTier,
        #[serde(default)]
        #[ts(optional = nullable)]
        source: Option<Box<QualityMediaSource>>,
    },
    /// Les versions d'un titre (4K, 1080p…), dans leur ordre ; vide s'il n'y en a qu'une.
    #[serde(rename = "mediaVersions")]
    MediaVersions {
        #[serde(default)]
        #[ts(optional = nullable)]
        sources: Option<Vec<MediaVersionSource>>,
    },
    /// L'URL de flux qu'un lecteur natif fabrique lui-même (lecture directe,
    /// remux progressif ou HLS) — l'ordre et l'encodage de ses paramètres
    /// sont ceux d'aujourd'hui. ⚠️ Elle porte le jeton quand le lecteur ne
    /// peut pas poser d'en-tête : elle ne se journalise pas.
    #[serde(rename = "buildStreamUrl", rename_all = "camelCase")]
    BuildStreamUrl {
        context: Box<StreamUrlContext>,
        item_id: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        options: Option<Box<StreamUrlOptions>>,
    },
    /// L'URL d'un sous-titre servi à côté du flux.
    #[serde(rename = "buildSubtitleUrl", rename_all = "camelCase")]
    BuildSubtitleUrl {
        base_url: String,
        item_id: String,
        media_source_id: String,
        stream_index: f64,
        format: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        access_token: Option<String>,
        use_credentials: bool,
    },
    /// Une `TranscodingUrl` que le serveur a plafonnée (débit Internet) : la
    /// définition qui va avec ce débit.
    #[serde(rename = "fitServerCappedTranscode")]
    FitServerCappedTranscode {
        url: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        source: Option<Box<QualityMediaSource>>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum PlaybackQualityAnswer {
    #[serde(rename = "qualityLadder")]
    QualityLadder(Vec<QualityPreset>),
    #[serde(rename = "qualityCap")]
    QualityCap(Option<QualityPreset>),
    #[serde(rename = "bestTierForBudget")]
    BestTierForBudget(Option<QualityPreset>),
    #[serde(rename = "sourceQuality")]
    SourceQuality(SourceQuality),
    #[serde(rename = "qualityDrop")]
    QualityDrop(Option<Box<QualityDrop>>),
    #[serde(rename = "qualityDropText")]
    QualityDropText(QualityDropText),
    #[serde(rename = "qualityDropNotice")]
    QualityDropNotice(Option<QualityDropNoticeView>),
    #[serde(rename = "mediaVersions")]
    MediaVersions(Vec<MediaVersion>),
    #[serde(rename = "buildStreamUrl")]
    BuildStreamUrl(String),
    #[serde(rename = "buildSubtitleUrl")]
    BuildSubtitleUrl(String),
    #[serde(rename = "applyTranscodeTarget")]
    ApplyTranscodeTarget(String),
    #[serde(rename = "fitServerCappedTranscode")]
    FitServerCappedTranscode(String),
}

/// Une adresse dont un paramètre ne se décode pas (`%` mal formé).
const MALFORMED_URL: Refusal = Refusal("malformed_url");

pub fn handle(intent: PlaybackQualityIntent) -> Result<PlaybackQualityAnswer, Refusal> {
    Ok(match intent {
        PlaybackQualityIntent::QualityLadder { source } => {
            PlaybackQualityAnswer::QualityLadder(quality::build_quality_ladder(source.as_deref()))
        }
        PlaybackQualityIntent::QualityCap { source, measured_bps } => {
            PlaybackQualityAnswer::QualityCap(quality::cap_for_bitrate(source.as_deref(), measured_bps))
        }
        PlaybackQualityIntent::BestTierForBudget { source, budget_bps } => {
            PlaybackQualityAnswer::BestTierForBudget(quality::best_tier_for_budget(source.as_deref(), budget_bps))
        }
        PlaybackQualityIntent::SourceQuality { item } => {
            PlaybackQualityAnswer::SourceQuality(quality::extract_source_quality(item.as_deref()))
        }
        PlaybackQualityIntent::QualityDrop(input) => {
            let drop = quality::quality_drop(&input).map_err(|_| MALFORMED_URL)?;
            PlaybackQualityAnswer::QualityDrop(drop.map(Box::new))
        }
        PlaybackQualityIntent::QualityDropText { drop, locale } => {
            PlaybackQualityAnswer::QualityDropText(quality::quality_drop_text(&drop, locale.as_deref()))
        }
        PlaybackQualityIntent::QualityDropNotice { input, locale } => {
            PlaybackQualityAnswer::QualityDropNotice(quality::quality_drop_notice_view(&input, locale.as_deref()))
        }
        PlaybackQualityIntent::MediaVersions { sources } => {
            PlaybackQualityAnswer::MediaVersions(quality::media_versions(sources.as_deref()))
        }
        PlaybackQualityIntent::BuildStreamUrl {
            context,
            item_id,
            options,
        } => PlaybackQualityAnswer::BuildStreamUrl(url::build_stream_url(&context, &item_id, options.as_deref())),
        PlaybackQualityIntent::BuildSubtitleUrl {
            base_url,
            item_id,
            media_source_id,
            stream_index,
            format,
            access_token,
            use_credentials,
        } => PlaybackQualityAnswer::BuildSubtitleUrl(url::build_subtitle_url(
            &base_url,
            &item_id,
            &media_source_id,
            stream_index,
            &format,
            access_token.as_deref(),
            use_credentials,
        )),
        PlaybackQualityIntent::ApplyTranscodeTarget { url, tier, source } => {
            let applied = url::apply_transcode_target(&url, &tier, source.as_deref()).map_err(|_| MALFORMED_URL)?;
            PlaybackQualityAnswer::ApplyTranscodeTarget(applied)
        }
        PlaybackQualityIntent::FitServerCappedTranscode { url, source } => {
            let fitted = url::fit_server_capped_transcode(&url, source.as_deref()).map_err(|_| MALFORMED_URL)?;
            PlaybackQualityAnswer::FitServerCappedTranscode(fitted)
        }
    })
}
