//! LA LISTE DES EXTENSIONS DU COMPTE (`/api/plugins/active`), lue au nom de
//! la session et gardée cinq minutes : une extension qu'on allume se voit à la
//! visite suivante. Tout ce qui lit un contrat (`titles`, `search`) part d'ici ;
//! le registre des pages (`pages::registry`) y range ce qu'il relit : une seule liste.
//!
//! - en direct (aucun serveur Tentacle) : aucune extension ;
//! - liste illisible : aucune (fermé à l'échec), et rien n'est gardé. `read` dit le refus à qui ne
//!   doit pas confondre « aucune » et « pas de réponse ».

use serde_json::Value;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::SessionMode;

/// Ce que vaut une liste lue (millisecondes).
const KEEP_MS: i64 = 5 * 60 * 1000;

const PATH: &str = "/api/plugins/active";

#[derive(Default)]
struct ActiveState {
    /// (session, lue à, la liste).
    known: Option<(String, i64, Vec<Value>)>,
}

/// La clé de la session : son serveur et son compte — une autre session ne lit jamais la liste d'avant.
fn session_key(context: &CoreContext) -> Option<String> {
    let session = context.session.current()?;
    if session.mode != SessionMode::Server {
        return None;
    }
    let view = session.view();
    Some(format!("{}|{}", view.server_url, view.user_id))
}

/// Les extensions actives de CETTE session ; vide sans serveur, sans session ou sans réponse lisible.
pub async fn active_plugins(context: &CoreContext) -> Vec<Value> {
    read(context).await.unwrap_or_default()
}

/// Les mêmes, le refus dit ; sans serveur ou sans session : aucune.
pub async fn read(context: &CoreContext) -> Result<Vec<Value>, Refusal> {
    let Some(key) = session_key(context) else {
        return Ok(Vec::new());
    };
    let now = context.now_ms();
    let kept = context.read_state(|state: &ActiveState| state.known.clone());
    if let Some((known, at, plugins)) = kept
        && known == key
        && now - at < KEEP_MS
    {
        return Ok(plugins);
    }
    reread(context).await
}

/// Relit la liste chez le serveur, et la garde.
pub async fn reread(context: &CoreContext) -> Result<Vec<Value>, Refusal> {
    let Some(key) = session_key(context) else {
        return Ok(Vec::new());
    };
    let Value::Array(plugins) = context.tentacle()?.get::<Value>(PATH).await? else {
        return Err(Refusal("server_unreadable"));
    };
    // Une réponse arrivée après un changement de compte n'est à personne.
    if session_key(context).as_deref() == Some(key.as_str()) {
        let kept = (key, context.now_ms(), plugins.clone());
        context.with_state(|state: &mut ActiveState| state.known = Some(kept));
    }
    Ok(plugins)
}

/// Oublie la liste gardée : la prochaine question la relit (une extension vient de changer).
pub fn forget(context: &CoreContext) {
    context.with_state(|state: &mut ActiveState| state.known = None);
}
