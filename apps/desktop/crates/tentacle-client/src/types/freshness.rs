//! La FRAÎCHEUR des réponses (`tentacle_core::freshness`) : combien de temps une demande vaut, ce qui la périme.
//! Le kit seul s'en sert (`tentacle-gpui-kit/src/engine/policy.rs`) ; une page n'en connaît rien.

pub use tentacle_core::freshness::{
    FreshnessAnswer, FreshnessEvent, FreshnessIntent, FreshnessView, FreshnessViews, Subject as FreshnessSubject,
};
