//! Le BANC DE TRACE du lecteur : il rejoue, pas à pas, ce que le banc
//! TypeScript a fait subir à `OctavePlayer`
//! (`packages/shared/src/octave/octavePlayerTraceKit.parity.test.ts`) et note
//! ce qui en sort dans les mêmes mots — les ordres au moteur, les rapports
//! d'écoute, les sources demandées, ce qui est dit aux extensions et à
//! l'interface, et l'état quand il change.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Map, Value, json};

use super::probe::Probe;
use super::sources::Resolved;
use super::trace_lines::{engine_line, flag, num, print, source_of, text};
use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response};
use crate::octave::parity_kit::{expand_in, fnv1a, queue_digest};
use crate::octave::state::OctaveState;

pub(super) struct TraceRig {
    host: TestHost,
    probe: Rc<Probe>,
    events: Rc<RefCell<Vec<Value>>>,
    /// Les requêtes déjà lues (les rapports d'écoute se lisent sur le réseau).
    seen_requests: usize,
    last: Map<String, Value>,
}

impl TraceRig {
    /// Un serveur Tentacle qui déclare la musique ; les sources passent par la sonde.
    pub fn new(uid_seq: u64, draws: Vec<f64>, engine: Option<&Value>) -> Self {
        let host = TestHost::with_server_session();
        let config = json!({ "version": "1.50.0" }).to_string();
        host.http.json(HttpMethod::Get, "/api/config", 200, &config);
        host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
        host.http.handle(|request| {
            request
                .url
                .contains("/api/music/playback")
                .then(|| Ok(json_response(200, "{}")))
        });
        let events: Rc<RefCell<Vec<Value>>> = Rc::default();
        let sink = events.clone();
        host.core()
            .subscribe(move |event| sink.borrow_mut().push(serde_json::from_str(event).unwrap()));
        let probe = Rc::new(Probe::default());
        let installed = probe.clone();
        host.context().with_state(|octave: &mut OctaveState| {
            // CEF ne retient pas l'aléatoire par playlist (D-49 s'en écarte, par décision) : sa trace se
            // rejoue sans cette mémoire.
            octave.shuffle_memory_off = true;
            octave.uids.queue = uid_seq;
            octave.scripted_draws = Some((draws, 0));
            octave.player.sources.probe = Some(installed);
        });
        let seen_requests = host.http.requests().len();
        let rig = Self {
            host,
            probe,
            events,
            seen_requests,
            last: Map::new(),
        };
        // Le lecteur TypeScript naissait avec le volume du moteur ; ici, l'hôte le dit en s'attachant.
        if let Some(engine) = engine {
            let state = json!({ "status": "idle", "trackKey": null, "positionMs": 0, "volume": engine["volume"], "muted": engine["muted"] });
            rig.ask(json!({ "event": { "type": "state", "state": state } }), "playerEngine");
            rig.events.borrow_mut().clear();
        }
        rig
    }

    fn ask(&self, mut intent: Value, kind: &str) {
        intent["domain"] = json!("octave");
        intent["type"] = json!(kind);
        let reply = self.host.ask(intent.clone());
        assert_eq!(reply["status"], "ok", "intention refusée : {intent} → {reply}");
    }

    /// Joue un pas, laisse tout ce qui attendait finir, et rend ce qui en sort.
    pub fn step(&mut self, step: &Value) -> Value {
        let now_ms = self.host.now_ms() as f64;
        if let Some(ms) = step["advance"].as_u64() {
            self.host.advance(ms);
            return self.observe();
        }
        if let Some(event) = step.get("engine") {
            self.ask(json!({ "event": event }), "playerEngine");
        } else if let Some(key) = step["resolve"].as_str() {
            let with = &step["with"];
            let resolved = match with {
                Value::Object(fields) if fields.contains_key("source") => {
                    Resolved::Source(source_of(key, &with["source"], now_ms))
                }
                Value::Object(fields) if fields.contains_key("retryAfterMs") => {
                    Resolved::Retry(with["retryAfterMs"].as_f64().unwrap_or(0.0))
                }
                Value::Object(_) => Resolved::Refused(with["refused"].as_str().unwrap_or("").to_owned()),
                // « none » : pas de source ; « error » : la demande a échoué — le lecteur n'y voit pas de différence.
                _ => Resolved::None,
            };
            self.probe.answer(key, resolved);
        } else if let Some(resolved) = step.get("resolved") {
            // Un titre hors bibliothèque a son élément Jellyfin : l'évènement du canal des comptes.
            let mut event = resolved.clone();
            expand_in(&mut event);
            event["type"] = json!("music:resolved");
            self.ask(json!({ "event": event }), "musicEvent");
        } else if let Some(saved) = step.get("restore") {
            let revive = step["reviveSeq"].as_u64().unwrap_or(0);
            self.host
                .context()
                .with_state(|octave: &mut OctaveState| octave.uids.revive = revive);
            let mut saved = saved.clone();
            expand_in(&mut saved);
            self.ask(json!({ "saved": saved }), "liveRestore");
        } else {
            let mut action = step.clone();
            expand_in(&mut action);
            if action["do"] == "kept" {
                // Les copies gardées s'écrivent en abrégé : leur source entière, marquée « gardée ».
                let specs = action["sources"].as_object().cloned().unwrap_or_default();
                let sources: Map<String, Value> = specs
                    .iter()
                    .map(|(key, spec)| {
                        let mut kept = spec.clone();
                        kept["kept"] = json!(true);
                        (key.clone(), source_of(key, &kept, now_ms))
                    })
                    .collect();
                action["sources"] = Value::Object(sources);
            }
            self.ask(action, "player");
        }
        self.host.advance(0);
        self.observe()
    }

