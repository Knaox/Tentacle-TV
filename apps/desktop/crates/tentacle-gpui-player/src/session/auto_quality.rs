//! LA QUALITÉ « AUTO » vue par l'écran : le plafond que le moteur tire du débit
//! du lien (`link.rs`) pour CE fichier, la mesure de ce débit (`aside.rs`), et
//! POURQUOI la qualité baisse. Tout vient du moteur ; l'écran pose le palier
//! sur l'ouverture et dit la raison.

use serde_json::Value;
use tentacle_client::{
    Client, PlaybackAnswer, PlaybackBitrateAnswer, PlaybackBitrateIntent, PlaybackIntent, PlaybackOpening,
    PlaybackQualityAnswer, PlaybackQualityIntent, QualityDrop, QualityDropCap, QualityDropInput,
    QualityDropNoticeInput, QualityDropNoticeView, QualityDropText, QualityMediaItem, QualityMediaSource,
    QualityPreset, SourceQuality,
};

/// Le plafond décidé pour une ouverture, et la mesure qui l'a décidé.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutoCap {
    pub preset: QualityPreset,
    pub measured_bps: Option<f64>,
}

/// La source d'un titre (son premier `MediaSource`), telle que les règles de qualité la lisent.
fn source_of(item: &Value) -> Option<QualityMediaSource> {
    let source = item.get("MediaSources")?.get(0)?;
    serde_json::from_value(source.clone()).ok()
}

/// Le plus long qu'une mesure dure : elle ne retient personne.
const MEASURE_MS: f64 = 12_000.0;

async fn bitrate(client: &Client, intent: PlaybackBitrateIntent) -> Option<PlaybackBitrateAnswer> {
    match client.ask(PlaybackIntent::Bitrate(Box::new(intent))).await.ok()? {
        PlaybackAnswer::Bitrate(answer) => Some(*answer),
        _ => None,
    }
}

async fn quality(client: &Client, intent: PlaybackQualityIntent) -> Option<PlaybackQualityAnswer> {
    match client.ask(PlaybackIntent::Quality(Box::new(intent))).await.ok()? {
        PlaybackAnswer::Quality(answer) => Some(*answer),
        _ => None,
    }
}

/// La qualité de la SOURCE (`extractSourceQuality`) : sa définition et ses plages, que le menu
/// Qualité dit sur « Original » (« — 4K », DV, HDR, Atmos).
pub async fn source_quality(client: &Client, item: &Value) -> Option<SourceQuality> {
    let item: QualityMediaItem = serde_json::from_value(item.clone()).ok()?;
    let intent = PlaybackQualityIntent::SourceQuality {
        item: Some(Box::new(item)),
    };
    match quality(client, intent).await? {
        PlaybackQualityAnswer::SourceQuality(source) => Some(source),
        _ => None,
    }
}

/// Amorce la mesure du débit (répond tout de suite ; le moteur la garde dix minutes).
pub async fn prime(client: &Client) {
    let _ = bitrate(client, PlaybackBitrateIntent::PrimeBitrate).await;
}

/// Mesure le débit pour ce titre, et attend le résultat : jamais sur le chemin d'une ouverture.
pub async fn measure(client: &Client, item_id: &str) -> Option<f64> {
    let intent = PlaybackBitrateIntent::ItemBitrate {
        item_id: item_id.to_owned(),
        max_wait_ms: Some(MEASURE_MS),
    };
    if let Some(PlaybackBitrateAnswer::ItemBitrate(measure)) = bitrate(client, intent).await
        && measure.bitrate.is_some()
    {
        return measure.bitrate;
    }
    // Le premier titre d'un lancement n'attend pas la mesure en vol : on la rejoint.
    match bitrate(client, PlaybackBitrateIntent::MeasureBitrate).await? {
        PlaybackBitrateAnswer::MeasureBitrate(measure) => measure.bitrate,
        _ => None,
    }
}

/// Le plafond « Auto » de ce titre sur un lien de ce débit ; `None` : aucun (lien inconnu, ou qui porte le fichier).
pub async fn cap_for(client: &Client, measured_bps: Option<f64>, item: &Value) -> Option<AutoCap> {
    measured_bps?;
    let intent = PlaybackQualityIntent::QualityCap {
        source: source_of(item).map(Box::new),
        measured_bps,
    };
    match quality(client, intent).await? {
        PlaybackQualityAnswer::QualityCap(Some(preset)) => Some(AutoCap { preset, measured_bps }),
        _ => None,
    }
}

/// Pourquoi la qualité a baissé pour cette ouverture ; `None` : elle n'a pas baissé.
pub async fn drop_of(
    client: &Client,
    auto: bool,
    cap: Option<AutoCap>,
    item: &Value,
    opening: &PlaybackOpening,
) -> Option<QualityDrop> {
    let input = QualityDropInput {
        auto,
        requested_bps: opening.requested_bps,
        cap: cap.map(|cap| QualityDropCap {
            measured_bps: cap.measured_bps,
        }),
        source: source_of(item),
        served: serde_json::from_value(opening.media_source.clone()).ok(),
    };
    match quality(client, PlaybackQualityIntent::QualityDrop(Box::new(input))).await? {
        PlaybackQualityAnswer::QualityDrop(drop) => drop.map(|drop| *drop),
        _ => None,
    }
}

/// Les mots d'une baisse (la ligne du menu Qualité).
pub async fn drop_text(client: &Client, drop: QualityDrop, locale: &str) -> Option<QualityDropText> {
    let intent = PlaybackQualityIntent::QualityDropText {
        drop,
        locale: Some(locale.to_owned()),
    };
    match quality(client, intent).await? {
        PlaybackQualityAnswer::QualityDropText(text) => Some(text),
        _ => None,
    }
}

/// Le message « Qualité réduite » à dire maintenant ; `None` : rien, ou déjà dit.
pub async fn drop_notice(
    client: &Client,
    drop: Option<QualityDrop>,
    started: bool,
    shown: Vec<String>,
    locale: &str,
) -> Option<QualityDropNoticeView> {
    let intent = PlaybackQualityIntent::QualityDropNotice {
        input: Box::new(QualityDropNoticeInput {
            drop,
            started,
            // Le rappel du compte (« Ne plus afficher ») arrive avec les préférences du
            // compte (zone `comptes`) : d'ici là, le message n'est jamais masqué pour de bon.
            dismissed: Some(false),
            shown,
        }),
        locale: Some(locale.to_owned()),
    };
    match quality(client, intent).await? {
        PlaybackQualityAnswer::QualityDropNotice(view) => view,
        _ => None,
    }
}
