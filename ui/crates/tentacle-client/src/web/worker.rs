//! Le moteur du web dans un WORKER dédié (fonction `web-worker`, PAS le web livré : voir
//! `web/mod.rs`) : la page ne garde que l'interface ; le moteur, sa base et ses calculs vivent
//! sur un autre fil, dans SON module (`tentacle-core-wasm`).
//!
//! Le Worker est CRÉÉ PAR L'AMORCE de la page (`ui/tools/web-boot.js`), avant que le module de
//! l'interface n'arrive : son module part en même temps, et le moteur démarre pendant que
//! l'interface se télécharge. L'amorce garde ce qu'il dit tant que personne n'écoute
//! (`window.__tentacleCore.early`) ; on le reprend ici, dans l'ordre.
//!
//! Le protocole est celui de `packages/core/src/web/protocol.ts` (le Worker est ce fichier,
//! `coreWorker.ts`) : `start` / `started`, `dispatch` / `reply`, `event`. Les demandes du moteur
//! à sa plateforme (stockage de l'app, identité, tri du texte) arrivent en évènements `host` :
//! la page y répond par l'intention `host/response` (`AppBridge`, les services de la page).
//!
//! ⚠️ Ces messages portent des jetons : rien ici ne les journalise.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use js_sys::{Function, Object, Promise, Reflect};
use tentacle_core::door::{Event, Intent};
use tentacle_core::host::HostBridge;
use tentacle_core::host::bridge::{HostEvent, HostIntent};
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen::closure::Closure;
use wasm_bindgen_futures::JsFuture;

use crate::bridge::AppBridge;
use crate::json::{EventSink, JsonDoor};
use crate::transport::LocalBoxFuture;
use crate::{Client, Refused};

/// La réponse quand le Worker ne répond pas (jamais vu : il rend toujours un `Reply`).
const LOST: &str = r#"{"status":"refused","code":"internal"}"#;
/// Le démarrage posté par l'amorce porte ce numéro ; les suivants commencent après.
const START_ID: u32 = 0;

fn get(target: &JsValue, name: &str) -> JsValue {
    Reflect::get(target, &JsValue::from_str(name)).unwrap_or(JsValue::UNDEFINED)
}

fn message(fields: &[(&str, JsValue)]) -> JsValue {
    let object = Object::new();
    for (name, value) in fields {
        let _ = Reflect::set(&object, &JsValue::from_str(name), value);
    }
    object.into()
}

#[derive(Default)]
struct Waiting {
    next: u32,
    resolvers: HashMap<u32, Function>,
}

/// La porte du moteur, vue de la page : un message par intention, une réponse par numéro.
#[derive(Clone)]
struct WorkerDoor {
    worker: JsValue,
    waiting: Rc<RefCell<Waiting>>,
}

impl WorkerDoor {
    fn new(worker: JsValue) -> Self {
        let waiting = Waiting {
            next: START_ID + 1,
            ..Waiting::default()
        };
        Self {
            worker,
            waiting: Rc::new(RefCell::new(waiting)),
        }
    }

    /// Une promesse tenue par la réponse de numéro `id` (le texte de la réponse).
    fn expect(&self, id: u32) -> Promise {
        let mut resolver = None;
        let promise = Promise::new(&mut |resolve, _| resolver = Some(resolve));
        if let Some(resolve) = resolver {
            self.waiting.borrow_mut().resolvers.insert(id, resolve);
        }
        promise
    }

    fn next_id(&self) -> u32 {
        let mut waiting = self.waiting.borrow_mut();
        let id = waiting.next;
        waiting.next = waiting.next.wrapping_add(1).max(START_ID + 1);
        id
    }

    fn post(&self, message: &JsValue) {
        if let Ok(post) = get(&self.worker, "postMessage").dyn_into::<Function>() {
            let _ = post.call1(&self.worker, message);
        }
    }

    /// (Re)démarre le moteur avec `config_json` ; rend le numéro à attendre.
    fn start(&self, glue_url: &JsValue, wasm_url: &JsValue, config_json: &str) -> Promise {
        let id = self.next_id();
        let promise = self.expect(id);
        self.post(&message(&[
            ("id", JsValue::from(id)),
            ("kind", JsValue::from_str("start")),
            ("glueUrl", glue_url.clone()),
            ("wasmUrl", wasm_url.clone()),
            ("configJson", JsValue::from_str(config_json)),
        ]));
        promise
    }

    fn resolve(&self, id: u32, value: &JsValue) {
        let resolver = self.waiting.borrow_mut().resolvers.remove(&id);
        if let Some(resolve) = resolver {
            let _ = resolve.call1(&JsValue::NULL, value);
        }
    }

