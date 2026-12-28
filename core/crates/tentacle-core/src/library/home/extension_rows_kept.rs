//! OÙ VIT LA PLACE des rangées d'extension : au compte quand le serveur sait la garder (`home.extensionRows`),
//! sinon SUR CET APPAREIL, par compte — montrer ou non une rangée, choisir sa place ne demande rien au serveur. Le
//! jour où il sait, le choix de l'appareil passe au compte, une fois ; un compte qui a déjà le sien l'emporte.

use serde_json::Value;

use super::extension_rows::{EXTENSION_ROWS_CAPABILITY, HomeExtensionRow};
use super::prefs::{HOME_LAYOUT_DOCUMENT, extension_rows_of};
use crate::accounts::{home_layout_turn, read_pref_document, write_pref_document};
use crate::context::CoreContext;
use crate::door::Refusal;

/// `tentacle_home_extension_rows:<compte>`.
const KEY: &str = "tentacle_home_extension_rows";

fn key(context: &CoreContext) -> Option<String> {
    let user = context.session.user_id()?.replace('-', "").to_ascii_lowercase();
    (!user.is_empty()).then(|| format!("{KEY}:{user}"))
}

/// Le compte garde-t-il ces rangées, ou l'appareil ?
pub fn at_account(context: &CoreContext) -> bool {
    context.capabilities.server_has(EXTENSION_ROWS_CAPABILITY)
}

async fn on_device(context: &CoreContext) -> Vec<HomeExtensionRow> {
    let Some(key) = key(context) else { return Vec::new() };
    let kept = context.services.store.get_json(&key).await;
    kept.ok().flatten().unwrap_or_default()
}

/// Garde sur l'appareil ; une liste vide n'y laisse rien.
pub async fn keep_on_device(context: &CoreContext, rows: &[HomeExtensionRow]) -> Result<(), Refusal> {
    let Some(key) = key(context) else { return Ok(()) };
    let store = &context.services.store;
    let done = match rows {
        [] => store.remove(&key).await,
        rows => store.set_json(&key, &rows).await,
    };
    done.map_err(|error| Refusal(error.code()))
}

/// Celles qui valent pour ce compte, d'après son document (`{ stored, layout, catalog }`). La réponse du compte
/// l'emporte : elle vaut même au lancement, quand le serveur n'a pas encore dit ce qu'il sait faire.
pub async fn kept(context: &CoreContext, document: &Value) -> Vec<HomeExtensionRow> {
    match extension_rows_of(document) {
        own if own.is_empty() => on_device(context).await,
        own => own,
    }
}

#[derive(Default)]
struct Moving(bool);

/// Le serveur sait garder ces rangées, le compte n'en a aucune et l'appareil si : elles passent au compte, puis
/// quittent l'appareil. En fond, une fois ; refusé, ce sera pour la prochaine. Une mise en page jamais choisie
/// n'est pas écrite pour autant : elles partiront avec elle.
pub fn move_to_account(context: &CoreContext, document: &Value) {
    let stored = document.get("stored").and_then(Value::as_bool) == Some(true);
    if !stored || !at_account(context) || !extension_rows_of(document).is_empty() {
        return;
    }
    if context.with_state(|moving: &mut Moving| std::mem::replace(&mut moving.0, true)) {
        return;
    }
    let inner = context.clone();
    context.tasks.spawn(async move {
        let rows = on_device(&inner).await;
        if let (false, Ok(value)) = (rows.is_empty(), serde_json::to_value(&rows)) {
            // La mise en page du moment, relue à son tour : celle d'avant effacerait un réglage changé entre-temps.
            let _turn = home_layout_turn(&inner).await;
            let now = read_pref_document(&inner, &HOME_LAYOUT_DOCUMENT).await.ok().flatten();
            let layout = now.and_then(|now| now.get("layout").filter(|layout| layout.is_object()).cloned());
            if let Some(mut layout) = layout {
                layout["extensionRows"] = value;
                if write_pref_document(&inner, &HOME_LAYOUT_DOCUMENT, &layout)
                    .await
                    .is_ok()
                {
                    let _ = keep_on_device(&inner, &[]).await;
                }
            }
        }
        inner.with_state(|moving: &mut Moving| moving.0 = false);
    });
}
