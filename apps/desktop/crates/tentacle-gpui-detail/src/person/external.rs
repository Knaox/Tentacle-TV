//! SOUS la filmographie : ce que les extensions connaissent d'autre de la personne
//! (`pages/Person.tsx` › `ExternalSections`, `usePersonPage`). Le dessin est à `parcourir` (les
//! titres hors bibliothèque) : la page le DEMANDE par l'emplacement du kit (`view_slot`), sans
//! dépendre de lui. Sans extension qui sait chercher une personne : rien, pas même une place.
use gpui::{AnyElement, App, Window, div, prelude::*};
use tentacle_client::{LibraryTwin, PersonView, SearchPerson};
use tentacle_gpui_kit::{theme, view_slot};

/// L'emplacement que `parcourir` fournit (`search::external::person::PERSON_SLOT`) ; ses arguments
/// sont du MÊME type des deux côtés (`PersonSlotArgs`) : la personne, ce que la page montre déjà, la
/// largeur d'une carte.
const PERSON_SLOT: &str = "personExternalFilmography";

pub fn section(person: &PersonView, role: Option<&str>, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    if person.name.is_empty() {
        return None;
    }
    let ask = SearchPerson {
        name: person.name.clone(),
        tmdb_id: person.tmdb_id.clone(),
        role: role.map(str::to_owned),
    };
    // Jamais proposé deux fois : ce que la bibliothèque montre déjà (titre, année).
    let library: Vec<LibraryTwin> = person
        .titles
        .iter()
        .map(|title| LibraryTwin {
            name: title.card.name.clone(),
            year: title.card.year,
        })
        .collect();
    let args: (SearchPerson, Vec<LibraryTwin>, f32) = (ask, library, super::titles::card_width(window));
    let section = view_slot::render(PERSON_SLOT, &args, window, cx)?;
    // `row-gutter`, comme la grille au-dessus.
    Some(div().px(theme::ROW_GUTTER_DESKTOP).child(section).into_any_element())
}
