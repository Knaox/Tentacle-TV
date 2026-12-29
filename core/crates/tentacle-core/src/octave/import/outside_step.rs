//! L'ÉTAPE DE L'EXTENSION dans un import : les titres que la bibliothèque n'a pas lui sont confiés, et l'écran suit son
//! avancée jusqu'au bilan.

use serde_json::{Value, json};

use super::door::{ImportTold, POLL_MS};
use super::flow::{ImportOutside, ImportView, report_of};
use super::outside::{self, Confided, OutsideRun};
use crate::context::CoreContext;
use crate::octave::extension::music_extension;
use crate::octave::state::OctaveState;

/// Un travail du cœur FINI, des absents, une extension qui les prend (`confideAbsent`) : on les lui confie (en fond),
/// puis l'écran suit son opération par ses sondages ; à la fin, le bilan dit ce qu'elle a pris. `None` : rien à
/// confier, le bilan du cœur vaut.
pub(super) async fn outside_step(
    context: &CoreContext,
    job_id: &str,
    body: &Value,
    view: &mut ImportView,
) -> Option<ImportTold> {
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
