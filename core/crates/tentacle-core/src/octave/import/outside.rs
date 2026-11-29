//! La part de l'EXTENSION DE MUSIQUE dans un import — `importRequests.ts` (`readByExtension`,
//! `confideImportTracks`, `fetchImportTracksProgress`), `importConfide.ts` (`confideAbsent`) et
//! `musicImportExtension.ts` (`importBatchesOf`, `MUSIC_IMPORT_BATCH`) : LIRE une source que le cœur ne lit pas
//! (`importRead`), puis CONFIER les absents d'un import fini (`importTracks`) et suivre son opération.
//!
//! Le cœur ne sait rien de l'extension : il lit SES routes dans son manifeste. Une extension qui déclare
//! `importBatches` reçoit des lots (500 titres, `importId`, `total`, `index` globaux) ; un lot que le RÉSEAU a fait
//! tomber est relancé deux fois, jamais un refus. Les lots partent l'un après l'autre (le cœur n'a pas d'exécution
//! concurrente : sous 500 absents, il n'y en a qu'un). Une extension d'avant : UN appel, 1 000 titres au plus.

use std::collections::{HashMap, HashSet};

use serde_json::{Value, json};

use crate::context::CoreContext;
use crate::host::HttpMethod;
use crate::octave::extension::MusicProvider;
use crate::octave::mode::paths::encode_uri_component;
use crate::octave::state::OctaveState;

/// `MUSIC_IMPORT_BATCH` : titres par lot, relances d'un lot tombé, plafond d'une extension sans lots.
pub const BATCH_SIZE: usize = 500;
const BATCH_RETRIES: u64 = 2;
const LEGACY_CAP: usize = 1_000;
/// `OUTSIDE_POLL_MS`, `OUTSIDE_WAIT_MS` : le suivi de l'opération, et l'échéance au-delà de laquelle le bilan part.
const POLL_MS: u64 = 700;
const WAIT_MS: i64 = 90_000;
/// Les refus de lecture que le client sait dire (`ImportReadRefusal`) ; un autre vaut « indisponible ».
const READ_REFUSALS: [&str; 6] = [
    "unsupported",
    "notFound",
    "private",
    "unavailable",
    "tooLarge",
    "budget",
];
/// Les refus d'une lecture « d'abord » qui laissent le cœur lire (`READ_FIRST_FALLBACK`).
pub const READ_FIRST_FALLBACK: [&str; 3] = ["unavailable", "budget", "unsupported"];

/// Ce que l'extension a fait des absents (`ImportOutsideOutcome`).
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// Aucune extension ne prend les absents.
    None,
    /// Refus ou échec de toute l'opération, et sa raison s'il y en a une.
    Refused(Option<String>),
    /// Les titres qu'elle n'a pas posés, et pourquoi.
    Done(HashMap<i64, String>),
}

/// `ConfideOutcome` : ce qu'elle a pris (et parmi eux, les fichiers du compte), ce qu'elle a dit du reste, et les
/// titres jamais confiés (au-delà du plafond d'une extension d'avant).
#[derive(Clone, Debug, PartialEq)]
pub struct Confided {
    pub added: i64,
    pub own: i64,
    pub outcome: Outcome,
    pub overflow: HashSet<i64>,
}

impl Confided {
    pub fn none() -> Self {
        Self {
            added: 0,
            own: 0,
            outcome: Outcome::None,
            overflow: HashSet::new(),
        }
    }
}

/// Une opération en cours pour un import (par l'identifiant du travail du cœur) : sondée par l'écran.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OutsideRun {
    pub total: i64,
    pub processed: i64,
    pub added: i64,
    pub done: Option<Confided>,
}

fn listed(provider: &MusicProvider, key: &str, source: &str) -> bool {
    provider
        .music
        .get(key)
        .and_then(Value::as_array)
        .is_some_and(|list| list.iter().any(|value| value.as_str() == Some(source)))
}

