//! Le GUET de la carte « Serveur Tentacle » (`useWatchedServerUpdate`) : la commande copiée, la
//! carte retient le processus en service (`bootId`) et sa version, relit le rapport toutes les 5 s
//! jusqu'à voir un AUTRE processus — c'est le serveur revenu : « Mise à jour faite », ou, même
//! version, « redémarré, toujours en … ». Au-delà d'un quart d'heure, elle cesse de guetter. Rien
//! n'est gardé hors de la mémoire du processus : un suivi, pas un réglage. Les deux pages qui
//! montrent la carte (vue d'ensemble, Système) lisent le même guet.
use std::sync::Mutex;
use std::time::{Duration, Instant};

use gpui::{App, Div, ParentElement, Styled, div, px};
use serde_json::Value;
use tentacle_client::AdminCallMethod;
use tentacle_gpui_kit::{Icon, engine, icon, t, theme};

use crate::remote::call;

const EVERY: Duration = Duration::from_secs(5);
const WATCH_FOR: Duration = Duration::from_secs(15 * 60);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Waiting,
    Updated(String),
    Same(String),
}

struct Target {
    boot_id: String,
    version: String,
    since: Instant,
}

static WATCH: Mutex<(Option<Target>, Option<Outcome>)> = Mutex::new((None, None));

/// Ce que dit un rapport relu, face au processus retenu (`None` : toujours le même).
pub fn settle(boot_id: &str, version: &str, report: &Value) -> Option<Outcome> {
    let now_boot = report.get("bootId").and_then(Value::as_str)?;
    if now_boot == boot_id {
        return None;
    }
    let current = report.get("current").and_then(Value::as_str).unwrap_or("").to_owned();
    Some(if current != version {
        Outcome::Updated(current)
    } else {
        Outcome::Same(current)
    })
}

pub fn outcome() -> Option<Outcome> {
    WATCH.lock().ok().and_then(|watch| watch.1.clone())
}

/// « Copier » : le guet commence (un seul à la fois).
pub fn start(cx: &mut App) {
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let Ok(report) = call(&client, AdminCallMethod::Get, "/api/admin/server-update", None).await else {
            return;
        };
        let (Some(boot_id), Some(version)) = (
            report.get("bootId").and_then(Value::as_str),
            report.get("current").and_then(Value::as_str),
        ) else {
            return;
        };
        {
            let Ok(mut watch) = WATCH.lock() else { return };
            if watch.0.is_some() {
                return;
            }
            watch.0 = Some(Target {
                boot_id: boot_id.to_owned(),
                version: version.to_owned(),
                since: Instant::now(),
            });
            watch.1 = Some(Outcome::Waiting);
        }
        cx.update(|cx| cx.refresh_windows());
        loop {
            cx.background_executor().timer(EVERY).await;
            let read = call(&client, AdminCallMethod::Get, "/api/admin/server-update", None).await;
            let done = {
                let Ok(mut watch) = WATCH.lock() else { return };
                let Some(target) = watch.0.as_ref() else { return };
                let settled = read
                    .ok()
                    .and_then(|report| settle(&target.boot_id, &target.version, &report));
                let expired = target.since.elapsed() >= WATCH_FOR;
                if let Some(outcome) = settled {
                    *watch = (None, Some(outcome));
                    true
                } else if expired {
                    *watch = (None, None);
                    true
                } else {
                    false
                }
            };
            if done {
                cx.update(|cx| cx.refresh_windows());
                return;
            }
        }
    })
    .detach();
}

/// La ligne sous la commande : l'attente, ou ce que le guet a constaté.
pub fn outcome_line() -> Option<Div> {
    let p = theme::palette();
    let (glyph, ink, text) = match outcome()? {
        Outcome::Waiting => (Icon::Info, p.text_tertiary, t!("adminOverview:watchWaiting")),
        Outcome::Updated(version) => (
            Icon::CheckCircle,
            p.status_success_fg,
            t!("adminOverview:watchUpdated", version = version),
        ),
        Outcome::Same(version) => (
            Icon::Warning,
            p.status_warning_fg,
            t!("adminOverview:watchSameVersion", version = version),
        ),
    };
    Some(
        div()
            .mt(px(12.0))
            .flex()
            .items_start()
            .gap(px(8.0))
            .text_size(px(13.0))
            .line_height(px(19.5))
            .text_color(ink)
            .child(icon(glyph, px(16.0), ink).mt(px(2.0)))
            .child(div().min_w_0().child(text)),
    )
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Outcome, settle};

    #[test]
    fn another_process_is_the_server_back_new_version_or_not() {
        let same_process = json!({ "bootId": "a", "current": "1.50.0" });
        assert_eq!(settle("a", "1.50.0", &same_process), None);
        let updated = json!({ "bootId": "b", "current": "1.51.0" });
        assert_eq!(settle("a", "1.50.0", &updated), Some(Outcome::Updated("1.51.0".into())));
        let restarted = json!({ "bootId": "b", "current": "1.50.0" });
        assert_eq!(settle("a", "1.50.0", &restarted), Some(Outcome::Same("1.50.0".into())));
        assert_eq!(settle("a", "1.50.0", &json!({ "current": "1.51.0" })), None);
    }
}
