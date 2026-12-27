//! LA PAGE D'ACCUEIL, d'un seul appel — ce que l'écran d'accueil (web et
//! bureau Dioxus) dessine sans rien décider : la mise en page du compte, ses
//! rangées VISIBLES décrites (titre, forme des cartes, « Tout voir »,
//! bibliothèque), la bannière choisie, et l'état de la page (rien de chargé,
//! bibliothèques sans titre). Portage de `apps/web/src/pages/Home.tsx` et de
//! son registre (`components/home/homeRowRegistry.tsx`).
//!
//! Les CARTES d'une rangée se lisent à part (`homeRowCards`), à l'approche de
//! la rangée : télécharger ce que l'utilisateur ne verra peut-être jamais est
//! un gaspillage. Une rangée de recommandation (`reco:<rangée>`) se lit dans la
//! page « Pour vous » (`discovery`), la même que la bannière en mode reco.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::fetch::{Remote, join_all};
pub use super::hero_slides::HeroSlide;
use super::hero_slides::{HeroReco, hero_slides};
pub use super::home_parts::{HeroDraw, home_page};
use super::home_parts::{describe_rows, featured, reco_hero_items};
use super::libraries::{LibraryEntry, futures_pair, libraries};
use super::{detail, home};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::models::{LibraryView, MediaItem};
use crate::library::home::hero::{HERO_MEDIA_MAX, HeroMediaInputs, HeroMediaPick, pick_hero_media, reco_hero_kind_of};
use crate::library::home::latest::library_has_no_titles;
use crate::library::home::prefs::home_layout;

/// Ce qu'une rangée de l'accueil montre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum HomeRowShape {
    /// « Reprendre », « Prochains épisodes » : la vignette 16:9, qui lance la lecture.
    Landscape,
    /// « Déjà vu » : la carte d'épisode.
    Episode,
    /// L'affiche 2:3, qui ouvre la fiche.
    Poster,
}

/// D'où viennent les titres d'une rangée.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum HomeRowSource {
    Resume,
    NextUp,
    Watched,
    Watchlist,
    Favorites,
    /// Les « Derniers ajouts » d'une bibliothèque (`library`).
    Latest,
    /// Une rangée de la page « Pour vous » (`recoRow`).
    Reco,
    /// Ce qu'une extension pose sur l'accueil (`extension`) : elle le dessine elle-même.
    Extension,
}

/// La bibliothèque d'une rangée « Derniers ajouts ».
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HomeRowLibrary {
    pub id: String,
    pub name: String,
    pub collection_type: Option<String>,
}

/// Une rangée visible de l'accueil, décrite.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HomeRowModel {
    /// La clé de la mise en page (`resume`, `library:<id>`, `reco:forYou`…).
    pub key: String,
    pub source: HomeRowSource,
    pub shape: HomeRowShape,
    /// Le titre : clé i18n (avec `{{name}}` pour une bibliothèque) ; `null` :
    /// une rangée reco, titrée par la page « Pour vous ».
    pub title_key: Option<String>,
    pub library: Option<HomeRowLibrary>,
    /// « Tout voir » : l'adresse de la page entière (`/watchlist`, `/library/<id>`…).
    pub see_all: Option<String>,
    /// Une rangée reco : le nom de sa rangée dans la page « Pour vous ».
    pub reco_row: Option<String>,
    /// La rangée se tait tant qu'elle est vide.
    pub hide_when_empty: bool,
    /// Une rangée d'extension : son identifiant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub extension: Option<String>,
}

/// L'état de la page, avant ses rangées.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum HomePageState {
    Ready,
    /// Ni bibliothèques, ni mise en avant, ni reprise : on le DIT.
    Unavailable,
    /// Aucun titre dans les bibliothèques : on dit quoi faire.
    EmptyLibraries,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HomePageModel {
    pub state: HomePageState,
    pub hero_mode: String,
    /// `compact`, `normal`, `large`.
    pub card_density: String,
    /// La bannière en mode « Pour vous » : le genre de titres à y montrer
    /// (`all`, `movie`, `tv`) ; `hero` est alors le repli tant qu'elle n'a rien.
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub reco_hero_kind: Option<crate::wire::FixedStr>,
    pub hero: HeroMediaPick,
    /// Les titres de la bannière avec leurs images (fond, logo), aux tailles de l'ancien web.
    pub hero_slides: Vec<HeroSlide>,
    pub rows: Vec<HomeRowModel>,
    /// Les extensions dont la rangée est éteinte (`describe_rows`).
    #[serde(default)]
    pub extensions_off: Vec<String>,
}