/// L'extension lit-elle cette source (`importRead` + `importSources`) ?
pub fn can_read(provider: &MusicProvider, source: &str) -> bool {
    provider.music.contains_key("importRead") && listed(provider, "importSources", source)
}

/// … EN ENTIER, avant le cœur (`importReadFirst`) ?
pub fn reads_first(provider: &MusicProvider, source: &str) -> bool {
    listed(provider, "importReadFirst", source)
}

/// Prend-elle les absents (`importTracks`) ?
pub fn can_confide(provider: &MusicProvider) -> bool {
    provider.music.contains_key("importTracks")
}

/// Les sources que l'extension lit (la boîte d'import les dit lisibles).
pub fn read_sources(provider: &MusicProvider) -> Vec<String> {
    if !provider.music.contains_key("importRead") {
        return Vec::new();
    }
    let sources = provider.music.get("importSources").and_then(Value::as_array);
    sources
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

/// `importBatchesOf` : les absents en lots, dans l'ordre de la source.
pub fn batches_of(tracks: &[Value], size: usize) -> Vec<Vec<Value>> {
    tracks.chunks(size.max(1)).map(<[Value]>::to_vec).collect()
}

/// Un appel à l'extension, la réponse en JSON — ou, refusée, son statut et son corps.
async fn send(
    context: &CoreContext,
    method: HttpMethod,
    path: &str,
    body: Option<&Value>,
) -> Result<Value, (Option<u16>, Value)> {
    let client = context.tentacle().map_err(|_| (None, Value::Null))?;
    let mut request = client.request(method, path, &[]);
    if let Some(body) = body {
        request = request.json(body);
    }
    let response = context.host.http.send(request).await.map_err(|_| (None, Value::Null))?;
    let json = response.json::<Value>().unwrap_or(Value::Null);
    if response.is_success() {
        Ok(json)
    } else {
        Err((Some(response.status), json))
    }
}

/// `readByExtension` : la playlist lue par l'extension (`ImportedPlaylist`), ou son refus (liste fermée).
pub async fn read(context: &CoreContext, provider: &MusicProvider, url: &str) -> Result<Value, &'static str> {
    let Some(path) = provider.route("importRead") else {
        return Err("unsupported");
    };
    match send(context, HttpMethod::Post, &path, Some(&json!({ "url": url }))).await {
        Ok(playlist) if playlist["tracks"].is_array() => Ok(playlist),
        Ok(_) => Err("unavailable"),
        Err((_, body)) => {
            let code = body["error"].as_str().unwrap_or_default();
            Err(READ_REFUSALS
                .into_iter()
                .find(|refusal| *refusal == code)
                .unwrap_or("unavailable"))
        }
    }
}

/// Un lot, relancé sur coupure du réseau (ou une réponse 5xx) ; `None` : refusé, ou perdu après les relances.
async fn send_batch(context: &CoreContext, path: &str, request: &Value) -> Option<String> {
    for attempt in 0..=BATCH_RETRIES {
        match send(context, HttpMethod::Post, path, Some(request)).await {
            Ok(accepted) => return accepted["operationId"].as_str().map(str::to_owned),
            Err((Some(status), _)) if status < 500 => return None,
            Err(_) if attempt < BATCH_RETRIES => context.timers.wait(400 * (attempt + 1)).await,
            Err(_) => return None,
        }
    }
    None
}

fn indices(tracks: &[Value]) -> impl Iterator<Item = i64> + '_ {
    tracks.iter().filter_map(|track| track["index"].as_i64())
}

/// Ce que dit une progression de l'opération (`skippedOf`) : `skipped` l'emporte sur `notFound`.
pub fn skipped_of(progress: &Value) -> HashMap<i64, String> {
    let mut out = HashMap::new();
    for index in progress["notFound"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_i64)
    {
        out.insert(index, "notFound".to_owned());
    }
    for skipped in progress["skipped"].as_array().into_iter().flatten() {
        if let (Some(index), Some(reason)) = (skipped["index"].as_i64(), skipped["reason"].as_str()) {
            out.insert(index, reason.to_owned());
        }
    }
    out
}

