//! LES PAGES du mur, en tuiles : la première se montre tout de suite, puis tout le reste se lit d'un coup. La COULEUR
//! range la bibliothèque ENTIÈRE, et les repères d'un autre tri (`marks`) la parcourent d'un geste. Le moteur retient
//! les affiches des derniers murs montrés : quand des tons s'apprennent, l'ordre se redemande seul (`order`).
use std::collections::VecDeque;
use std::future::Future;
use std::pin::Pin;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::marks::{WallMark, marks_of};
use super::ribbon::{WallRibbon, ribbon_of};
use super::tile::{TitleTile, tiles, whole_time};
use super::{arrange, sort};
use crate::appearance::picture::{Tone, memory};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::models::MediaItem;
use crate::library::cards::image_url::CardImageSizes;
use crate::library::catalog::browse::BrowseState;
use crate::library::catalog::query::{CatalogFields, CatalogFilters};
use crate::library::remote::browse_cards::{browse_cards, browse_filters};
use crate::library::remote::card_model::CardOptions;
use crate::library::remote::cards::build_cards;
use crate::library::remote::cards_door::by_ids;
use crate::library::remote::fetch::{Remote, join_all};
use crate::library::remote::libraries::{catalog, counts};
use crate::library::remote::platform_filter::{PlatformOption, platform_options};

/// Une page qu'on défile : douze rangées de cinq, quinze de quatre, vingt de trois.
const PAGE: i64 = 60;
/// Une page lue pour ranger la bibliothèque entière, et combien ensemble.
const WHOLE_PAGE: i64 = 300;
const TOGETHER: usize = 3;
/// Les murs retenus : ceux d'un aller-retour entre bibliothèques.
const KEPT: usize = 4;

/// Une page du mur.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WallPage {
    pub tiles: Vec<TitleTile>,
    /// Les titres que la barre retient, d'après Jellyfin.
    #[ts(type = "number")]
    pub total: i64,
    /// Où commence la page suivante ; `null` : tout est lu.
    #[ts(type = "number | null")]
    pub next_start: Option<i64>,
    /// Rangé par couleur : l'ordre des tuiles, et le spectre.
    pub order: Option<WallOrder>,
    /// Rangé autrement : où l'ordre change de lettre, de décennie… Des titres rendus ICI, depuis le premier.
    pub marks: Vec<WallMark>,
    /// La durée de tous ses films (« 20 h 18 »), une fois la bibliothèque lue en entier et sans filtre.
    pub time: Option<String>,
    pub platforms: Vec<PlatformOption>,
}

/// L'ordre d'un mur rangé par couleur, d'après ce qu'on sait maintenant.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WallOrder {
    /// Les clés des tuiles, dans l'ordre de l'écran.
    pub keys: Vec<String>,
    /// `null` : trop peu de titres pour un arc-en-ciel.
    pub ribbon: Option<WallRibbon>,
    /// Les petites images à lire (`appearance.learn`), celles qu'on regarde d'abord. Vide : l'ordre est le bon.
    pub wants: Vec<String>,
}

/// Les quatre nombres d'une bibliothèque.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WallFacts {
    pub total: u32,
    pub unwatched: u32,
    pub resuming: u32,
    pub favorites: u32,
}

/// Ce qu'on retient d'un mur montré : assez pour le ranger de nouveau.
struct KeptWall {
    account: String,
    library: String,
    /// L'état tel que Jellyfin l'a lu : le sens de la couleur n'y compte pas.
    state: BrowseState,
    posters: Vec<(String, Option<String>)>,
    total: usize,
    whole: bool,
}

#[derive(Default)]
struct Walls(VecDeque<KeptWall>);

/// Range des affiches. `missing` : les titres que la bibliothèque a encore à lire. PUR.
fn order_of(posters: &[(String, Option<String>)], tones: &[Option<Tone>], reversed: bool, total: usize) -> WallOrder {
    let ranks = arrange::ranks(tones, reversed);
    let known: Vec<Tone> = ranks.iter().filter_map(|rank| tones[*rank]).collect();
    WallOrder {
        keys: ranks.iter().map(|rank| posters[*rank].0.clone()).collect(),
        ribbon: ribbon_of(&known, total),
        wants: Vec::new(),
    }
}

