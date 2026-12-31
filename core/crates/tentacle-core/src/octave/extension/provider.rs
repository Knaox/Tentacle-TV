//! QUI rend la musique hors bibliothèque, pour cette session : l'extension
//! trouvée dans la liste que tient le domaine des extensions
//! (`extensions/remote/active.rs`), puis gardée — jusqu'à ce que le serveur
//! dise qu'elle a changé, ou les droits du compte (`music:provider`,
//! `rights:changed`) : la liste se relit alors (`forget`).

use std::collections::HashMap;

use serde_json::Value;

use super::manifest::{MusicProvider, find_music_provider};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::extensions::remote::active;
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
    /// Un autre compte : la sienne est à lire.
    pub fn forget_provider(&mut self) {
        self.provider = None;
    }
}

/// L'extension a changé (apparue, coupée, autres droits) : à relire, et avec elle la liste d'où elle vient.
pub fn forget(context: &CoreContext) {
    active::forget(context);
    crate::octave::gestures::acquire::forget(context);
    context.with_state(|octave: &mut OctaveState| octave.extension.forget_provider());
}

/// L'extension de musique de cette session ; `None` : aucune (mode direct,
/// serveur sans musique, aucune extension qui réponde au contrat, ou la liste
/// n'a pas pu être lue — elle sera redemandée).
pub async fn music_extension(context: &CoreContext) -> Option<MusicProvider> {
    active_extension(context).await.ok().flatten()
}

/// La même, pour qui ne doit pas prendre une panne pour une absence : un refus dit que la liste n'a pas pu être lue, ou que
/// le serveur n'a pas dit ce qu'il sait faire (un démarrage sans réseau). Au lancement, elle attend qu'il l'ait dit.
pub async fn read_extension(context: &CoreContext) -> Result<Option<MusicProvider>, Refusal> {
    crate::octave::net::capabilities_ready(context).await;
    if context.session.mode() == Some(SessionMode::Server) && !context.capabilities.known() {
        return Err(Refusal("unreachable"));
    }
    active_extension(context).await
}

async fn active_extension(context: &CoreContext) -> Result<Option<MusicProvider>, Refusal> {
    if context.session.mode() != Some(SessionMode::Server) || !context.capabilities.server_has("music.library") {
        return Ok(None);
    }
    if let Some(known) = context.read_state(|octave: &OctaveState| octave.extension.provider.clone()) {
        return Ok(known);
    }
    let plugins = active::read(context).await?;
    let found = find_music_provider(Some(&Value::Array(plugins)));
    context.with_state(|octave: &mut OctaveState| octave.extension.provider = Some(found.clone()));
    Ok(found)
}
