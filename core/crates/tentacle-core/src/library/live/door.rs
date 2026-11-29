//! Ce que la porte rend des ajouts en direct (`library.*`).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::relay::{LiveRelayState, carousel_query_keys, relay_library_changed, relay_user_data_changed};

/// Un message de la socket de Jellyfin : son `MessageType`, ses `Data`, et
/// l'heure (ms) où il est arrivé.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct JellyfinLiveEvent {
    pub message_type: String,
    #[serde(default)]
    #[ts(type = "unknown")]
    pub data: Value,
    #[ts(type = "number")]
    pub now: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum LiveIntent {
    /// Ce que des évènements de Jellyfin, dans l'ordre, font rafraîchir.
    #[serde(rename = "liveJellyfinEvents")]
    LiveJellyfinEvents {
        #[ts(optional = nullable)]
        state: Option<LiveRelayState>,
        events: Vec<JellyfinLiveEvent>,
    },
    /// Les clés de cache qu'une rangée à rafraîchir invalide.
    #[serde(rename = "carouselQueryKeys")]
    CarouselQueryKeys { carousel: String },
}

/// Ce qu'un évènement fait rafraîchir : des rangées, pour tous (`userId`
/// absent) ou pour un compte.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LiveRefresh {
    pub user_id: Option<String>,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub carousels: Vec<&'static str>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LiveRelayed {
    pub state: LiveRelayState,
    /// Un par évènement reçu, dans l'ordre ; rien à rafraîchir : aucune rangée.
    pub refreshed: Vec<LiveRefresh>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum LiveAnswer {
    #[serde(rename = "liveJellyfinEvents")]
    LiveJellyfinEvents(LiveRelayed),
    #[serde(rename = "carouselQueryKeys")]
    CarouselQueryKeys(Vec<Vec<String>>),
}

pub fn handle(intent: LiveIntent) -> LiveAnswer {
    match intent {
        LiveIntent::LiveJellyfinEvents { state, events } => {
            let mut state = state.unwrap_or_default();
            let refreshed = events
                .iter()
                .map(|event| match event.message_type.as_str() {
                    "LibraryChanged" => LiveRefresh {
                        user_id: None,
                        carousels: relay_library_changed(&mut state, event.now).to_vec(),
                    },
                    "UserDataChanged" => match relay_user_data_changed(&mut state, &event.data, event.now) {
                        Some((user_id, carousels)) => LiveRefresh {
                            user_id: Some(user_id),
                            carousels: carousels.to_vec(),
                        },
                        None => LiveRefresh {
                            user_id: None,
                            carousels: Vec::new(),
                        },
                    },
                    _ => LiveRefresh {
                        user_id: None,
                        carousels: Vec::new(),
                    },
                })
                .collect();
            LiveAnswer::LiveJellyfinEvents(LiveRelayed { state, refreshed })
        }
        LiveIntent::CarouselQueryKeys { carousel } => LiveAnswer::CarouselQueryKeys(carousel_query_keys(&carousel)),
    }
}
