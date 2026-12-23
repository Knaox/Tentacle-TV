//! LA BOBINE d'un titre : une couleur par vignette, moissonnée dans les PLANCHES de Jellyfin.
//!
//! Une planche pèse environ 2 Mo pour 16 minutes de film (mesuré : `GUIDE-SOCLE.md`) : une vignette
//! de l'accueil n'en télécharge JAMAIS pour son ruban. Mais l'app en décode déjà — la vignette d'une
//! reprise en découpe une, le lecteur les montre au survol de sa barre : chacune donne ses cent
//! couleurs au passage (`harvest`), et elles restent. Un titre qu'on reprend a donc, peu à peu, son
//! vrai ruban. Pour une fiche qui veut le ruban ENTIER : `super::complete`.
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock, PoisonError};

use super::strip::{self, UNKNOWN};
use crate::disk_table::fingerprint;

/// La grille des planches d'un titre (`TrickplayInfo` de Jellyfin).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grid {
    pub columns: u32,
    pub rows: u32,
    /// Les vignettes du film entier ; 0 : inconnu.
    pub count: u32,
}

const HEADER: &[u8; 4] = b"RBN2";
/// Les bobines gardées en mémoire, et sur le disque (une dizaine de Ko au plus chacune).
const IN_MEMORY: usize = 48;
const ON_DISK: usize = 1500;
/// Garde-fou : trois jours de film à une vignette toutes les dix secondes.
const LONGEST: usize = 26_000;

static DIR: OnceLock<PathBuf> = OnceLock::new();
static REELS: Mutex<Vec<(u64, Vec<[u8; 3]>)>> = Mutex::new(Vec::new());
/// Les grilles dites d'avance (`expect`) : une planche décodée entière ne dit pas la sienne.
static GRIDS: Mutex<Option<HashMap<u64, Grid>>> = Mutex::new(None);

/// Pose le dossier (une fois, au lancement) ; le vide s'il déborde.
pub(super) fn set_dir(dir: PathBuf) {
    if std::fs::create_dir_all(&dir).is_err() || DIR.set(dir.clone()).is_err() {
        return;
    }
    std::thread::spawn(move || {
        let entries = std::fs::read_dir(&dir).into_iter().flatten().flatten();
        let mut files: Vec<_> = entries
            .filter_map(|entry| Some((entry.metadata().ok()?.modified().ok()?, entry.path())))
            .collect();
        if files.len() > ON_DISK {
            files.sort();
            for (_, path) in files.drain(..ON_DISK / 2) {
                let _ = std::fs::remove_file(path);
            }
        }
    });
}

fn key(item: &str) -> u64 {
    fingerprint(item)
}

/// `(titre, largeur, rang)` d'une planche, d'après son adresse : `…/Videos/<id>/Trickplay/320/3.jpg`. PUR.
fn sheet_of(url: &str) -> Option<(&str, usize)> {
    let path = url.split(['?', '#']).next()?;
    let (before, after) = path.split_once("/Trickplay/")?;
    let item = before.rsplit('/').next().filter(|id| !id.is_empty())?;
    let index = after.rsplit('/').next()?.split('.').next()?.parse().ok()?;
    Some((item, index))
}

/// Dit la grille des planches d'un titre, pour qui les affiche entières (le lecteur).
pub(super) fn expect(item: &str, grid: Grid) {
    let mut grids = GRIDS.lock().unwrap_or_else(PoisonError::into_inner);
    grids.get_or_insert_default().insert(key(item), grid);
}

fn grid_of(item: &str) -> Option<Grid> {
    let grids = GRIDS.lock().unwrap_or_else(PoisonError::into_inner);
    grids.as_ref()?.get(&key(item)).copied()
}

/// Une planche ENTIÈRE vient d'être décodée (RGBA) : ses couleurs au passage. Hors du fil de
/// l'interface. `tile` : la grille, si la demande en découpait une case.
pub(crate) fn harvest(url: &str, sheet: &image::RgbaImage, tile: Option<[u32; 4]>) {
    let Some((item, index)) = sheet_of(url) else { return };
    let grid = grid_of(item).or(tile.map(|[columns, rows, ..]| Grid {
        columns,
        rows,
        count: 0,
    }));
    let Some(grid) = grid.filter(|grid| grid.columns > 0 && grid.rows > 0) else {
        return;
    };
    let per_sheet = (grid.columns * grid.rows) as usize;
    let first = index * per_sheet;
    if first + per_sheet > LONGEST {
        return;
    }
    with(key(item), |reel| {
        // Déjà moissonnée : rien à relire.
        if reel.get(first).is_some_and(|frame| *frame != UNKNOWN) {
            return false;
        }
        let length = (first + per_sheet).max(grid.count as usize);
        if reel.len() < length {
            reel.resize(length, UNKNOWN);
        }
        let colors = colors(sheet, grid);
        for (slot, color) in reel[first..].iter_mut().zip(&colors) {
            *slot = *color;
        }
        if grid.count > 0 {
            reel.truncate(grid.count as usize);
        } else if reel.len() == first + per_sheet {
            // La dernière planche finit par des cases vides : elles ne sont pas du film.
            let used = colors.iter().rposition(|color| !strip::is_filler(*color));
            reel.truncate(first + used.map_or(0, |last| last + 1));
        }
        true
    });
}

