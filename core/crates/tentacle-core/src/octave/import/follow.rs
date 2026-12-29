//! UN IMPORT SUIVI PAR LE MOTEUR (`octave.import` › `follow`) — `useMusicImport.ts` et la boucle de `importFlow.ts` : lancé, il
//! va au bout tout seul, et chaque étape se dit par `octave.importChanged`. La feuille peut se fermer, l'écran changer :
//! rouverte, elle reprend où il en est (`state`). Un seul à la fois ; un nouveau remplace l'ancien.

use super::door::{ImportAsk, ImportTold, POLL_MS, failed, import, start};
use super::entry::ImportUserInput;
use super::flow::ImportView;
use super::outside;
use crate::context::CoreContext;
use crate::door::Event;
use crate::octave::door::OctaveEvent;
use crate::octave::extension::music_extension;

/// Des lectures manquées de suite : le serveur ne répond plus (`POLL_RETRIES`).
const MISSES: u32 = 5;

#[derive(Default)]
struct ImportRun {
    turn: u64,
    view: Option<ImportView>,
}

/// Où en est l'import ; `None` : aucun, ou son bilan a été fermé.
pub async fn state(context: &CoreContext) -> ImportTold {
    ImportTold {
        view: now(context),
        takes_absent: takes_absent(context).await,
        ..ImportTold::default()
    }
}

fn now(context: &CoreContext) -> Option<ImportView> {
    context.read_state(|run: &ImportRun| run.view.clone())
}

async fn takes_absent(context: &CoreContext) -> bool {
    music_extension(context)
        .await
        .as_ref()
        .is_some_and(outside::can_confide)
}

fn tell(context: &CoreContext, turn: u64, view: Option<ImportView>) -> bool {
    let mine = context.with_state(|run: &mut ImportRun| {
        let mine = run.turn == turn;
        if mine {
            run.view.clone_from(&view);
        }
        mine
    });
    if mine {
        context.events.emit(&Event::Octave(OctaveEvent::ImportChanged {
            view: view.map(Box::new),
        }));
    }
    mine
}

fn next_turn(context: &CoreContext) -> u64 {
    context.with_state(|run: &mut ImportRun| {
        run.turn += 1;
        run.turn
    })
}

/// Le bilan est lu, ou l'import abandonné : la feuille repart de rien.
pub fn forget(context: &CoreContext) -> ImportTold {
    let turn = next_turn(context);
    tell(context, turn, None);
    ImportTold::default()
}

/// L'avancée (`importFraction`) : le rapprochement s'arrête plus tôt quand l'extension doit prendre la suite.
fn fraction(view: &ImportView, outside: bool) -> f64 {
    let end = if outside { 0.7 } else { 0.9 };
    let share = |done: i64, total: i64| if total > 0 { done as f64 / total as f64 } else { 0.0 };
    match view.phase.as_str() {
        "reading" => 0.06,
        "matching" => 0.1 + share(view.matched, view.total) * (end - 0.1),
        "creating" => end + 0.05,
        "outside" => 0.8 + view.outside.as_ref().map_or(0.0, |out| share(out.processed, out.total)) * 0.2,
        _ => 1.0,
    }
}

async fn run(context: &CoreContext, turn: u64, input: ImportUserInput, name: Option<String>) {
    let outside = takes_absent(context).await;
    let shown = |view: ImportView| ImportView {
        fraction: fraction(&view, outside),
        ..view
    };
    let mut told = start(context, &input, name.as_deref()).await;
    let Some(job_id) = told.job_id.clone() else {
        tell(context, turn, told.view.map(shown));
        return;
    };
    let mut misses = 0;
    loop {
        match told.view.take() {
            Some(view) => {
                misses = 0;
                if !tell(context, turn, Some(shown(view))) {
                    return;
                }
            }
            None => misses += 1,
        }
        if misses > MISSES {
            tell(context, turn, failed("network").view);
            return;
        }
        if told.poll_ms.is_none() {
            return;
        }
        context.timers.wait(u64::from(POLL_MS)).await;
        let job_id = job_id.clone();
        told = import(context, ImportAsk::Job { job_id }).await;
    }
}

