//! LE TÉMOIN du canal en direct : Jellyfin répond « 204 » à presque tout, et ne dit la suite que par la
//! socket. Quand elle ne la dit pas — socket ouverte mais sourde, proxy qui ne relaie rien, titre refusé —,
//! rien ne se voyait : l'appareil restait devant la porte, ou jouait seul (24/12). Ici, ce qui était
//! ATTENDU et n'est pas venu se répare (une socket neuve, l'entrée redemandée), et sinon se DIT.

use serde_json::Value;

use super::super::journal;
use super::super::room_state::WtToastEffect;
use super::super::server::runtime::say;
use super::super::syncplay::{GroupUpdate, SendCommand, SyncPlayAdapter, SyncPlayCall};
use super::state::{WtDirect, is_current};
use super::{channel, outbox};
use crate::context::CoreContext;
use crate::door::Refusal;

/// Le temps laissé à Jellyfin pour dire par la socket ce qu'un appel vient de demander.
const SAID_MS: u64 = 3_000;
/// Le temps laissé à la réponse d'un `KeepAlive`.
const ALIVE_MS: u64 = 2_000;
const POLL_MS: u64 = 50;

/// Jellyfin a pris la demande, mais sa socket n'en a rien dit.
pub const REFUSAL_SILENT: &str = "wt_channel_silent";

/// Un avis d'échec, dit à l'écran où qu'on soit.
pub(in crate::watch_together) fn tell(context: &CoreContext, key: &'static str) {
    let toast = WtToastEffect {
        kind: "error",
        ..WtToastEffect::info(key)
    };
    say(context, vec![toast], None, None);
}

/// Attend `SAID_MS` au plus que `seen` soit vrai ; faux : rien n'est venu, ou ce canal n'est plus.
async fn said(context: &CoreContext, within_ms: u64, seen: impl Fn(&WtDirect) -> bool) -> bool {
    let mut waited = 0;
    loop {
        if context.read_state(&seen) {
            return true;
        }
        if waited >= within_ms || !context.read_state(|direct: &WtDirect| direct.running) {
            return false;
        }
        context.timers.wait(POLL_MS).await;
        waited += POLL_MS;
    }
}

/// La socket répond-elle ? (Jellyfin répond à chaque `KeepAlive`.)
pub(super) async fn alive(context: &CoreContext) -> bool {
    let before = context.read_state(|direct: &WtDirect| direct.heard);
    channel::ping(context) && said(context, ALIVE_MS, move |direct| direct.heard != before).await
}

/// L'entrée vient d'être demandée (`call`) : si Jellyfin ne la dit pas, une socket neuve et l'entrée
/// redemandée ; toujours rien, on sort et on le dit. Sans attendre : le geste a déjà rendu la main.
pub(super) fn entry(context: &CoreContext, call: SyncPlayCall) {
    let generation = context.with_state(|direct: &mut WtDirect| {
        direct.entering = direct
            .adapter
            .as_ref()
            .and_then(SyncPlayAdapter::room)
            .is_none()
            .then_some(call);
        direct.generation
    });
    let task = context.clone();
    context.tasks.spawn(async move {
        if said(&task, SAID_MS, |direct| direct.entering.is_none()).await || !is_current(&task, generation) {
            return;
        }
        journal::alert(format_args!(
            "groupe : entrée non dite par la socket, une neuve est ouverte"
        ));
        channel::reopen(&task);
        let generation = task.read_state(|direct: &WtDirect| direct.generation);
        if channel::opened(&task).await.is_ok()
            && let Some(call) = task.read_state(|direct: &WtDirect| direct.entering.clone())
        {
            outbox::carry(&task, vec![call]);
            if said(&task, SAID_MS, |direct| direct.entering.is_none()).await {
                journal::note(format_args!("groupe : entré au second essai"));
                super::session::release_unless_watching(&task);
                return;
            }
        }
        if is_current(&task, generation) {
            journal::alert(format_args!("groupe : jamais entré, la socket ne dit rien"));
            let _ = super::session::leave(&task).await;
            tell(&task, "channelSilent");
        }
    });
}

/// « Rejoindre » la lecture du groupe : l'appareil redemande à y entrer — le groupe se met en pause et
/// l'attend, sa file et sa position reviennent fraîches —, au besoin par une socket neuve.
pub async fn rejoin(context: &CoreContext) -> Result<(), Refusal> {
    let fresh = |direct: &WtDirect| direct.adapter.as_ref().is_some_and(|adapter| !adapter.queue_expected());
    let calls = context.with_state(|direct: &mut WtDirect| {
        let calls = direct.adapter.as_mut().map(|adapter| adapter.restore(true));
        calls.unwrap_or_default()
    });
    outbox::carry(context, calls);
    super::session::release_unless_watching(context);
    if said(context, SAID_MS, fresh).await {
        return Ok(());
    }
    journal::alert(format_args!(
        "rejoindre : le groupe n'a rien redit, une socket neuve est ouverte"
    ));
    channel::reopen(context);
    channel::opened(context).await?;
    super::session::release_unless_watching(context);
    if said(context, SAID_MS, fresh).await {
        return Ok(());
    }
    journal::alert(format_args!("rejoindre : toujours rien, abandon"));
    Err(Refusal(REFUSAL_SILENT))
}

/// Une mise à jour du groupe : ce qui est dit l'est au journal ; une entrée refusée, à l'écran aussi.
pub(super) fn group_says(context: &CoreContext, raw: &Value, update: &GroupUpdate) {
    let entering = match update {
        GroupUpdate::GroupJoined { .. } | GroupUpdate::Gone => context
            .with_state(|direct: &mut WtDirect| direct.entering.take())
            .is_some(),
        _ => false,
    };
    match update {
        GroupUpdate::GroupJoined {
            state, participants, ..
        } => {
            journal::note(format_args!(
                "groupe : entré ({state:?}, {} présents)",
                participants.len()
            ));
        }
        GroupUpdate::UserJoined { .. } => journal::note(format_args!("groupe : quelqu'un arrive")),
        GroupUpdate::UserLeft { .. } => journal::note(format_args!("groupe : quelqu'un part")),
        GroupUpdate::StateUpdate { state, reason } => {
            journal::note(format_args!("groupe : {state:?} (après {reason})"));
        }
        GroupUpdate::PlayQueue {
            item_id, new_playlist, ..
        } => {
            let title = journal::title(item_id.as_deref());
            journal::note(format_args!("file reçue : titre {title}, lancé : {new_playlist}"));
        }
        GroupUpdate::Gone => {
            let kind = raw.get("Type").and_then(Value::as_str).unwrap_or_default();
            journal::note(format_args!("groupe : {kind}"));
            match kind {
                "LibraryAccessDenied" => tell(context, "joinNoAccess"),
                "GroupDoesNotExist" if entering => tell(context, "joinGone"),
                _ => {}
            }
            if entering {
                channel::stop(context); // Resté dehors : rien à tenir.
            }
        }
    }
}

/// Une commande datée, suivie ou non.
pub(super) fn order_received(command: &SendCommand, followed: bool) {
    let lead = command.when_ms - command.emitted_at_ms;
    let fate = if followed { "suivi" } else { "ignoré, hors d'un groupe" };
    journal::note(format_args!("ordre {:?} (dans {lead:.0} ms) : {fate}", command.kind));
}
