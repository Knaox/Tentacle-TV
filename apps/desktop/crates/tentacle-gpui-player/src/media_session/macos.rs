//! macOS : les touches média du clavier (F7 F8 F9, touches d'avance et de recul), le Centre de
//! contrôle et l'écran verrouillé, par `MPRemoteCommandCenter` + `MPNowPlayingInfoCenter`
//! (framework MediaPlayer, M-9 de la vague 4M). macOS route ces touches vers l'app « en lecture »
//! — celle qui a posé une fiche (`nowPlayingInfo`) et un état (`playbackState`) — tant qu'une autre
//! ne l'a pas reprise. Les gestionnaires (des blocs) sont appelés sur le fil principal : ils ne font
//! qu'envoyer la commande sur le canal, relu par le moyeu.
//!
//! Hors d'une session (`activate` … `deactivate`) : aucune cible, fiche effacée — les touches
//! reviennent aux autres apps (Musique, Spotify, un navigateur). Les touches de VOLUME restent au
//! système : MediaPlayer ne les voit pas.

use std::ptr::NonNull;

use block2::RcBlock;
use futures_channel::mpsc::UnboundedSender;
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::AnyObject;
use objc2::{class, msg_send};
use objc2_foundation::NSString;

use super::hub::Backend;
use super::{Command, Controls, Kind, NowPlaying, Playback, SKIP_MS, Status};

#[link(name = "MediaPlayer", kind = "framework")]
unsafe extern "C" {
    static MPMediaItemPropertyTitle: &'static NSString;
    static MPMediaItemPropertyArtist: &'static NSString;
    static MPMediaItemPropertyAlbumTitle: &'static NSString;
    static MPMediaItemPropertyPlaybackDuration: &'static NSString;
    static MPNowPlayingInfoPropertyElapsedPlaybackTime: &'static NSString;
    static MPNowPlayingInfoPropertyPlaybackRate: &'static NSString;
    static MPNowPlayingInfoPropertyDefaultPlaybackRate: &'static NSString;
    static MPNowPlayingInfoPropertyMediaType: &'static NSString;
    static MPMediaItemPropertyArtwork: &'static NSString;
}

/// `MPNowPlayingPlaybackState` (macOS seulement).
const STATE_PLAYING: isize = 1;
const STATE_PAUSED: isize = 2;
const STATE_STOPPED: isize = 3;
/// `MPNowPlayingInfoMediaType`.
const MEDIA_AUDIO: isize = 1;
const MEDIA_VIDEO: isize = 2;

/// Ce qu'une commande du système devient ; `event` : l'objet `MPRemoteCommandEvent` reçu.
type Translate = fn(NonNull<AnyObject>) -> Option<Command>;

/// Les commandes écoutées : leur accesseur sur `MPRemoteCommandCenter` et leur traduction.
const COMMANDS: &[(&str, Translate)] = &[
    ("togglePlayPauseCommand", |_| Some(Command::Toggle)),
    ("playCommand", |_| Some(Command::Play)),
    ("pauseCommand", |_| Some(Command::Pause)),
    ("stopCommand", |_| Some(Command::Stop)),
    ("nextTrackCommand", |_| Some(Command::Next)),
    ("previousTrackCommand", |_| Some(Command::Previous)),
    ("skipForwardCommand", |event| Some(Command::SeekBy(interval_ms(event)))),
    ("skipBackwardCommand", |event| {
        Some(Command::SeekBy(-interval_ms(event)))
    }),
    // Touche d'avance ou de recul TENUE : un saut au début de l'appui, rien au relâcher.
    ("seekForwardCommand", |event| {
        seek_begins(event).then_some(Command::SeekBy(SKIP_MS))
    }),
    ("seekBackwardCommand", |event| {
        seek_begins(event).then_some(Command::SeekBy(-SKIP_MS))
    }),
    ("changePlaybackPositionCommand", |event| {
        // SÛRETÉ : `positionTime` existe sur `MPChangePlaybackPositionCommandEvent`, seul type reçu ici.
        let seconds: f64 = unsafe { msg_send![event.as_ptr(), positionTime] };
        Some(Command::Seek(seconds * 1000.0))
    }),
];

fn interval_ms(event: NonNull<AnyObject>) -> f64 {
    // SÛRETÉ : `interval` existe sur `MPSkipIntervalCommandEvent`, seul type reçu par les sauts.
    let seconds: f64 = unsafe { msg_send![event.as_ptr(), interval] };
    if seconds > 0.0 { seconds * 1000.0 } else { SKIP_MS }
}

