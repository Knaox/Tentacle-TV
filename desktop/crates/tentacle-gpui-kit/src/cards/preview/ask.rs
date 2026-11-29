//! Ce que l'aperçu DEMANDE au moteur : ses réglages et ses temps, le pas suivant de la machine
//! (`discovery.previewReduce`), le flux d'un titre, son bandeau, la place de la mini-carte.
use tentacle_client::{
    Client, DiscoveryAnswer, DiscoveryIntent, DiscoveryTrailersAnswer, DiscoveryTrailersIntent, PreviewAnswer,
    PreviewEvent, PreviewIntent, PreviewPanel, PreviewPlacement, PreviewRect, PreviewShape, PreviewState, PreviewStep,
    PreviewTiming, PreviewViewport, PreviewWarm, RelayStream, TrailerPreviewMediaType, TrailerPreviewOutcome,
    TrailerPreviewSettings,
};

/// Les réglages d'appareil (allumé, délai) et les temps ; `None` : la porte a refusé.
pub async fn settings(client: &Client) -> Option<TrailerPreviewSettings> {
    let intent = DiscoveryIntent::Trailers(DiscoveryTrailersIntent::TrailerPreviewSettings {});
    match client.ask(intent).await.ok()? {
        DiscoveryAnswer::Trailers(DiscoveryTrailersAnswer::TrailerPreviewSettings(settings)) => Some(settings),
        _ => None,
    }
}

/// L'état de la machine après ces évènements (le dernier pas).
pub async fn reduce(
    client: &Client,
    state: PreviewState,
    events: Vec<PreviewEvent>,
    timing: PreviewTiming,
) -> Option<PreviewStep> {
    let intent = DiscoveryIntent::Preview(PreviewIntent::PreviewReduce {
        state: Some(Box::new(state)),
        events,
        timing: Some(Box::new(timing)),
        profile: None,
        delay_ms: None,
    });
    match client.ask(intent).await.ok()? {
        DiscoveryAnswer::Preview(PreviewAnswer::PreviewReduce(steps)) => steps.into_iter().last(),
        _ => None,
    }
}

/// Le flux de l'aperçu d'un titre ; `None` : la porte a refusé (identifiant illisible…).
pub async fn stream(client: &Client, item_id: String, lang: &str, retries: f64) -> Option<TrailerPreviewOutcome> {
    let intent = DiscoveryIntent::Trailers(DiscoveryTrailersIntent::TrailerPreview {
        item_id,
        lang: Some(lang.to_owned()),
        retries,
    });
    match client.ask(intent).await.ok()? {
        DiscoveryAnswer::Trailers(DiscoveryTrailersAnswer::TrailerPreview(outcome)) => Some(outcome),
        _ => None,
    }
}

/// Le flux de l'aperçu d'un titre désigné par sa clé TMDB (hors bibliothèque : une case
/// d'extension) ; `None` : la porte a refusé (clé illisible…). Même réponse que `stream`.
pub async fn title_stream(
    client: &Client,
    tmdb_id: f64,
    media_type: TrailerPreviewMediaType,
    lang: &str,
    retries: f64,
) -> Option<TrailerPreviewOutcome> {
    let intent = DiscoveryIntent::Trailers(DiscoveryTrailersIntent::TrailerPreviewTitle {
        tmdb_id,
        media_type,
        lang: Some(lang.to_owned()),
        retries,
    });
    match client.ask(intent).await.ok()? {
        DiscoveryAnswer::Trailers(DiscoveryTrailersAnswer::TrailerPreview(outcome)) => Some(outcome),
        _ => None,
    }
}

/// Le flux de DÉPART pour ce cadre vidéo (points) à l'échelle de l'écran : le maître à hauteur
/// fixe du niveau qui le couvre — celui que le serveur a lu d'avance (`previewStart`). Refusé : le
/// flux tel quel.
pub async fn start(
    client: &Client,
    stream: RelayStream,
    heights: Vec<f64>,
    frame: (f64, f64),
    scale: f64,
) -> RelayStream {
    let intent = DiscoveryIntent::Trailers(DiscoveryTrailersIntent::PreviewStart {
        stream: stream.clone(),
        heights,
        width: frame.0,
        height: frame.1,
        scale,
    });
    match client.ask(intent).await {
        Ok(DiscoveryAnswer::Trailers(DiscoveryTrailersAnswer::PreviewStart(start))) => start,
        _ => stream,
    }
}

/// La préparation des aperçus de ces titres (`trailers.previewWarm`) ; `None` : la porte a refusé.
pub async fn warm(client: &Client, item_ids: Vec<String>, lang: &str) -> Option<PreviewWarm> {
    let intent = DiscoveryIntent::Trailers(DiscoveryTrailersIntent::TrailerPreviewWarm {
        item_ids,
        lang: Some(lang.to_owned()),
    });
    match client.ask(intent).await.ok()? {
        DiscoveryAnswer::Trailers(DiscoveryTrailersAnswer::TrailerPreviewWarm(warm)) => Some(warm),
        _ => None,
    }
}

/// La préparation des aperçus de titres désignés par leur clé TMDB (« movie:603 » : les cases
/// d'extension à l'écran) ; chaque aperçu prêt revient sous sa clé. `None` : la porte a refusé.
pub async fn warm_titles(client: &Client, titles: Vec<String>, lang: &str) -> Option<PreviewWarm> {
    let intent = DiscoveryIntent::Trailers(DiscoveryTrailersIntent::TrailerPreviewWarmTitles {
        titles,
        lang: Some(lang.to_owned()),
    });
    match client.ask(intent).await.ok()? {
        DiscoveryAnswer::Trailers(DiscoveryTrailersAnswer::TrailerPreviewWarm(warm)) => Some(warm),
        _ => None,
    }
}

/// Le bandeau de la mini-carte d'un titre : son logo, ses deux lignes.
pub async fn panel(client: &Client, item_id: String) -> Option<PreviewPanel> {
    let intent = DiscoveryIntent::Trailers(DiscoveryTrailersIntent::PreviewPanel { item_id });
    match client.ask(intent).await.ok()? {
        DiscoveryAnswer::Trailers(DiscoveryTrailersAnswer::PreviewPanel(panel)) => Some(panel),
        _ => None,
    }
}

/// La place de la mini-carte pour une carte à cet endroit de la fenêtre.
pub async fn place(
    client: &Client,
    anchor: PreviewRect,
    shape: PreviewShape,
    viewport: PreviewViewport,
) -> Option<PreviewPlacement> {
    let intent = DiscoveryIntent::Preview(PreviewIntent::PreviewPlace {
        anchor,
        shape,
        viewport,
        start: None,
    });
    match client.ask(intent).await.ok()? {
        DiscoveryAnswer::Preview(PreviewAnswer::PreviewPlace(placement)) => placement,
        _ => None,
    }
}
