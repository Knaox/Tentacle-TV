//! La compatibilité de Jellyfin, côté chargement : la lecture (`admin.compatView`) et « Revérifier »,
//! qui relit le référentiel publié et GitHub sans attendre qu'ils vieillissent — la carte garde
//! le rapport affiché jusqu'à la réponse, et dit « Vérification… » pendant ce temps.
use gpui::Context;
use tentacle_client::{AdminAnswer, AdminCompatView, AdminIntent, Client, Refused};
use tentacle_gpui_kit::engine;

pub(crate) async fn load_compat(client: Client, refresh: bool) -> Result<AdminCompatView, Refused> {
    let intent = AdminIntent::CompatView {
        refresh,
        locale: tentacle_gpui_kit::i18n::current_lang().code().to_owned(),
        tz_offset_minutes: tentacle_gpui_kit::device::tz_offset_minutes(),
    };
    match client.ask(intent).await? {
        AdminAnswer::CompatView(view) => Ok(*view),
        _ => Err(Refused::internal()),
    }
}

/// « Revérifier » : la relecture forcée ; `done` reçoit le rapport (`None` : refusé — l'ancien reste).
pub(crate) fn recheck_compat<V: 'static>(
    cx: &mut Context<V>,
    done: fn(&mut V, Option<AdminCompatView>, &mut Context<V>),
) {
    let client = engine::client(cx);
    cx.spawn(async move |page, cx| {
        let next = load_compat(client, true).await.ok();
        let _ = page.update(cx, |page, cx| done(page, next, cx));
    })
    .detach();
}
