//! La PORTE de l'import : ce qui est collé (`pasted`), le départ (`start` : `POST /api/music/import`) et le
//! suivi (`job` : `GET /api/music/import/:jobId`, sondé par l'écran toutes les 400 ms, `CORE_POLL_MS`).
//! Serveur Tentacle seulement (capacité `music.playlistImport`) ; en direct, `unsupported`.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::entry::{ImportUserInput, PastedImport, classify_pasted, core_reads_import};
use super::flow::{ImportOutside, ImportView, report_of, start_refusal, view_of};
use super::links::recognize_import_url;
use super::outside::{self, Confided, OutsideRun, READ_FIRST_FALLBACK};
use super::relay;
use crate::context::CoreContext;
use crate::host::HttpMethod;
use crate::octave::extension::{MusicProvider, music_extension};
use crate::octave::mode::paths::encode_uri_component;
use crate::octave::state::OctaveState;
use crate::session::TentacleError;

/// Le sondage d'un import en cours, en ms (`CORE_POLL_MS`).
pub const POLL_MS: u32 = 400;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveImportAsk")]
pub enum ImportAsk {
    /// Ce qui est collé dans la boîte.
    Pasted {
        raw: String,
        #[serde(default)]
        extension_sources: Vec<String>,
    },
    /// Lancer l'import ; `name` : le nom choisi (sinon celui de la source).
    Start {
        input: ImportUserInput,
        #[serde(default)]
        name: Option<String>,
    },
    /// Où en est cet import.
    Job { job_id: String },
    /// Le lancer et le laisser au moteur : chaque étape se dit par `octave.importChanged` (`follow.rs`).
    Follow {
        input: ImportUserInput,
        #[serde(default)]
        name: Option<String>,
    },
    /// Où en est l'import confié au moteur ; `view` nulle : aucun.
    State,
    /// Son bilan est lu : la feuille repart de rien.
    Forget,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveImportTold")]
pub struct ImportTold {
    pub pasted: Option<PastedImport>,
    /// Le travail lancé, à suivre par `job`.
    pub job_id: Option<String>,
    /// Le départ refusé, ou l'état d'un travail.
    pub view: Option<ImportView>,
    /// L'écran resonde dans `poll_ms` (rien : fini).
    pub poll_ms: Option<u32>,
    /// `state` : l'extension du compte prendra les titres que la bibliothèque n'a pas.
    #[serde(default)]
    pub takes_absent: bool,
}

/// Le serveur lit-il les liens de partage d'un autre Tentacle (`music.playlistShare`) ?
fn tentacle_share(context: &CoreContext) -> bool {
    context.capabilities.server_has("music.playlistShare")
}

pub(super) fn failed(failure: &str) -> ImportTold {
    ImportTold {
        view: Some(ImportView {
            phase: "failed".to_owned(),
            failure: Some(failure.to_owned()),
            fraction: 1.0,
            ..ImportView::default()
        }),
        ..ImportTold::default()
    }
}

/// Le code d'un refus du serveur au départ (`importRoutes.ts` : 429 `busy`, 400 `unsupported_url`, 404 `not_found`
/// d'un compte sans musique, 403 `forbidden` d'un serveur d'avant le 11/12 en « voir en tant que »). Un refus n'est
/// jamais « le serveur ne répond pas » : celui-là est pour l'absence de réponse.
fn start_code(error: TentacleError) -> Option<&'static str> {
    match error.status() {
        Some(429) => Some("busy"),
        Some(400) => Some("unsupported_url"),
        Some(403) => Some("forbidden"),
        Some(404) => Some("not_found"),
        _ => None,
    }
}