/// Lance l'import et rend la main : la suite se dit par évènement.
pub fn follow(context: &CoreContext, input: ImportUserInput, name: Option<String>) -> ImportTold {
    let turn = next_turn(context);
    let reading = ImportView {
        phase: "reading".to_owned(),
        fraction: 0.06,
        ..ImportView::default()
    };
    tell(context, turn, Some(reading));
    let task = context.clone();
    context.tasks.spawn(async move { run(&task, turn, input, name).await });
    ImportTold {
        view: now(context),
        ..ImportTold::default()
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use serde_json::{Value, json};

    use super::*;
    use crate::host::HttpMethod;
    use crate::host::testing::{TestHost, json_response, path_and_query};
    use crate::octave::rows::tests::declares;

    /// Un serveur dont le travail avance à chaque lecture ; `dies` : il ne répond plus.
    fn importing(dies: bool) -> (TestHost, Rc<RefCell<Vec<String>>>) {
        let host = TestHost::with_server_session();
        declares(&host, &["music.library", "music.playlistImport"]);
        host.http.json(HttpMethod::Get, "/api/plugins/active", 200, "[]");
        let step = Cell::new(0);
        host.http.handle(move |request| {
            let path = path_and_query(&request.url);
            if path == "/api/music/import" {
                return Some(Ok(json_response(200, r#"{ "jobId": "j" }"#)));
            }
            if path != "/api/music/import/j" {
                return None;
            }
            if dies {
                return Some(Ok(json_response(503, "{}")));
            }
            step.set(step.get() + 1);
            let job = |stage: &str, result: Value| {
                json!({ "jobId": "j", "stage": stage, "name": "Été", "total": 10, "matched": 4, "found": 3, "result": result })
            };
            let told = match step.get() {
                1 => job("matching", Value::Null),
                2 => job("creating", Value::Null),
                _ => job(
                    "done",
                    json!({ "playlistId": "p", "name": "Été", "source": "text", "total": 10, "added": 10, "absent": [] }),
                ),
            };
            Some(Ok(json_response(200, &told.to_string())))
        });
        let phases = Rc::new(RefCell::new(Vec::new()));
        let told = phases.clone();
        host.core().subscribe_typed(move |event| {
            if let Event::Octave(OctaveEvent::ImportChanged { view }) = event {
                let phase = view.as_ref().map_or("rien", |view| view.phase.as_str());
                told.borrow_mut().push(phase.to_owned());
            }
        });
        (host, phases)
    }

    fn ask(host: &TestHost, mut intent: Value) -> Value {
        intent["domain"] = json!("octave");
        intent["type"] = json!("import");
        host.ask(intent)["data"].clone()
    }

    #[test]
    fn an_import_goes_to_its_end_alone_and_its_report_waits_to_be_read() {
        let (host, phases) = importing(false);
        ask(
            &host,
            json!({ "op": "follow", "input": { "kind": "text", "text": "A - B" } }),
        );
        host.advance(5_000);
        assert_eq!(*phases.borrow(), ["reading", "reading", "matching", "creating", "done"]);
        // La feuille se rouvre : le bilan est là, jusqu'à ce qu'il soit lu.
        let state = ask(&host, json!({ "op": "state" }));
        assert_eq!(state["view"]["report"]["playlistId"], "p");
        ask(&host, json!({ "op": "forget" }));
        assert_eq!(ask(&host, json!({ "op": "state" }))["view"], Value::Null);
    }

    #[test]
    fn a_server_that_no_longer_answers_ends_it() {
        let (host, phases) = importing(true);
        ask(
            &host,
            json!({ "op": "follow", "input": { "kind": "text", "text": "A - B" } }),
        );
        host.advance(20_000);
        assert_eq!(phases.borrow().last().map(String::as_str), Some("failed"));
        assert_eq!(ask(&host, json!({ "op": "state" }))["view"]["failure"], "network");
    }

    #[test]
    fn another_import_takes_the_place_of_the_first() {
        let (host, phases) = importing(false);
        let start = json!({ "op": "follow", "input": { "kind": "text", "text": "A - B" } });
        ask(&host, start.clone());
        ask(&host, json!({ "op": "forget" }));
        host.advance(5_000);
        assert_eq!(
            phases.borrow().last().map(String::as_str),
            Some("rien"),
            "abandonné : plus un mot"
        );
    }

    #[test]
    fn the_bar_never_goes_back_when_the_extension_takes_over() {
        let at = |phase: &str, matched: i64| {
            let view = ImportView {
                phase: phase.to_owned(),
                total: 10,
                matched,
                ..ImportView::default()
            };
            fraction(&view, true)
        };
        let steps = [
            at("reading", 0),
            at("matching", 0),
            at("matching", 10),
            at("creating", 10),
            at("outside", 10),
            at("done", 10),
        ];
        assert!(steps.windows(2).all(|pair| pair[0] < pair[1]), "{steps:?}");
    }
}
