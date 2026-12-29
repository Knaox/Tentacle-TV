//! Ce que la porte rend de la note personnelle (`library.*`), dans les deux
//! modes (`personal`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::personal::{PersonalIdentity, RatingEntry, delete_rating, my_ratings, personal_key, rate_item, rate_stars};
use crate::context::CoreContext;
use crate::door::Refusal;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum PersonalIntent {
    /// Toutes les notes du compte (une seule liste, un seul cache).
    #[serde(rename = "myRatings")]
    MyRatings {},
    /// Pose ou remplace une note (1..10).
    #[serde(rename = "rateItem")]
    RateItem {
        identity: PersonalIdentity,
        score: f64,
        #[serde(default)]
        #[ts(optional = nullable)]
        jellyfin_item_id: Option<String>,
    },
    /// Note en étoiles entières (cinq valent dix) ; aucune retire la note.
    #[serde(rename = "rateStars")]
    RateStars {
        identity: PersonalIdentity,
        stars: u32,
        #[serde(default)]
        #[ts(optional = nullable)]
        jellyfin_item_id: Option<String>,
    },
    /// Retire une note.
    #[serde(rename = "deleteRating")]
    DeleteRating { identity: PersonalIdentity },
    /// La clé d'une note (« movie:603:0:0 »), pour la retrouver dans la liste.
    #[serde(rename = "personalKey")]
    PersonalKey { identities: Vec<PersonalIdentity> },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum PersonalAnswer {
    #[serde(rename = "myRatings")]
    MyRatings(Vec<RatingEntry>),
    #[serde(rename = "rateItem")]
    RateItem(RatingEntry),
    #[serde(rename = "rateStars")]
    RateStars(u32),
    #[serde(rename = "deleteRating")]
    DeleteRating(bool),
    #[serde(rename = "personalKey")]
    PersonalKey(Vec<String>),
}

pub async fn handle(context: &CoreContext, intent: PersonalIntent) -> Result<PersonalAnswer, Refusal> {
    Ok(match intent {
        PersonalIntent::MyRatings {} => PersonalAnswer::MyRatings(my_ratings(context).await?),
        PersonalIntent::RateItem {
            identity,
            score,
            jellyfin_item_id,
        } => PersonalAnswer::RateItem(rate_item(context, &identity, score, jellyfin_item_id).await?),
        PersonalIntent::RateStars {
            identity,
            stars,
            jellyfin_item_id,
        } => PersonalAnswer::RateStars(rate_stars(context, &identity, stars, jellyfin_item_id).await?),
        PersonalIntent::DeleteRating { identity } => {
            delete_rating(context, &identity).await?;
            PersonalAnswer::DeleteRating(true)
        }
        PersonalIntent::PersonalKey { identities } => {
            PersonalAnswer::PersonalKey(identities.iter().map(personal_key).collect())
        }
    })
}
