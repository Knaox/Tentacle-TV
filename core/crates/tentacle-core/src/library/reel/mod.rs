//! LE FILM EN COULEURS, pour une app qui ne lit pas les planches de vignettes elle-même : ses chapitres, et le ruban de
//! ses couleurs. Le moteur dit quelles planches lire, l'app lui prête leurs pixels réduits, il garde les couleurs pour
//! toujours — jamais les planches (environ 2 Mo par quart d'heure de film : `kit/ribbon` du bureau).
//!
//! `chapters` et `pick` sont les règles de la fiche du bureau (`tentacle-gpui-detail/src/media/reel_data.rs`).

pub mod memory;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::appearance::picture::mean;
use crate::appearance::picture::ribbon::{UNKNOWN, from_reel, is_filler};
use crate::appearance::pixels_of;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::models::MediaItem;
use crate::library::remote::detail::lasting_title;
use crate::library::remote::fetch::Remote;
use crate::playback::address::MediaAddressing;
use crate::text::clock::media_clock;

const TICKS_PER_SECOND: f64 = 10_000_000.0;
/// La largeur de vignette visée (celle du moteur, `pickBestTrickplayWidth`).
const WIDTH: i64 = 320;
/// Garde-fou : trois jours de film à une vignette toutes les dix secondes.
const LONGEST: usize = 26_000;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReelChapter {
    pub name: String,
    pub seconds: f64,
    /// « 12:40 ».
    pub clock: String,
    /// Sa place dans le film, de 0 à 1.
    pub at: f64,
}

/// Une planche dont le moteur n'a pas encore les couleurs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReelSheet {
    pub index: u32,
    pub url: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TitleReel {
    pub seconds: f64,
    /// Vides : aucun, ou un seul, qui ne dit rien.
    pub chapters: Vec<ReelChapter>,
    /// Le ruban (`#rrggbb`), une fois toutes ses planches lues ; vide avant.
    pub colors: Vec<String>,
    /// Ce qu'il faut encore lire pour l'avoir ; vide avec `colors` vide : ce film n'en aura pas.
    pub wants: Vec<ReelSheet>,
}

/// La grille des planches d'un titre (`TrickplayInfo` de Jellyfin).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid {
    pub source: String,
    pub width: i64,
    pub columns: usize,
    pub rows: usize,
    /// Les vignettes du film entier.
    pub count: usize,
}

impl Grid {
    fn per_sheet(&self) -> usize {
        self.columns * self.rows
    }

    pub fn sheets(&self) -> usize {
        self.count.div_ceil(self.per_sheet())
    }
}

/// Les grilles dites par `title_reel` : `learn` y range les couleurs qu'on lui prête.
#[derive(Default)]
struct Expected(Vec<(String, Grid)>);

/// Les chapitres utiles : dans le film, dans l'ordre, et plus d'un (un seul couvre tout le film). PUR.
pub fn chapters(item: &MediaItem, seconds: f64) -> Vec<ReelChapter> {
    let mut chapters: Vec<ReelChapter> = (item.chapters.iter().flatten())
        .filter_map(|chapter| {
            let at = chapter.start_position_ticks? as f64 / TICKS_PER_SECOND;
            (at < seconds).then(|| ReelChapter {
                name: chapter.name.clone().unwrap_or_default(),
                seconds: at,
                clock: media_clock(at),
                at: at / seconds,
            })
        })
        .collect();
    chapters.sort_by(|a, b| a.seconds.total_cmp(&b.seconds));
    chapters.dedup_by(|a, b| a.seconds == b.seconds);
    if chapters.len() > 1 { chapters } else { Vec::new() }
}

/// La largeur de planches à lire et sa grille ; `source` : la version choisie, sinon la première. PUR.
pub fn pick(item: &MediaItem, source: Option<&str>) -> Option<Grid> {
    let manifest = item.trickplay.as_ref()?;
    let (source, widths) = source
        .and_then(|id| manifest.get_key_value(id))
        .or_else(|| manifest.iter().next())?;
    let (width, info) = (widths.iter())
        .filter_map(|(width, info)| Some((width.parse::<i64>().ok()?, info)))
        .min_by_key(|(width, _)| (width - WIDTH).abs())?;
    let positive = |value: Option<i32>| usize::try_from(value?).ok().filter(|v| *v > 0);
    let grid = Grid {
        source: source.clone(),
        width,
        columns: positive(info.tile_width)?,
        rows: positive(info.tile_height)?,
        count: positive(info.thumbnail_count)?,
    };
    (grid.count <= LONGEST).then_some(grid)
}