/// Ce que le cœur reçoit pour un lien : le lien (il le lit), ou la playlist que l'extension en a lue (`readFirst`,
/// `readThenImport`) — sinon le refus à dire.
async fn url_request(
    context: &CoreContext,
    provider: Option<&MusicProvider>,
    url: &str,
) -> Result<Value, &'static str> {
    let found = recognize_import_url(url).ok_or("unsupported")?;
    let share = tentacle_share(context);
    // Un lien Tentacle face à un serveur qui ne les lit pas : aucune extension ne le lirait mieux.
    if found.source == "tentacle" && !share {
        return Err("unsupported");
    }
    let reader = provider.filter(|provider| outside::can_read(provider, &found.source));
    if let Some(reader) = reader.filter(|reader| outside::reads_first(reader, &found.source)) {
        match outside::read(context, reader, &found.url).await {
            Ok(playlist) => return Ok(json!({ "playlist": playlist })),
            // Ses refus « je ne peux pas » rendent la main au cœur.
            Err(refusal) if READ_FIRST_FALLBACK.contains(&refusal) => {}
            Err(refusal) => return Err(refusal),
        }
    }
    if core_reads_import(&found.source, share) {
        return Ok(json!({ "url": url }));
    }
    let reader = reader.ok_or("needsExtension")?;
    let playlist = outside::read(context, reader, &found.url).await?;
    Ok(json!({ "playlist": playlist }))
}

pub(super) async fn start(context: &CoreContext, input: &ImportUserInput, name: Option<&str>) -> ImportTold {
    if context.tentacle().is_err() {
        return failed("unsupported");
    }
    let provider = music_extension(context).await;
    let mut request = match input {
        ImportUserInput::Url { url } => match url_request(context, provider.as_ref(), url).await {
            Ok(request) => request,
            Err(refusal) => return failed(refusal),
        },
        ImportUserInput::Text { text } => json!({ "text": text }),
    };
    if let Some(name) = name.map(str::trim).filter(|name| !name.is_empty()) {
        request["name"] = Value::from(name);
    }
    // Une extension qui prend les absents : la playlist est créée même sans titre de la bibliothèque.
    request["keepEmpty"] = Value::from(provider.as_ref().is_some_and(outside::can_confide));
    let told = post(context, &request).await;
    if let Some(job) = &told.job_id {
        relay::watch(context, provider.as_ref(), job, &request);
    }
    told
}

/// `POST /api/music/import` : le travail lancé, à sonder — sinon le refus du départ.
pub(super) async fn post(context: &CoreContext, request: &Value) -> ImportTold {
    let Ok(client) = context.tentacle() else {
        return failed("unsupported");
    };
    let path = "/api/music/import";
    let call = client.request(HttpMethod::Post, path, &[]).json(request);
    match client.send(call, path).await {
        Ok(response) => match response
            .json::<Value>()
            .as_ref()
            .and_then(|body| body.get("jobId"))
            .and_then(Value::as_str)
        {
            Some(job_id) => ImportTold {
                job_id: Some(job_id.to_owned()),
                view: Some(view_of(&json!({ "stage": "reading" }))),
                poll_ms: Some(POLL_MS),
                ..ImportTold::default()
            },
            None => failed("network"),
        },
        Err(error) => failed(start_refusal(start_code(error))),
    }
}

async fn job(context: &CoreContext, asked: &str) -> ImportTold {
    // Un import relayé se suit par son second travail (l'écran garde le premier identifiant).
    let job_id = &relay::current(context, asked);
    let Ok(client) = context.tentacle() else {
        return failed("network");
    };
    let path = format!("/api/music/import/{}", encode_uri_component(job_id));
    let call = client.request(HttpMethod::Get, &path, &[]);
    // Une lecture manquée n'arrête pas l'import : l'écran resonde (il compte ses ratés, `POLL_RETRIES`).
    let Ok(response) = client.send(call, &path).await else {
        return ImportTold {
            poll_ms: Some(POLL_MS),
            ..ImportTold::default()
        };
    };
    let Some(body) = response.json::<Value>() else {
        return failed("network");
    };
    let mut view = view_of(&body);
    if view.phase == "failed"
        && let Some(told) = relay::relay(context, asked, view.failure.as_deref()).await
    {
        return told;
    }
    if view.phase == "done"
        && let Some(told) = outside_step(context, job_id, &body, &mut view).await
    {
        return told;
    }
    let finished = view.phase == "done" || view.phase == "failed";
    ImportTold {
        job_id: Some(job_id.to_owned()),
        poll_ms: (!finished).then_some(POLL_MS),
        view: Some(view),
        ..ImportTold::default()
    }
}

