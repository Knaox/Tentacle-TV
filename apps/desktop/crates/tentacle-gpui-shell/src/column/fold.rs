//! UNE SECTION LONGUE SE REPLIE : trente bibliothèques ne font pas une barre de navigation. La colonne en montre ce qui
//! TIENT dans la fenêtre, tout le reste compté — ses places, les extensions, les intertitres — : l'ordre est celui de
//! l'utilisateur, et la page ouverte, où qu'elle soit, en est toujours ; une ligne dit combien il en reste, et les
//! déplie. L'appareil retient ce qu'on a déplié. Les extensions restent à l'écran quoi qu'il arrive (`lists.rs`).
use gpui::App;
use serde_json::{Value, json};
use tentacle_gpui_kit::device;

/// Repliées, ce qu'elle en montre au moins ; et ce qu'il faut de plus pour que les replier vaille un clic.
const LEAST: usize = 4;
const WORTH: usize = 2;
/// Les extensions d'une colonne trop pleine : elles tiennent leur place, elles ne la prennent pas toute.
const PAGES: usize = 5;

/// Les sections dépliées (`libraries`, `extensions`). Jamais renommée, les noms non plus.
const KEY: &str = "tentacle_column_unfolded";

/// Combien en montrer d'office sur `count`, quand `lines` lignes tiennent ; `None` : toutes. PUR.
pub(super) fn first(count: usize, lines: usize) -> Option<usize> {
    if count <= lines {
        return None;
    }
    // La ligne qui dit le reste prend la sienne.
    let first = lines.saturating_sub(1).max(LEAST);
    (count >= first + WORTH).then_some(first)
}

/// Ce qui se montre d'office des bibliothèques et des extensions, quand `lines` lignes tiennent pour elles. PUR.
pub(super) fn shares(libraries: usize, pages: usize, lines: usize) -> (Option<usize>, Option<usize>) {
    if libraries + pages <= lines {
        return (None, None);
    }
    let kept = first(pages, PAGES);
    let taken = kept.map_or(pages, |kept| kept + 1);
    (first(libraries, lines.saturating_sub(taken)), kept)
}

/// Les rangs montrés sur `count`, `first` au plus, celui de la page ouverte compris (`None` : tous). PUR.
pub(super) fn seen(count: usize, first: Option<usize>, lit: Option<usize>, unfolded: bool) -> Vec<usize> {
    let Some(first) = first.filter(|_| !unfolded) else {
        return (0..count).collect();
    };
    // Hors d'elles, la page ouverte prend la place de la dernière : rien ne pousse.
    let far = lit.filter(|lit| *lit >= first);
    let first = first - usize::from(far.is_some());
    (0..first).chain(far).collect()
}

fn read(raw: Option<&str>) -> Vec<String> {
    let known = raw.and_then(|raw| serde_json::from_str::<Value>(raw).ok());
    let names = known.as_ref().and_then(Value::as_array).into_iter().flatten();
    names.filter_map(Value::as_str).map(str::to_owned).collect()
}

pub(super) fn unfolded(section: &str, cx: &App) -> bool {
    read(device::get(KEY, cx).as_deref())
        .iter()
        .any(|known| known == section)
}

pub(super) fn toggle(section: &str, cx: &App) {
    let mut known = read(device::get(KEY, cx).as_deref());
    let before = known.len();
    known.retain(|one| one != section);
    if known.len() == before {
        known.push(section.to_owned());
    }
    device::set(KEY, &json!(known).to_string(), cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_section_shows_what_fits_and_the_open_one() {
        assert_eq!(
            (first(6, 6), first(7, 6)),
            (None, Some(5)),
            "la ligne du reste a la sienne"
        );
        // Une fenêtre basse : quatre au moins, et on ne replie pas pour une seule.
        assert_eq!((first(5, 1), first(6, 1), first(30, 0)), (None, Some(4), Some(4)));
        assert_eq!(seen(30, Some(6), Some(2), false), (0..6).collect::<Vec<_>>());
        assert_eq!(seen(30, Some(6), Some(21), false), vec![0, 1, 2, 3, 4, 21]);
        assert_eq!(seen(30, Some(6), Some(21), true).len(), 30);
        assert_eq!(seen(3, None, None, false).len(), 3);
    }

    #[test]
    fn the_extensions_keep_their_lines_and_the_libraries_take_the_rest() {
        // 1440 × 900, vingt bibliothèques et Vigie : sept lignes.
        assert_eq!(shares(20, 1, 7), (Some(5), None));
        assert_eq!(shares(6, 1, 7), (None, None));
        // Une foule d'extensions se replie d'abord.
        assert_eq!(shares(20, 12, 14), (Some(8), Some(4)));
        assert_eq!(shares(20, 0, 7), (Some(6), None));
    }

    #[test]
    fn a_broken_memory_folds_everything() {
        assert!(read(None).is_empty() && read(Some("{abîmé")).is_empty());
        assert_eq!(read(Some(r#"["libraries"]"#)), ["libraries"]);
    }
}
