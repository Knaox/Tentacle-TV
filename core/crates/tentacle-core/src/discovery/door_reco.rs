//! Ce que la porte rend des recommandations et des bandes-annonces
//! (`discovery.*`) : la page « Pour vous », et une intention par règle pure,
//! du nom de la règle TypeScript qu'elle remplace.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::features::FOR_YOU;
use super::reco_dismiss::RecoFeedbackAction;
use super::trailers::{TRAILER_PREVIEW_DELAYS, TrailerPreviewPace, TrailerReadinessSummary};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::Provider;

/// Les intentions des recommandations et des bandes-annonces.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum DiscoveryRecoIntent {
    /// La page « Pour vous » : celle du serveur, sinon celle du cœur (Jellyfin).
    /// `providers` (filtre de plateformes), `trendingNow` et `themedRows` ne
    /// valent que pour le serveur.
    RecoPage {
        #[serde(default)]
        #[ts(optional)]
        providers: Option<Vec<f64>>,
        #[serde(default)]
        trending_now: bool,
        #[serde(default)]
        themed_rows: bool,
    },
    NormalizeProviderFilter {
        #[serde(default)]
        #[ts(optional)]
        ids: Option<Vec<f64>>,
    },
    RecoFilterKey {
        #[serde(default)]
        #[ts(optional)]
        ids: Option<Vec<f64>>,
    },
    RecoPageKey {
        #[serde(default)]
        #[ts(optional)]
        ids: Option<Vec<f64>>,
        #[serde(default)]
        trending_now: bool,
    },
    RecoPageQuery {
        #[serde(default)]
        #[ts(optional)]
        ids: Option<Vec<f64>>,
        #[serde(default)]
        trending_now: bool,
        #[serde(default)]
        themed_rows: bool,
    },
    WantsTrendingHead {
        #[serde(default)]
        #[ts(type = "unknown")]
        config: Value,
        #[serde(default)]
        #[ts(type = "unknown")]
        settings: Value,
        app_accepts: bool,
    },
    RemoveRecoItem {
        #[serde(default)]
        #[ts(type = "unknown")]
        page: Value,
        item_key: String,
    },
    ParseTrailerPreviewDelay {
        #[serde(default)]
        #[ts(type = "unknown")]
        raw: Value,
        #[serde(default)]
        #[ts(optional)]
        choices: Option<Vec<f64>>,
    },
    TrailerPreviewTimingFor {
        #[ts(type = "unknown")]
        base: Value,
        #[ts(type = "unknown")]
        delay_ms: Value,
        pace: TrailerPreviewPace,
    },
    PreviewSessionDwellLeft {
        since: f64,
        now: f64,
    },
    ShouldShowTrailerHint {
        #[ts(type = "unknown")]
        input: Value,
    },
    DescribeTrailerReadiness {
        #[serde(default)]
        #[ts(type = "unknown")]
        readiness: Value,
    },
    /// « Pour vous » prêt à afficher : titres des rangées, adresses des affiches (`reco_view`).
    RecoPageView {},
    /// Le guide « Bandes-annonces » (`/help/trailers`), ses liens résolus pour ce compte et cette plateforme.
    TrailerGuide {
        context: super::guide::GuideContext,
    },
    /// « Ne plus me proposer » : le serveur le garde ; en direct, les préférences du compte.
    RecoFeedback {
        item_key: String,
        action: RecoFeedbackAction,
    },
    /// Cette personne est-elle aimée (serveur seulement, `reco_people`) ? Sa clé si oui.
    PersonLiked {
        name: String,
    },
    /// Lesquelles de ces personnes sont aimées — UNE lecture pour tout un générique : la clé de
    /// chacune (dans l'ordre des noms), `null` si elle ne l'est pas.
    PeopleLiked {
        names: Vec<String>,
    },
    /// Aimer une personne, par son nom (et sa clé TMDB si on la connaît).
    LikePerson {
        name: String,
        #[serde(default)]
        #[ts(optional)]
        person_id: Option<f64>,
    },
    UnlikePerson {
        person_id: f64,
    },
    /// Une liste DONNÉE (Ma liste), chaque titre noté pour ce compte sur l'échelle de la page (`reco_titles`) :
    /// son identifiant Jellyfin, ou sa clé TMDB (« movie:603 »).
    RecoTitles {
        titles: Vec<String>,
    },
    /// Le panneau « Filtres » de « Pour vous » : les plateformes de la région, la sélection (`reco_filters`).
    RecoFilters {},
    /// Une plateforme choisie ou retirée (son id principal) ; sans id : toutes les plateformes.
    ToggleRecoPlatform {
        #[serde(default)]
        #[ts(optional)]
        id: Option<f64>,
    },
}