/// Une rangée de la mise en page, décrite ; `None` : une clé que l'accueil ne sait pas rendre.
pub fn describe_row(key: &str, libraries: &[LibraryEntry]) -> Option<HomeRowModel> {
    let row = |source, shape, title: &str, see_all: Option<&str>| HomeRowModel {
        key: key.to_owned(),
        source,
        shape,
        title_key: Some(title.to_owned()),
        library: None,
        see_all: see_all.map(str::to_owned),
        reco_row: None,
        hide_when_empty: true,
        extension: None,
    };
    use HomeRowShape as S;
    use HomeRowSource as R;
    match key {
        "resume" => Some(row(R::Resume, S::Landscape, "common:resumeWatching", None)),
        "nextUp" => Some(row(R::NextUp, S::Landscape, "common:nextEpisodes", None)),
        "watchlist" => Some(row(R::Watchlist, S::Poster, "common:myList", Some("/watchlist"))),
        "watched" => Some(row(R::Watched, S::Episode, "common:alreadyWatched", None)),
        "favorites" => Some(row(R::Favorites, S::Poster, "common:myFavorites", Some("/favorites"))),
        _ => {
            if let Some(id) = key.strip_prefix("library:") {
                let view = &libraries.iter().find(|entry| entry.view.id == id)?.view;
                let mut model = row(R::Latest, S::Poster, "common:latestAdditions", None);
                model.see_all = Some(format!("/library/{id}"));
                model.library = Some(HomeRowLibrary {
                    id: view.id.clone(),
                    name: view.name.clone(),
                    collection_type: view.collection_type.clone(),
                });
                return Some(model);
            }
            let reco = key.strip_prefix("reco:").filter(|row| !row.is_empty())?;
            Some(HomeRowModel {
                title_key: None,
                reco_row: Some(reco.to_owned()),
                hide_when_empty: true,
                ..row(R::Reco, S::Poster, "", None)
            })
        }
    }
}

/// Les lectures de la page, de front ; une source en échec vaut `None`.
struct Sources {
    libraries: Option<Vec<LibraryEntry>>,
    resume: Option<Vec<MediaItem>>,
    featured: Option<Vec<MediaItem>>,
    fixed: Option<Option<MediaItem>>,
    /// Les titres « Pour vous » de la bannière (modes reco) ; `None` : le mode ne les lit pas.
    reco: Option<Vec<(MediaItem, HeroReco)>>,
}

async fn read_sources(remote: &Remote, drawn: &[String]) -> Sources {
    type Read<'a> = std::pin::Pin<Box<dyn Future<Output = Part> + 'a>>;
    enum Part {
        Libraries(Option<Vec<LibraryEntry>>),
        Resume(Option<Vec<MediaItem>>),
        Featured(Option<Vec<MediaItem>>),
        Warmed,
    }
    let reads: Vec<Read<'_>> = vec![
        Box::pin(async { Part::Libraries(libraries(remote).await.ok()) }),
        Box::pin(async { Part::Resume(home::resume(remote).await.ok()) }),
        Box::pin(async { Part::Featured(featured(remote, drawn).await) }),
        // Les listes de séries des cartes de la bannière, lues d'avance (`cards::warm_lists`).
        Box::pin(async {
            super::cards::warm_lists(&remote.context, remote).await;
            Part::Warmed
        }),
    ];
    let mut sources = Sources {
        libraries: None,
        resume: None,
        featured: None,
        fixed: None,
        reco: None,
    };
    for part in join_all(reads).await {
        match part {
            Part::Libraries(value) => sources.libraries = value,
            Part::Resume(value) => sources.resume = value,
            Part::Featured(value) => sources.featured = value,
            Part::Warmed => {}
        }
    }
    sources
}