fn arranged(context: &CoreContext, wall: &KeptWall, reversed: bool) -> WallOrder {
    let urls: Vec<String> = wall.posters.iter().filter_map(|(_, url)| url.clone()).collect();
    let known = memory::known(context, &urls);
    let mut seen = known.iter();
    // Une affiche illisible, un titre sans affiche : ni ton, ni rien à lire.
    let (mut tones, mut wanted) = (Vec::with_capacity(wall.posters.len()), Vec::new());
    for (_, url) in &wall.posters {
        let picture = url.as_ref().and_then(|_| seen.next());
        tones.push(picture.and_then(|picture| picture.tone));
        wanted.push(picture.is_some_and(|picture| picture.seen == crate::appearance::picture::Seen::Unread));
    }
    let toned = tones.iter().flatten().count();
    let missing = wanted.iter().any(|wanted| *wanted);
    // Tout est lu, ou il ne manque que des titres sans couleur : le spectre est plein.
    let total = if wall.whole && !missing { toned } else { wall.total };
    let mut order = order_of(&wall.posters, &tones, reversed, total);
    let small = |(at, wanted): (usize, &bool)| wanted.then(|| wall.posters[at].1.as_deref().map(arrange::small));
    order.wants = wanted.iter().enumerate().filter_map(small).flatten().collect();
    order
}

fn keep(context: &CoreContext, wall: KeptWall) {
    context.with_state(|walls: &mut Walls| {
        let same = |other: &KeptWall| {
            other.account == wall.account && other.library == wall.library && other.state == wall.state
        };
        walls.0.retain(|other| !same(other));
        walls.0.push_front(wall);
        walls.0.truncate(KEPT);
    });
}

fn reversed(state: &BrowseState) -> bool {
    state.sort_order == "Descending"
}

/// L'ordre d'un mur déjà montré ; `None` : on ne le connaît plus, la page se redemande.
pub fn order(context: &CoreContext, library: &str, state: &BrowseState) -> Option<WallOrder> {
    if !sort::by_color(state) {
        return None;
    }
    let account = context.session.user_id()?;
    let wired = sort::wire(state);
    context.read_state(|walls: &Walls| {
        let wall = (walls.0.iter()).find(|w| w.account == account && w.library == library && w.state == wired)?;
        Some(arranged(context, wall, reversed(state)))
    })
}

/// Le reste d'une bibliothèque, plusieurs pages à la fois. Une page qui manque : on s'arrête là, sa suite se dira.
async fn read_rest(
    remote: &Remote,
    library: &str,
    filters: &CatalogFilters,
    start: i64,
    total: i64,
) -> (Vec<MediaItem>, Option<i64>) {
    let mut more = Vec::new();
    let starts: Vec<i64> = (0..)
        .map(|k| start + k * WHOLE_PAGE)
        .take_while(|at| *at < total)
        .collect();
    for lot in starts.chunks(TOGETHER) {
        type Reading<'a> = Pin<Box<dyn Future<Output = Option<Vec<MediaItem>>> + 'a>>;
        let one = |at: i64| -> Reading<'_> {
            Box::pin(async move { Some(catalog(remote, library, filters, Some(at)).await.ok()?.items) })
        };
        let read = join_all(lot.iter().map(|at| one(*at)).collect()).await;
        for (found, at) in read.into_iter().zip(lot) {
            match found {
                Some(items) => more.extend(items),
                None => return (more, Some(*at)),
            }
        }
    }
    (more, None)
}