/// La page « Pour vous » et qui l'a rendue.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DiscoveryRecoPage {
    /// `tentacle` : la page du serveur ; `jellyfin` : calculée par le cœur.
    pub provider: Provider,
    /// Le contrat `RecoPage` (`packages/shared/src/reco/recoPageTypes.ts`).
    #[ts(type = "unknown")]
    pub page: Value,
}

/// Leurs réponses — une variante par intention, du MÊME `type`.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum DiscoveryRecoAnswer {
    RecoPage(DiscoveryRecoPage),
    NormalizeProviderFilter(Vec<i64>),
    RecoFilterKey(String),
    RecoPageKey(Vec<String>),
    RecoPageQuery(String),
    WantsTrendingHead(bool),
    RemoveRecoItem(#[ts(type = "unknown")] Value),
    ParseTrailerPreviewDelay(f64),
    TrailerPreviewTimingFor(#[ts(type = "unknown")] Value),
    PreviewSessionDwellLeft(f64),
    ShouldShowTrailerHint(bool),
    DescribeTrailerReadiness(Option<TrailerReadinessSummary>),
    TrailerGuide(#[ts(type = "unknown")] Value),
    RecoPageView(super::reco_view::RecoPageView),
    RecoFeedback,
    PersonLiked(Option<f64>),
    PeopleLiked(Vec<Option<f64>>),
    LikePerson,
    UnlikePerson,
    RecoTitles(super::reco_titles::RecoTitles),
    RecoFilters(super::reco_filters::RecoFilters),
    ToggleRecoPlatform(super::reco_filters::RecoFilters),
}

async fn reco_page(
    context: &CoreContext,
    providers: Option<&[f64]>,
    trending_now: bool,
    themed_rows: bool,
) -> Result<DiscoveryRecoPage, Refusal> {
    match context.capabilities.provider_of(&FOR_YOU, context) {
        Some(Provider::Tentacle) => {
            let page = super::reco_fetch::server_page(context, providers, trending_now, themed_rows).await?;
            Ok(DiscoveryRecoPage {
                provider: Provider::Tentacle,
                page,
            })
        }
        Some(provider) => {
            let page = super::reco_fetch::direct_page(context).await?;
            let page = serde_json::to_value(page).map_err(|_| Refusal("unreadable"))?;
            Ok(DiscoveryRecoPage { provider, page })
        }
        None => Err(Refusal("no_session")),
    }
}

/// La page telle que le bureau la demande : les rangées à thème, filtrée par les plateformes
/// choisies du compte, et « Tendances actuelles » en tête quand elle est voulue.
pub async fn reco_page_for_view(context: &CoreContext) -> Result<DiscoveryRecoPage, Refusal> {
    // Le filtre de plateformes du compte (le serveur filtre la page ; vide : toutes) et la tête de
    // tendances, lus de front.
    let (providers, trending_now) = super::reco_gate::join2(
        super::reco_filters::provider_filter(context),
        super::reco_fetch::trending_head_wanted(context),
    )
    .await;
    let providers: Vec<f64> = providers.into_iter().map(|id| id as f64).collect();
    reco_page(
        context,
        (!providers.is_empty()).then_some(&providers[..]),
        trending_now,
        true,
    )
    .await
}

pub async fn handle(context: &CoreContext, intent: DiscoveryRecoIntent) -> Result<DiscoveryRecoAnswer, Refusal> {
    use DiscoveryRecoAnswer as A;
    use DiscoveryRecoIntent as I;
    Ok(match intent {
        I::RecoPage {
            providers,
            trending_now,
            themed_rows,
        } => A::RecoPage(reco_page(context, providers.as_deref(), trending_now, themed_rows).await?),
        I::NormalizeProviderFilter { ids } => {
            A::NormalizeProviderFilter(super::reco_query::normalize_provider_filter(ids.as_deref()))
        }
        I::RecoFilterKey { ids } => A::RecoFilterKey(super::reco_query::reco_filter_key(ids.as_deref())),
        I::RecoPageKey { ids, trending_now } => {
            A::RecoPageKey(super::reco_query::reco_page_key(ids.as_deref(), trending_now))
        }
        I::RecoPageQuery {
            ids,
            trending_now,
            themed_rows,
        } => A::RecoPageQuery(super::reco_query::reco_page_query(
            ids.as_deref(),
            trending_now,
            themed_rows,
        )),
        I::WantsTrendingHead {
            config,
            settings,
            app_accepts,
        } => A::WantsTrendingHead(super::reco_query::wants_trending_head(&config, &settings, app_accepts)),
        I::RemoveRecoItem { page, item_key } => {
            A::RemoveRecoItem(super::reco_query::remove_reco_item(&page, &item_key))
        }
        I::ParseTrailerPreviewDelay { raw, choices } => A::ParseTrailerPreviewDelay(
            super::trailers::parse_trailer_preview_delay(&raw, choices.as_deref().unwrap_or(TRAILER_PREVIEW_DELAYS)),
        ),
        I::TrailerPreviewTimingFor { base, delay_ms, pace } => {
            A::TrailerPreviewTimingFor(super::trailers::trailer_preview_timing_for(&base, &delay_ms, pace))
        }
        I::PreviewSessionDwellLeft { since, now } => {
            A::PreviewSessionDwellLeft(super::trailers::preview_session_dwell_left(since, now))
        }
        I::ShouldShowTrailerHint { input } => {
            A::ShouldShowTrailerHint(super::trailers::should_show_trailer_hint(&input))
        }
        I::DescribeTrailerReadiness { readiness } => {
            A::DescribeTrailerReadiness(super::trailers::describe_trailer_readiness(&readiness))
        }
        I::RecoPageView {} => A::RecoPageView(super::reco_view::reco_view(context).await?),
        I::TrailerGuide { context: guide } => A::TrailerGuide(super::guide::trailer_guide(&guide)),
        I::RecoFeedback { item_key, action } => {
            super::reco_dismiss::send_feedback(context, &item_key, action).await?;
            A::RecoFeedback
        }
        I::PersonLiked { name } => {
            let people = super::reco_people::liked_people(context).await?;
            A::PersonLiked(super::reco_people::liked_id(&people, &name))
        }
        I::PeopleLiked { names } => {
            let people = super::reco_people::liked_people(context).await?;
            A::PeopleLiked(super::reco_people::liked_ids(&people, &names))
        }
        I::LikePerson { name, person_id } => {
            super::reco_people::like_person(context, &name, person_id).await?;
            A::LikePerson
        }
        I::UnlikePerson { person_id } => {
            super::reco_people::unlike_person(context, person_id).await?;
            A::UnlikePerson
        }
        I::RecoTitles { titles } => A::RecoTitles(super::reco_titles::reco_titles(context, &titles).await?),
        I::RecoFilters {} => A::RecoFilters(super::reco_filters::reco_filters(context).await?),
        I::ToggleRecoPlatform { id } => {
            A::ToggleRecoPlatform(super::reco_filters::toggle_reco_platform(context, id).await?)
        }
    })
}
