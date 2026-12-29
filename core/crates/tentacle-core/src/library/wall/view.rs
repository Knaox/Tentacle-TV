//! CE QU'UN MUR MONTRE, et ce qu'il demande ensuite : le mur gardé d'abord, tout de suite et dans son ordre ; sinon la
//! première page, puis tout le reste d'une seule réponse. L'app montre `page` et pose la question suivante, sans choisir.
//!
//! - la COULEUR range la bibliothèque entière : elle se lit toujours en entier ;
//! - un autre tri se parcourt par ses repères, qui veulent aussi tout savoir ; en économie de données, ou filtré par
//!   plateforme (une seule page, large), il se lit page après page ;
//! - lue à moitié, une bibliothèque rangée autrement continue en pages ; un mur gardé, lui, ne raccourcit pas.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::page::{WallPage, wall};
use super::{kept, sort};
use crate::connectivity::data_saver;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::cards::image_url::CardImageSizes;
use crate::library::catalog::browse::BrowseState;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WallView {
    /// Ce qui se montre ; `null` : le reste n'a pas pu se lire en entier, les pages déjà là continuent.
    pub page: Option<Box<WallPage>>,
    /// Le reste se demande tout de suite, d'un coup (`whole`).
    pub rest: bool,
    /// Sinon, où commence la page suivante, lue en défilant ; `null` : aucune.
    #[ts(type = "number | null")]
    pub next_start: Option<i64>,
}

/// L'ouverture ou une page (`start`), en attendant le reste.
pub async fn opening(
    context: &CoreContext,
    library: &str,
    state: &BrowseState,
    start: i64,
    sizes: CardImageSizes,
) -> Result<WallView, Refusal> {
    if start == 0
        && let Some(page) = kept::page(context, library, state, sizes)
    {
        return Ok(WallView {
            page: Some(Box::new(page)),
            rest: true,
            next_start: None,
        });
    }
    let mut page = wall(context, library, state, Some(start), false, sizes).await?;
    let by_color = sort::by_color(state);
    let next = page.next_start;
    if next.is_some() {
        // Des repères tirés d'une seule page mentiraient sur la suite.
        page.marks.clear();
    }
    let paged = !state.platform_ids.is_empty() || data_saver::view(context).active;
    Ok(WallView {
        page: Some(Box::new(page)),
        rest: start == 0 && next.is_some() && (by_color || !paged),
        next_start: next.filter(|_| !by_color),
    })
}

/// La bibliothèque entière.
pub async fn whole(
    context: &CoreContext,
    library: &str,
    state: &BrowseState,
    sizes: CardImageSizes,
) -> Result<WallView, Refusal> {
    let read = wall(context, library, state, None, true, sizes).await?;
    let page = if read.next_start.is_none() {
        Some(read)
    } else if sort::by_color(state) {
        Some(kept::page(context, library, state, sizes).unwrap_or(read))
    } else {
        None
    };
    Ok(WallView {
        page: page.map(Box::new),
        rest: false,
        next_start: None,
    })
}
