//! Ce que la porte rend des bandes-annonces d'une FICHE (`discovery.*`) : ce
//! qui se joue pour un titre et ce que lance son bouton (`ficheTrailers`), et
//! les deux règles pures du catalogue, à parité avec le TypeScript.
//!
//! Avec un serveur qui déclare `trailers.catalog` : SON catalogue (déjà
//! ordonné), la première entrée que la plateforme sait lire. En connexion
//! DIRECTE : le catalogue que le cœur tire de Jellyfin avec le jeton du compte
//! (`trailer_library_catalog`), mêmes règles. Face à un serveur d'avant : la
//! bande-annonce LOCALE du titre, rien d'autre.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::features::TRAILER_CATALOG;
use super::online_extras::{OnlineExtra, online_extras};
use super::trailer_catalog::{TrailerCatalog, TrailerEntry, catalog_path, item_id_of, read_catalog};
use super::trailer_library_catalog::catalog_from_library;
use super::trailer_preview::{TrailerPreviewOutcome, trailer_preview};
use super::trailer_preview_settings::{TrailerPreviewSettings, trailer_preview_settings};
use super::trailer_preview_title::{TrailerPreviewMediaType, trailer_preview_title};
use super::trailer_show::{TrailerShow, TrailerShowTarget};
use super::trailer_step::{TrailerPlace, TrailerStep, ended_step, failure_step};
use super::trailer_stream::{RelayStream, RelayedPlayback, TrailerStreamResult, read_stream, trailer_stream};
use super::trailer_target::{
    RichTrailer, TrailerPlayable, TrailerTarget, catalog_remote_trailers, catalog_trailer_target,
};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::remote::fetch::Remote;
use crate::session::Provider;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum DiscoveryTrailersIntent {
    /// Les bandes-annonces d'un titre de la bibliothèque, et ce que lance le
    /// bouton de sa fiche sur une plateforme qui sait lire `playable`.
    FicheTrailers {
        item_id: String,
        /// La langue de l'interface (ne sert que si le serveur ignore la sienne).
        #[serde(default)]
        #[ts(optional = nullable)]
        lang: Option<String>,
        playable: Vec<TrailerPlayable>,
    },
    /// La lecture d'une réponse du catalogue, et ce qu'on en tire (règle pure).
    TrailerCatalogRead {
        #[ts(type = "unknown")]
        value: Value,
        playable: Vec<TrailerPlayable>,
    },
    /// La séance de bandes-annonces d'un titre : sa file ; `start` : la clé de la vidéo touchée (« yt:… »).
    TrailerShow {
        target: TrailerShowTarget,
        #[serde(default)]
        #[ts(optional = nullable)]
        start: Option<String>,
        #[serde(default)]
        #[ts(optional = nullable)]
        lang: Option<String>,
    },
    /// Une vidéo de la séance : son flux et ses sous-titres, ou ce qu'il faut faire à la place.
    TrailerOpen {
        playback: RelayedPlayback,
        #[serde(default)]
        #[ts(optional = nullable)]
        version: Option<String>,
        #[serde(default)]
        #[ts(optional = nullable)]
        language: Option<String>,
        place: TrailerPlace,
    },
    /// Sa première image est là, au bout de `ms` : dit au serveur.
    TrailerStarted { playback: RelayedPlayback, ms: f64 },
    /// Sa lecture a échoué : dit au serveur, et ce qui suit.
    TrailerFailed {
        playback: RelayedPlayback,
        ms: f64,
        reason: String,
        place: TrailerPlace,
    },
    /// Elle est finie : ce qui suit.
    TrailerEnded { place: TrailerPlace },
    /// Le sous-titre choisi, retenu pour les suivantes ; `lang` nul : désactivés.
    TrailerSubtitle {
        #[serde(default)]
        #[ts(optional = nullable)]
        lang: Option<String>,
    },
    /// Le flux RELAYÉ d'une vidéo en ligne du catalogue (YouTube, Dailymotion).
    TrailerStream { playback: RelayedPlayback },
    /// Le flux de l'APERÇU au survol d'une carte (`/api/trailers/preview` ; en
    /// direct, la bande-annonce locale) et ce que la carte en fait.
    TrailerPreview {
        item_id: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        lang: Option<String>,
        /// Les refus passagers déjà essuyés pendant ce survol.
        #[serde(default)]
        retries: f64,
    },
    /// L'aperçu d'un titre désigné par sa clé TMDB (souvent hors bibliothèque : le `subject`
    /// d'une case de vue d'extension), même machine, mêmes refus ; avec un serveur seulement
    /// (`trailers.preview`) — en direct, `unsupported`.
    TrailerPreviewTitle {
        tmdb_id: f64,
        media_type: TrailerPreviewMediaType,
        #[serde(default)]
        #[ts(optional = nullable)]
        lang: Option<String>,
        #[serde(default)]
        retries: f64,
    },
    /// Le flux de DÉPART d'un aperçu pour son cadre vidéo (points) à l'échelle de l'écran : le
    /// maître à hauteur fixe du niveau qui le couvre (règle pure, `trailer_preview_start`).
    PreviewStart {
        stream: RelayStream,
        heights: Vec<f64>,
        width: f64,
        height: f64,
        scale: f64,
    },
    /// La préparation des aperçus des titres à l'écran (`/api/trailers/preview/warm`).
    TrailerPreviewWarm {
        item_ids: Vec<String>,
        #[serde(default)]
        #[ts(optional = nullable)]
        lang: Option<String>,
    },
    /// La préparation des aperçus des titres TMDB à l'écran (les cases d'extension : leur
    /// `subject`, « movie:603 ») — même route, même capacité, même réponse ; chaque aperçu prêt
    /// revient sous sa clé (`trailer_preview_warm_titles`).
    TrailerPreviewWarmTitles {
        titles: Vec<String>,
        #[serde(default)]
        #[ts(optional = nullable)]
        lang: Option<String>,
    },
    /// Les réglages d'appareil de l'aperçu (allumé, délai) et les temps qui en découlent.
    TrailerPreviewSettings {},
    /// Le bandeau de la mini-carte d'un titre : son logo et ses deux lignes (`previewInfo.ts`).
    PreviewPanel { item_id: String },
    /// La lecture d'une réponse de flux relayé (règle pure).
    TrailerStreamRead {
        #[ts(type = "unknown")]
        body: Value,
        server_url: String,
    },
    /// Le chemin de la demande du catalogue pour un titre (règle pure).
    /// « Vous ne voyez pas les bandes-annonces ? » paraît-il sur cette fiche (REC-3) ?
    #[serde(rename = "trailerHint")]
    TrailerHint { item_type: String, trailer_visible: bool },
    /// L'état des bandes-annonces du serveur, décrit (le guide : « Sur ce serveur ») ; `null` en direct.
    #[serde(rename = "trailerReadiness")]
    TrailerReadiness {},
    TrailerCatalogPath {
        #[serde(default)]
        #[ts(type = "unknown")]
        item_id: Value,
        #[serde(default)]
        #[ts(type = "unknown")]
        lang: Value,
    },
}