fn seek_begins(event: NonNull<AnyObject>) -> bool {
    // SÛRETÉ : `type` existe sur `MPSeekCommandEvent` ; 0 = `MPSeekCommandEventTypeBeginSeeking`.
    let kind: isize = unsafe { msg_send![event.as_ptr(), type] };
    kind == 0
}

/// L'accesseur `name` du centre des commandes (un singleton d'AppKit, vivant autant que l'app).
fn command(name: &str) -> *mut AnyObject {
    // SÛRETÉ : messages publics de MediaPlayer, sans argument ; les noms viennent de `COMMANDS`.
    unsafe {
        let center: *mut AnyObject = msg_send![class!(MPRemoteCommandCenter), sharedCommandCenter];
        match name {
            "togglePlayPauseCommand" => msg_send![center, togglePlayPauseCommand],
            "playCommand" => msg_send![center, playCommand],
            "pauseCommand" => msg_send![center, pauseCommand],
            "stopCommand" => msg_send![center, stopCommand],
            "nextTrackCommand" => msg_send![center, nextTrackCommand],
            "previousTrackCommand" => msg_send![center, previousTrackCommand],
            "skipForwardCommand" => msg_send![center, skipForwardCommand],
            "skipBackwardCommand" => msg_send![center, skipBackwardCommand],
            "seekForwardCommand" => msg_send![center, seekForwardCommand],
            "seekBackwardCommand" => msg_send![center, seekBackwardCommand],
            _ => msg_send![center, changePlaybackPositionCommand],
        }
    }
}

fn set_enabled(name: &str, enabled: bool) {
    let command = command(name);
    // SÛRETÉ : `MPRemoteCommand.enabled`, un booléen.
    unsafe {
        let _: () = msg_send![command, setEnabled: enabled];
    }
}

fn number(value: f64) -> Retained<AnyObject> {
    // SÛRETÉ : constructeur public de Foundation.
    unsafe { msg_send![class!(NSNumber), numberWithDouble: value] }
}

fn integer(value: isize) -> Retained<AnyObject> {
    // SÛRETÉ : constructeur public de Foundation.
    unsafe { msg_send![class!(NSNumber), numberWithInteger: value] }
}

fn info_center() -> *mut AnyObject {
    // SÛRETÉ : le singleton de MediaPlayer.
    unsafe { msg_send![class!(MPNowPlayingInfoCenter), defaultCenter] }
}

pub(super) struct NowPlayingBackend {
    tx: UnboundedSender<Command>,
    /// Les cibles posées (commande, cible rendue par `addTargetWithHandler:`), retirées à la fin.
    targets: Vec<(&'static str, *mut AnyObject)>,
    kind: Kind,
    now: NowPlaying,
    playback: Playback,
    controls: Controls,
    /// La pochette prête (`MPMediaItemArtwork`), pour l'adresse `artwork_for`.
    artwork: Option<(String, Retained<AnyObject>)>,
}

impl NowPlayingBackend {
    pub(super) fn new(tx: UnboundedSender<Command>) -> Self {
        Self {
            tx,
            targets: Vec::new(),
            kind: Kind::Video,
            now: NowPlaying::default(),
            playback: Playback::default(),
            controls: Controls::default(),
            artwork: None,
        }
    }

    fn apply_controls(&self) {
        for (name, _) in COMMANDS {
            let enabled = match *name {
                "nextTrackCommand" => self.controls.next,
                "previousTrackCommand" => self.controls.previous,
                "skipForwardCommand"
                | "skipBackwardCommand"
                | "seekForwardCommand"
                | "seekBackwardCommand"
                | "changePlaybackPositionCommand" => self.controls.seek,
                _ => true,
            };
            set_enabled(name, enabled);
        }
    }

