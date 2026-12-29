//! Une SÉRIE mise au programme sans son épisode : la salle montre celui qui se lira — l'entamé, ou le premier pas vu.

use super::super::{WatchTogetherIntent, route};
use super::Held;
use crate::context::CoreContext;
use crate::library::detail::title_sheet::title_sheet;

/// Le titre qui attend vient de changer : regardé une fois, en tâche de fond.
pub(super) fn aim(context: &CoreContext) {
    let waiting = context.with_state(|held: &mut Held| {
        let waiting = held
            .session
            .as_ref()
            .and_then(|session| session.waiting_item_id.clone());
        if waiting == held.aimed {
            return None;
        }
        held.aimed.clone_from(&waiting);
        waiting
    });
    let Some(waiting) = waiting else { return };
    let context = context.clone();
    context.clone().tasks.spawn(async move {
        let Ok(sheet) = title_sheet(&context, &waiting).await else {
            return;
        };
        let episode = sheet.play.filter(|_| sheet.kind == "Series").map(|play| play.item_id);
        // Un autre titre a pu être choisi pendant la lecture.
        let still = context.read_state(|held: &Held| held.aimed.as_ref() == Some(&waiting));
        if let Some(episode) = episode.filter(|_| still) {
            let program = WatchTogetherIntent::SessionProgram { item_id: Some(episode) };
            let _ = route::handle(&context, program).await;
        }
    });
}