/// La couleur de chaque case d'une planche, de gauche à droite puis de haut en bas. PUR.
fn colors(sheet: &image::RgbaImage, grid: Grid) -> Vec<[u8; 3]> {
    let (width, height) = (sheet.width() / grid.columns, sheet.height() / grid.rows);
    if width == 0 || height == 0 {
        return Vec::new();
    }
    // Un pixel sur huit de chaque côté : une vignette de 320 × 180 en donne neuf cents.
    let step = (width / 40).max(1) as usize;
    (0..grid.rows * grid.columns)
        .map(|cell| {
            let (left, top) = (cell % grid.columns * width, cell / grid.columns * height);
            let rows = (top..top + height).step_by(step);
            let pixels = rows.flat_map(|y| (left..left + width).step_by(step).map(move |x| (x, y)));
            strip::mean(pixels.map(|(x, y)| {
                let [r, g, b, _] = sheet.get_pixel(x, y).0;
                [r, g, b]
            }))
        })
        .collect()
}

/// La bobine d'un titre, si on en a une part. Lit le disque la première fois : hors de l'interface.
/// Jamais plus longue que le film, quand on sait combien il a de vignettes (`expect`).
pub(super) fn read(item: &str) -> Option<Vec<[u8; 3]>> {
    let count = grid_of(item).map_or(0, |grid| grid.count as usize);
    let mut found = None;
    with(key(item), |reel| {
        if count > 0 && reel.len() > count {
            reel.truncate(count);
            found = Some(reel.clone());
            return true;
        }
        found = (!reel.is_empty()).then(|| reel.clone());
        false
    });
    found
}

/// Ouvre une bobine (mémoire, puis disque) ; `edit` rend vrai s'il l'a changée : elle s'écrit.
fn with(key: u64, edit: impl FnOnce(&mut Vec<[u8; 3]>) -> bool) {
    let path = DIR.get().map(|dir| dir.join(format!("{key:016x}.rbn")));
    let mut reels = REELS.lock().unwrap_or_else(PoisonError::into_inner);
    let mut reel = match reels.iter().position(|(known, _)| *known == key) {
        Some(at) => reels.remove(at).1,
        None => path
            .as_ref()
            .and_then(|path| std::fs::read(path).ok())
            .and_then(|bytes| parse(&bytes))
            .unwrap_or_default(),
    };
    if edit(&mut reel)
        && let Some(path) = path
    {
        let bytes = [HEADER, reel.as_flattened()].concat();
        if let Err(error) = std::fs::write(path, bytes) {
            log::warn!("[ruban] bobine non écrite : {}", error.kind());
        }
    }
    reels.push((key, reel));
    if reels.len() > IN_MEMORY {
        reels.remove(0);
    }
}

fn parse(bytes: &[u8]) -> Option<Vec<[u8; 3]>> {
    let body = bytes.strip_prefix(HEADER)?;
    Some(body.as_chunks::<3>().0.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    #[test]
    fn a_sheet_is_known_by_its_address() {
        let direct = "http://h/Videos/ab12/Trickplay/320/3.jpg?mediaSourceId=s&ApiKey=x#gpui-decode=10x10";
        assert_eq!(sheet_of(direct), Some(("ab12", 3)));
        assert_eq!(
            sheet_of("https://t/api/jellyfin/Videos/ab12/Trickplay/320/0.jpg"),
            Some(("ab12", 0))
        );
        assert_eq!(sheet_of("http://h/Items/ab12/Images/Primary"), None);
        assert_eq!(sheet_of("http://h/Videos/ab12/Trickplay/320/x.jpg"), None);
    }

    #[test]
    fn the_sheets_of_a_film_fill_its_reel_in_any_order() {
        let paint = |r: u8| RgbaImage::from_fn(80, 40, |x, _| Rgba([r, if x < 40 { 10 } else { 200 }, 30, 255]));
        let item = "essai-bobine";
        expect(
            item,
            Grid {
                columns: 2,
                rows: 1,
                count: 5,
            },
        );
        let url = |sheet: u32| format!("http://h/Videos/{item}/Trickplay/40/{sheet}.jpg");
        assert!(read(item).is_none());
        harvest(&url(1), &paint(90), None);
        let reel = read(item).expect("une part");
        assert_eq!((reel.len(), reel[0], reel[4]), (5, UNKNOWN, UNKNOWN));
        assert_eq!((reel[2], reel[3]), ([90, 10, 30], [90, 200, 30]));
        harvest(&url(0), &paint(60), None);
        harvest(&url(2), &paint(70), None);
        let reel = read(item).expect("entière");
        assert!(
            reel.len() == 5 && reel.iter().all(|frame| *frame != UNKNOWN),
            "{reel:?}"
        );
    }

    /// Une carte découpe la planche avant que quiconque ait dit combien le film a de vignettes.
    #[test]
    fn the_empty_cells_of_the_last_sheet_are_not_the_film() {
        let sheet = |black: u32| {
            RgbaImage::from_fn(160, 40, move |x, _| {
                Rgba(if x / 40 >= black {
                    [0, 0, 0, 255]
                } else {
                    [120, 60, 20, 255]
                })
            })
        };
        let url = |item: &str| format!("http://h/Videos/{item}/Trickplay/40/0.jpg");
        harvest(&url("essai-fin"), &sheet(3), Some([4, 1, 0, 0]));
        assert_eq!(read("essai-fin").map(|reel| reel.len()), Some(3));
        // Dit après coup, le compte l'emporte, même si la planche est déjà lue.
        harvest(&url("essai-compte"), &sheet(4), Some([4, 1, 0, 0]));
        assert_eq!(read("essai-compte").map(|reel| reel.len()), Some(4));
        let (columns, rows, count) = (4, 1, 2);
        expect("essai-compte", Grid { columns, rows, count });
        assert_eq!(read("essai-compte").map(|reel| reel.len()), Some(2));
    }
}
