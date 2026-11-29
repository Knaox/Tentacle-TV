//! LA LISTE DES EXTENSIONS DU COMPTE (`/api/plugins/active`), lue au nom de
//! la session et gardée cinq minutes : une extension qu'on allume se voit à la
//! visite suivante. Tout ce qui lit un contrat (`titles`, `search`) part d'ici.
//!
//! - en direct (aucun serveur Tentacle) : aucune extension ;
//! - liste illisible : aucune (fermé à l'échec), et rien n'est gardé.

use serde_json::Value;

use crate::context::CoreContext;
use crate::host::HttpMethod;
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
    let Some(key) = session_key(context) else {
        return Vec::new();
    };
    let now = context.now_ms();
    let kept = context.read_state(|state: &ActiveState| state.known.clone());
    if let Some((known, at, plugins)) = kept
        && known == key
        && now - at < KEEP_MS
    {
        return plugins;
    }
    let Ok(client) = context.tentacle() else {
        return Vec::new();
    };
    let Ok(response) = client.send(client.request(HttpMethod::Get, PATH, &[]), PATH).await else {
        return Vec::new();
    };
    let Some(Value::Array(plugins)) = response.json::<Value>() else {
        return Vec::new();
    };
    context.with_state(|state: &mut ActiveState| state.known = Some((key, now, plugins.clone())));
    plugins
}

/// Oublie la liste gardée : la prochaine question la relit (une extension vient de changer).
pub fn forget(context: &CoreContext) {
    context.with_state(|state: &mut ActiveState| state.known = None);
}
