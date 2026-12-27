//! « VU », ET POURTANT À REPRENDRE : revoir un titre déjà vu et s'arrêter au milieu le laisse dans cet état, et il sort de
//! « Reprendre ». Une fois l'arrêt pris par Jellyfin, on le relit, et on retire « vu » en gardant la place
//! (`tracking::resume_over_played` dit quand). Comme l'app mobile et le web d'avant ; le bureau ne le fait pas encore.

use serde_json::{Value, json};

use super::seat::Seat;
use crate::context::CoreContext;
use crate::jellyfin::JellyfinRequest;
use crate::library::live::gesture::tell_stop;
use crate::playback::tracking::{TrackingUserData, played_but_resumable, user_data_path};

/// Défait la contradiction, si elle existe. Rien ne se dit d'un échec : c'est un confort.
async fn clear_played(context: &CoreContext, item_id: &str) -> Option<()> {
    let user_id = context.session.user_id()?;
    let jellyfin = context.jellyfin().ok()?;
    let path = user_data_path(item_id, &user_id);
    let mut data: Value = jellyfin.fetch(JellyfinRequest::get(&*path).telemetry()).await.ok()?;
    let read: TrackingUserData = serde_json::from_value(data.clone()).ok()?;
    played_but_resumable(Some(&read))?;
    // L'objet ENTIER, avec le seul « vu » retourné : le reste (note, favori, Ma liste) se perdrait sinon.
    data["Played"] = json!(false);
    let write = JellyfinRequest::post(&*path).json(&data).telemetry();
    jellyfin.execute(write).await.ok()?;
    tell_stop(context);
    Some(())
}

impl Seat {
    /// À la fermeture, tout remis. Rien ne l'attend.
    pub(super) fn mend_played(&self) {
        let item = self.closing(|session| {
            let taken = session.on_a_phone() && session.mailbox.stop_taken;
            session.watch().filter(|_| taken).map(|watch| watch.item_id.clone())
        });
        let Some(Some(item_id)) = item else { return };
        let context = self.context.clone();
        self.spawn(async move {
            clear_played(&context, &item_id).await;
        });
    }
}