/// Note où en est l'opération de l'import `job_id` (l'écran la lit à son prochain sondage).
fn note(context: &CoreContext, job_id: &str, change: impl FnOnce(&mut OutsideRun)) {
    context.with_state(|octave: &mut OctaveState| change(octave.import_outside.entry(job_id.to_owned()).or_default()));
}

/// `confideAbsent` : confie les absents de l'import `job_id` (`ctx` : `playlistId`, `source`, `name`, `artworkUrl`),
/// suit l'opération jusqu'à sa fin ou l'échéance, et rend ce qu'elle a pris et ce qu'elle a dit du reste.
pub async fn confide(
    context: &CoreContext,
    provider: &MusicProvider,
    ctx: &Value,
    absent: &[Value],
    job_id: &str,
) -> Confided {
    let Some(path) = provider.route("importTracks") else {
        return Confided::none();
    };
    let (mut lost, mut overflow) = (HashSet::new(), HashSet::new());
    let mut operation: Option<String> = None;
    if provider.music.get("importBatches") == Some(&Value::Bool(true)) {
        for batch in batches_of(absent, BATCH_SIZE) {
            let request = json!({ "playlistId": ctx["playlistId"], "source": ctx["source"], "tracks": batch,
                "importId": job_id, "total": absent.len(), "name": ctx["name"], "artworkUrl": ctx["artworkUrl"] });
            match send_batch(context, &path, &request).await {
                Some(id) => operation = operation.or(Some(id)),
                None => lost.extend(indices(&batch)),
            }
        }
    } else {
        // Extension d'avant : la requête d'avant, telle quelle, bornée.
        let kept = absent.len().min(LEGACY_CAP);
        overflow.extend(indices(&absent[kept..]));
        let request = json!({ "playlistId": ctx["playlistId"], "source": ctx["source"], "tracks": &absent[..kept] });
        operation = send(context, HttpMethod::Post, &path, Some(&request))
            .await
            .ok()
            .and_then(|accepted| accepted["operationId"].as_str().map(str::to_owned));
    }
    let Some(operation) = operation else {
        return Confided {
            added: 0,
            own: 0,
            outcome: Outcome::Refused(None),
            overflow,
        };
    };
    let progress_path = format!("{path}/{}", encode_uri_component(&operation));
    let deadline = context.now_ms() + WAIT_MS;
    let mut last: Option<Value> = None;
    while context.now_ms() < deadline {
        if let Ok(progress) = send(context, HttpMethod::Get, &progress_path, None).await {
            let int = |key: &str| progress[key].as_i64().unwrap_or(0);
            let (total, processed, added) = (int("total"), int("processed"), int("added"));
            note(context, job_id, |run| {
                (run.total, run.processed, run.added) = (total, processed, added)
            });
            let running = progress["state"] == "running";
            last = Some(progress);
            if !running {
                break;
            }
        }
        context.timers.wait(POLL_MS).await;
    }
    let last = last.unwrap_or(Value::Null);
    let added = last["added"].as_i64().unwrap_or(0);
    if last["state"] == "failed" && added == 0 {
        let reason = last["reason"].as_str().map(str::to_owned);
        return Confided {
            added: 0,
            own: 0,
            outcome: Outcome::Refused(reason),
            overflow,
        };
    }
    let mut skipped = skipped_of(&last);
    skipped.extend(lost.into_iter().map(|index| (index, "unavailable".to_owned())));
    skipped.extend(overflow.iter().map(|index| (*index, "extensionLimit".to_owned())));
    Confided {
        added,
        own: last["own"].as_i64().unwrap_or(0),
        outcome: Outcome::Done(skipped),
        overflow,
    }
}
