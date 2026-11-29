//! Le RELAIS d'un lien que le cœur ne lit plus — `importFlow.ts` › `runImport` : « Le cœur ne lit plus cette page
//! (forme changée, refus) : l'extension qui la lit prend le relais. » Un import parti par le lien (Spotify, Apple
//! Music, Deezer) dont le travail échoue en `unavailable`, face à une extension de musique qui lit cette source
//! (`importRead` + `importSources`) : elle lit la playlist, et un SECOND travail du cœur part avec la playlist lue
//! (`readThenImport`). Un refus de sa lecture est l'échec dit.
//!
//! L'écran ne sait rien du relais : il garde l'identifiant du premier travail, que le moteur suit jusqu'au second.

use serde_json::{Value, json};

use super::door::ImportTold;
use super::links::recognize_import_url;
use super::outside;
use crate::context::CoreContext;
use crate::octave::extension::{MusicProvider, music_extension};
use crate::octave::state::OctaveState;

/// Ce que le moteur retient d'un import parti par le lien.
#[derive(Clone, Debug, PartialEq)]
pub enum ImportRelay {
    /// Le cœur lit le lien ; s'il n'y arrive plus, l'extension le relira (avec le nom choisi).
    Watching { url: String, name: Option<String> },
    /// Relayé : le travail du cœur qui a pris la suite.
    Relayed(String),
}

/// Au départ d'un import par le lien `request["url"]` : retenu si l'extension de la séance lit sa source.
pub fn watch(context: &CoreContext, provider: Option<&MusicProvider>, job_id: &str, request: &Value) {
    let Some(url) = request["url"].as_str() else {
        return;
    };
    let Some(found) = recognize_import_url(url) else {
        return;
    };
    if !provider.is_some_and(|provider| outside::can_read(provider, &found.source)) {
        return;
    }
    let relay = ImportRelay::Watching {
        url: found.url,
        name: request["name"].as_str().map(str::to_owned),
    };
    context.with_state(|octave: &mut OctaveState| octave.import_relays.insert(job_id.to_owned(), relay));
}

/// Le travail du cœur à suivre pour l'import `job_id` (le second, s'il a été relayé).
pub fn current(context: &CoreContext, job_id: &str) -> String {
    context.read_state(|octave: &OctaveState| match octave.import_relays.get(job_id) {
        Some(ImportRelay::Relayed(next)) => next.clone(),
        _ => job_id.to_owned(),
    })
}

/// Le travail `job_id` a échoué en `failure` : relayé s'il était surveillé et que le cœur ne lit plus la page.
/// `None` : rien à relayer, l'échec du cœur vaut.
pub async fn relay(context: &CoreContext, job_id: &str, failure: Option<&str>) -> Option<ImportTold> {
    let watched = context.with_state(|octave: &mut OctaveState| match octave.import_relays.get(job_id) {
        Some(ImportRelay::Watching { .. }) => octave.import_relays.remove(job_id),
        _ => None,
    });
    let Some(ImportRelay::Watching { url, name }) = watched else {
        return None;
    };
    if failure != Some("unavailable") {
        return None;
    }
    let provider = music_extension(context).await?;
    let playlist = match outside::read(context, &provider, &url).await {
        Ok(playlist) => playlist,
        Err(refusal) => return Some(super::door::failed(refusal)),
    };
    let mut request = json!({ "playlist": playlist, "keepEmpty": outside::can_confide(&provider) });
    if let Some(name) = name {
        request["name"] = Value::from(name);
    }
    let told = super::door::post(context, &request).await;
    if let Some(next) = &told.job_id {
        let relay = ImportRelay::Relayed(next.clone());
        context.with_state(|octave: &mut OctaveState| octave.import_relays.insert(job_id.to_owned(), relay));
    }
    Some(told)
}
