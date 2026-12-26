//! LES MARQUES du compte sur les titres à la demande, par la porte (`library.*`) : lesquels sont dans Ma liste ou
//! aimés, et le geste qui en pose ou en retire une.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::face::AbsentFace;
use super::memory::{self, Kept};
use super::read::root;
use super::sheet::{AbsentSheet, absent_sheet};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::extensions::pages::marks::{MarkKind, MarkOutcome, toggle};
use crate::library::remote::account::UserList;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all_fields = "camelCase")]
#[ts(export, rename = "LibraryAbsentIntent")]
pub enum AbsentIntent {
    /// Les titres à la demande de Ma liste, et ceux que le compte aime (leurs clés TMDB).
    #[serde(rename = "absentMarks")]
    AbsentMarks {},
    /// La feuille d'un titre à la demande (« movie:603 ») : sa demande, ses marques, sa note.
    #[serde(rename = "absentSheet")]
    AbsentSheet { key: String, lang: String },
    /// Pose ou retire une marque ; `on` : le sens voulu, sinon il est lu au moment du geste. Le titre tel que l'écran
    /// le montrait se retient : sa liste saura le dessiner.
    #[serde(rename = "absentMark")]
    AbsentMark {
        face: Box<AbsentFace>,
        kind: MarkKind,
        #[serde(default)]
        #[ts(optional)]
        on: Option<bool>,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "LibraryAbsentMarks")]
pub struct AbsentMarks {
    pub watchlist: Vec<String>,
    pub likes: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export, rename = "LibraryAbsentAnswer")]
pub enum AbsentAnswer {
    #[serde(rename = "absentMarks")]
    AbsentMarks(AbsentMarks),
    #[serde(rename = "absentSheet")]
    AbsentSheet(Box<AbsentSheet>),
    #[serde(rename = "absentMark")]
    AbsentMark(MarkOutcome),
}

pub async fn handle(context: &CoreContext, intent: AbsentIntent) -> Result<AbsentAnswer, Refusal> {
    Ok(match intent {
        AbsentIntent::AbsentMarks {} => {
            let server = context.tentacle()?;
            let path = |list| format!("{}/pending", root(list));
            AbsentAnswer::AbsentMarks(AbsentMarks {
                watchlist: server.get(&path(UserList::Watchlist)).await?,
                likes: server.get(&path(UserList::Favorites)).await?,
            })
        }
        AbsentIntent::AbsentSheet { key, lang } => {
            AbsentAnswer::AbsentSheet(Box::new(absent_sheet(context, &key, &lang).await?))
        }
        AbsentIntent::AbsentMark { face, kind, on } => {
            // Retenu AVANT le geste : la liste qui se relit après lui sait déjà le dessiner.
            if on != Some(false) && face.is_named() {
                let added_at = Some(context.now_ms());
                memory::remember(
                    context,
                    vec![Kept {
                        face: (*face).clone(),
                        added_at,
                    }],
                )
                .await;
            }
            AbsentAnswer::AbsentMark(toggle(context, &face.key, kind, on).await?)
        }
    })
}
