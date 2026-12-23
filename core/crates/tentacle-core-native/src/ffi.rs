//! La porte en C (`include/tentacle_core.h`) : ses trois fonctions, le
//! désabonnement, et le service de la plateforme.
//!
//! Rien ne traverse en panique : une entrée illisible est un refus, un fil du
//! cœur absent aussi. Les rappels reçoivent un JSON terminé par un zéro, qui
//! ne vaut que pendant l'appel.

use std::ffi::{CStr, CString, c_char, c_void};
use std::panic::catch_unwind;

use crate::listeners::{Key, Role};
use crate::runtime::{self, LISTENERS};

/// Le rappel d'un hôte en C : `(context, message, length)`.
pub type Callback = unsafe extern "C" fn(context: *mut c_void, message: *const c_char, length: usize);

/// Un rappel et son contexte, portés jusqu'au fil du cœur.
struct Target {
    callback: Callback,
    context: *mut c_void,
}

// SAFETY : le contrat de l'en-tête dit que les rappels arrivent sur le fil du
// cœur ; l'hôte donne un contexte qu'il sait employer depuis un autre fil.
unsafe impl Send for Target {}

impl Target {
    /// Un écouteur C se nomme par ce qu'il a donné : son rappel et son contexte.
    fn key(&self) -> Key {
        Key(self.callback as usize, self.context as usize)
    }

    fn call(&self, json: &str) {
        // Un JSON ne porte jamais d'octet nul ; s'il en portait un, rien n'est remis.
        if let Ok(message) = CString::new(json) {
            // SAFETY : `callback` vient de l'hôte, qui le garantit appelable
            // avec ce contexte ; `message` vit jusqu'à la fin de l'appel.
            unsafe { (self.callback)(self.context, message.as_ptr(), json.len()) };
        }
    }
}

/// Lit un texte C. `None` : pointeur nul ou UTF-8 invalide.
///
/// # Safety
/// `text` est nul, ou pointe sur un texte terminé par un zéro.
unsafe fn read(text: *const c_char) -> Option<String> {
    if text.is_null() {
        return None;
    }
    // SAFETY : garanti par l'appelant.
    unsafe { CStr::from_ptr(text) }.to_str().ok().map(str::to_owned)
}

/// Démarre le cœur. 0 : démarré (ou déjà là) ; sinon le code de l'échec.
///
/// # Safety
/// `config_json` est nul, ou pointe sur un texte terminé par un zéro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tentacle_core_start(config_json: *const c_char) -> i32 {
    // SAFETY : garanti par l'appelant.
    let Some(config) = (unsafe { read(config_json) }) else {
        return runtime::StartFailure::InvalidConfig as i32;
    };
    match catch_unwind(|| runtime::start(&config)) {
        Ok(Ok(())) => 0,
        Ok(Err(failure)) => failure as i32,
        Err(_) => runtime::StartFailure::Thread as i32,
    }
}

/// Envoie une intention ; `on_reply` est appelé une fois avec la réponse.
///
/// # Safety
/// `intent_json` est nul, ou pointe sur un texte terminé par un zéro ;
/// `on_reply` est appelable avec `context` depuis le fil du cœur.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tentacle_core_dispatch(intent_json: *const c_char, on_reply: Callback, context: *mut c_void) {
    let target = Target {
        callback: on_reply,
        context,
    };
    // SAFETY : garanti par l'appelant.
    let Some(intent) = (unsafe { read(intent_json) }) else {
        target.call(r#"{"status":"refused","code":"invalid_intent"}"#);
        return;
    };
    let _ = catch_unwind(move || runtime::dispatch(&intent, move |json| target.call(json)));
}

/// Abonne `on_event` aux évènements du cœur ; la même paire n'est abonnée qu'une fois.
///
/// # Safety
/// `on_event` est appelable avec `context` depuis le fil du cœur, jusqu'au
/// retour de `tentacle_core_unsubscribe`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tentacle_core_subscribe(on_event: Callback, context: *mut c_void) {
    listen(Role::Events, on_event, context);
}

/// Ôte ce que cette paire a mis en place (abonnement, service, ou les deux).
/// Au retour, `callback` n'est plus appelé avec ce contexte.
///
/// # Safety
/// L'appelant ne tient aucun verrou que `callback` attend.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tentacle_core_unsubscribe(callback: Callback, context: *mut c_void) {
    let key = Target { callback, context }.key();
    let _ = catch_unwind(|| LISTENERS.remove_key(key));
}

/// Confie les demandes du cœur à la plateforme (`host/request`) à `on_request`, à lui seul.
///
/// # Safety
/// Celle de `tentacle_core_subscribe`. L'appelant ne tient aucun verrou que le
/// service remplacé attend.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tentacle_core_serve_host(on_request: Callback, context: *mut c_void) {
    listen(Role::HostRequests, on_request, context);
}

fn listen(role: Role, callback: Callback, context: *mut c_void) {
    let target = Target { callback, context };
    let key = target.key();
    let _ = catch_unwind(move || LISTENERS.add(role, Some(key), Box::new(move |json| target.call(json))));
}
