//! CE QUE LA SALLE ORDONNE au lecteur en place (`room`) : lire, s'arrêter, se poser, rattraper — et ce qu'un geste d'ici
//! lui demande.

use super::order::PlayerOrder;
use super::room::holder;
use super::seat::Seat;
use crate::context::CoreContext;
use crate::playback::overlay::PlaybackOverlayGesture;
use crate::playback::quality::TranscodeSeekRequest;
use crate::watch_together::drive::seat::{self, SeatView};
use crate::watch_together::drive::snapshot::PlayerCommand;
use crate::watch_together::playback_link::WtRemoteDismissal;

impl Seat {
    /// « Lecture », demandée : dans la salle, elle repart pour tous au même instant ; sinon, tout de suite.
    pub(super) fn play_asked(&self) {
        self.forget_the_cut();
        let snapshot = self.with(|session| session.room_snapshot(self.now())).flatten();
        let planned = self.holds_the_place() && seat::request_play(&self.context, snapshot.as_ref()) == Some(true);
        if !planned {
            self.before_the_stream(false);
            self.order(PlayerOrder::Play);
        }
    }

    /// « Pause », demandée : elle se fait tout de suite, et la salle l'apprend de ce que raconte le lecteur.
    pub(super) fn pause_asked(&self) {
        if !self.before_the_stream(true) {
            self.order(PlayerOrder::Pause);
        }
    }

    /// Rien n'est encore remis au lecteur : le film s'ouvrira en pause, ou non. Faux : il l'est déjà.
    fn before_the_stream(&self, paused: bool) -> bool {
        let early = self.with(|session| {
            let early = session.load.is_none();
            if early {
                session.join_paused = paused;
            }
            early
        });
        early == Some(true)
    }

    /// Un ordre de la salle.
    fn obey_the_room(&self, command: PlayerCommand) {
        let clock = self.clock();
        match command {
            PlayerCommand::Play | PlayerCommand::Pause => {
                let paused = command == PlayerCommand::Pause;
                self.with(|session| session.room.ordered_pause = Some((paused, clock)));
                self.order(if paused { PlayerOrder::Pause } else { PlayerOrder::Play });
            }
            PlayerCommand::SeekTo { seconds } => {
                let phone = self.with(|session| {
                    session.room.ordered_seek = true;
                    (session.on_a_phone(), session.offset())
                });
                match phone {
                    // Un téléphone montre l'attente d'un saut, et regroupe ceux d'une conversion.
                    Some((true, _)) => {
                        self.seek(TranscodeSeekRequest::To { to: seconds });
                    }
                    Some((false, offset)) => self.order(PlayerOrder::Seek {
                        seconds: (seconds - offset).max(0.0),
                    }),
                    None => {}
                }
            }
            PlayerCommand::SetRate { rate } => self.order(PlayerOrder::Rate { rate }),
            PlayerCommand::CancelAutoNext => self.overlay_step(Some(PlaybackOverlayGesture::RemoteNextDismiss)),
            // Le geste qui lève les restrictions d'un navigateur : rien pour ces lecteurs.
            PlayerCommand::PrimeGesture => {}
        }
    }
}

/// Un ordre de la salle au lecteur en place ; faux : aucune séance ne la tient, l'ordre est à l'app (évènement).
pub fn obey_room(context: &CoreContext, command: PlayerCommand) -> bool {
    let Some(id) = holder(context) else { return false };
    Seat::new(context, id).obey_the_room(command);
    true
}

/// Un autre membre a refusé un passage, ou la suite : elle se tait ici aussi. Faux : aucune séance en place.
pub fn dismissed_in_room(context: &CoreContext, dismissal: WtRemoteDismissal) -> bool {
    let Some(id) = holder(context) else { return false };
    let gesture = match dismissal {
        WtRemoteDismissal::Segment { segment_type } => PlaybackOverlayGesture::RemoteSegmentDismiss { segment_type },
        WtRemoteDismissal::Next => PlaybackOverlayGesture::RemoteNextDismiss,
    };
    Seat::new(context, id).overlay_step(Some(gesture));
    true
}

/// La salle a changé : ce lecteur est-il toujours sur son titre ?
pub fn room_changed(context: &CoreContext, view: SeatView) {
    let Some(id) = holder(context) else { return };
    let seat = Seat::new(context, id);
    let changed = seat.with(|session| {
        if session.on_a_phone() {
            session.in_group = view.active;
        }
        std::mem::replace(&mut session.room.on_item, view.on_group_item) != view.on_group_item
    });
    if changed == Some(true) {
        seat.tell();
    }
}
