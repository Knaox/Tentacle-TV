//! Domaine `discovery` : « Pour vous », nouveautés.

pub use tentacle_core::discovery::{DiscoveryAnswer, DiscoveryEvent, DiscoveryIntent};
// ── fiche (session `fiche`) : « Pour vous », Affiner, aperçu des bandes-annonces, guide.
pub use tentacle_core::discovery::door_reco::{DiscoveryRecoAnswer, DiscoveryRecoIntent, DiscoveryRecoPage};
// ── fiche : le filtre de plateformes de « Pour vous ».
pub use tentacle_core::discovery::guide::GuideContext;
pub use tentacle_core::discovery::preview::door::{PreviewAnswer, PreviewIntent, PreviewStep};
pub use tentacle_core::discovery::preview::placement::{
    PreviewFrom, PreviewPlacement, PreviewRect, PreviewShape, PreviewViewport,
};
pub use tentacle_core::discovery::preview::state::{PreviewEvent, PreviewFailure, PreviewPhase, PreviewState};
pub use tentacle_core::discovery::preview::timing::{PreviewProfile, PreviewTiming};
pub use tentacle_core::discovery::reco_filters::{RecoFilters, RecoPlatform};
pub use tentacle_core::discovery::time_budget;
// ── apercus : le flux de l'aperçu au survol d'une carte, les réglages d'appareil qui le règlent.
pub use tentacle_core::discovery::reco_dismiss::RecoFeedbackAction;
pub use tentacle_core::discovery::reco_reason::ReasonText;
// ── cartes : Ma liste triée par recommandation.
pub use tentacle_core::discovery::reco_spotlight::{RecoSpotlight, RecoSpotlightItem};
pub use tentacle_core::discovery::reco_titles::{RecoTitleMatch, RecoTitles};
// ── parcourir : la page de la visite de « Pour vous » (règles pures, appelées telles quelles).
pub use tentacle_core::discovery::reco_view::{RecoBanner, RecoCard, RecoPageView, RecoRowView, RowTitle};
pub use tentacle_core::discovery::reco_visit;
pub use tentacle_core::discovery::refine::deck::SwipeCounts;
pub use tentacle_core::discovery::refine::deck::{SwipeAction, SwipeDeck, SwipeVerdict};
pub use tentacle_core::discovery::refine::door::{RefineAnswer, RefineIntent, SwipeMediaType, SwipeStep};
pub use tentacle_core::discovery::refine::gesture::DragPoint;
pub use tentacle_core::discovery::trailer_preview::{PreviewMissReason, TrailerPreviewOutcome};
// ── apercus : l'aperçu d'un titre désigné par sa clé TMDB (le `subject` d'une case d'extension).
pub use tentacle_core::discovery::trailer_preview_settings::TrailerPreviewSettings;
pub use tentacle_core::discovery::trailer_preview_title::TrailerPreviewMediaType;
pub use tentacle_core::discovery::trailer_preview_warm::{PreviewWarm, PreviewWarmReady};
// ── fiche : les bandes-annonces d'un titre (catalogue du serveur, cible du bouton).
pub use tentacle_core::discovery::door_cold::{
    COLD_START_TARGET, ColdStartCard, ColdStartTitle, DiscoveryColdAnswer, DiscoveryColdIntent,
};
pub use tentacle_core::discovery::door_people::{
    ActorBubble, ActorsPanel, DiscoveryPeopleAnswer, DiscoveryPeopleIntent,
};
pub use tentacle_core::discovery::door_trailers::{DiscoveryTrailersAnswer, DiscoveryTrailersIntent, FicheTrailers};
pub use tentacle_core::discovery::preview_panel::{PreviewFacts, PreviewLine, PreviewPanel, PreviewProgress};
pub use tentacle_core::discovery::reco_why::elision as reco_elision;
pub use tentacle_core::discovery::reco_why::{Phrase as RecoPhrase, PhraseValue as RecoPhraseValue};
pub use tentacle_core::discovery::trailer_catalog::{TrailerEntry, TrailerPlayback};
// ── comptes (guide des bandes-annonces) : l'état décrit du serveur (`trailerReadiness`).
pub use tentacle_core::discovery::trailer_stream::{RelayHeader, RelayStream, RelayedPlayback, TrailerStreamResult};
pub use tentacle_core::discovery::trailer_target::{RichTrailer, TrailerPlayable, TrailerTarget};
pub use tentacle_core::discovery::trailers::{TrailerReadinessSummary, TrailerReasonText};
