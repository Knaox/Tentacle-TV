//! Les fonctions GLOBALES de JavaScript dont l'habit web se sert — celles du
//! fil courant (`globalThis`), jamais celles de `window` : elles n'existent ni
//! dans un Worker ni dans Node.

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = setTimeout)]
    pub fn set_timeout(handler: &js_sys::Function, timeout_ms: u32) -> JsValue;

    #[wasm_bindgen(js_name = clearTimeout)]
    pub fn clear_timeout(handle: &JsValue);

    /// `performance.now()` — présent dans la page, dans un Worker et dans Node.
    #[wasm_bindgen(js_namespace = performance, js_name = now)]
    pub fn performance_now() -> f64;

    /// `crypto.getRandomValues` — remplit `buffer` d'octets imprévisibles.
    #[wasm_bindgen(js_namespace = crypto, js_name = getRandomValues, catch)]
    pub fn get_random_values(buffer: &mut [u8]) -> Result<(), JsValue>;

    #[wasm_bindgen(js_namespace = Math, js_name = random)]
    pub fn math_random() -> f64;
}
