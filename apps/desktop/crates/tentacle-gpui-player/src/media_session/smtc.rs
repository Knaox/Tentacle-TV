//! Windows : les SystemMediaTransportControls (SMTC) de la fenêtre principale, par l'ABI WinRT
//! (`media_session_windows.cpp` de la coquille) — `ISystemMediaTransportControlsInterop::
//! GetForWindow`, l'appartement du fil principal tel que GPUI l'a posé (STA). SMTC appelle ses
//! évènements sur un fil de travail : ils n'y font qu'envoyer la commande sur le canal.
//! Hors d'une session (`activate` … `deactivate`) SMTC est éteint, sans abonnement : les touches
//! reviennent au système (Spotify, navigateur…).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use futures_channel::mpsc::UnboundedSender;
use windows::Foundation::{TimeSpan, TypedEventHandler, Uri};
use windows::Media::{
    MediaPlaybackStatus, MediaPlaybackType, PlaybackPositionChangeRequestedEventArgs, SystemMediaTransportControls,
    SystemMediaTransportControlsButton, SystemMediaTransportControlsButtonPressedEventArgs,
    SystemMediaTransportControlsTimelineProperties,
};
use windows::Storage::Streams::RandomAccessStreamReference;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::WinRT::ISystemMediaTransportControlsInterop;
use windows::core::{HSTRING, factory};

use super::hub::Backend;
use super::{Command, Controls, Kind, NowPlaying, Playback, Status};

pub(super) struct SmtcBackend {
    smtc: SystemMediaTransportControls,
    tx: UnboundedSender<Command>,
    /// Une commande en vol pendant `deactivate` ne part pas.
    live: Arc<AtomicBool>,
    tokens: Option<(i64, i64)>,
    controls: Controls,
}

fn log_failure(what: &str, err: &windows::core::Error) {
    eprintln!("[smtc] {what} : {:#010x}", err.code().0);
}

/// Les cent nanosecondes de WinRT.
fn span(ms: f64) -> TimeSpan {
    TimeSpan {
        Duration: (ms.max(0.0) * 10_000.0) as i64,
    }
}

fn command_of(button: SystemMediaTransportControlsButton) -> Option<Command> {
    // Pas de « bascule » dans SMTC : la touche lecture/pause arrive en Play ou en Pause selon
    // l'état donné.
    match button {
        SystemMediaTransportControlsButton::Play => Some(Command::Play),
        SystemMediaTransportControlsButton::Pause => Some(Command::Pause),
        SystemMediaTransportControlsButton::Stop => Some(Command::Stop),
        SystemMediaTransportControlsButton::Next => Some(Command::Next),
        SystemMediaTransportControlsButton::Previous => Some(Command::Previous),
        // Les touches d'avance et de recul (M-9) : 10 s, comme les commandes du lecteur.
        SystemMediaTransportControlsButton::FastForward => Some(Command::SeekBy(super::SKIP_MS)),
        SystemMediaTransportControlsButton::Rewind => Some(Command::SeekBy(-super::SKIP_MS)),
        _ => None,
    }
}

impl SmtcBackend {
    pub(super) fn open(hwnd: HWND, tx: UnboundedSender<Command>) -> Option<Self> {
        let opened = (|| -> windows::core::Result<SystemMediaTransportControls> {
            let interop = factory::<SystemMediaTransportControls, ISystemMediaTransportControlsInterop>()?;
            // SAFETY : la fenêtre principale vit tant que l'app.
            let smtc: SystemMediaTransportControls = unsafe { interop.GetForWindow(hwnd)? };
            // Rien à montrer tant qu'une source ne l'a pas demandé.
            smtc.SetIsEnabled(false)?;
            Ok(smtc)
        })();
        match opened {
            Ok(smtc) => Some(Self {
                smtc,
                tx,
                live: Arc::new(AtomicBool::new(false)),
                tokens: None,
                controls: Controls::default(),
            }),
            Err(err) => {
                log_failure("SMTC indisponible", &err);
                None
            }
        }
    }

    fn subscribe(&mut self) -> windows::core::Result<()> {
        let (tx, live) = (self.tx.clone(), self.live.clone());
        let buttons = TypedEventHandler::<
            SystemMediaTransportControls,
            SystemMediaTransportControlsButtonPressedEventArgs,
        >::new(move |_, args| {
            if let (Ok(args), true) = (args.ok(), live.load(Ordering::Acquire))
                && let Some(command) = command_of(args.Button()?)
            {
                let _ = tx.unbounded_send(command);
            }
            Ok(())
        });
        let (tx, live) = (self.tx.clone(), self.live.clone());
        let seeks = TypedEventHandler::<SystemMediaTransportControls, PlaybackPositionChangeRequestedEventArgs>::new(
            move |_, args| {
                if let (Ok(args), true) = (args.ok(), live.load(Ordering::Acquire)) {
                    let target = args.RequestedPlaybackPosition()?;
                    let _ = tx.unbounded_send(Command::Seek(target.Duration as f64 / 10_000.0));
                }
                Ok(())
            },
        );
        let button_token = self.smtc.ButtonPressed(&buttons)?;
        let seek_token = self.smtc.PlaybackPositionChangeRequested(&seeks)?;
        self.tokens = Some((button_token, seek_token));
        Ok(())
    }