/// Ce qu'une fiche sait de ses bandes-annonces.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryFicheTrailers")]
pub struct FicheTrailers {
    /// Le serveur a servi son catalogue (sinon : la locale seule).
    pub catalog: bool,
    pub entries: Vec<TrailerEntry>,
    /// `false` : une source du serveur n'a pas fini, redemander plus tard.
    pub complete: bool,
    pub language: Option<String>,
    /// Ce que lance le bouton ; `null` : aucun bouton.
    pub target: Option<TrailerTarget>,
    /// Les vidéos YouTube du catalogue, dans son ordre (lecteur officiel).
    pub remote: Vec<RichTrailer>,
    /// Celles que la bibliothèque n'a pas, pour la rangée « Extras », après les siennes.
    #[serde(default)]
    pub extras: Vec<OnlineExtra>,
}

/// Une réponse du catalogue lue, et ce qu'une plateforme en tire.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "DiscoveryTrailerCatalogReading")]
pub struct CatalogReading {
    pub catalog: TrailerCatalog,
    pub target: Option<TrailerTarget>,
    pub remote: Vec<RichTrailer>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum DiscoveryTrailersAnswer {
    FicheTrailers(FicheTrailers),
    TrailerCatalogRead(Option<CatalogReading>),
    TrailerCatalogPath(Option<String>),
    TrailerShow(TrailerShow),
    TrailerOpen(TrailerStep),
    TrailerStarted(bool),
    TrailerFailed(TrailerStep),
    TrailerEnded(TrailerStep),
    TrailerSubtitle(bool),
    TrailerStream(TrailerStreamResult),
    TrailerStreamRead(Option<RelayStream>),
    TrailerPreview(TrailerPreviewOutcome),
    TrailerPreviewTitle(TrailerPreviewOutcome),
    PreviewStart(RelayStream),
    TrailerPreviewWarm(super::trailer_preview_warm::PreviewWarm),
    TrailerPreviewWarmTitles(super::trailer_preview_warm::PreviewWarm),
    TrailerPreviewSettings(TrailerPreviewSettings),
    PreviewPanel(super::preview_panel::PreviewPanel),
    TrailerHint(bool),
    TrailerReadiness(Option<super::trailers::TrailerReadinessSummary>),
}

/// La première bande-annonce LOCALE du titre (un fichier à côté du film), lue
/// chez Jellyfin ; une panne ou une liste vide : aucune.
async fn first_local_trailer(context: &CoreContext, item_id: &str) -> Option<String> {
    let remote = Remote::open(context).ok()?;
    let list: Vec<Value> = remote
        .get(&remote.user_path(&format!("Items/{item_id}/LocalTrailers")), &[])
        .await
        .unwrap_or_default();
    list.iter()
        .find_map(|trailer| trailer.get("Id").and_then(Value::as_str))
        .map(str::to_owned)
}

async fn fiche_trailers(
    context: &CoreContext,
    item_id: &str,
    lang: Option<&str>,
    playable: &[TrailerPlayable],
) -> Result<FicheTrailers, Refusal> {
    context.session.current().ok_or(Refusal("no_session"))?;
    // L'identifiant part dans une adresse : il se lit avant tout.
    let id = Value::from(item_id);
    let item_id = item_id_of(Some(&id)).ok_or(Refusal("invalid_item_id"))?;
    let served = match context.capabilities.provider_of(&TRAILER_CATALOG, context) {
        Some(Provider::Tentacle) => {
            let lang = lang.map(Value::from);
            match catalog_path(Some(&id), lang.as_ref()) {
                // Une réponse illisible ou une panne : comme sans catalogue.
                Some(path) => context
                    .tentacle()?
                    .get::<Value>(&path)
                    .await
                    .ok()
                    .as_ref()
                    .and_then(read_catalog),
                None => None,
            }
        }
        Some(Provider::Jellyfin) => catalog_from_library(context, &item_id, lang).await,
        _ => None,
    };
    let catalog = served.is_some();
    let read = served.unwrap_or(TrailerCatalog {
        entries: Vec::new(),
        complete: true,
        language: None,
    });
    let mut target = catalog_trailer_target(&read.entries, playable);
    // Une locale annoncée par Jellyfin, pas (encore) au catalogue : elle d'abord, comme avant.
    if target.is_none() && playable.contains(&TrailerPlayable::Local) {
        target = first_local_trailer(context, &item_id)
            .await
            .map(|item_id| TrailerTarget::Local { item_id });
    }
    Ok(FicheTrailers {
        catalog,
        remote: catalog_remote_trailers(&read.entries),
        extras: online_extras(&read.entries),
        entries: read.entries,
        complete: read.complete,
        language: read.language,
        target,
    })
}

pub async fn handle(
    context: &CoreContext,
    intent: DiscoveryTrailersIntent,
) -> Result<DiscoveryTrailersAnswer, Refusal> {
    use DiscoveryTrailersAnswer as A;
    use DiscoveryTrailersIntent as I;
    Ok(match intent {
        I::FicheTrailers {
            item_id,
            lang,
            playable,
        } => A::FicheTrailers(fiche_trailers(context, &item_id, lang.as_deref(), &playable).await?),
        I::TrailerHint {
            item_type,
            trailer_visible,
        } => A::TrailerHint(super::trailer_hint::fiche_trailer_hint(context, &item_type, trailer_visible).await),
        I::TrailerReadiness {} => A::TrailerReadiness(super::trailer_hint::trailer_readiness(context).await),
        I::TrailerCatalogRead { value, playable } => {
            A::TrailerCatalogRead(read_catalog(&value).map(|catalog| CatalogReading {
                target: catalog_trailer_target(&catalog.entries, &playable),
                remote: catalog_remote_trailers(&catalog.entries),
                catalog,
            }))
        }
        I::TrailerCatalogPath { item_id, lang } => A::TrailerCatalogPath(catalog_path(Some(&item_id), Some(&lang))),
        I::TrailerShow { target, start, lang } => A::TrailerShow(
            super::trailer_show::trailer_show(context, &target, start.as_deref(), lang.as_deref()).await?,
        ),
        I::TrailerOpen {
            playback,
            version,
            language,
            place,
        } => A::TrailerOpen(super::trailer_show::trailer_open(context, &playback, version, language, place).await?),
        I::TrailerStarted { playback, ms } => {
            super::trailer_report::report(context, &playback, ms, None).await;
            A::TrailerStarted(true)
        }
        I::TrailerFailed {
            playback,
            ms,
            reason,
            place,
        } => {
            super::trailer_report::report(context, &playback, ms, Some(&reason)).await;
            A::TrailerFailed(failure_step(&playback, place, false))
        }
        I::TrailerEnded { place } => A::TrailerEnded(ended_step(place)),
        I::TrailerSubtitle { lang } => {
            A::TrailerSubtitle(super::trailer_subtitles::keep_subtitle(context, lang.as_deref()).await?)
        }
        I::TrailerStream { playback } => A::TrailerStream(trailer_stream(context, &playback).await?),
        I::TrailerPreview { item_id, lang, retries } => {
            A::TrailerPreview(trailer_preview(context, &item_id, lang.as_deref(), retries).await?)
        }
        I::TrailerPreviewTitle {
            tmdb_id,
            media_type,
            lang,
            retries,
        } => {
            A::TrailerPreviewTitle(trailer_preview_title(context, tmdb_id, media_type, lang.as_deref(), retries).await?)
        }
        I::PreviewStart {
            stream,
            heights,
            width,
            height,
            scale,
        } => A::PreviewStart(super::trailer_preview_start::start_stream(
            &stream, &heights, width, height, scale,
        )),
        I::TrailerPreviewWarm { item_ids, lang } => A::TrailerPreviewWarm(
            super::trailer_preview_warm::trailer_preview_warm(context, &item_ids, lang.as_deref()).await?,
        ),
        I::TrailerPreviewWarmTitles { titles, lang } => A::TrailerPreviewWarmTitles(
            super::trailer_preview_warm_titles::trailer_preview_warm_titles(context, &titles, lang.as_deref()).await?,
        ),
        I::TrailerPreviewSettings {} => A::TrailerPreviewSettings(trailer_preview_settings(context).await),
        I::PreviewPanel { item_id } => A::PreviewPanel(super::preview_panel::preview_panel(context, &item_id).await?),
        I::TrailerStreamRead { body, server_url } => A::TrailerStreamRead(read_stream(&body, &server_url)),
    })
}
