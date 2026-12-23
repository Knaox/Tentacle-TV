//! La porte pour la machine virtuelle d'Android (JNI) : ses trois fonctions, le
//! désabonnement, et le service de la plateforme.
//!
//! Le jumeau Kotlin est `com.tentacletv.core.TentacleCoreBridge`
//! (`packages/core-native/android`) : une méthode native par fonction, et un
//! rappel `onMessage(String)` pour les réponses, les évènements et les demandes.
//! Les rappels arrivent sur le fil du cœur, qui s'attache à la machine virtuelle.
//!
//! ⚠️ Les noms `Java_com_tentacletv_core_TentacleCoreBridge_*` sont cherchés
//! par la machine virtuelle : ils ne se renomment qu'avec la classe Kotlin.

use jni::errors::{Result, ThrowRuntimeExAndDefault};
use jni::objects::{Global, JClass, JObject, JString};
use jni::sys::{jint, jlong};
use jni::{EnvUnowned, JValue, JavaVM, jni_sig, jni_str};

use crate::runtime::{self, ListenerId};

/// Remet un message au rappel Kotlin, depuis le fil du cœur.
fn deliver(callback: &Global<JObject<'static>>, json: &str) {
    let Ok(vm) = JavaVM::singleton() else {
        return;
    };
    // Une exception levée par le rappel est attrapée ici : elle n'arrête pas le cœur.
    let _ = vm.attach_current_thread(|env| -> Result<()> {
        let message = JString::from_str(env, json)?;
        env.call_method(
            callback,
            jni_str!("onMessage"),
            jni_sig!((message: java.lang.String) -> void),
            &[JValue::Object(&message)],
        )?;
        Ok(())
    });
}

/// `start(context, configJson)` — 0 : démarré (ou déjà là), sinon le code de l'échec.
/// `context` est le contexte de l'application : la vérification des
/// certificats passe par le magasin d'Android, qui se demande à la machine virtuelle.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_tentacletv_core_TentacleCoreBridge_start<'caller>(
    mut unowned_env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    context: JObject<'caller>,
    config: JString<'caller>,
) -> jint {
    unowned_env
        .with_env(|env| -> Result<jint> {
            // Déjà initialisé (rechargement du JavaScript) : sans effet.
            rustls_platform_verifier::android::init_with_env(env, context)?;
            Ok(match runtime::start(&config.to_string()) {
                Ok(()) => 0,
                Err(failure) => failure as jint,
            })
        })
        .resolve::<ThrowRuntimeExAndDefault>()
}

/// `dispatch(intentJson, callback)` — `callback.onMessage` reçoit la réponse, une fois.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_tentacletv_core_TentacleCoreBridge_dispatch<'caller>(
    mut unowned_env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    intent: JString<'caller>,
    callback: JObject<'caller>,
) {
    unowned_env
        .with_env(|env| -> Result<()> {
            let callback = env.new_global_ref(&callback)?;
            runtime::dispatch(&intent.to_string(), move |json| deliver(&callback, json));
            Ok(())
        })
        .resolve::<ThrowRuntimeExAndDefault>();
}

/// `subscribe(listener)` — `listener.onMessage` reçoit chaque évènement. Rend le
/// numéro à donner à `unsubscribe`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_tentacletv_core_TentacleCoreBridge_subscribe<'caller>(
    mut unowned_env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    listener: JObject<'caller>,
) -> jlong {
    unowned_env
        .with_env(|env| -> Result<jlong> {
            let listener = env.new_global_ref(&listener)?;
            Ok(number(runtime::subscribe(move |json| deliver(&listener, json))))
        })
        .resolve::<ThrowRuntimeExAndDefault>()
}

/// `serveHost(service)` — `service.onMessage` reçoit SEUL les demandes du cœur à la plateforme
/// (`host/request`). Rend le numéro à donner à `unsubscribe`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_tentacletv_core_TentacleCoreBridge_serveHost<'caller>(
    mut unowned_env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    service: JObject<'caller>,
) -> jlong {
    unowned_env
        .with_env(|env| -> Result<jlong> {
            let service = env.new_global_ref(&service)?;
            Ok(number(runtime::serve_host(move |json| deliver(&service, json))))
        })
        .resolve::<ThrowRuntimeExAndDefault>()
}

/// `unsubscribe(listenerId)` — au retour, l'écouteur ou le service de ce numéro n'est plus appelé.
/// Un numéro déjà ôté, ou inconnu, est sans effet.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_tentacletv_core_TentacleCoreBridge_unsubscribe<'caller>(
    mut unowned_env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    listener_id: jlong,
) {
    unowned_env
        .with_env(|_| -> Result<()> {
            runtime::unsubscribe(ListenerId(listener_id.cast_unsigned()));
            Ok(())
        })
        .resolve::<ThrowRuntimeExAndDefault>();
}

fn number(id: ListenerId) -> jlong {
    id.0.cast_signed()
}
