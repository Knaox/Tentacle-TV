//! UN AUTRE COMPTE : la musique du premier s'arrête, et l'attend. De retour sur ce compte dans le même lancement, son
//! titre et sa file sont là, EN PAUSE, à leur place. L'app fermée pour de bon repart de zéro (29/10) : rien n'est écrit
//! sur l'appareil, le moteur vit aussi longtemps que le lancement — d'où aucune écriture pendant l'écoute.

use super::{MusicMoment, MusicVerdict, verdict};
use crate::context::CoreContext;
use crate::octave::js;
use crate::octave::player::Effect;
use crate::octave::player::shell::act;
use crate::octave::player::transport::clear;
use crate::octave::queue::{QueueState, current_item};
use crate::octave::state::OctaveState;
use crate::session::Session;
use crate::session::launch_mirror::owner;

/// Au plus tant de comptes gardés, les plus récents (`MAX_OWNERS` de `playerResumeStore.ts`).
const MAX_LEFT: usize = 4;

/// L'écoute d'un compte, telle qu'il l'a laissée.
pub struct LeftListening {
    owner: String,
    queue: QueueState,
    position_ms: f64,
}

fn owner_of(session: Option<&Session>) -> Option<String> {
    session.map(|session| {
        let view = session.view();
        owner(&view.server_url, &view.user_id)
    })
}

/// La séance va changer (`session::install`, AVANT qu'elle ne change : le dernier rapport d'écoute part encore au nom
/// du compte qui s'en va). Un jeton renouvelé n'est pas un autre compte.
pub(crate) fn session_changing(context: &CoreContext, next: Option<&Session>) {
    let scope = context.read_state(|octave: &OctaveState| octave.listening.scope);
    if verdict(scope, MusicMoment::AccountLeft) != MusicVerdict::Stop {
        return;
    }
    let from = owner_of(context.session.current().as_deref());
    let to = owner_of(next);
    if from == to {
        return;
    }
    act(context, |octave, fx, _, _| {
        if let Some(from) = from {
            put_away(octave, from);
        }
        if octave.player.snapshot.current.is_some() {
            clear(octave, fx);
        }
        octave.player.sources.forget_account();
        octave.book.set_kept([]);
        octave.listening.kept.forget();
        octave.listening.names = Default::default();
        octave.continuation.forget_account();
        octave.extension.forget_provider();
        octave.radio = Default::default();
        if let Some(to) = to {
            take_back(octave, &to);
        }
    });
    // Ses extensions, et ce qu'elles déclarent, peuvent différer.
    #[cfg(not(target_arch = "wasm32"))]
    crate::octave::client_fetch::agent::forget_manifests(context);
}

/// L'écoute en cours, gardée pour ce compte ; rien en cours : ce qu'il avait laissé ne vaut plus.
fn put_away(octave: &mut OctaveState, owner: String) {
    octave.listening.left.retain(|left| left.owner != owner);
    if octave.player.snapshot.current.is_none() || current_item(&octave.queue).is_none() {
        return;
    }
    let left = LeftListening {
        owner,
        queue: octave.queue.clone(),
        position_ms: octave.player.position.position_ms,
    };
    octave.listening.left.insert(0, left);
    octave.listening.left.truncate(MAX_LEFT);
}

/// L'écoute que ce compte avait laissée revient, en pause : le premier « Lecture » la lance à sa place.
fn take_back(octave: &mut OctaveState, owner: &str) {
    let Some(at) = octave.listening.left.iter().position(|left| left.owner == owner) else {
        return;
    };
    let left = octave.listening.left.remove(at);
    crate::octave::player::aside::set_aside(octave, left.queue, js::number(left.position_ms));
}

/// L'application fermée pour de bon (balayée) alors que le processus survit : la musique s'arrête, plus rien n'attend.
pub fn app_closed(octave: &mut OctaveState, fx: &mut Vec<Effect>) {
    octave.listening.left.clear();
    if octave.player.snapshot.current.is_some() {
        clear(octave, fx);
    }
}
