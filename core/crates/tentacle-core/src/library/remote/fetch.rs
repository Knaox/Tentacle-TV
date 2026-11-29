//! De quoi PARLER à Jellyfin au nom du compte de la session — dans les deux
//! modes : en direct, ou par le proxy du serveur Tentacle (les chemins sont
//! les mêmes, c'est le client du socle qui choisit la route).

use std::future::{Future, poll_fn};
use std::pin::Pin;
use std::task::Poll;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::models::MediaItem;
use crate::jellyfin::{JellyfinClient, JellyfinError, JellyfinRequest};
use crate::session::SessionMode;

/// La session en cours, prête à interroger Jellyfin.
pub struct Remote {
    pub jellyfin: JellyfinClient,
    pub user_id: String,
    pub mode: SessionMode,
    /// `Configuration.DisplayMissingEpisodes` du compte, tel qu'il a été lu à
    /// la connexion : les dossiers vides ont alors leur carte.
    pub display_missing_episodes: bool,
    /// Le cœur (une poignée) : ce qu'un domaine garde d'une demande à l'autre (`libraries_memo`).
    pub(crate) context: CoreContext,
}

/// Une liste de titres telle que Jellyfin la rend (`{ Items, TotalRecordCount }`).
#[derive(Serialize, Deserialize)]
struct ItemsBody {
    #[serde(rename = "Items")]
    items: Option<Vec<MediaItem>>,
    #[serde(rename = "TotalRecordCount")]
    total: Option<i64>,
}

/// Une page de titres et le total que Jellyfin annonce.
pub struct ItemsPage {
    pub items: Vec<MediaItem>,
    pub total: i64,
}

impl Remote {
    /// La session en cours ; sans session : le refus `no_session`.
    pub fn open(context: &CoreContext) -> Result<Self, Refusal> {
        let session = context.session.current().ok_or(Refusal("no_session"))?;
        let display_missing_episodes = session
            .user
            .raw
            .pointer("/Configuration/DisplayMissingEpisodes")
            .and_then(serde_json::Value::as_bool)
            == Some(true);
        Ok(Self {
            jellyfin: context.jellyfin()?,
            user_id: session.user.id.clone(),
            mode: session.mode,
            display_missing_episodes,
            context: context.clone(),
        })
    }

    pub async fn get<T: DeserializeOwned>(&self, path: &str, query: &[(&str, &str)]) -> Result<T, JellyfinError> {
        self.jellyfin.get(path, query).await
    }

    /// Les titres d'une réponse `{ Items: […] }` ; une réponse sans `Items` : aucun.
    pub async fn items(&self, path: &str, query: &[(&str, &str)]) -> Result<Vec<MediaItem>, JellyfinError> {
        Ok(self.page(path, query).await?.items)
    }

    pub async fn page(&self, path: &str, query: &[(&str, &str)]) -> Result<ItemsPage, JellyfinError> {
        let body: ItemsBody = self.get(path, query).await?;
        let items = body.items.unwrap_or_default();
        Ok(ItemsPage {
            total: body.total.unwrap_or(items.len() as i64),
            items,
        })
    }

    /// Une écriture sans réponse à lire (favori, vu, Ma liste).
    pub async fn write(&self, request: JellyfinRequest) -> Result<(), JellyfinError> {
        self.jellyfin.execute(request).await
    }

    /// Le chemin d'une ressource du compte : `/Users/<id>/<rest>`.
    pub fn user_path(&self, rest: &str) -> String {
        format!("/Users/{}/{rest}", self.user_id)
    }
}

/// Mène plusieurs demandes DE FRONT et rend leurs réponses dans l'ordre —
/// `Promise.all`, sans tâche de fond : tout s'arrête si l'appelant s'arrête.
pub async fn join_all<'a, T>(mut futures: Vec<Pin<Box<dyn Future<Output = T> + 'a>>>) -> Vec<T> {
    let mut done: Vec<Option<T>> = futures.iter().map(|_| None).collect();
    poll_fn(|cx| {
        let mut pending = false;
        for (future, slot) in futures.iter_mut().zip(done.iter_mut()) {
            if slot.is_none() {
                match future.as_mut().poll(cx) {
                    Poll::Ready(value) => *slot = Some(value),
                    Poll::Pending => pending = true,
                }
            }
        }
        if pending { Poll::Pending } else { Poll::Ready(()) }
    })
    .await;
    done.into_iter().flatten().collect()
}
