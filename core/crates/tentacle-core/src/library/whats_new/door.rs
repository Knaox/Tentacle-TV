//! La PORTE de l'écran des nouveautés (bureau) — `useWhatsNewGate`,
//! `whatsNewStorage` et `freshInstall` de l'ancien web.
//!
//! UNE décision, une fois les conditions réunies : version courante plus
//! récente que la vue ET des nouveautés dans l'intervalle → l'écran ; sinon
//! rien, et si l'intervalle est vide on note la version courante tout de
//! suite. La première installation se note à la connexion
//! (`whatsNewFreshInstall`, page du choix du serveur). Aucune version vue,
//! sans être passé par elle (profil d'Electron repris sans sa version vue) :
//! la VERSION COURANTE SEULE (`unseen_floor`, J-3) — l'« avant l'écran » de
//! l'ancien web (tout le registre) n'existe plus pour le bureau GPUI : tout
//! Electron avait l'écran depuis 1.21, et ses scènes décrivent ses écrans.
//! Fermer note la version courante, quel que soit le geste. Jamais décidé sans
//! la réponse du serveur : une nouveauté qui exige une capacité serait tue
//! pour de bon.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::media::{SceneMedia, scene_media};
use super::model::Selection;
use super::registry::WHATS_NEW_RELEASES;
use super::select::{Audience, WHATS_NEW_MAX_FEATURES, is_newer_version, select, unseen_floor};
use crate::context::CoreContext;
use crate::door::Refusal;

/// La clé de l'appareil (traversée par une chaîne : jamais renommée).
pub const WHATS_NEW_SEEN_KEY: &str = "tentacle_whats_new_seen";

/// Le trait d'un appareil où la connexion directe à Jellyfin est compilée (posé par le moteur).
pub const DIRECT_TRAIT: &str = "jellyfinDirect";

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum WhatsNewIntent {
    /// La décision de la porte pour cette version de l'app.
    #[serde(rename = "whatsNewDecide")]
    Decide {
        /// La version de l'app ; `null` : celle que l'appareil déclare.
        #[serde(default)]
        #[ts(optional = nullable)]
        current: Option<String>,
        /// `null` : d'après la politique du compte de la session.
        #[serde(default)]
        #[ts(optional = nullable)]
        is_admin: Option<bool>,
        /// Les traits de l'appareil : `liquidGlass`, `liquidGlassPlayer`.
        #[serde(default)]
        traits: Vec<String>,
    },
    /// L'écran est fermé : la version courante (`null` : celle de l'appareil) est vue.
    #[serde(rename = "whatsNewSeen")]
    Seen {
        #[serde(default)]
        #[ts(optional = nullable)]
        version: Option<String>,
    },
    /// Première installation (connexion au serveur) : la version courante est notée, rien n'est montré.
    #[serde(rename = "whatsNewFreshInstall")]
    FreshInstall { version: String },
    /// Les vraies images des scènes (affiches et décor de l'accueil, `media`).
    #[serde(rename = "whatsNewMedia")]
    Media {},
}

/// Ce que décide la porte.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum WhatsNewDecision {
    /// Le serveur n'a pas encore dit ce qu'il sait faire : rien à trancher.
    Pending,
    /// Rien à montrer.
    Nothing,
    /// L'écran, avec ces nouveautés.
    Show { selection: Selection },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum WhatsNewAnswer {
    #[serde(rename = "whatsNewDecide")]
    Decide(Box<WhatsNewDecision>),
    #[serde(rename = "whatsNewSeen")]
    Seen(bool),
    #[serde(rename = "whatsNewFreshInstall")]
    FreshInstall(bool),
    #[serde(rename = "whatsNewMedia")]
    Media(Box<SceneMedia>),
}

/// Une version lisible (`^\d+\.\d+`).
fn version_shape(text: &str) -> bool {
    let mut parts = text.splitn(2, '.');
    let major = parts.next().unwrap_or("");
    let minor = parts.next().unwrap_or("");
    !major.is_empty()
        && major.bytes().all(|b| b.is_ascii_digit())
        && minor.bytes().next().is_some_and(|b| b.is_ascii_digit())
}

async fn read_seen(context: &CoreContext) -> Option<String> {
    let raw = context.services.store.get(WHATS_NEW_SEEN_KEY).await.ok().flatten()?;
    let raw = crate::text::js_trim(&raw);
    version_shape(raw).then(|| raw.to_owned())
}

/// La version de l'app, telle que l'appareil la déclare.
async fn app_version(context: &CoreContext) -> Option<String> {
    context.services.device().await.ok().map(|device| device.app_version)
}

/// Le compte de la session administre-t-il Jellyfin ?
fn session_is_admin(context: &CoreContext) -> bool {
    context.session.current().is_some_and(|session| {
        session.user.raw.pointer("/Policy/IsAdministrator") == Some(&serde_json::Value::Bool(true))
    })
}

async fn write_seen(context: &CoreContext, version: &str) -> bool {
    // Stockage refusé : l'écran se remontrera, sans casse.
    version_shape(version) && context.services.store.set(WHATS_NEW_SEEN_KEY, version).await.is_ok()
}

pub async fn handle(context: &CoreContext, intent: WhatsNewIntent) -> Result<WhatsNewAnswer, Refusal> {
    Ok(match intent {
        WhatsNewIntent::Decide {
            current,
            is_admin,
            traits,
        } => {
            let current = match current {
                Some(current) => current,
                None => app_version(context).await.ok_or(Refusal("no_app_version"))?,
            };
            let is_admin = is_admin.unwrap_or_else(|| session_is_admin(context));
            // La connexion directe à Jellyfin n'existe que compilée (H-11) : le moteur le sait.
            let mut traits = traits;
            if crate::session::discovery::direct_offered_here(context).await {
                traits.push(DIRECT_TRAIT.to_owned());
            }
            if !context.capabilities.settled() {
                return Ok(WhatsNewAnswer::Decide(Box::new(WhatsNewDecision::Pending)));
            }
            let seen = read_seen(context).await;
            // Égale ou rétrogradée : rien à montrer, et rien à écrire.
            if seen.as_deref().is_some_and(|seen| !is_newer_version(&current, seen)) {
                return Ok(WhatsNewAnswer::Decide(Box::new(WhatsNewDecision::Nothing)));
            }
            let capabilities = context.capabilities.server();
            let audience = Audience {
                is_admin,
                capabilities: &capabilities,
                traits: &traits,
            };
            // Jamais rien noté : le plancher (la version courante seule), jamais tout le registre.
            let from = seen.as_deref().or_else(|| unseen_floor(&current, WHATS_NEW_RELEASES));
            let selection = select(
                Some(&current),
                from,
                WHATS_NEW_RELEASES,
                &audience,
                WHATS_NEW_MAX_FEATURES,
            );
            let decision = if selection.features.is_empty() {
                write_seen(context, &current).await;
                WhatsNewDecision::Nothing
            } else {
                WhatsNewDecision::Show { selection }
            };
            WhatsNewAnswer::Decide(Box::new(decision))
        }
        WhatsNewIntent::Seen { version } => {
            let version = match version {
                Some(version) => Some(version),
                None => app_version(context).await,
            };
            WhatsNewAnswer::Seen(match version {
                Some(version) => write_seen(context, &version).await,
                None => false,
            })
        }
        WhatsNewIntent::Media {} => WhatsNewAnswer::Media(Box::new(scene_media(context).await)),
        WhatsNewIntent::FreshInstall { version } => {
            let fresh = read_seen(context).await.is_none();
            WhatsNewAnswer::FreshInstall(fresh && write_seen(context, &version).await)
        }
    })
}
