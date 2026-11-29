//! En direct, les DOCUMENTS d'Octave que le serveur garderait dans sa base
//! (`music_list_prefs`) : l'ordre des listes et celui des rubriques. Ils
//! vivent dans les préférences du COMPTE chez Jellyfin, par la mécanique
//! commune (`accounts::read_pref_document` — chez Jellyfin, sinon l'appareil
//! quand il refuse) : ils suivent le compte d'un appareil à l'autre, comme
//! ceux du serveur.
//!
//! Chaque document est un objet de clés (une liste, une rubrique) : changer
//! une clé relit puis réécrit le document entier. Deux changements du même
//! cœur passent donc l'un après l'autre (`doc_turn`), sinon le second
//! effacerait le premier. Deux APPAREILS au même instant : le dernier
//! l'emporte (aucun verrou chez Jellyfin), comme toute préférence en direct.

use serde_json::{Map, Value};

use crate::accounts::{PrefDocument, read_pref_document, write_pref_document};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::sync::{SlotSender, slot};

/// Les préférences d'ordre des listes du compte : `{ "liked" | "playlist:<id>": MusicListPrefs }`.
pub(super) const LISTS: PrefDocument = PrefDocument {
    name: "octave-lists",
    // Jamais lue en direct ; c'est la racine des routes de l'ordre chez le serveur.
    server_path: "/api/music/lists",
};

/// L'ordre personnel des rubriques : `{ "albums": [clés], "artists": […], "playlists": […] }`.
pub(super) const SHELVES: PrefDocument = PrefDocument {
    name: "octave-shelves",
    server_path: "/api/music/library/shelves",
};

/// Le document tel qu'il est gardé ; rien (ou illisible) : un objet vide.
pub(super) async fn read_doc(context: &CoreContext, document: &PrefDocument) -> Result<Map<String, Value>, Refusal> {
    Ok(match read_pref_document(context, document).await? {
        Some(Value::Object(fields)) => fields,
        _ => Map::new(),
    })
}

/// Change UNE clé du document (`None` : la retirer), à partir de ce qu'il est
/// à cet instant ; les autres clés restent telles quelles.
pub(super) async fn write_key(
    context: &CoreContext,
    document: &PrefDocument,
    key: &str,
    value: Option<Value>,
) -> Result<(), Refusal> {
    let _turn = doc_turn(context).await;
    let mut fields = read_doc(context, document).await?;
    match value {
        Some(value) => fields.insert(key.to_owned(), value),
        None => fields.remove(key),
    };
    write_pref_document(context, document, &Value::Object(fields)).await?;
    Ok(())
}

/// Les changements de documents en attente (une case de l'état du cœur).
#[derive(Default)]
pub struct OctaveDocWrites {
    busy: bool,
    waiting: Vec<SlotSender<()>>,
}

/// Le tour tenu : rendu quand la garde tombe, même sur un refus.
pub(super) struct DocTurn(CoreContext);

impl Drop for DocTurn {
    fn drop(&mut self) {
        let waiting = self.0.with_state(|writes: &mut OctaveDocWrites| {
            writes.busy = false;
            std::mem::take(&mut writes.waiting)
        });
        // Réveillés HORS de l'emprunt : chacun retente de prendre son tour.
        for waiter in waiting {
            waiter.fill(());
        }
    }
}

/// Attend son tour pour changer un document d'Octave.
pub(super) async fn doc_turn(context: &CoreContext) -> DocTurn {
    loop {
        let wait = context.with_state(|writes: &mut OctaveDocWrites| {
            if writes.busy {
                let (sender, receiver) = slot();
                writes.waiting.push(sender);
                Some(receiver)
            } else {
                writes.busy = true;
                None
            }
        });
        match wait {
            Some(receiver) => {
                let _ = receiver.await;
            }
            None => return DocTurn(context.clone()),
        }
    }
}
