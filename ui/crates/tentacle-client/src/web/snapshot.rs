//! L'INSTANTANÉ de la base du moteur, gardé dans OPFS (le système de fichiers
//! privé de l'origine) par ses API ASYNCHRONES — les seules permises hors d'un
//! Worker. Relu au démarrage ; réécrit quand la base a changé (relevé toutes
//! les deux secondes : `total_changes`, presque rien).
//!
//! Absent (navigation privée de Safari, navigateur ancien) : `None`, et la base
//! reste en mémoire. Deux onglets : le dernier qui écrit l'emporte.

use std::rc::Rc;

use js_sys::{Object, Promise, Uint8Array};
use tentacle_core::Core;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

const DIRECTORY: &str = "tentacle-web";
const FILE: &str = "core-snapshot.sqlite";
const EVERY_MS: i32 = 2_000;

/// `target[name](...args)`, attendu s'il rend une promesse.
async fn call(target: &JsValue, name: &str, args: &[JsValue]) -> Option<JsValue> {
    let function: js_sys::Function = js_sys::Reflect::get(target, &JsValue::from_str(name))
        .ok()?
        .dyn_into()
        .ok()?;
    let args: js_sys::Array = args.iter().collect();
    let value = function.apply(target, &args).ok()?;
    match value.dyn_into::<Promise>() {
        Ok(promise) => JsFuture::from(promise).await.ok(),
        Err(value) => Some(value),
    }
}

fn create() -> JsValue {
    let options = Object::new();
    let _ = js_sys::Reflect::set(&options, &JsValue::from_str("create"), &JsValue::TRUE);
    options.into()
}

/// Le fichier de l'instantané (créé s'il manque) ; `None` sans OPFS.
pub async fn open() -> Option<JsValue> {
    let navigator: JsValue = web_sys::window()?.navigator().into();
    let storage = js_sys::Reflect::get(&navigator, &JsValue::from_str("storage")).ok()?;
    if storage.is_undefined() {
        return None;
    }
    let root = call(&storage, "getDirectory", &[]).await?;
    let directory = call(&root, "getDirectoryHandle", &[JsValue::from_str(DIRECTORY), create()]).await?;
    call(&directory, "getFileHandle", &[JsValue::from_str(FILE), create()]).await
}

/// Les octets de l'instantané ; `None` s'il est illisible.
pub async fn read(handle: &JsValue) -> Option<Vec<u8>> {
    let file = call(handle, "getFile", &[]).await?;
    let buffer = call(&file, "arrayBuffer", &[]).await?;
    Some(Uint8Array::new(&buffer).to_vec())
}

/// Remplace l'instantané ; faux si le navigateur refuse.
async fn write(handle: &JsValue, bytes: &[u8]) -> bool {
    let Some(writable) = call(handle, "createWritable", &[]).await else {
        return false;
    };
    let data: JsValue = Uint8Array::from(bytes).into();
    call(&writable, "write", &[data]).await.is_some() && call(&writable, "close", &[]).await.is_some()
}

async fn pause(ms: i32) {
    let promise = Promise::new(&mut |resolve, _| {
        if let Some(window) = web_sys::window() {
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms);
        }
    });
    let _ = JsFuture::from(promise).await;
}

/// Garde l'instantané à jour, pour la vie de la page.
pub fn keep(core: Rc<Core>, handle: JsValue) {
    wasm_bindgen_futures::spawn_local(async move {
        // Rien d'écrit encore : le premier relevé écrit (la base migrée).
        let mut written: Option<u64> = None;
        loop {
            let changes = core.context().storage.changes();
            if written != Some(changes)
                && let Ok(bytes) = core.context().storage.snapshot()
                && write(&handle, &bytes).await
            {
                written = Some(changes);
            }
            pause(EVERY_MS).await;
        }
    });
}
