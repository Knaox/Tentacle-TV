//! LES CHOIX DE PISTES. Une piste du fichier se change DANS le lecteur, sans renégocier le flux ; un sous-titre texte se
//! charge à part ; une image s'incruste côté serveur quand le flux est converti — ou quand le lecteur du système, qui ne
//! les rend pas, lit.

use super::load::{drawn_subtitle, image_subtitle, source_tracks, subtitle_of};
use super::negotiate::tracking;
use super::order::{PlayerAudioPick, PlayerEngine, PlayerOrder, PlayerSubtitle};
use super::report::{PlayerListedTrack, PlayerTracks};
use super::reports::Dispatch;
use super::seat::Seat;
use super::state::Session;
use crate::playback::tracks::native::{AudioSwitch, NativeTrack, SubtitleSwitch, audio_switch, subtitle_switch};
use crate::playback::watch::WatchItem;

/// Les pistes INTERNES que le lecteur liste (un fichier chargé à part n'en est pas).
fn listed(tracks: &[PlayerListedTrack]) -> Vec<NativeTrack> {
    let inside = tracks.iter().filter(|track| track.file.is_none());
    inside
        .map(|track| NativeTrack {
            id: track.id.clone(),
            lang: track.language.clone(),
        })
        .collect()
}

fn audio_choice(watch: &WatchItem, direct: bool, index: f64, tracks: &PlayerTracks) -> AudioSwitch {
    audio_switch(
        direct,
        index,
        &source_tracks(&watch.audio_tracks),
        &listed(&tracks.audio),
    )
}

fn subtitle_choice(watch: &WatchItem, direct: bool, index: Option<f64>, session: &Session) -> SubtitleSwitch {
    let tracks = &session.tracks;
    // Le lecteur donne sa liste au chargement du fichier : une piste au moins, toujours.
    let known = session.facts.started || !tracks.audio.is_empty() || !tracks.subtitles.is_empty();
    subtitle_switch(
        direct,
        index,
        &source_tracks(&watch.subtitle_tracks),
        &listed(&tracks.subtitles),
        known,
    )
}

/// La piste, avec son rang pour le lecteur du système.
fn pick(watch: &WatchItem, index: f64, id: String) -> PlayerAudioPick {
    let position = watch.audio_tracks.iter().position(|track| track.index == index);
    PlayerAudioPick {
        index: Some(index),
        id: Some(id),
        position: position.and_then(|at| u32::try_from(at).ok()),
    }
}

/// Ce qu'un choix demande.
enum Change {
    Nothing,
    Order(PlayerOrder),
    /// Le flux se renégocie à cette position.
    Reopen(f64),
}

impl Seat {
    /// Lecture directe : les pistes ont été posées PAR LE RANG à l'ouverture. Le lecteur les ayant listées, elles se
    /// relient par la langue — et rien n'est renvoyé si la piste est déjà la bonne (une piste reposée vide la réserve
    /// de mpv).
    pub(super) fn settle_tracks(&self) {
        let orders = self.with(|session| {
            let ready = session.facts.started && session.kept.is_none() && session.player() == PlayerEngine::Mpv;
            let direct = session.stream.as_ref().is_some_and(|stream| stream.is_direct_play);
            if session.settled || !ready || !direct {
                return Vec::new();
            }
            let Some(watch) = session.watch().cloned() else {
                return Vec::new();
            };
            session.settled = true;
            let mut orders = Vec::new();
            if let Some(index) = session.audio
                && let AudioSwitch::Native { id } = audio_choice(&watch, true, index, &session.tracks)
                && session.tracks.audio_on.as_ref() != Some(&id)
            {
                let pick = pick(&watch, index, id);
                orders.push(PlayerOrder::Audio { pick });
            }
            if let Some(subtitle) = subtitle_of(&subtitle_choice(&watch, true, session.subtitle, session))
                && subtitle != session.tracks.subtitle_on
            {
                orders.push(PlayerOrder::Subtitle { subtitle });
            }
            orders
        });
        for order in orders.unwrap_or_default() {
            self.order(order);
        }
    }

    fn change(&self, change: Option<Change>) {
        match change {
            Some(Change::Order(order)) => self.order(order),
            Some(Change::Reopen(at)) => self.reopen(at),
            Some(Change::Nothing) | None => {}
        }
        self.tell();
    }

    /// Une autre piste audio : le lecteur en change lui-même quand il lit le fichier tel quel ; sinon le flux se
    /// renégocie à la position courante.
    pub(super) fn choose_audio(&self, index: f64) {
        if self.with(|session| session.kept.is_some()) == Some(true) {
            return self.choose_kept_audio(index);
        }
        let mut described = None;
        let change = self.with(|session| {
            session.audio = Some(index);
            let at = session.resting_place();
            let (Some(stream), Some(watch)) = (session.stream.clone(), session.watch().cloned()) else {
                return Change::Reopen(at);
            };
            // Une télé ne change pas de piste d'elle-même : son flux se refait.
            if session.player() == PlayerEngine::Cast {
                return Change::Reopen(at);
            }
            match audio_choice(&watch, stream.is_direct_play, index, &session.tracks) {
                AudioSwitch::Native { id } => {
                    // Jellyfin apprend la piste jouée (son tableau de bord la montre).
                    described = Some(tracking(&stream, &watch.item_id, Some(index)));
                    let pick = pick(&watch, index, id);
                    Change::Order(PlayerOrder::Audio { pick })
                }
                AudioSwitch::Renegotiate => Change::Reopen(at),
            }
        });
        self.change(change);
        if let Some(props) = described {
            self.post(Dispatch::Describe(Box::new(props)));
        }
    }

    /// Un autre sous-titre, ou aucun : la piste du fichier, sinon le fichier à part. Une IMAGE sur un flux converti
    /// s'incruste — le flux se renégocie, comme pour la retirer.
    pub(super) fn show_subtitle(&self, index: Option<f64>) {
        if self.with(|session| session.kept.is_some()) == Some(true) {
            return self.show_kept_subtitle(index);
        }
        let change = self.with(|session| {
            let previous = std::mem::replace(&mut session.subtitle, index);
            let (Some(stream), Some(watch)) = (session.stream.clone(), session.watch().cloned()) else {
                return Change::Nothing;
            };
            let direct = stream.is_direct_play;
            let was_image = image_subtitle(&watch, previous).is_some();
            let at = session.resting_place();
            if session.player() == PlayerEngine::Cast {
                return Change::Reopen(at);
            }
            if session.player() == PlayerEngine::System {
                // Le lecteur du système ne rend aucune image : le serveur la grave, ou cesse de la graver.
                if was_image || image_subtitle(&watch, index).is_some() {
                    return Change::Reopen(at);
                }
                let subtitle = drawn_subtitle(&watch, index);
                return Change::Order(PlayerOrder::Subtitle { subtitle });
            }
            match subtitle_choice(&watch, direct, index, session) {
                SubtitleSwitch::BurnIn { .. } => Change::Reopen(at),
                _ if !direct && was_image => Change::Reopen(at),
                switch => match subtitle_of(&switch) {
                    Some(subtitle) => Change::Order(PlayerOrder::Subtitle { subtitle }),
                    None => Change::Nothing,
                },
            }
        });
        self.change(change);
    }

    /// Aucun sous-titre, et le flux rouvert (un échec d'incrustation).
    pub(super) fn drop_subtitle(&self) {
        self.with(|session| {
            session.subtitle = None;
            session.tracks.subtitle_on = PlayerSubtitle::Off;
        });
    }
}
