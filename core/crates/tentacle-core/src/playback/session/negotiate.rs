//! NÉGOCIER le flux d'un titre et le remettre au lecteur — à l'ouverture, à chaque changement de qualité, de piste
//! incrustée ou de version, après une coupure. La lecture d'avant est d'abord arrêtée côté Jellyfin.

use std::rc::Rc;

use super::ahead::Groundwork;
use super::cast::{UNREACHABLE, load_for_the_tv};
use super::link;
use super::load::{Handing, image_subtitle};
use super::order::PlayerEngine;
use super::quality::{Tier, cap_for, drop_of, ladder_of};
use super::reports::Dispatch;
use super::seat::Seat;
use super::setup::PlayerDevice;
use super::state::{Refused, Session};
use super::view::PlayerOpening;
use crate::connectivity::{self, ConnectivityIntent};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::playback::device::{PlaybackRefusal, PlaybackRights};
use crate::playback::open::{
    NativeStreamOptions, PlaybackOpenFailure, PlaybackOpenInput, PlaybackOpenOutcome, PlaybackOpening, open_playback,
};
use crate::playback::profile::{MobileProfile, PlaybackProfileRequest};
use crate::playback::tracking::TrackingPlaybackProps;
use crate::playback::watch::WatchItem;

const TICKS_PER_SECOND: f64 = 10_000_000.0;

/// Ce qu'on demande à Jellyfin : la même demande vaut la même réponse (`ahead`).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct OpenRequest {
    pub item_id: String,
    pub version: Option<String>,
    pub audio: Option<f64>,
    /// Le sous-titre demandé, et s'il est une IMAGE : elle seule entre dans la négociation.
    pub subtitle: Option<f64>,
    pub image: Option<f64>,
    pub start: f64,
    pub tier: Option<Tier>,
    pub engine: PlayerEngine,
    /// Aucune lecture directe : une conversion que tout lecteur lit.
    pub convert: bool,
}

/// La négociation : le profil de CE lecteur, et ce qu'il veut lire.
pub(super) async fn open(
    context: &CoreContext,
    device: PlayerDevice,
    watch: &WatchItem,
    request: &OpenRequest,
    rights: Option<PlaybackRights>,
) -> Result<PlaybackOpening, Refused> {
    // Une télé ne lit presque rien tel quel : sans le droit de convertir, autant le dire avant de lui parler.
    if request.engine == PlayerEngine::Cast && rights.is_some_and(|rights| !rights.video_transcoding) {
        return Err(Refused::Answer(PlaybackOpenFailure::Refusal {
            refusal: PlaybackRefusal::ConversionNotAllowed,
        }));
    }
    let input = PlaybackOpenInput {
        item_id: request.item_id.clone(),
        profile: profile_of(device, watch, request),
        media_source_id: request.version.clone(),
        audio_stream_index: request.audio,
        subtitle_stream_index: request.image,
        start_time_ticks: (request.start > 0.0).then(|| (request.start * TICKS_PER_SECOND).round()),
        max_streaming_bitrate: request.tier.map(|tier| tier.bitrate),
        max_width: None,
        max_height: request.tier.and_then(|tier| tier.height),
        force_transcode: request.convert,
        restart: None,
        rights,
        native: native_options(device, request),
    };
    match open_playback(context, input).await {
        Ok(PlaybackOpenOutcome::Opened(opening)) => Ok(*opening),
        Ok(PlaybackOpenOutcome::Failed(failure)) => Err(Refused::Answer(failure)),
        Err(Refusal(code)) => Err(Refused::Code(code)),
    }
}

fn profile_of(device: PlayerDevice, watch: &WatchItem, request: &OpenRequest) -> PlaybackProfileRequest {
    match device {
        _ if request.engine == PlayerEngine::Cast => PlaybackProfileRequest::Cast,
        PlayerDevice::Desktop => PlaybackProfileRequest::Mpv,
        PlayerDevice::Mobile {
            system, av1_hardware, ..
        } => {
            let audio = watch
                .audio_tracks
                .iter()
                .find(|track| Some(track.index) == request.audio);
            PlaybackProfileRequest::Mobile(MobileProfile {
                system,
                engine: request.engine,
                av1_hardware,
                source_audio_codec: audio.and_then(|track| track.codec.clone()),
            })
        }
    }
}

/// Ce qu'un téléphone demande de plus à l'adresse d'une conversion : les textes hors du manifeste (l'app les montre
/// elle-même), et le jeton dans l'adresse pour AirPlay.
fn native_options(device: PlayerDevice, request: &OpenRequest) -> Option<NativeStreamOptions> {
    match device {
        PlayerDevice::Desktop => None,
        PlayerDevice::Mobile { .. } => Some(NativeStreamOptions {
            manifest_subtitles: Some(false),
            // L'adresse suffit à elle seule : ni en-tête à poser, ni session à prêter à AirPlay ou à une télé.
            token_in_proxy_url: true,
            subtitle_stream_index: request.subtitle,
        }),
    }
}

/// La description de la lecture, pour le suivi de Jellyfin.
pub(super) fn tracking(opening: &PlaybackOpening, item_id: &str, audio: Option<f64>) -> TrackingPlaybackProps {
    TrackingPlaybackProps {
        item_id: Some(item_id.to_owned()),
        media_source_id: opening.media_source_id.clone(),
        is_direct_play: opening.is_direct_play,
        is_direct_stream: Some(opening.is_direct_stream),
        play_session_id: opening.play_session_id.clone(),
        audio_stream_index: audio.unwrap_or(0.0),
        subtitle_stream_index: None,
        edges_only: None,
    }
}