/// Un travail du cœur FINI, des absents, une extension qui les prend (`confideAbsent`) : on les lui confie (en fond),
/// puis l'écran suit son opération par ses sondages ; à la fin, le bilan dit ce qu'elle a pris. `None` : rien à
/// confier, le bilan du cœur vaut.
async fn outside_step(context: &CoreContext, job_id: &str, body: &Value, view: &mut ImportView) -> Option<ImportTold> {
    let result = body.get("result")?;
    let absent = result["absent"].as_array().filter(|absent| !absent.is_empty())?.clone();
    let provider = music_extension(context).await.filter(outside::can_confide)?;
    let run = context.read_state(|octave: &OctaveState| octave.import_outside.get(job_id).cloned());
    match run {
        Some(OutsideRun {
            done: Some(confided), ..
        }) => {
            context.with_state(|octave: &mut OctaveState| octave.import_outside.remove(job_id));
            view.report = report_of(result, Some(&confided));
            None
        }
        Some(run) => Some(outside_told(job_id, view, &run)),
        None => {
            let run = OutsideRun {
                total: absent.len() as i64,
                ..OutsideRun::default()
            };
            context.with_state(|octave: &mut OctaveState| octave.import_outside.insert(job_id.to_owned(), run.clone()));
            // La source dite à l'extension (`extensionImportSource`) : un lien Tentacle se dit « texte ».
            let source = match result["source"].as_str() {
                Some("tentacle") => json!("text"),
                _ => result["source"].clone(),
            };
            let ctx = json!({ "playlistId": result["playlistId"], "source": source, "name": result["name"],
                "artworkUrl": result.get("artworkUrl").cloned().unwrap_or(Value::Null) });
            let (background, job) = (context.clone(), job_id.to_owned());
            context.tasks.spawn(async move {
                let confided: Confided = outside::confide(&background, &provider, &ctx, &absent, &job).await;
                background.with_state(|octave: &mut OctaveState| {
                    octave.import_outside.entry(job.clone()).or_default().done = Some(confided);
                });
            });
            Some(outside_told(job_id, view, &run))
        }
    }
}

/// L'import en est à l'extension (`phase: "outside"`) : où elle en est ; l'écran resonde.
fn outside_told(job_id: &str, view: &ImportView, run: &OutsideRun) -> ImportTold {
    let share = if run.total > 0 {
        run.processed as f64 / run.total as f64
    } else {
        0.0
    };
    ImportTold {
        job_id: Some(job_id.to_owned()),
        poll_ms: Some(POLL_MS),
        view: Some(ImportView {
            phase: "outside".to_owned(),
            report: None,
            fraction: 0.8 + share.min(1.0) * 0.2,
            outside: Some(ImportOutside {
                total: run.total,
                processed: run.processed,
                added: run.added,
            }),
            ..view.clone()
        }),
        ..ImportTold::default()
    }
}

pub async fn import(context: &CoreContext, ask: ImportAsk) -> ImportTold {
    match ask {
        ImportAsk::Pasted { raw, extension_sources } => {
            // Ce que l'extension du compte lit en plus du cœur (YouTube…) : son contrat le dit, l'écran n'en sait rien.
            let sources = if extension_sources.is_empty() {
                music_extension(context)
                    .await
                    .map(|provider| outside::read_sources(&provider))
                    .unwrap_or_default()
            } else {
                extension_sources
            };
            ImportTold {
                pasted: Some(classify_pasted(&raw, &sources, tentacle_share(context))),
                ..ImportTold::default()
            }
        }
        ImportAsk::Start { input, name } => start(context, &input, name.as_deref()).await,
        ImportAsk::Follow { input, name } => super::follow::follow(context, input, name),
        ImportAsk::State => super::follow::state(context).await,
        ImportAsk::Forget => super::follow::forget(context),
        ImportAsk::Job { job_id } => {
            let told = job(context, &job_id).await;
            // Fini : la playlist est là, ses absents attendent.
            if told.poll_ms.is_none() {
                crate::freshness::music::import_ended(context);
            }
            told
        }
    }
}
