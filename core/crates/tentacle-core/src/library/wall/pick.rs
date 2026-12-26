//! « AU HASARD » : un titre pas encore vu, tiré par Jellyfin (`SortBy=Random`) dans ce que la grille montre : la
//! recherche et les filtres posés tiennent. Les tirés se retiennent d'une demande à l'autre (`deck`) : l'app les rend,
//! et le moteur n'en propose jamais deux fois de suite le même.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::sort;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::cards::image_url::CardImageSizes;
use crate::library::catalog::browse::BrowseState;
use crate::library::catalog::query::CatalogFields;
use crate::library::remote::browse_cards::{browse_cards, browse_filters};
use crate::library::remote::card_model::{CardModel, CardOptions};
use crate::library::remote::cards::build_cards;
use crate::library::remote::cards_door::by_ids;
use crate::library::remote::fetch::Remote;
use crate::library::remote::libraries::catalog;

/// Un titre tiré, et ce qui reste à tirer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WallPick {
    /// Sa carte entière (résumé, logo, décor) ; `null` : il n'y a plus rien à voir ici.
    pub card: Option<Box<CardModel>>,
    pub deck: Vec<String>,
}

/// Le tirage : la grille montrée, ses filtres, ce qui n'est pas vu, dans le désordre. PUR.
pub fn drawing_state(state: &BrowseState) -> BrowseState {
    let mut wanted = sort::wire(state);
    wanted.sort_by = "Random".to_owned();
    // « En cours » est déjà un choix parmi les titres pas finis : il tient.
    if wanted.status_filter.as_deref().is_none_or(str::is_empty) {
        wanted.status_filter = Some("IsUnplayed".to_owned());
    }
    wanted
}

/// Le paquet d'un tirage : jamais deux fois de suite le même, sauf s'il est seul. PUR.
pub fn deck_of(mut drawn: Vec<String>, shown: Option<&str>) -> Vec<String> {
    drawn.reverse();
    if drawn.len() > 1 {
        drawn.retain(|id| Some(id.as_str()) != shown);
    }
    drawn
}

/// Le prochain titre du tirage.
pub async fn draw(
    context: &CoreContext,
    library: &str,
    state: &BrowseState,
    mut deck: Vec<String>,
    shown: Option<&str>,
    sizes: Option<CardImageSizes>,
) -> Result<WallPick, Refusal> {
    let remote = Remote::open(context)?;
    if deck.is_empty() {
        let wanted = drawing_state(state);
        let drawn: Vec<String> = if wanted.platform_ids.is_empty() {
            let mut filters = browse_filters(context, &remote, library, &wanted).await;
            filters.fields = Some(CatalogFields::Grid);
            let page = catalog(&remote, library, &filters, Some(0)).await?;
            page.items.into_iter().map(|item| item.id).collect()
        } else {
            let page = browse_cards(context, &remote, library, &wanted, None, CardOptions::default()).await?;
            page.cards.into_iter().map(|card| card.item.id).collect()
        };
        deck = deck_of(drawn, shown);
    }
    let Some(id) = deck.pop() else {
        return Ok(WallPick { card: None, deck });
    };
    let options = CardOptions {
        image_sizes: sizes,
        ..CardOptions::default()
    };
    let cards = build_cards(context, &remote, by_ids(&remote, &[id]).await?, options).await;
    Ok(WallPick {
        card: cards.into_iter().next().map(Box::new),
        deck,
    })
}
