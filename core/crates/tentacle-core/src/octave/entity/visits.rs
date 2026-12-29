//! LES PAGES CONSULTÉES, notées par le moteur (`octave.entityVisited`) : la règle est `pages/visits.rs`, la clé de l'appareil
//! est `tentacle_octave_recent_visits`. Une page seulement préparée d'avance n'est pas une page consultée : c'est l'écran qui
//! dit qu'il la montre.

use serde_json::Value;

use super::EntityKind;
use crate::context::CoreContext;
use crate::octave::pages::visits::{RECENT_VISITS_KEY, record_visit};
use crate::octave::rows::undressed;
use crate::session::launch_mirror::owner;

/// À qui sont les pages consultées : `<serveur>|<compte>`, un profil de la Famille compris.
pub(crate) fn owner_here(context: &CoreContext) -> Option<String> {
    let session = context.session.current()?;
    let view = session.view();
    Some(owner(&view.server_url, &view.user_id))
}

pub async fn visited(context: &CoreContext, kind: EntityKind, item: &Value) {
    let kind = match kind {
        EntityKind::Album => "album",
        EntityKind::Artist => "artist",
        _ => return,
    };
    let Some(owner) = owner_here(context).filter(|_| item["key"].is_string()) else {
        return;
    };
    let store = &context.services.store;
    let stored = store.get(RECENT_VISITS_KEY).await.ok().flatten();
    #[allow(clippy::cast_precision_loss)]
    let at = context.now_ms() as f64;
    if let Some(next) = record_visit(stored.as_deref(), &owner, kind, &undressed(item), at) {
        // Un stockage plein ou refusé : la page marche quand même.
        let _ = store.set(RECENT_VISITS_KEY, &next).await;
    }
}
