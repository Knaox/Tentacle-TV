//! LES RANGÉES de la fiche, en cartes prêtes à afficher (`view_images::FicheCard`) :
//! titres proches, collection, saisons, épisodes d'une saison, filmographie
//! d'une personne, extras locaux (bandes-annonces locales, bonus) — lus chez Jellyfin par les requêtes de la
//! fiche (`remote::detail`), dessinés d'un seul appel.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::person::person_filmography;
use super::seasons::{SeasonSelectionInput, resolve_season_selection};
use super::view_images::{FicheCard, fiche_cards};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::remote::detail::{self, EpisodeDetail};
use crate::library::remote::fetch::Remote;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, rename = "LibraryFicheRow")]
pub enum FicheRow {
    Similar {
        item_id: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        parent_id: Option<String>,
    },
    Collection {
        box_set_id: String,
    },
    /// « Fait partie de » : les collections qui contiennent ce titre (Jellyfin 12.0+).
    IncludedIn {
        item_id: String,
    },
    Seasons {
        series_id: String,
    },
    Episodes {
        series_id: String,
        season_id: String,
    },
    Filmography {
        person_id: String,
    },
    /// Les extras LOCAUX (bandes-annonces locales, bonus) de ces titres, en vignettes.
    Extras {
        #[ts(type = "unknown[]")]
        owners: Vec<Value>,
    },
    /// Les extras locaux d'une FICHE : le titre, sa série et ses saisons selon `ficheExtrasPlan`.
    ItemExtras {
        item_id: String,
    },
}

fn as_values<T: serde::Serialize>(items: &[T]) -> Vec<Value> {
    items
        .iter()
        .filter_map(|item| serde_json::to_value(item).ok())
        .collect()
}

/// Les saisons, celle que la fiche ouvre d'office marquée (`seasonSelection` : la
/// saison de l'épisode à reprendre, sinon la première qui n'est pas « Spéciaux »…).
async fn seasons_row(remote: &Remote, series_id: &str) -> Result<Vec<FicheCard>, Refusal> {
    let seasons = detail::seasons(remote, series_id).await?;
    let watch = detail::series_watch_state(remote, series_id).await.ok();
    let selection = resolve_season_selection(&SeasonSelectionInput {
        seasons: Some(&seasons),
        preferred_season_id: None,
        watch_state: watch.as_ref(),
        watch_pending: false,
        provisional: false,
    });
    let mut cards = fiche_cards(remote, &as_values(&seasons), false);
    for card in &mut cards {
        card.selected = selection.season_id.as_deref() == Some(card.id.as_str());
    }
    Ok(cards)
}

pub async fn fiche_row(context: &CoreContext, row: &FicheRow) -> Result<Vec<FicheCard>, Refusal> {
    if let FicheRow::Filmography { person_id } = row {
        let film = person_filmography(context, person_id, 200).await?;
        let items: Vec<Value> = film.entries.iter().map(|entry| entry["item"].clone()).collect();
        let remote = Remote::open(context)?;
        return Ok(fiche_cards(&remote, &items, false));
    }
    let remote = Remote::open(context)?;
    let r = &remote;
    let planned = match row {
        FicheRow::ItemExtras { item_id } => Some(super::item_extras::item_extras_owners(r, item_id).await?),
        _ => None,
    };
    let owners = match (row, &planned) {
        (_, Some(planned)) => Some(planned.as_slice()),
        (FicheRow::Extras { owners }, None) => Some(owners.as_slice()),
        _ => None,
    };
    if let Some(owners) = owners {
        let extras = super::extras::local_extras(r, owners).await?;
        let items = extras
            .get("local")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut cards = fiche_cards(r, &items, true);
        for (card, item) in cards.iter_mut().zip(&items) {
            let text = |field: &str| item.get(field).and_then(Value::as_str);
            card.extra = Some(super::extra_labels::fiche_extra(
                text("Name"),
                text("ExtraType"),
                text("Type"),
            ));
        }
        return Ok(cards);
    }
    let (items, wide) = match row {
        FicheRow::Similar { item_id, parent_id } => (detail::similar(r, item_id, parent_id.as_deref()).await?, false),
        FicheRow::Collection { box_set_id } => (detail::collection_items(r, box_set_id).await?, false),
        FicheRow::IncludedIn { item_id } => (detail::included_in(r, item_id).await?, false),
        FicheRow::Seasons { series_id } => return seasons_row(r, series_id).await,
        FicheRow::Episodes { series_id, season_id } => (
            // Avec leurs flux : la ligne d'épisode de la fiche dit sa qualité et ses langues.
            detail::season_episodes(r, series_id, season_id, EpisodeDetail::Full).await?,
            true,
        ),
        FicheRow::Filmography { .. } | FicheRow::Extras { .. } | FicheRow::ItemExtras { .. } => {
            unreachable!("lues plus haut")
        }
    };
    Ok(fiche_cards(r, &as_values(&items), wide))
}
