//! Ce que la porte rend de la VEILLE (`library.*`) : la socket du compte en
//! direct ou le canal du serveur Tentacle, et la santé de Jellyfin.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::runtime::{self, LiveState};
use super::{channel_door, server_channel};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::health::outage::{JellyfinHealth, OutageView, outage_view};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum LiveSessionIntent {
    /// Démarre la veille (sans effet si elle tourne) : en direct la socket du
    /// compte chez Jellyfin, avec un serveur Tentacle son canal.
    #[serde(rename = "liveStart")]
    LiveStart {},
    #[serde(rename = "liveStop")]
    LiveStop {},
    /// La santé de Jellyfin telle que le cœur la connaît, et ce qu'un lecteur en fait.
    #[serde(rename = "liveHealth")]
    LiveHealth {},
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LiveStatus {
    /// Le cœur tient sa veille.
    pub running: bool,
    /// Par qui : « jellyfin » (la socket du compte), « tentacle » (le canal
    /// du serveur) ; `null` : elle ne tourne pas.
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub provider: Option<crate::wire::FixedStr>,
    pub health: JellyfinHealth,
    pub view: OutageView,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum LiveSessionAnswer {
    #[serde(rename = "liveStart")]
    LiveStart(LiveStatus),
    #[serde(rename = "liveStop")]
    LiveStop(LiveStatus),
    #[serde(rename = "liveHealth")]
    LiveHealth(LiveStatus),
}

fn status(context: &CoreContext) -> LiveStatus {
    let now = context.now_ms() as f64;
    let by_server = server_channel::is_running(context);
    context.read_state(|live: &LiveState| LiveStatus {
        running: live.running || by_server,
        provider: if live.running {
            Some("jellyfin")
        } else if by_server {
            Some("tentacle")
        } else {
            None
        },
        health: live.health,
        view: outage_view(&live.health, now, None),
    })
}

pub fn handle(context: &CoreContext, intent: LiveSessionIntent) -> Result<LiveSessionAnswer, Refusal> {
    Ok(match intent {
        LiveSessionIntent::LiveStart {} => {
            if context.session.current().is_none() {
                return Err(Refusal("no_session"));
            }
            // En direct la socket du compte ; sinon le canal du serveur Tentacle.
            if !runtime::start(context) {
                server_channel::start(context);
            }
            channel_door::app_away(context, false);
            LiveSessionAnswer::LiveStart(status(context))
        }
        LiveSessionIntent::LiveStop {} => {
            runtime::stop(context);
            // Le canal du serveur, lui, reste tant que l'app le lit.
            channel_door::app_away(context, true);
            LiveSessionAnswer::LiveStop(status(context))
        }
        LiveSessionIntent::LiveHealth {} => LiveSessionAnswer::LiveHealth(status(context)),
    })
}
