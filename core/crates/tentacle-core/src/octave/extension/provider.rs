//! QUI rend la musique hors bibliothèque, pour cette session : l'extension
//! trouvée dans `/api/plugins/active`, lue une fois puis gardée — jusqu'à ce
//! que le serveur dise qu'elle a changé (`music:provider`).
//!
//! ⚠️ La liste des extensions actives appartient au domaine des extensions
//! (axe 5), encore vide : le jour où il la tient, cette lecture passe par lui.

use std::collections::HashMap;

use serde_json::Value;

use super::manifest::{MusicProvider, find_music_provider};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HttpMethod;
use crate::octave::state::OctaveState;
use crate::session::SessionMode;

/// Ce qu'Octave garde des extensions de musique.
#[derive(Default)]
pub struct ExtensionState {
    /// `None` : pas encore lu ; `Some(None)` : lu, aucune extension de musique.
    provider: Option<Option<MusicProvider>>,
    /// Le dernier signal d'anticipation, par (extension, intention, titre).
    pub recent_prefetch: HashMap<String, f64>,
}

impl ExtensionState {
    /// L'extension a changé (apparue, coupée, autres droits) : à relire.
    pub fn forget_provider(&mut self) {
        self.provider = None;
    }
}

/// L'extension de musique de cette session ; `None` : aucune (mode direct,
/// serveur sans musique, aucune extension qui réponde au contrat, ou la liste
/// n'a pas pu être lue — elle sera redemandée).
pub async fn music_extension(context: &CoreContext) -> Option<MusicProvider> {
    active_extension(context).await.ok().flatten()
}

/// La même, pour qui ne doit pas prendre une panne pour une absence : un refus dit que la liste n'a pas pu être lue. Au
/// lancement, elle attend que le serveur ait dit ce qu'il sait faire.
pub async fn read_extension(context: &CoreContext) -> Result<Option<MusicProvider>, Refusal> {
    crate::octave::net::capabilities_ready(context).await;
    active_extension(context).await
}

async fn active_extension(context: &CoreContext) -> Result<Option<MusicProvider>, Refusal> {
    if context.session.mode() != Some(SessionMode::Server) || !context.capabilities.server_has("music.library") {
        return Ok(None);
    }
    if let Some(known) = context.read_state(|octave: &OctaveState| octave.extension.provider.clone()) {
        return Ok(known);
    }
    let client = context.tentacle()?;
    let path = "/api/plugins/active";
    let response = client.send(client.request(HttpMethod::Get, path, &[]), path).await?;
    let found = find_music_provider(response.json::<Value>().as_ref());
    context.with_state(|octave: &mut OctaveState| octave.extension.provider = Some(found.clone()));
    Ok(found)
}