    /// La fiche entière, reposée d'un coup (le moyeu n'appelle que sur un changement).
    fn publish(&self) {
        if self.targets.is_empty() {
            return;
        }
        autoreleasepool(|_| {
            // SÛRETÉ : un dictionnaire neuf (+1, rendu par `Retained`), des clés constantes de
            // MediaPlayer, des valeurs NSString / NSNumber ; le centre recopie le dictionnaire.
            unsafe {
                let info: Retained<AnyObject> = msg_send![class!(NSMutableDictionary), new];
                let put = |key: &NSString, value: &AnyObject| {
                    let _: () = msg_send![&*info, setObject: value, forKey: key];
                };
                put(MPMediaItemPropertyTitle, &NSString::from_str(&self.now.title));
                if !self.now.artist.is_empty() {
                    put(MPMediaItemPropertyArtist, &NSString::from_str(&self.now.artist));
                }
                if !self.now.album.is_empty() {
                    put(MPMediaItemPropertyAlbumTitle, &NSString::from_str(&self.now.album));
                }
                let media = if self.kind == Kind::Music {
                    MEDIA_AUDIO
                } else {
                    MEDIA_VIDEO
                };
                put(MPNowPlayingInfoPropertyMediaType, &integer(media));
                if let Some(duration) = self.playback.duration_ms.filter(|d| *d > 0.0) {
                    put(MPMediaItemPropertyPlaybackDuration, &number(duration / 1000.0));
                }
                put(
                    MPNowPlayingInfoPropertyElapsedPlaybackTime,
                    &number(self.playback.position_ms.max(0.0) / 1000.0),
                );
                let playing = self.playback.status == Status::Playing;
                put(
                    MPNowPlayingInfoPropertyPlaybackRate,
                    &number(if playing { self.playback.rate } else { 0.0 }),
                );
                put(MPNowPlayingInfoPropertyDefaultPlaybackRate, &number(1.0));
                if let Some((url, artwork)) = &self.artwork
                    && self.now.artwork_url.as_deref() == Some(url.as_str())
                {
                    put(MPMediaItemPropertyArtwork, artwork);
                }
                let center = info_center();
                let _: () = msg_send![center, setNowPlayingInfo: &*info];
                let state = match self.playback.status {
                    Status::Playing => STATE_PLAYING,
                    Status::Paused => STATE_PAUSED,
                    Status::Stopped => STATE_STOPPED,
                };
                let _: () = msg_send![center, setPlaybackState: state];
            }
        });
    }
}

impl Backend for NowPlayingBackend {
    fn activate(&mut self) {
        if !self.targets.is_empty() {
            return;
        }
        for (name, translate) in COMMANDS {
            let (tx, translate) = (self.tx.clone(), *translate);
            let handler = RcBlock::new(move |event: *mut AnyObject| -> isize {
                if let Some(command) = NonNull::new(event).and_then(translate) {
                    let _ = tx.unbounded_send(command);
                }
                0 // MPRemoteCommandHandlerStatusSuccess
            });
            let command = command(name);
            // SÛRETÉ : le centre COPIE le bloc et garde la cible rendue (un objet qu'il retient) ;
            // elle ne sert qu'à `removeTarget:`, sur le même fil.
            let target: *mut AnyObject = unsafe { msg_send![command, addTargetWithHandler: &*handler] };
            self.targets.push((name, target));
        }
        // Le saut des touches d'avance et de recul : 10 s, comme les commandes du lecteur.
        autoreleasepool(|_| {
            // SÛRETÉ : `preferredIntervals` prend un NSArray de NSNumber.
            unsafe {
                let ten = number(SKIP_MS / 1000.0);
                let intervals: Retained<AnyObject> = msg_send![class!(NSArray), arrayWithObject: &*ten];
                for name in ["skipForwardCommand", "skipBackwardCommand"] {
                    let _: () = msg_send![command(name), setPreferredIntervals: &*intervals];
                }
            }
        });
        self.apply_controls();
        self.publish();
    }

    fn deactivate(&mut self) {
        for (name, target) in self.targets.drain(..) {
            // SÛRETÉ : la cible rendue par `addTargetWithHandler:` sur cette même commande.
            unsafe {
                let _: () = msg_send![command(name), removeTarget: target];
            }
        }
        // SÛRETÉ : effacer la fiche (`nil`) rend les touches aux autres apps.
        unsafe {
            let center = info_center();
            let _: () = msg_send![center, setNowPlayingInfo: std::ptr::null::<AnyObject>()];
            let _: () = msg_send![center, setPlaybackState: STATE_STOPPED];
        }
    }

    fn set_now_playing(&mut self, kind: Kind, now: &NowPlaying) {
        self.kind = kind;
        self.now = now.clone();
        self.publish();
    }

    fn set_playback(&mut self, playback: &Playback) {
        self.playback = *playback;
        self.publish();
    }

    fn set_controls(&mut self, controls: &Controls) {
        self.controls = *controls;
        if !self.targets.is_empty() {
            self.apply_controls();
        }
    }

    fn set_artwork(&mut self, url: &str, bytes: &[u8]) {
        self.artwork = super::macos_artwork::artwork_of(bytes).map(|artwork| (url.to_owned(), artwork));
        self.publish();
    }
}
