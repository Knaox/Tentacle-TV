//! « RETIRER DE CET APPAREIL » (vague 4M, M-14) : sur la fiche d'un film, d'un épisode, d'une saison,
//! d'une série, et sur la carte qui s'ouvre — là où « sur cet appareil » se dit. Une autre zone l'ouvre
//! SANS dépendre de cette crate, par l'action nommée `offline::RemoveFromDevice` et ses données en JSON :
//!
//! ```ignore
//! let data = serde_json::json!({ "target_id": id, "scope": "item", "title": nom });
//! if let Ok(action) = cx.build_action("offline::RemoveFromDevice", Some(data)) {
//!     cx.defer(move |cx| cx.dispatch_action(action.as_ref()));
//! }
//! ```
//!
//! Ce que le geste retire est une règle du moteur (`files_to_remove`) ; la confirmation dit combien de
//! titres partent (Entrée retire, Échap annule). Chaque retrait émet `downloads://changed` : la fiche,
//! les cartes et les pages suivent aussitôt. Hors ligne, une fiche qui n'a plus rien à servir ramène
//! aux titres de l'appareil.
use gpui::{Action, App};
use serde::Deserialize;
use tentacle_client::{
    Client, OfflineAnswer, OfflineEngineAnswer, OfflineEngineIntent, OfflineIntent, OfflineListEntry, RemovalTarget,
    files_to_remove, removal_count,
};
use tentacle_gpui_kit::components::{ConfirmSpec, confirm_dialog, modal};
use tentacle_gpui_kit::{connectivity, engine, i18n, route, t};

/// Retirer de cet appareil un titre, une saison ou une série.
#[derive(Clone, PartialEq, Deserialize, schemars::JsonSchema, Action)]
#[action(namespace = offline)]
pub struct RemoveFromDevice {
    /// Le film ou l'épisode, la saison, la série.
    pub target_id: String,
    /// `item` (défaut), `season`, `series`.
    #[serde(default)]
    pub scope: Option<String>,
    /// Ce que la confirmation nomme (« Severance — S2 · É5 », « Severance · Saison 2 »).
    pub title: String,
}

impl RemoveFromDevice {
    fn target(&self) -> RemovalTarget {
        let id = self.target_id.clone();
        match self.scope.as_deref() {
            Some("season") => RemovalTarget::Season(id),
            Some("series") => RemovalTarget::Series(id),
            _ => RemovalTarget::Item(id),
        }
    }
}

pub(crate) fn init(cx: &mut App) {
    cx.on_action(|action: &RemoveFromDevice, cx| ask(action.clone(), cx));
}

async fn kept(client: &Client) -> Vec<OfflineListEntry> {
    match client
        .ask(OfflineIntent::Engine(Box::new(OfflineEngineIntent::List)))
        .await
    {
        Ok(OfflineAnswer::Engine(answer)) => match *answer {
            OfflineEngineAnswer::List(entries) => entries,
            _ => Vec::new(),
        },
        _ => Vec::new(),
    }
}

/// La liste de l'appareil d'abord : ce que le geste retire, et combien de titres.
fn ask(action: RemoveFromDevice, cx: &mut App) {
    if !engine::is_installed(cx) {
        return;
    }
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let entries = kept(&client).await;
        let target = action.target();
        let files = files_to_remove(&entries, &target);
        let count = removal_count(&entries, &target);
        if files.is_empty() {
            return;
        }
        cx.update(|cx| confirm(action, files, count, cx));
    })
    .detach();
}

fn confirm(action: RemoveFromDevice, files: Vec<i64>, count: usize, cx: &mut App) {
    let (title, message) = if count <= 1 {
        (
            i18n::tr("offline:removeConfirmTitle"),
            i18n::tr("offline:removeConfirmMessage"),
        )
    } else {
        (
            t!("offline:bulkRemoveConfirmTitle", count = count),
            i18n::tr("offline:bulkRemoveConfirmMessage"),
        )
    };
    let spec = ConfirmSpec {
        title: title.into(),
        message: format!("{}\n\n{message}", action.title).into(),
        confirm: i18n::tr("offline:remove").into(),
        cancel: i18n::tr("common:cancel").into(),
        danger: true,
    };
    let target = action.target_id.clone();
    confirm_dialog(cx, spec, move |dialog, _, cx| {
        dialog.update(cx, |dialog, cx| dialog.set_pending(true, cx)).ok();
        let (client, files, target) = (engine::client(cx), files.clone(), target.clone());
        cx.spawn(async move |cx| {
            for file_id in files {
                let intent = OfflineEngineIntent::Remove { file_id };
                let _ = client.ask(OfflineIntent::Engine(Box::new(intent))).await;
            }
            cx.update(|cx| {
                modal::close(cx);
                left_behind(&target, cx);
            });
        })
        .detach();
    });
}

/// Hors ligne, la fiche du titre retiré n'a plus rien à servir : retour aux titres de l'appareil.
fn left_behind(target_id: &str, cx: &mut App) {
    if connectivity::offline(cx) && route::current(cx).path.contains(target_id) {
        route::navigate("/on-device", cx);
    }
}
