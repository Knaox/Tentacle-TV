//! Ce que la porte rend de l'accueil LU CHEZ JELLYFIN (`library.*`) — au nom
//! du compte de la session, dans les deux modes.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::fetch::Remote;
use super::home_page::{HomePageModel, home_page};
use super::home_parts::{HomeRowsModel, home_rows};
use super::home_scene::{HomeSceneModel, home_scene, renew_scene};
use super::{home, latest};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::models::MediaItem;
use crate::library::home::prefs::{HomeLayoutInput, HomeLayoutView, home_layout, save_home_layout};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum RemoteHomeIntent {
    /// La mise en page de l'accueil du compte, et les rangées à montrer.
    #[serde(rename = "homeLayout")]
    HomeLayout {},
    /// Écrit la mise en page de l'accueil du compte.
    #[serde(rename = "homeLayoutSave")]
    HomeLayoutSave { layout: HomeLayoutInput },
    /// La page d'accueil entière : sa mise en page, ses rangées visibles
    /// décrites, sa bannière, son état (les cartes se lisent par rangée).
    #[serde(rename = "homePage")]
    HomePage {},
    /// Les rangées de l'accueil décrites seules (sans la bannière) : l'accueil les monte dès
    /// qu'elles arrivent, la page entière suit.
    #[serde(rename = "homeRows")]
    HomeRows {
        /// La langue d'un téléphone ou d'une tablette : les rangées d'extension jamais réglées y sont, après les autres.
        #[serde(default)]
        #[ts(optional)]
        extensions: Option<String>,
    },
    /// La scène de l'accueil : les titres qu'on glisse, et « Là où vous en étiez » (`home_scene`).
    #[serde(rename = "homeScene")]
    HomeScene {},
    /// Un nouveau tirage de la scène : « tirer pour rafraîchir ».
    #[serde(rename = "homeSceneRenew")]
    HomeSceneRenew {},
    /// La rangée « Reprendre ».
    #[serde(rename = "homeResume")]
    HomeResume {},
    /// La rangée « Prochains épisodes » ; `dataSaver` : fenêtres réduites.
    #[serde(rename = "homeNextUp", rename_all = "camelCase")]
    HomeNextUp {
        #[ts(optional = nullable)]
        data_saver: Option<bool>,
    },
    /// La rangée « Déjà vu ».
    #[serde(rename = "homeWatched")]
    HomeWatched {},
    /// Les titres mis en avant (bannière en mode « au hasard »).
    #[serde(rename = "homeFeatured")]
    HomeFeatured {},
    /// La rangée « Derniers ajouts » d'une bibliothèque.
    #[serde(rename = "homeLatest", rename_all = "camelCase")]
    HomeLatest {
        parent_id: String,
        /// `tvshows`, `movies`… — le `CollectionType` de la bibliothèque.
        #[ts(optional = nullable)]
        collection_type: Option<String>,
        #[ts(optional = nullable)]
        data_saver: Option<bool>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum RemoteHomeAnswer {
    #[serde(rename = "homeLayout")]
    HomeLayout(HomeLayoutView),
    /// `true` : écrite.
    #[serde(rename = "homeLayoutSave")]
    HomeLayoutSave(bool),
    #[serde(rename = "homePage")]
    HomePage(Box<HomePageModel>),
    #[serde(rename = "homeRows")]
    HomeRows(HomeRowsModel),
    #[serde(rename = "homeScene")]
    HomeScene(Box<HomeSceneModel>),
    #[serde(rename = "homeSceneRenew")]
    HomeSceneRenew(bool),
    #[serde(rename = "homeResume")]
    HomeResume(Vec<MediaItem>),
    #[serde(rename = "homeNextUp")]
    HomeNextUp(Vec<MediaItem>),
    #[serde(rename = "homeWatched")]
    HomeWatched(Vec<MediaItem>),
    #[serde(rename = "homeFeatured")]
    HomeFeatured(Vec<MediaItem>),
    #[serde(rename = "homeLatest")]
    HomeLatest(Vec<MediaItem>),
}

pub async fn handle(context: &CoreContext, intent: RemoteHomeIntent) -> Result<RemoteHomeAnswer, Refusal> {
    use RemoteHomeIntent as I;
    // La mise en page passe par les préférences du compte, pas par une lecture d'ici.
    let intent = match intent {
        I::HomeLayout {} => return Ok(RemoteHomeAnswer::HomeLayout(home_layout(context).await?)),
        I::HomeLayoutSave { layout } => {
            save_home_layout(context, &layout).await?;
            return Ok(RemoteHomeAnswer::HomeLayoutSave(true));
        }
        I::HomePage {} => return Ok(RemoteHomeAnswer::HomePage(Box::new(home_page(context).await?))),
        I::HomeRows { extensions } => {
            return Ok(RemoteHomeAnswer::HomeRows(
                home_rows(context, extensions.as_deref()).await?,
            ));
        }
        I::HomeScene {} => return Ok(RemoteHomeAnswer::HomeScene(Box::new(home_scene(context).await?))),
        I::HomeSceneRenew {} => {
            renew_scene(context);
            return Ok(RemoteHomeAnswer::HomeSceneRenew(true));
        }
        other => other,
    };
    let remote = Remote::open(context)?;
    Ok(match intent {
        I::HomeLayout {}
        | I::HomeLayoutSave { .. }
        | I::HomePage {}
        | I::HomeRows { .. }
        | I::HomeScene {}
        | I::HomeSceneRenew {} => {
            unreachable!("traitées plus haut")
        }
        I::HomeResume {} => RemoteHomeAnswer::HomeResume(home::resume(&remote).await?),
        I::HomeNextUp { data_saver } => {
            RemoteHomeAnswer::HomeNextUp(home::next_up(&remote, data_saver == Some(true)).await?)
        }
        I::HomeWatched {} => RemoteHomeAnswer::HomeWatched(home::watched(&remote).await?),
        I::HomeFeatured {} => RemoteHomeAnswer::HomeFeatured(home::featured(&remote).await?),
        I::HomeLatest {
            parent_id,
            collection_type,
            data_saver,
        } => RemoteHomeAnswer::HomeLatest(
            latest::latest(
                &remote,
                &parent_id,
                collection_type.as_deref(),
                data_saver == Some(true),
            )
            .await?,
        ),
    })
}