    fn unsubscribe(&mut self) {
        if let Some((buttons, seeks)) = self.tokens.take() {
            let _ = self.smtc.RemoveButtonPressed(buttons);
            let _ = self.smtc.RemovePlaybackPositionChangeRequested(seeks);
        }
    }

    fn apply_controls(&self) -> windows::core::Result<()> {
        self.smtc.SetIsNextEnabled(self.controls.next)?;
        self.smtc.SetIsFastForwardEnabled(self.controls.seek)?;
        self.smtc.SetIsRewindEnabled(self.controls.seek)?;
        self.smtc.SetIsPreviousEnabled(self.controls.previous)
    }

    fn display(&self, kind: Kind, now: &NowPlaying) -> windows::core::Result<()> {
        let updater = self.smtc.DisplayUpdater()?;
        updater.ClearAll()?;
        match kind {
            Kind::Music => {
                updater.SetType(MediaPlaybackType::Music)?;
                let music = updater.MusicProperties()?;
                music.SetTitle(&HSTRING::from(&now.title))?;
                music.SetArtist(&HSTRING::from(&now.artist))?;
                if !now.album.is_empty() {
                    music.SetAlbumTitle(&HSTRING::from(&now.album))?;
                }
            }
            Kind::Video => {
                updater.SetType(MediaPlaybackType::Video)?;
                let video = updater.VideoProperties()?;
                video.SetTitle(&HSTRING::from(&now.title))?;
                // La série, « S01E02 ».
                video.SetSubtitle(&HSTRING::from(&now.artist))?;
            }
        }
        // La pochette : Windows la lit lui-même à son adresse (pas de copie en mémoire ici).
        if let Some(url) = now.artwork_url.as_deref().filter(|url| url.starts_with("http")) {
            match Uri::CreateUri(&HSTRING::from(url)).and_then(|uri| RandomAccessStreamReference::CreateFromUri(&uri)) {
                Ok(thumbnail) => updater.SetThumbnail(&thumbnail)?,
                Err(err) => log_failure("vignette refusée", &err),
            }
        }
        updater.Update()
    }

    fn timeline(&self, playback: &Playback) -> windows::core::Result<()> {
        let props = SystemMediaTransportControlsTimelineProperties::new()?;
        let end = playback.duration_ms.filter(|d| *d > 0.0).unwrap_or(0.0);
        props.SetStartTime(span(0.0))?;
        props.SetEndTime(span(end))?;
        props.SetPosition(span(playback.position_ms.clamp(0.0, end)))?;
        props.SetMinSeekTime(span(0.0))?;
        props.SetMaxSeekTime(span(if self.controls.seek { end } else { 0.0 }))?;
        self.smtc.UpdateTimelineProperties(&props)
    }
}

impl Backend for SmtcBackend {
    fn activate(&mut self) {
        self.live.store(true, Ordering::Release);
        let result = (|| -> windows::core::Result<()> {
            self.smtc.SetIsPlayEnabled(true)?;
            self.smtc.SetIsPauseEnabled(true)?;
            self.smtc.SetIsStopEnabled(true)?;
            self.apply_controls()?;
            self.subscribe()?;
            self.smtc.SetIsEnabled(true)
        })();
        if let Err(err) = result {
            log_failure("activation", &err);
        }
    }

    fn deactivate(&mut self) {
        self.live.store(false, Ordering::Release);
        self.unsubscribe();
        if let Ok(updater) = self.smtc.DisplayUpdater() {
            let _ = updater.ClearAll();
            let _ = updater.Update();
        }
        let _ = self.smtc.SetPlaybackStatus(MediaPlaybackStatus::Closed);
        // Les touches reviennent au système.
        let _ = self.smtc.SetIsEnabled(false);
    }

    fn set_now_playing(&mut self, kind: Kind, now: &NowPlaying) {
        if let Err(err) = self.display(kind, now) {
            log_failure("DisplayUpdater.Update", &err);
        }
    }

    fn set_playback(&mut self, playback: &Playback) {
        let status = match playback.status {
            Status::Playing => MediaPlaybackStatus::Playing,
            Status::Paused => MediaPlaybackStatus::Paused,
            Status::Stopped => MediaPlaybackStatus::Stopped,
        };
        let _ = self.smtc.SetPlaybackStatus(status);
        if playback.rate > 0.0 {
            let _ = self.smtc.SetPlaybackRate(playback.rate);
        }
        if let Err(err) = self.timeline(playback) {
            log_failure("ligne de temps", &err);
        }
    }

    fn set_controls(&mut self, controls: &Controls) {
        self.controls = *controls;
        let _ = self.apply_controls();
    }
}

impl Drop for SmtcBackend {
    fn drop(&mut self) {
        self.deactivate();
    }
}
