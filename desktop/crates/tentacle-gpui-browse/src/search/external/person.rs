//! LA FILMOGRAPHIE HORS BIBLIOTHÈQUE sous la page d'une personne (`pages/Person.tsx` ›
//! `ExternalSections`, `usePersonPage` : 40 titres) — la page est à la fiche, le dessin est ici :
//! fourni par l'emplacement `PERSON_SLOT` du kit (`view_slot`), sans que l'une dépende de l'autre.
//!
//! Une seule personne à la fois : la section d'une autre personne remplace la précédente, une
//! même personne garde la sienne (rien ne se redemande à chaque image).
use gpui::{App, AppContext, Entity, Global, IntoElement};
use tentacle_client::{LibraryTwin, SearchPerson};
use tentacle_gpui_kit::view_slot;

use super::ExternalResults;

/// L'emplacement : ce que la page d'une personne demande (`tentacle-gpui-detail`).
pub const PERSON_SLOT: &str = "personExternalFilmography";
/// Ce que la page demande aux extensions (`EXTERNAL_LIMIT`).
const PERSON_LIMIT: u32 = 40;

/// Les arguments de l'emplacement — le MÊME type des deux côtés (sinon rien ne se dessine) :
/// la personne, ce que sa page montre déjà, la largeur d'une carte.
pub type PersonSlotArgs = (SearchPerson, Vec<LibraryTwin>, f32);

#[derive(Default)]
struct Held(Option<(String, Entity<ExternalResults>)>);

impl Global for Held {}

pub fn install(cx: &mut App) {
    view_slot::provide(cx, PERSON_SLOT, |(person, library, width): &PersonSlotArgs, _, cx| {
        let key = format!("{}|{}", person.name, person.tmdb_id.as_deref().unwrap_or_default());
        let held = cx.default_global::<Held>().0.clone().filter(|(held, _)| *held == key);
        let entity = match held {
            Some((_, entity)) => entity,
            None => {
                let (person, library) = (person.clone(), library.clone());
                let entity = cx.new(|cx| {
                    let mut results = ExternalResults::new(cx);
                    results.filmography(person, library, PERSON_LIMIT, cx);
                    results
                });
                cx.set_global(Held(Some((key, entity.clone()))));
                entity
            }
        };
        entity.update(cx, |results, _| results.show(None, None, *width));
        Some(entity.into_any_element())
    });
}
