//! Le réseau de l'hôte web : `fetch`, celui de la page, d'un Worker ou de Node.
//!
//! Écrit sur `web-sys` plutôt que sur un client HTTP complet : le module web
//! se télécharge, chaque dépendance s'y paie en octets.

use async_trait::async_trait;
use js_sys::{Array, Uint8Array};
use tentacle_core::host::{HttpRequest, HttpResponse, HttpTransport, TransportError};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{AbortController, Headers, Request, RequestCredentials, RequestInit, RequestRedirect, Response};

use crate::js::{clear_timeout, set_timeout};

#[wasm_bindgen]
extern "C" {
    /// Le `fetch` global — pas celui de `window`, qui n'existe ni dans un
    /// Worker ni dans Node.
    #[wasm_bindgen(js_name = fetch)]
    fn global_fetch(request: &Request) -> js_sys::Promise;
}

pub struct FetchTransport;

#[async_trait(?Send)]
impl HttpTransport for FetchTransport {
    async fn send(&self, request: HttpRequest) -> Result<HttpResponse, TransportError> {
        let controller = AbortController::new().map_err(|_| TransportError::Other)?;
        let js_request = build_request(&request, &controller)?;

        // Le délai : `fetch` n'en a pas, on l'abandonne par son signal.
        let abort = controller.clone();
        let on_timeout = Closure::once(move || abort.abort());
        let timer = set_timeout(on_timeout.as_ref().unchecked_ref(), request.timeout_ms);
        let outcome = read_response(&js_request).await;
        clear_timeout(&timer);

        outcome.map_err(|_| {
            if controller.signal().aborted() {
                TransportError::Timeout
            } else {
                TransportError::Unreachable
            }
        })
    }
}

fn build_request(request: &HttpRequest, controller: &AbortController) -> Result<Request, TransportError> {
    let headers = Headers::new().map_err(|_| TransportError::Other)?;
    for (name, value) in &request.headers {
        headers.set(name, value).map_err(|_| TransportError::InvalidRequest)?;
    }
    let init = RequestInit::new();
    init.set_method(request.method.as_str());
    init.set_headers(&headers);
    init.set_signal(Some(&controller.signal()));
    if request.with_credentials {
        // La session du client web vit dans un cookie : il part avec la requête.
        init.set_credentials(RequestCredentials::Include);
    }
    if !request.follow_redirects {
        // Le navigateur ne montre pas la redirection : statut 0, sans en-têtes.
        init.set_redirect(RequestRedirect::Manual);
    }
    if let Some(body) = &request.body {
        init.set_body(&Uint8Array::from(body.as_slice()));
    }
    Request::new_with_str_and_init(&request.url, &init).map_err(|_| TransportError::InvalidRequest)
}

/// La réponse entière, corps compris. Toute erreur de `fetch` est rendue telle
/// quelle : c'est l'appelant qui dit si c'était le délai.
async fn read_response(request: &Request) -> Result<HttpResponse, JsValue> {
    let response: Response = JsFuture::from(global_fetch(request)).await?.dyn_into()?;
    let status = response.status();
    let mut headers = Vec::new();
    // `Headers` s'itère en paires [nom, valeur].
    if let Some(iterator) = js_sys::try_iter(&response.headers())? {
        for pair in iterator {
            let pair: Array = pair?.dyn_into()?;
            if let (Some(name), Some(value)) = (pair.get(0).as_string(), pair.get(1).as_string()) {
                headers.push((name, value));
            }
        }
    }
    let buffer = JsFuture::from(response.array_buffer()?).await?;
    Ok(HttpResponse {
        status,
        headers,
        body: Uint8Array::new(&buffer).to_vec(),
    })
}
