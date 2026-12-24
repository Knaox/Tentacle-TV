//! LE JOURNAL de « Regarder ensemble » : de quoi dire, après coup, pourquoi deux appareils ne se sont pas
//! suivis — l'état de la socket, l'entrée dans le groupe, ce qui est demandé, reçu, ignoré et pourquoi.
//!
//! ⚠️ Jamais un jeton, une adresse, un nom de compte ni celui d'un groupe : un titre s'y dit par les
//! premiers signes de son identifiant, un refus par son code.

use super::drive::seat::SeatView;
use crate::context::CoreContext;

/// La rubrique du journal : le bureau l'écrit toujours, quel que soit son niveau.
pub const TARGET: &str = "watch-together";

pub(crate) fn note(line: std::fmt::Arguments<'_>) {
    log::info!(target: TARGET, "{line}");
}

/// Ce qui empêche la synchronisation : un AVIS, qui se cherche d'un mot dans le journal.
pub(crate) fn alert(line: std::fmt::Arguments<'_>) {
    log::warn!(target: TARGET, "{line}");
}

/// Un titre, assez pour le reconnaître d'une ligne à l'autre.
pub(crate) fn title(item_id: Option<&str>) -> &str {
    item_id.map_or("aucun", |id| id.get(..6).unwrap_or(id))
}

/// Ce qui a été dit en dernier du lecteur.
#[derive(Default)]
struct Noted(Option<SeatView>);

/// Le lecteur suit-il le groupe ? Dit quand ça change.
pub(crate) fn seat(context: &CoreContext, view: Option<SeatView>) {
    let changed = context.with_state(|noted: &mut Noted| std::mem::replace(&mut noted.0, view) != view);
    if let Some(view) = view.filter(|_| changed) {
        let (active, on_item) = (view.active, view.on_group_item);
        note(format_args!(
            "lecteur : dans une séance : {active}, sur le titre du groupe : {on_item}"
        ));
    }
}