    /// Écoute le Worker : réponses, évènements, demandes de plateforme ; reprend d'abord ce
    /// que l'amorce a gardé (`early`), dans l'ordre. Pour la vie de la page.
    fn listen(&self, early: &JsValue, sink: EventSink, bridge: Rc<AppBridge>) {
        let door = self.clone();
        let receive = move |data: JsValue| door.receive(&data, &sink, &bridge);
        if let Ok(kept) = early.clone().dyn_into::<js_sys::Array>() {
            for data in kept.iter() {
                receive(data);
            }
            kept.set_length(0);
        }
        let handler = Closure::<dyn Fn(JsValue)>::new(move |event: JsValue| receive(get(&event, "data")));
        let _ = Reflect::set(&self.worker, &JsValue::from_str("onmessage"), handler.as_ref());
        handler.forget();
    }

    fn receive(&self, data: &JsValue, sink: &EventSink, bridge: &Rc<AppBridge>) {
        let kind = get(data, "kind").as_string().unwrap_or_default();
        let id = get(data, "id").as_f64().map(|id| id as u32);
        match (kind.as_str(), id) {
            ("reply", Some(id)) => self.resolve(id, &get(data, "replyJson")),
            ("started", Some(id)) => self.resolve(id, &get(data, "code")),
            ("event", _) => {
                let Some(json) = get(data, "eventJson").as_string() else {
                    return;
                };
                // Une demande du moteur à sa plateforme : la page répond (jamais montrée aux écrans).
                if json.starts_with(r#"{"domain":"host""#) {
                    self.answer_host(&json, bridge.clone());
                } else {
                    sink.push(&json);
                }
            }
            _ => {}
        }
    }

    fn answer_host(&self, json: &str, bridge: Rc<AppBridge>) {
        let Ok(Event::Host(HostEvent::Request { id, request })) = serde_json::from_str::<Event>(json) else {
            return;
        };
        let door = self.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let result = bridge.call(request).await;
            if let Ok(intent) = serde_json::to_string(&Intent::Host(HostIntent::Response { id, result })) {
                let _ = door.dispatch(intent).await;
            }
        });
    }
}

impl JsonDoor for WorkerDoor {
    fn dispatch(&self, intent_json: String) -> LocalBoxFuture<String> {
        let id = self.next_id();
        let reply = self.expect(id);
        self.post(&message(&[
            ("id", JsValue::from(id)),
            ("kind", JsValue::from_str("dispatch")),
            ("intentJson", JsValue::from_str(&intent_json)),
        ]));
        Box::pin(async move {
            JsFuture::from(reply)
                .await
                .ok()
                .and_then(|json| json.as_string())
                .unwrap_or_else(|| LOST.to_owned())
        })
    }
}

/// La base en mémoire, quand OPFS n'est pas là (navigation privée, un second onglet la tient).
const IN_MEMORY: &str = "{}";
/// Le code de `start` quand le stockage demandé est refusé (`tentacle_core_wasm::start`).
const STORAGE_REFUSED: u32 = 2;

/// Le code d'un démarrage (`started`) ; `None` : le Worker ne l'a pas dit.
async fn started(promise: Promise) -> Option<u32> {
    JsFuture::from(promise).await.ok()?.as_f64().map(|code| code as u32)
}

/// Reprend le moteur que l'amorce a lancé (base PERSISTANTE : `{"databasePath":…,"databaseVfs":
/// "opfs"}`, ouverte dans OPFS par `tentacle-core-wasm/src/opfs.rs`) ; sans OPFS, en mémoire.
pub async fn start(bridge: AppBridge) -> Result<Client, Refused> {
    let window: JsValue = web_sys::window().ok_or_else(Refused::internal)?.into();
    let core = get(&window, "__tentacleCore");
    let worker = get(&core, "worker");
    if worker.is_undefined() || worker.is_null() {
        return Err(Refused::new("not_started"));
    }
    let door = WorkerDoor::new(worker);
    // La réponse au démarrage posté par l'amorce peut déjà attendre dans `early`.
    let first = door.expect(START_ID);
    let (client, sink) = crate::json::over(door.clone());
    door.listen(&get(&core, "early"), sink, Rc::new(bridge));
    let mut code = started(first).await;
    if code == Some(STORAGE_REFUSED) {
        let (glue, wasm) = (get(&core, "glueUrl"), get(&core, "wasmUrl"));
        code = started(door.start(&glue, &wasm, IN_MEMORY)).await;
    }
    match code {
        Some(0) => Ok(client),
        Some(STORAGE_REFUSED) => Err(Refused::new("storage")),
        _ => Err(Refused::new("not_started")),
    }
}