/// Ce qu'une négociation emporte de la séance.
struct Asked {
    number: u64,
    watch: Rc<WatchItem>,
    auto: bool,
    request: OpenRequest,
    device: PlayerDevice,
    rights: Option<PlaybackRights>,
    renegotiation: bool,
    /// Ce n'est pas la première négociation de cette séance : on recommence, après une coupure ou un échec.
    again: bool,
}

impl Session {
    /// Commence une négociation à partir de `start` secondes de film ; rien sans titre, ni pour un titre gardé.
    fn ask(&mut self, start: f64) -> Option<Asked> {
        let watch = self.watch()?.clone();
        if self.kept.is_some() {
            return None;
        }
        self.negotiation += 1;
        let renegotiation = self.opening == PlayerOpening::Ready;
        self.opening = PlayerOpening::Pending;
        Some(Asked {
            number: self.negotiation,
            auto: self.auto,
            request: OpenRequest {
                item_id: watch.item_id.clone(),
                version: self.version.clone().or_else(|| watch.media_source_id.clone()),
                audio: self.audio,
                subtitle: self.subtitle,
                image: image_subtitle(&watch, self.subtitle),
                start,
                tier: self.tier,
                engine: self.engine.chosen(),
                convert: self.engine.convert,
            },
            device: self.setup.device,
            rights: self.engine.rights,
            renegotiation,
            again: self.negotiation > 1,
            watch,
        })
    }

    /// Où l'on en est, pour rouvrir au même endroit : la position du lecteur, sinon le départ de cette ouverture.
    pub fn resting_place(&self) -> f64 {
        let opened = || self.load.as_ref().map(|load| load.start_seconds + load.offset_seconds);
        self.position().or_else(opened).unwrap_or(0.0)
    }
}

impl Seat {
    /// (Re)négocie le flux à partir de `start` secondes, puis le remet au lecteur.
    pub(super) fn reopen(&self, start: f64) {
        self.reopen_with(start, None);
    }

    /// La même chose, avec ce qui a déjà été demandé d'avance : ce qui vaut encore n'est pas redemandé.
    pub(super) fn reopen_with(&self, start: f64, ahead: Option<Rc<Groundwork>>) {
        let Some(asked) = self.with(|session| session.ask(start)).flatten() else {
            return;
        };
        self.tell();
        let seat = self.clone();
        self.spawn(async move { seat.negotiate(asked, ahead).await });
    }

    fn is_current(&self, number: u64) -> bool {
        self.with(|session| session.negotiation == number) == Some(true)
    }

    /// On RECOMMENCE alors que la veille du réseau nous croit hors ligne : on va voir. Sans cela, la demande serait
    /// refusée d'ici même, le serveur revenu — la veille, prudente, le confirme quelques secondes après.
    pub(super) async fn look_again(&self) {
        if connectivity::offline_now(&self.context) {
            let _ = connectivity::handle(&self.context, ConnectivityIntent::Retry).await;
        }
    }

    async fn negotiate(&self, asked: Asked, ahead: Option<Rc<Groundwork>>) {
        let context = &self.context;
        if asked.again {
            self.look_again().await;
        }
        if asked.renegotiation {
            self.report(Dispatch::Stop).await;
        }
        // « Auto » : le plafond d'après le débit CONNU de ce lien, sans attendre sa mesure (`link`, `aside`).
        let known = link::known(context).await;
        let cap = match &ahead {
            Some(work) => work.cap,
            None if asked.auto => cap_for(known, &asked.watch.item),
            None => None,
        };
        let request = OpenRequest {
            tier: match cap {
                Some(cap) => Tier::of(&cap.preset),
                None => asked.request.tier,
            },
            ..asked.request
        };
        let ready = ahead
            .filter(|work| work.request == request)
            .map(|work| work.opening.clone());
        let outcome = match ready {
            Some(opening) => Ok(opening),
            None => open(context, asked.device, &asked.watch, &request, asked.rights).await,
        };
        let opening = match outcome {
            Ok(opening) => Rc::new(opening),
            Err(refused) => return self.refused(asked.number, cap, refused),
        };
        let props = tracking(&opening, &asked.watch.item_id, request.audio);
        self.report(Dispatch::Describe(Box::new(props))).await;
        if !self.is_current(asked.number) {
            return;
        }
        let load = self.with(|session| {
            session.load_of(Handing {
                watch: &asked.watch,
                opening: &opening,
                start: request.start,
                engine: request.engine,
                audio: request.audio,
                subtitle: request.subtitle,
                known,
                reopening: asked.renegotiation,
            })
        });
        let Some(mut load) = load else { return };
        if load.engine == PlayerEngine::Cast {
            let container = opening
                .media_source
                .get("Container")
                .and_then(serde_json::Value::as_str);
            let Some(theirs) = load_for_the_tv(context, load, container) else {
                return self.refused(asked.number, cap, Refused::Code(UNREACHABLE));
            };
            load = theirs;
        }
        self.hand_over(load);
        self.with(|session| {
            session.cap = cap;
            session.ladder = session.engine.offered(ladder_of(&opening.media_source));
            session.drop = drop_of(asked.auto, cap, &asked.watch.item, &opening);
            session.stream = Some(opening);
            session.opening = PlayerOpening::Ready;
            session.refused = None;
        });
        self.follow_dry();
        self.tell();
    }

    /// Jellyfin, les droits ou le moteur disent non : l'échec passe au diagnostic.
    fn refused(&self, number: u64, cap: Option<super::quality::AutoCap>, refused: Refused) {
        if !self.is_current(number) {
            return;
        }
        self.with(|session| {
            session.cap = cap;
            session.opening = PlayerOpening::Failed;
            session.refused = Some(refused);
        });
        self.watch_failures();
        self.tell();
    }
}
