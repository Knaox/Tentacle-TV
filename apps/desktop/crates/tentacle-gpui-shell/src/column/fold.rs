//! UNE SECTION LONGUE SE REPLIE : trente bibliothèques ne font pas une barre de navigation. Au-delà d'une dizaine, la
//! colonne en montre les premières — l'ordre est celui de l'utilisateur — et la page ouverte, où qu'elle soit ; une
//! ligne dit combien il en reste, et les déplie. L'appareil retient ce qu'on a déplié.
use gpui::App;
use serde_json::{Value, json};
use tentacle_gpui_kit::device;

/// Repliée, ce qu'elle montre au moins ; et ce qu'il faut de plus pour que la replier vaille un clic.
const FIRST: usize = 6;
const WORTH: usize = 4;
/// Ce que la colonne porte d'autre (la marque, la recherche, les places, une extension, le pied), et une ligne.
const AROUND: f32 = 640.0;
const LINE: f32 = 37.0;

/// Combien en montrer dans une fenêtre haute de `window` : une grande fenêtre a la place. PUR.
pub(super) fn first(window: f32) -> usize {
    (((window - AROUND) / LINE).max(0.0) as usize).max(FIRST)
}

/// Les sections dépliées (`libraries`, `extensions`). Jamais renommée, les noms non plus.
const KEY: &str = "tentacle_column_unfolded";

/// Les rangs montrés sur `count`, `first` d'office, celui de la page ouverte compris ; `None` : la section n'est pas longue. PUR.
pub(super) fn seen(count: usize, first: usize, lit: Option<usize>, unfolded: bool) -> Option<Vec<usize>> {
    if count < first + WORTH {
        return None;
    }
    if unfolded {
        return Some((0..count).collect());
    }
    Some((0..count).filter(|at| *at < first || Some(*at) == lit).collect())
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
    fn a_long_section_shows_its_first_ones_and_the_open_one() {
        assert_eq!(seen(9, 6, None, false), None, "trois de plus : elle se montre entière");
        assert_eq!(seen(30, 6, Some(2), false), Some((0..6).collect()));
        assert_eq!(seen(30, 6, Some(21), false), Some(vec![0, 1, 2, 3, 4, 5, 21]));
        assert_eq!(seen(30, 6, Some(21), true).map(|seen| seen.len()), Some(30));
        assert_eq!((first(600.0), first(900.0), first(1300.0)), (6, 7, 17));
    }

    #[test]
    fn a_broken_memory_folds_everything() {
        assert!(read(None).is_empty() && read(Some("{abîmé")).is_empty());
        assert_eq!(read(Some(r#"["libraries"]"#)), ["libraries"]);
    }
}
