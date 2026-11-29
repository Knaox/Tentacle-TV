//! Où mène une ligne qui désigne un TITRE ou une PAGE D'EXTENSION, ou une demande sans cible
//! (`useNotificationOpener` › `resolveNotificationDestination`) : le moteur le résout au clic
//! (`extensions.remote.notificationDestination` : le titre cherché dans la bibliothèque, la page
//! que la navigation montre ici) ; nulle part : on n'ouvre rien. Retouche d'`ext-plugins` (F-11).
use gpui::App;
use tentacle_client::{ExtensionsAnswer, ExtensionsIntent, NotificationRow, RemoteAnswer, RemoteIntent};
use tentacle_gpui_kit::{engine, i18n, route};

/// La ligne attend-elle le moteur pour savoir où elle mène ?
pub(super) fn resolved_at_click(row: &NotificationRow) -> bool {
    let kind = row.target.get("kind").and_then(|kind| kind.as_str());
    matches!(kind, Some("title" | "extension")) || (row.route.is_none() && row.r#type == "request_status")
}

/// La ligne mène-t-elle quelque part (le chevron) ? Une route déjà connue, ou une cible `title` : elle
/// mène toujours (le titre dans la bibliothèque, sinon son repli) — `notificationHasDestination`. Une
/// page d'extension dépend de l'extension installée : le moteur ne le sait qu'au clic, pas de chevron.
pub(super) fn leads_somewhere(row: &NotificationRow) -> bool {
    row.route.is_some() || row.target.get("kind").and_then(|kind| kind.as_str()) == Some("title")
}

pub(super) fn open(row: &NotificationRow, cx: &mut App) {
    let client = engine::client(cx);
    let intent = ExtensionsIntent::Remote(RemoteIntent::NotificationDestination {
        kind: row.r#type.clone(),
        ref_id: row.ref_id.clone(),
        target: row.target.clone(),
        lang: i18n::current_lang().code().to_owned(),
    });
    cx.spawn(async move |cx| {
        if let Ok(ExtensionsAnswer::Remote(RemoteAnswer::NotificationDestination(Some(path)))) =
            client.ask(intent).await
        {
            cx.update(|cx| route::navigate(path.as_str(), cx));
        }
    })
    .detach();
}
