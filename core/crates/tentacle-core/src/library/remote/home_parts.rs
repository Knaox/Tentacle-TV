//! Les lectures de l'accueil À PART de sa page entière : les RANGÉES décrites seules (mise en
//! page et bibliothèques), que l'accueil demande EN MÊME TEMPS que la page pour monter ses
//! rangées sans attendre la bannière (D-32 : chez Damien, une vague de serveur de moins en série),
//! et les titres « Pour vous » de la bannière.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::fetch::{Remote, join_all};
use super::hero_slides::HeroReco;
use super::home_page::{
    HomePageModel, HomePageState, HomeRowModel, HomeRowShape, HomeRowSource, describe_row, home_page_drawn,
};
use super::home_resume::Resumes;
use super::libraries::{LibraryEntry, futures_pair, library_views};
use super::{detail, home};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::extensions::pages::registry;
use crate::extensions::pages::slots::{SlotEntry, slots_of};
use crate::extensions::views::ViewSlotPlace;
use crate::jellyfin::models::{LibraryView, MediaItem};
use crate::library::home::extension_rows::{plugin_of, row_key};
use crate::library::home::hero::has_hero_image;
use crate::library::home::latest::library_has_no_titles;
use crate::library::home::layout::HomeRowDescriptor;
use crate::library::home::prefs::home_layout;
use crate::library::home::reco_hero::{RecoPick, reco_hero_picks, visit_seed};

/// Les rangées de l'accueil, décrites, et la taille de leurs cartes — sans la bannière.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HomeRowsModel {
    /// `compact`, `normal`, `large`.
    pub card_density: String,
    pub rows: Vec<HomeRowModel>,
    /// Les extensions dont la rangée est éteinte (`describe_rows`).
    #[serde(default)]
    pub extensions_off: Vec<String>,
}

/// La rangée d'une extension : sa place seulement, elle la dessine et la titre elle-même.
fn extension_row(key: &str) -> Option<HomeRowModel> {
    Some(HomeRowModel {
        key: key.to_owned(),
        source: HomeRowSource::Extension,
        shape: HomeRowShape::Poster,
        title_key: None,
        library: None,
        see_all: None,
        reco_row: None,
        hide_when_empty: true,
        extension: Some(plugin_of(key)?.to_owned()),
    })
}

/// Les rangées allumées, décrites, et les extensions dont la rangée est éteinte. Une extension que ni l'une
/// ni l'autre ne nomme n'a jamais été réglée : sa rangée vient après toutes les autres.
pub(super) fn describe_rows(
    rows: &[HomeRowDescriptor],
    libraries: &[LibraryEntry],
) -> (Vec<HomeRowModel>, Vec<String>) {
    let describe = |row: &HomeRowDescriptor| extension_row(&row.key).or_else(|| describe_row(&row.key, libraries));
    let shown = rows.iter().filter(|row| row.enabled);
    let off = rows.iter().filter(|row| !row.enabled);
    (
        shown.filter_map(describe).collect(),
        off.filter_map(|row| plugin_of(&row.key)).map(str::to_owned).collect(),
    )
}

/// Les rangées d'extension que le compte n'a ni allumées ni éteintes : après toutes les autres.
fn unset_extensions(rows: &[HomeRowModel], off: &[String], slots: &[SlotEntry]) -> Vec<HomeRowModel> {
    let mut settled: BTreeSet<&str> = off.iter().map(String::as_str).collect();
    settled.extend(rows.iter().filter_map(|row| row.extension.as_deref()));
    let home = slots.iter().filter(|slot| slot.place == ViewSlotPlace::Home);
    home.filter(|slot| settled.insert(slot.plugin_id.as_str()))
        .filter_map(|slot| extension_row(&row_key(&slot.plugin_id)))
        .collect()
}

/// Les rangées visibles du compte, dans son ordre (celles de `home_page`, à l'identique).
/// La mise en page et les NOMS des bibliothèques, de front (D-32) : décrire une rangée n'attend
/// ni les comptes ni les titres au hasard de chaque bibliothèque (dix requêtes de plus, une
/// vague de plus chez le serveur), seulement `Views`.
/// `extensions` : la langue d'un téléphone, qui montre aussi les rangées d'extension que le compte n'a jamais réglées.
pub async fn home_rows(context: &CoreContext, extensions: Option<&str>) -> Result<HomeRowsModel, Refusal> {
    let remote = Remote::open(context)?;
    let (view, entries) = futures_pair(home_layout(context), library_views(&remote)).await;
    let view = view?;
    let entries = entries.unwrap_or_default();
    let (mut rows, extensions_off) = describe_rows(&view.rows, &entries);
    if let Some(lang) = extensions {
        // Ce que la séance ou l'appareil sait déjà : l'accueil n'attend pas les extensions. Apprises ensuite, elles le relisent.
        let plugins = registry::restore(context, lang).unwrap_or_default();
        rows.extend(unset_extensions(&rows, &extensions_off, &slots_of(&plugins)));
    }
    Ok(HomeRowsModel {
        card_density: view.layout.card_density,
        rows,
        extensions_off,
    })
}

