//! LA SÉANCE DE LECTURE. Une app ouvre un titre, puis fait deux choses : elle EXÉCUTE les ordres reçus et RACONTE ce que
//! fait son lecteur. Tout le reste se décide ici — le titre (gardé sur l'appareil, ou chez Jellyfin), où il commence, la
//! négociation du flux et ses renégociations, les pistes, la qualité et « Auto », le suivi rapporté à Jellyfin, la panne,
//! les échecs et leurs gestes, les passages à sauter, la suite, « Vous regardez encore ? ».
//!
//! ```text
//! openSession ─▶ évènement `session` : item · state · order(load) ─▶ le lecteur ouvre
//! sessionReport ◀─ facts, tracks, notices (première image, saut, pause, fin)
//! sessionGesture ◀─ piste, sous-titre, qualité, réessayer…
//! closeSession ─▶ rend la main quand le dernier rapport est remis
//! ```
//!
//! - `setup`, `order`, `report`, `gesture`, `view` : le contrat ;
//! - `state`, `seat` : ce que la séance retient, et sa poignée ;
//! - `opening`, `ahead`, `negotiate`, `load`, `choice`, `falls` : l'ouverture, le lecteur choisi et ses replis ;
//! - `quality`, `link`, `aside` : « Auto », le débit du lien, sa mesure ;
//! - `tracks`, `lines`, `remember`, `kept`, `kept_tracks` : les pistes, leurs mots, le choix retenu, un titre gardé ;
//! - `hear`, `reports`, `mend` : ce que le lecteur raconte, son suivi, un « vu » à défaire ;
//! - `outage`, `outage_gate`, `problem`, `fault`, `probe` : la panne et les échecs ;
//! - `leftover` : la conversion d'une app tuée en pleine lecture ;
//! - `wait`, `stuck`, `away`, `cast` : ce qu'un téléphone vit de plus — attendre, passer derrière, diffuser ;
//! - `room`, `room_orders` : le lecteur dans une salle « Regarder ensemble » ;
//! - `presence`, `overlay` : « Vous regardez encore ? », les passages et la suite.

mod ahead;
mod aim;
mod aside;
mod away;
mod cast;
mod choice;
mod falls;
mod fault;
mod gesture;
mod hear;
mod kept;
mod kept_tracks;
mod leftover;
mod lines;
mod link;
mod load;
mod mend;
mod negotiate;
mod opening;
mod order;
mod outage;
mod outage_gate;
mod overlay;
mod presence;
mod probe;
mod problem;
mod quality;
mod remember;
mod report;
mod reports;
mod room;
mod room_orders;
mod seat;
mod setup;
mod state;
mod stuck;
#[cfg(test)]
mod tests;
mod tracks;
mod view;
mod wait;

pub use gesture::PlayerGesture;
pub use leftover::free_leftover;
pub use order::{
    PlayerAudioPick, PlayerEngine, PlayerLoad, PlayerOrder, PlayerStreamKind, PlayerSubtitle, PlayerSubtitleFile,
};
pub use report::{
    PlayerFacts, PlayerFault, PlayerListedTrack, PlayerNotice, PlayerPhase, PlayerReport, PlayerSample, PlayerTracks,
};
pub use room_orders::{dismissed_in_room, obey_room, room_changed};
pub use setup::{MobileSystem, PlayerDevice, PlayerNeighbours, PlayerSetup, PlayerTarget, PlayerTrackWords};
pub use view::{
    PlayerExit, PlayerKept, PlayerOpening, PlayerPresence, PlayerQuality, PlayerSessionNews, PlayerSessionReading,
    PlayerSessionState,
};
pub use wait::PlayerWaiting;

use seat::Seat;
use state::{PlayerSessions, Session};

use crate::context::CoreContext;
use crate::library::health::outage::JellyfinHealthState;
use crate::playback::watch::WatchItem;

/// Prépare la lecture d'un titre visé ; rend le titre dès qu'il est là (`None` : gardé, sans flux, ou illisible).
pub async fn aim(context: &CoreContext, target: PlayerTarget, setup: PlayerSetup) -> Option<Box<WatchItem>> {
    let item = ahead::aim(context, target, setup).await?;
    Some(Box::new(WatchItem::clone(&item)))
}

/// Ouvre une séance et rend son numéro ; la suite arrive par l'évènement `session`.
pub fn open(
    context: &CoreContext,
    target: PlayerTarget,
    setup: PlayerSetup,
    neighbours: Option<PlayerNeighbours>,
) -> u32 {
    let session = Session::new(target.clone(), setup, neighbours);
    let id = context.with_state(|sessions: &mut PlayerSessions| {
        sessions.last += 1;
        sessions.open.insert(sessions.last, session);
        sessions.last
    });
    let seat = Seat::new(context, id);
    seat.take_the_place();
    seat.arm_outage();
    seat.follow_presence();
    seat.follow_passages();
    let opening = seat.clone();
    seat.spawn(async move {
        opening.tell();
        opening.run(target).await;
    });
    id
}

pub fn report(context: &CoreContext, session: u32, report: PlayerReport) {
    Seat::new(context, session).hear(report);
}

pub fn gesture(context: &CoreContext, session: u32, gesture: PlayerGesture) {
    Seat::new(context, session).gesture(gesture);
}

/// Un banc, le menu de débogage : Jellyfin passe à cet état pour cette séance.
pub fn simulate_health(context: &CoreContext, session: u32, state: JellyfinHealthState) {
    Seat::new(context, session).simulate_health(state);
}

/// Relit tout ce qui vaut encore ; `None` : la séance est fermée.
pub fn read(context: &CoreContext, session: u32) -> Option<PlayerSessionReading> {
    let seat = Seat::new(context, session);
    let direct = seat.direct();
    seat.with(|session| PlayerSessionReading {
        item: session.watch().map(|watch| Box::new(WatchItem::clone(watch))),
        state: session.view(direct),
        load: session.load.as_ref().map(|load| Box::new(PlayerLoad::clone(load))),
        overlay: session.passages.view.clone(),
        presence: session.presence.shown,
    })
}

/// Ferme la séance : la dernière position, l'arrêt, la progression d'un titre gardé. Rend la main quand tout est remis —
/// une app qui se quitte l'attend, sinon la position de reprise se perd. `next` : un autre titre s'ouvre dans ce lecteur.
pub async fn close(context: &CoreContext, session: u32, next: bool) {
    let seat = Seat::new(context, session);
    let ends = seat.with(|session| {
        session.negotiation += 1;
        session.outage.stop();
        session.waits.stop();
        session.away.stop();
        session.room.stop();
        session.closed = true;
    });
    if ends.is_none() {
        return;
    }
    seat.leave_the_place(next);
    seat.remember_presence();
    seat.forget_passages();
    seat.report_end();
    seat.finish_kept().await;
    seat.delivered().await;
    seat.mend_played();
    context.with_state(|sessions: &mut PlayerSessions| sessions.open.remove(&session));
}