/// La couleur de chaque case d'une planche réduite à `width` × `height`. Le bord d'une case porte un peu de sa voisine
/// (la réduction les mêle) : seul son milieu compte. PUR.
pub fn cells(pixels: &[[u8; 4]], width: usize, height: usize, grid: &Grid) -> Vec<[u8; 3]> {
    let span = |cell: usize, cells: usize, full: usize| {
        let size = full as f64 / cells as f64;
        let from = ((cell as f64 + 0.2) * size).floor() as usize;
        let to = ((cell as f64 + 0.8) * size).ceil() as usize;
        from..to.clamp(from + 1, full.max(from + 1))
    };
    (0..grid.per_sheet())
        .map(|cell| {
            let columns = span(cell % grid.columns, grid.columns, width);
            let rows = span(cell / grid.columns, grid.rows, height);
            let inside = rows.flat_map(|y| columns.clone().map(move |x| y * width + x));
            mean(inside.filter_map(|at| pixels.get(at)).map(|[r, g, b, _]| [*r, *g, *b]))
        })
        .collect()
}

/// Range les couleurs d'une planche dans la bobine, à leur place. PUR.
pub fn harvest(reel: &mut Vec<[u8; 3]>, index: usize, colors: &[[u8; 3]], grid: &Grid) {
    reel.resize(grid.count, UNKNOWN);
    let first = index * grid.per_sheet();
    for (slot, color) in reel.iter_mut().skip(first).zip(colors) {
        // Un noir absolu dans le film se distingue d'une case jamais lue.
        *slot = if is_filler(*color) { [3, 3, 3] } else { *color };
    }
}

/// Les planches dont la première case n'est pas connue. PUR.
pub fn missing(reel: &[[u8; 3]], grid: &Grid) -> Vec<usize> {
    let known = |index: &usize| {
        reel.get(index * grid.per_sheet())
            .is_some_and(|frame| *frame != UNKNOWN)
    };
    (0..grid.sheets()).filter(|index| !known(index)).collect()
}

fn hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Le ruban d'un titre : ses chapitres, ses couleurs s'il est entier, sinon les planches à lire.
pub async fn title_reel(context: &CoreContext, item_id: &str, source: Option<&str>) -> Result<TitleReel, Refusal> {
    let remote = Remote::open(context)?;
    let item = lasting_title(context, &remote, item_id).await?;
    let seconds = item.run_time_ticks.unwrap_or(0) as f64 / TICKS_PER_SECOND;
    let mut view = TitleReel {
        seconds,
        chapters: chapters(&item, seconds),
        ..TitleReel::default()
    };
    // Un épisode, un film ; une série n'a pas de planches à elle.
    let Some(grid) = pick(&item, source) else {
        return Ok(view);
    };
    let reel = memory::read(context, item_id).filter(|reel| reel.len() == grid.count);
    let left = missing(reel.as_deref().unwrap_or_default(), &grid);
    if left.is_empty() {
        view.colors = from_reel(&reel.unwrap_or_default(), None).map(hex).to_vec();
        return Ok(view);
    }
    if crate::connectivity::offline_now(context) {
        return Ok(view);
    }
    let addressing = MediaAddressing::of(context)?;
    view.wants = (left.into_iter())
        .map(|index| ReelSheet {
            index: index as u32,
            url: addressing.trickplay_tile_url(item_id, &grid.source, grid.width as f64, index as f64),
        })
        .collect();
    context.with_state(|expected: &mut Expected| {
        expected.0.retain(|(known, _)| known != item_id);
        expected.0.push((item_id.to_owned(), grid));
        let extra = expected.0.len().saturating_sub(8);
        expected.0.drain(..extra);
    });
    Ok(view)
}

/// Les pixels réduits d'une planche (RGBA, base64) : ses couleurs se gardent. Rend vrai quand le ruban est entier.
pub fn learn(
    context: &CoreContext,
    item_id: &str,
    index: u32,
    pixels: &str,
    width: usize,
    height: usize,
) -> Result<bool, Refusal> {
    let grid = context
        .read_state(|expected: &Expected| {
            let known = expected.0.iter().find(|(known, _)| known == item_id);
            known.map(|(_, grid)| grid.clone())
        })
        .filter(|grid| (index as usize) < grid.sheets())
        .ok_or(Refusal("reel_unknown"))?;
    let pixels = pixels_of(pixels, width, height)?;
    let mut reel = memory::read(context, item_id).unwrap_or_default();
    harvest(&mut reel, index as usize, &cells(&pixels, width, height, &grid), &grid);
    memory::write(context, item_id, &reel);
    Ok(missing(&reel, &grid).is_empty())
}