/// Les titres de la bannière « Pour vous » : la page des recommandations du compte, puis chaque
/// titre retenu lu dans Jellyfin (un titre effacé est sauté). Vide : la reprise prend le relais.
pub(super) async fn reco_hero_items(
    context: &CoreContext,
    remote: &Remote,
    kind: &str,
    seed: u32,
) -> Vec<(MediaItem, HeroReco)> {
    let Ok(page) = crate::discovery::door_reco::reco_page_for_view(context).await else {
        return Vec::new();
    };
    let picks = reco_hero_picks(&page.page, kind, seed);
    let reads = picks
        .iter()
        .map(|pick| {
            let said = said_of(&page.page, pick);
            Box::pin(async move { detail::item(remote, &pick.id).await.ok().map(|item| (item, said)) })
                as std::pin::Pin<Box<_>>
        })
        .collect();
    join_all(reads)
        .await
        .into_iter()
        .flatten()
        .filter(|(item, _)| has_hero_image(item))
        .collect()
}

/// Ce que la page des recommandations dit de ce titre (`reco_view_card`).
fn said_of(page: &Value, pick: &RecoPick) -> HeroReco {
    let rows = page["rows"].as_array().map_or(&[][..], Vec::as_slice);
    let found = rows.iter().find_map(|row| {
        let item = row["items"]
            .as_array()?
            .iter()
            .find(|item| item["key"] == pick.key.as_str())?;
        Some(crate::discovery::reco_view::hero_facts(item, row))
    });
    let (match_percent, reason, why) = found.unwrap_or_default();
    HeroReco {
        key: pick.key.clone(),
        match_percent,
        reason,
        why,
    }
}

/// L'état de la page. Tout a raté : on le dit, même avec des reprises d'avant.
pub(super) fn page_state(others_failed: bool, views: Option<&[LibraryView]>, resume: &Resumes) -> HomePageState {
    let nothing = resume.items.is_empty();
    if others_failed && (nothing || !resume.read) {
        HomePageState::Unavailable
    } else if library_has_no_titles(views) && nothing {
        HomePageState::EmptyLibraries
    } else {
        HomePageState::Ready
    }
}

/// Les titres au hasard ; `drawn` : ceux d'un tirage déjà fait, relus tels quels.
pub(super) async fn featured(remote: &Remote, drawn: &[String]) -> Option<Vec<MediaItem>> {
    if drawn.is_empty() {
        return home::featured(remote).await.ok();
    }
    super::cards_door::by_ids(remote, drawn).await.ok()
}

/// Le tirage de la bannière : la graine des modes « Pour vous », les titres déjà tirés du mode « au hasard ».
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HeroDraw {
    pub seed: u32,
    pub titles: Vec<String>,
}

impl HeroDraw {
    /// Un tirage neuf.
    pub fn fresh() -> Self {
        Self {
            seed: visit_seed(),
            titles: Vec::new(),
        }
    }
}

/// La page d'accueil du compte ; sa bannière se tire à chaque lecture.
pub async fn home_page(context: &CoreContext) -> Result<HomePageModel, Refusal> {
    home_page_drawn(context, &HeroDraw::fresh()).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_extension_row_nobody_set_comes_last_once() {
        let slot = |plugin: &str, place| SlotEntry {
            plugin_id: plugin.to_owned(),
            plugin_name: plugin.to_owned(),
            place,
            view: "/views/slot".to_owned(),
        };
        let slots = [
            slot("on", ViewSlotPlace::Home),
            slot("off", ViewSlotPlace::Home),
            slot("new", ViewSlotPlace::Home),
            slot("new", ViewSlotPlace::Home),
            slot("elsewhere", ViewSlotPlace::Search),
        ];
        let rows: Vec<HomeRowModel> = extension_row(&row_key("on")).into_iter().collect();
        let unset = unset_extensions(&rows, &["off".to_owned()], &slots);
        let names: Vec<Option<&str>> = unset.iter().map(|row| row.extension.as_deref()).collect();
        assert_eq!(names, [Some("new")]);
    }
}