    fn observe(&mut self) -> Value {
        let mut out = Map::new();
        let mut put = |name: &str, lines: Vec<String>| {
            if !lines.is_empty() {
                out.insert(name.to_owned(), json!(lines));
            }
        };
        let (mut engine, mut learned, mut unavailable) = (Vec::new(), Vec::new(), Vec::new());
        for event in self.events.borrow_mut().drain(..) {
            match event["type"].as_str() {
                Some("engine") => engine.push(engine_line(&event["command"])),
                Some("playabilityLearned") => {
                    learned.extend(
                        event["keys"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .map(|key| text(Some(key))),
                    );
                }
                Some("trackUnavailable") => unavailable.push(text(event["track"].get("key"))),
                _ => {}
            }
        }
        let requests = self.host.http.requests();
        let reports = requests[self.seen_requests..]
            .iter()
            .filter(|request| request.url.contains("/api/music/playback"))
            .map(|request| {
                let body: Value =
                    serde_json::from_slice(request.body.as_deref().unwrap_or_default()).unwrap_or_default();
                let field = |name: &str| text(body.get(name));
                format!(
                    "{}:{}:{}:{}",
                    field("event"),
                    field("itemId"),
                    field("positionMs"),
                    field("completed")
                )
            })
            .collect();
        self.seen_requests = requests.len();
        put("engine", engine);
        put("reports", reports);
        put("asked", std::mem::take(&mut *self.probe.asked.borrow_mut()));
        put("prefetch", std::mem::take(&mut *self.probe.prefetch.borrow_mut()));
        put("played", std::mem::take(&mut *self.probe.played.borrow_mut()));
        put("learned", learned);
        put("unavailable", unavailable);
        let state = self.host.context().read_state(|octave: &OctaveState| {
            let (s, pos) = (&octave.player.snapshot, &octave.player.position);
            let track = s.current.as_ref().map(|track| Value::Object(track.0.clone()));
            let snap = format!(
                "cur={} t={} w={} ph={} d={} v={} m={} f={} o={} dev={} e={} n={}",
                s.current.as_ref().map_or("-", |track| track.key()),
                print(track.as_ref()),
                flag(s.wants_play),
                s.phase,
                text(s.duration_ms.as_ref()),
                num(s.volume),
                flag(s.muted),
                print(s.format.as_ref()),
                s.origin.as_deref().unwrap_or("-"),
                flag(s.from_device),
                s.error.unwrap_or("-"),
                s.notice.unwrap_or("-")
            );
            let position = format!(
                "p={} d={} r={}",
                num(pos.position_ms),
                text(pos.duration_ms.as_ref()),
                flag(pos.running)
            );
            let queue = format!(
                "c={} n={} h={}",
                octave.queue.cursor,
                octave.queue.items.len(),
                fnv1a(&queue_digest(&octave.queue, &octave.book))
            );
            let more = format!(
                "next={} nd={} ra={}",
                octave.player.next_uid.as_deref().unwrap_or("-"),
                flag(octave.player.next_from_device),
                text(octave.restored_at_ms.as_ref())
            );
            [("snap", snap), ("pos", position), ("queue", queue), ("more", more)]
        });
        for (name, line) in state {
            let line = json!(line);
            if self.last.get(name) != Some(&line) {
                out.insert(name.to_owned(), line.clone());
            }
            self.last.insert(name.to_owned(), line);
        }
        Value::Object(out)
    }
}
