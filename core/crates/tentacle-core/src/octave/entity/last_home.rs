//! LE DERNIER ACCUEIL LU, gardé en mémoire : un mix s'ouvre sans rien redemander (ses titres y sont déjà), et la recherche
//! vide y lit ce que le compte écoute ailleurs. Oublié quand la bibliothèque change : la relecture d'un mix le redemande.

use serde_json::Value;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::octave::net::MusicCall;
use crate::octave::rows;

#[derive(Default)]
struct LastHome(Option<Value>);

/// Un accueil vient d'être rendu à quelqu'un.
pub(crate) fn remember(context: &CoreContext, home: &Value) {
    let home = home.clone();
    context.with_state(|last: &mut LastHome| last.0 = Some(home));
}

pub(crate) fn forget(context: &CoreContext) {
    context.with_state(|last: &mut LastHome| last.0 = None);
}

/// Un morceau du dernier accueil ; `None` : aucun n'a été lu.
pub(crate) fn known<T>(context: &CoreContext, read: impl FnOnce(&Value) -> T) -> Option<T> {
    context.read_state(|last: &LastHome| last.0.as_ref().map(read))
}

/// `forYou.mixes` (`findHomeMix`) ; `null` : renouvelé depuis, ou un serveur qui n'en fait pas.
fn mix_in(home: &Value, id: &str) -> Value {
    let mixes = home["forYou"]["mixes"].as_array().into_iter().flatten();
    mixes
        .into_iter()
        .find(|mix| mix["id"] == id)
        .cloned()
        .unwrap_or(Value::Null)
}

pub(super) async fn mix(context: &CoreContext, id: &str) -> Result<Value, Refusal> {
    if let Some(mix) = known(context, |home| mix_in(home, id)).filter(|mix| !mix.is_null()) {
        return Ok(mix);
    }
    let home = rows::music_rows(context, MusicCall::Home).await?;
    Ok(mix_in(&home, id))
}