/// Une page du mur. `whole` : la bibliothèque entière, pour son ruban ou ses repères.
pub async fn wall(
    context: &CoreContext,
    library: &str,
    state: &BrowseState,
    start: Option<i64>,
    whole: bool,
    sizes: CardImageSizes,
) -> Result<WallPage, Refusal> {
    let remote = Remote::open(context)?;
    let wired = sort::wire(state);
    let by_color = sort::by_color(state);
    let options = CardOptions {
        image_sizes: Some(sizes),
        ..CardOptions::default()
    };
    // Les plateformes se filtrent ici, sur une page large : la grille tient en une réponse.
    let (cards, total, next_start, time) = if !wired.platform_ids.is_empty() {
        let page = browse_cards(context, &remote, library, &wired, None, options).await?;
        (page.cards, page.total, page.next_page_start, None)
    } else {
        let mut filters = browse_filters(context, &remote, library, &wired).await;
        let fields = if by_color {
            CatalogFields::Grid
        } else {
            CatalogFields::Marked
        };
        filters.fields = Some(fields);
        filters.limit = Some(if whole { WHOLE_PAGE } else { PAGE });
        let page = catalog(&remote, library, &filters, start).await?;
        let (mut items, mut next) = (page.items, page.next_page_start);
        if let Some(from) = next.filter(|_| whole) {
            let (more, left) = read_rest(&remote, library, &filters, from, page.total_record_count).await;
            items.extend(more);
            next = left;
        }
        let entire = start.unwrap_or(0) == 0 && next.is_none() && !sort::narrowed(state);
        let time = entire.then(|| whole_time(&items)).flatten();
        let cards = build_cards(context, &remote, items, options).await;
        (cards, page.total_record_count, next, time)
    };
    let first = cards.iter().filter(|_| start.unwrap_or(0) == 0);
    let marks = marks_of(first.map(|card| &card.item), &state.sort_by);
    let tiles = tiles(&cards, sizes);
    let order = by_color.then(|| {
        let wall = KeptWall {
            account: remote.user_id.clone(),
            library: library.to_owned(),
            state: wired,
            posters: tiles
                .iter()
                .map(|tile| (tile.key.clone(), tile.poster.clone()))
                .collect(),
            total: usize::try_from(total).unwrap_or(0).max(tiles.len()),
            whole: next_start.is_none(),
        };
        let order = arranged(context, &wall, reversed(state));
        keep(context, wall);
        order
    });
    Ok(WallPage {
        tiles,
        total,
        next_start,
        order,
        marks,
        time,
        platforms: platform_options(),
    })
}

/// Les tuiles de ces titres, relues chez Jellyfin.
pub async fn some_tiles(
    context: &CoreContext,
    ids: &[String],
    sizes: CardImageSizes,
) -> Result<Vec<TitleTile>, Refusal> {
    let remote = Remote::open(context)?;
    let options = CardOptions {
        image_sizes: Some(sizes),
        ..CardOptions::default()
    };
    let cards = build_cards(context, &remote, by_ids(&remote, ids).await?, options).await;
    Ok(tiles(&cards, sizes))
}

/// Les filtres dont l'en-tête d'une bibliothèque dit les nombres : tous, non vus, en cours, favoris.
pub fn header_filters() -> Vec<CatalogFilters> {
    let filter = |status: Option<&str>, favorite: Option<bool>| CatalogFilters {
        status_filter: status.map(str::to_owned),
        is_favorite: favorite,
        ..CatalogFilters::default()
    };
    vec![
        filter(None, None),
        filter(Some("IsUnplayed"), None),
        filter(Some("IsResumable"), None),
        filter(None, Some(true)),
    ]
}

/// Les nombres de l'en-tête ; `None` : l'un d'eux n'a pas pu être lu.
pub async fn facts(context: &CoreContext, library: &str) -> Result<Option<WallFacts>, Refusal> {
    let remote = Remote::open(context)?;
    Ok(match counts(&remote, library, &header_filters()).await[..] {
        [Some(total), Some(unwatched), Some(resuming), Some(favorites)] => Some(WallFacts {
            total,
            unwatched,
            resuming,
            favorites,
        }),
        _ => None,
    })
}
