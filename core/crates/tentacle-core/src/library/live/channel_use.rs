//! QUI TIENT LE CANAL DU SERVEUR. App devant (`liveStart`), il est ouvert. Derrière (`liveStop`), une connexion tenue réveille
//! la radio pour des écrans que personne ne regarde : il se ferme, et `liveStart` rattrape ce qui a bougé.
//!
//! Il reste pour ce qui continue sans l'écran : une salle « Regarder ensemble », un film (image dans l'image, son seul), la
//! musique. Le tableau de bord y suit et y commande la lecture, un titre attendu y rejoint la file. La lecture finie, il se
//! ferme dans la minute.

use super::server_channel;
use crate::context::CoreContext;
use crate::host::TaskHandle;
use crate::watch_together::server::runtime as company;

/// Derrière, on regarde tant que ça joue si cela joue encore.
const STILL_PLAYING_MS: u64 = 60_000;

#[derive(Default)]
struct ChannelUse {
    /// L'app est derrière.
    away: bool,
    look: Option<TaskHandle>,
}

fn is_away(context: &CoreContext) -> bool {
    context.read_state(|channel: &ChannelUse| channel.away)
}

/// Quelque chose continue-t-il sans l'écran ?
fn needed(context: &CoreContext) -> bool {
    company::room(context).is_some()
        || crate::playback::session::plays(context)
        || crate::connectivity::cadence::music_plays(context)
}

fn settle(context: &CoreContext) {
    if let Some(look) = context.with_state(|channel: &mut ChannelUse| channel.look.take()) {
        look.cancel();
    }
    if !needed(context) {
        if is_away(context) {
            server_channel::stop(context);
        }
        return;
    }
    server_channel::start(context);
    if is_away(context) {
        let task = context.clone();
        let look = context.timers.after(STILL_PLAYING_MS, move || {
            // Ce regard a fait son temps : le suivant n'a pas à l'annuler.
            task.with_state(|channel: &mut ChannelUse| channel.look = None);
            settle(&task);
        });
        context.with_state(|channel: &mut ChannelUse| channel.look = Some(look));
    }
}

/// L'app passe derrière (`liveStop`), ou revient (`liveStart`).
pub(super) fn app_away(context: &CoreContext, away: bool) {
    context.with_state(|channel: &mut ChannelUse| channel.away = away);
    settle(context);
    if !away {
        server_channel::wake(context);
        company::app_back(context);
    }
}

/// La musique repart, l'app derrière (l'écran verrouillé, un casque) : le canal fermé pendant la pause se rouvre.
pub(crate) fn music_started(context: &CoreContext) {
    if is_away(context) {
        settle(context);
    }
}

/// Le serveur avait fermé le canal pour de bon (compte bloqué) ; revenu, il se rouvre pour qui s'en servait.
pub(crate) fn reopen(context: &CoreContext) {
    if !is_away(context) {
        server_channel::start(context);
    }
    settle(context);
}

/// Le serveur répond de nouveau (réseau revenu, base prête) : rouvrir sans attendre un recul monté jusqu'à trente secondes.
pub(crate) fn server_is_back(context: &CoreContext) {
    server_channel::retry(context);
}