/// La page d'accueil, sur un tirage donné.
pub async fn home_page_drawn(context: &CoreContext, draw: &HeroDraw) -> Result<HomePageModel, Refusal> {
    let remote = Remote::open(context)?;
    // De FRONT (D-32) : la mise en page du compte et ce qui ne dépend pas d'elle (bibliothèques,
    // reprise, titres à la une). En série, chaque étape coûtait un aller-retour et le temps du
    // serveur ; `Views`, demandé des deux côtés, ne part qu'une fois (`net/coalesce.rs`).
    let (view, mut sources) = futures_pair(home_layout(context), read_sources(&remote, &draw.titles)).await;
    let view = view?;
    let layout = view.layout;
    let fixed_id = (layout.hero_mode == "fixed")
        .then_some(layout.hero_fixed_item_id.as_deref())
        .flatten();
    let reco_kind = reco_hero_kind_of(Some(&layout.hero_mode));
    // Ce qui dépend de la mise en page part dès qu'elle est lue, de front lui aussi : le titre
    // épinglé et les titres « Pour vous » de la bannière.
    let (fixed, reco) = futures_pair(
        async {
            match fixed_id {
                // Un titre épinglé effacé de Jellyfin (404) : `None`, la bannière retombe sur la reprise.
                Some(id) => Some(detail::item(&remote, id).await.ok()),
                None => None,
            }
        },
        async {
            match reco_kind {
                Some(kind) => Some(reco_hero_items(context, &remote, kind, draw.seed).await),
                None => None,
            }
        },
    )
    .await;
    sources.fixed = fixed;
    sources.reco = reco;
    let views: Option<Vec<LibraryView>> = sources
        .libraries
        .as_ref()
        .map(|entries| entries.iter().map(|entry| entry.view.clone()).collect());
    let no_resume = sources.resume.as_ref().is_none_or(Vec::is_empty);
    let state = if sources.libraries.is_none() && sources.featured.is_none() && no_resume {
        HomePageState::Unavailable
    } else if library_has_no_titles(views.as_deref()) && no_resume {
        HomePageState::EmptyLibraries
    } else {
        HomePageState::Ready
    };
    // Une source en échec ne s'attend plus : elle vaut une liste vide.
    let inputs = HeroMediaInputs {
        resume: Some(sources.resume.unwrap_or_default()),
        featured: Some(sources.featured.unwrap_or_default()),
        fixed: sources.fixed.clone().flatten(),
        fixed_loaded: fixed_id.is_none() || sources.fixed.is_some(),
    };
    let entries = sources.libraries.unwrap_or_default();
    // Un mode « Pour vous » montre ses titres ; sans eux, la bannière de la reprise (`RecoBillboardSlot`).
    let reco = sources.reco.filter(|items| !items.is_empty()).unwrap_or_default();
    let hero = if reco.is_empty() {
        pick_hero_media(&layout.hero_mode, &inputs, HERO_MEDIA_MAX)
    } else {
        HeroMediaPick {
            items: reco.iter().take(HERO_MEDIA_MAX).map(|(item, _)| item.clone()).collect(),
            pending: false,
        }
    };
    let mut slides = hero_slides(context, &remote, &hero.items).await;
    // Une diapositive « Pour vous » porte sa clé : son habit et « Ne plus me proposer ».
    for slide in &mut slides {
        let said = reco.iter().find(|(item, _)| item.id == slide.item.id);
        slide.reco = said.map(|(_, said)| said.clone());
        slide.reco_key = said.map(|(_, said)| said.key.clone());
    }
    let (rows, extensions_off) = describe_rows(&view.rows, &entries);
    Ok(HomePageModel {
        state,
        reco_hero_kind: reco_kind,
        hero_slides: slides,
        hero,
        rows,
        extensions_off,
        hero_mode: layout.hero_mode,
        card_density: layout.card_density,
    })
}
