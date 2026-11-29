//! Une page de la GRILLE d'une bibliothèque, en cartes, d'après l'état de sa
//! barre (`LibraryBrowseState`) — ce que l'ancien web faisait en trois temps
//! (`useLibraryFilters` → `useLibraryCatalog` → une carte par titre) : la
//! requête du catalogue (avec les codes Jellyfin de la langue choisie), la
//! page, ses cartes habillées, et où commence la suivante.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::card_model::{CardModel, CardOptions};
use super::cards::build_cards;
use super::fetch::Remote;
use super::languages::{language_values, library_languages};
use super::libraries::catalog;
use super::platform_filter::{PlatformOption, filter_by_platforms, platform_options};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::catalog::browse::{BrowseState, catalog_filters};
use crate::library::catalog::browse_door::year_of;
use crate::library::catalog::query::{CatalogFields, CatalogFilters};
use crate::library::detail::images::PosterImageMode;

/// Une page de cartes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CardPage {
    pub cards: Vec<CardModel>,
    /// Les titres du catalogue filtré (d'après Jellyfin).
    pub total: i64,
    /// Où commence la page suivante ; `null` : tout est chargé.
    pub next_page_start: Option<i64>,
    /// Les plateformes du menu « Plateformes » (`default` : un dernier contenu connu d'avant).
    #[serde(default)]
    pub platforms: Vec<PlatformOption>,
}

/// La requête du catalogue d'après l'état de la barre — avec les codes
/// Jellyfin de la langue choisie (lus seulement si une langue l'est).
pub async fn browse_filters(
    context: &CoreContext,
    remote: &Remote,
    library_id: &str,
    state: &BrowseState,
) -> CatalogFilters {
    let wants_language = state.audio_lang.is_some() || state.subtitle_lang.is_some();
    let languages = match wants_language {
        true => library_languages(remote, library_id).await.ok().flatten(),
        false => None,
    };
    let audio = languages
        .as_ref()
        .and_then(|found| language_values(&found.audio, state.audio_lang.as_deref()));
    let subtitles = languages
        .as_ref()
        .and_then(|found| language_values(&found.subtitle, state.subtitle_lang.as_deref()));
    catalog_filters(state, audio, subtitles, year_of(context.now_ms()))
}

pub async fn browse_cards(
    context: &CoreContext,
    remote: &Remote,
    library_id: &str,
    state: &BrowseState,
    page_start: Option<i64>,
    options: CardOptions,
) -> Result<CardPage, Refusal> {
    let mut filters = browse_filters(context, remote, library_id, state).await;
    let platforms = !state.platform_ids.is_empty();
    if platforms {
        // Les plateformes filtrent ici : studios et identifiants TMDB lus avec la page (500 titres).
        filters.fields = Some(CatalogFields::Full);
    }
    let page = catalog(remote, library_id, &filters, page_start).await?;
    let options = CardOptions {
        poster_mode: PosterImageMode::default(),
        ..options
    };
    let (items, total, next_page_start) = match platforms {
        true => {
            let kept = filter_by_platforms(context, page.items, &state.platform_ids).await;
            let total = i64::try_from(kept.len()).unwrap_or(i64::MAX);
            (kept, total, None)
        }
        false => (page.items, page.total_record_count, page.next_page_start),
    };
    Ok(CardPage {
        total,
        next_page_start,
        cards: build_cards(context, remote, items, options).await,
        platforms: platform_options(),
    })
}
