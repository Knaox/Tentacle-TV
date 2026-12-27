//! LES ORDRES DU MOTEUR, joués par le lecteur. Un flux qui remplace celui du même titre garde sa dernière image à
//! l'écran ; l'image qui s'ouvre à toute la fenêtre gagne sa place avant que le film ne se charge.

use std::sync::Arc;
use std::time::Duration;

use gpui::{AsyncApp, Context, FutureExt, RenderImage, WeakEntity};
use tentacle_client::{PlayerLoad, PlayerOrder, PlayerStreamKind, PlayerSubtitle};
use tentacle_core::playback::engines::seek_landing::BACKOFF_OPTION;
use tentacle_gpui_kit::images;

use super::step;
use super::tell::Told;
use super::watch::WatchSession;
use crate::chrome::still::give_back;
use crate::contract::{ExternalSubtitle, LoadRequest, PlayerTrackId, SeekMode, StreamKind, SubtitleChoice};
use crate::video::mpv::trace;
use crate::video::{RESERVE_OPTION, driver_lock};

/// Le plus long qu'on attende la dernière image : au-delà, on rouvre sans elle.
const STILL_WAIT: Duration = Duration::from_millis(160);
/// Sa largeur, en pixels.
const STILL_WIDTH: usize = 1920;

/// L'image du film à cet instant, prise d'un autre fil ; rien si aucune n'a encore été montrée.
async fn last_frame(session: &WeakEntity<WatchSession>, cx: &mut AsyncApp) -> Option<Arc<RenderImage>> {
    let take = session.update(cx, |session, cx| {
        let player = session.player.read(cx);
        player.state().started.then(|| player.frame_aside()).flatten()
    });
    let take = take.ok().flatten()?;
    let executor = cx.background_executor().clone();
    let shot = executor.spawn(async move { take().map(|shot| shot.small(STILL_WIDTH)) });
    let (width, height, pixels) = shot.with_timeout(STILL_WAIT, &executor).await.ok().flatten()?;
    images::render_image_from_bgra(width, height, pixels)
}

fn choice_of(subtitle: PlayerSubtitle) -> SubtitleChoice {
    match subtitle {
        PlayerSubtitle::Off => SubtitleChoice::Off,
        PlayerSubtitle::Track { id } => SubtitleChoice::Embedded(PlayerTrackId(id)),
        PlayerSubtitle::File { key } => SubtitleChoice::External(key),
    }
}

/// Le flux du moteur, en demande pour mpv : sa réserve arrière se compte d'après son débit, son recul et sa réserve de
/// départ sont ceux que le moteur dit.
fn request_of(load: PlayerLoad) -> LoadRequest {
    let hls = load.kind == PlayerStreamKind::Hls;
    let mut engine_options = crate::video::open_options(load.bitrate, hls);
    for (_, value) in engine_options.iter_mut().filter(|(name, _)| name == BACKOFF_OPTION) {
        *value = load.seek_backoff_seconds.to_string();
    }
    if let Some(reserve) = load.reserve_seconds {
        engine_options.push((RESERVE_OPTION.to_owned(), reserve.to_string()));
    }
    let files = load.files.into_iter().map(|file| ExternalSubtitle {
        key: file.key,
        url: file.url,
        codec: file.codec,
        language: file.language,
        label: file.label,
        forced: file.forced,
    });
    LoadRequest {
        url: load.url,
        kind: match load.kind {
            PlayerStreamKind::Hls => StreamKind::Hls,
            PlayerStreamKind::File => StreamKind::Progressive,
            PlayerStreamKind::Kept => StreamKind::Local,
        },
        start_seconds: load.start_seconds,
        start_paused: load.start_paused,
        audio: load.audio.and_then(|pick| pick.id).map(PlayerTrackId),
        subtitle: choice_of(load.subtitle),
        external_subtitles: files.collect(),
        headers: Vec::new(),
        known_duration_seconds: load.duration_seconds,
        title: load.title,
        subtitle_line: load.subtitle_line,
        poster_url: load.poster_url,
        engine_options,
    }
}

impl WatchSession {
    pub(super) fn obey(&mut self, order: PlayerOrder, cx: &mut Context<Self>) {
        match order {
            PlayerOrder::Load { load } => self.hand_over(*load, cx),
            PlayerOrder::Audio { pick } => {
                if let Some(id) = pick.id {
                    self.player.read(cx).select_audio(PlayerTrackId(id));
                }
            }
            PlayerOrder::Subtitle { subtitle } => {
                let choice = choice_of(subtitle);
                self.player.update(cx, |player, _| player.select_subtitle(choice));
            }
            PlayerOrder::Play => self.player.read(cx).play(),
            PlayerOrder::Pause => self.player.read(cx).pause(),
            PlayerOrder::Seek { seconds } => self
                .player
                .update(cx, |player, _| player.seek(seconds, SeekMode::Exact)),
            PlayerOrder::Rate { rate } => self.player.update(cx, |player, _| player.set_rate(rate)),
            PlayerOrder::Tune {
                seek_backoff_seconds,
                reserve_seconds,
            } => {
                let player = self.player.read(cx);
                if let Some(seconds) = seek_backoff_seconds {
                    player.set_seek_backoff(seconds);
                }
                if let Some(seconds) = reserve_seconds {
                    player.set_dry_reserve(seconds);
                }
            }
            PlayerOrder::CheckStream => self.tell_stream(cx),
        }
    }

    /// Le flux négocié passe au lecteur.
    fn hand_over(&mut self, load: PlayerLoad, cx: &mut Context<Self>) {
        step("negotiated");
        trace::line(
            "order",
            || serde_json::json!({ "load": load.load, "reopening": load.reopening, "at": load.start_seconds }),
        );
        self.handing = true;
        let number = load.load;
        self.load = Some((number, u64::MAX));
        self.told = Told::default();
        // Un fichier du disque part tout de suite : rien ne se rouvre, rien ne se négocie.
        if load.kind == PlayerStreamKind::Kept {
            return self.pass(number, load, None, cx);
        }
        cx.spawn(async move |this, cx| {
            // Le même titre se rouvre : sa dernière image reste à l'écran jusqu'à la première du nouveau flux.
            let held = if load.reopening {
                last_frame(&this, cx).await
            } else {
                None
            };
            // L'image qui s'ouvre à toute la fenêtre gagne sa place d'abord.
            driver_lock::before_opening(cx).await;
            let _ = this.update(cx, |session, cx| session.pass(number, load, held, cx));
        })
        .detach();
    }

    fn pass(&mut self, number: u32, load: PlayerLoad, held: Option<Arc<RenderImage>>, cx: &mut Context<Self>) {
        // Une ouverture plus neuve l'a dépassée, ou la séance s'est fermée.
        if self.is_closed() || self.load.map(|(load, _)| load) != Some(number) {
            return;
        }
        self.handing = false;
        give_back(std::mem::replace(&mut self.held, held), cx);
        let request = request_of(load);
        self.player.update(cx, |player, cx| player.load(request, cx));
        // Ce que le lecteur dit à partir d'ici est de cette ouverture — un cœur qui n'est pas né compris.
        self.load = Some((number, self.player.read(cx).state().load_id));
        self.tell_facts(cx);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load(kind: PlayerStreamKind) -> PlayerLoad {
        serde_json::from_value(serde_json::json!({
            "load": 1, "engine": "mpv", "kind": kind, "url": "http://jf.test/f", "reopening": false,
            "startSeconds": 597.5, "offsetSeconds": 0, "startPaused": false,
            "audio": { "index": 1, "id": "1", "position": 0 }, "subtitle": { "kind": "file", "key": "3" },
            "files": [], "durationSeconds": 6000, "title": "Mire", "subtitleLine": null, "posterUrl": null,
            "bitrate": null, "reserveSeconds": 2, "seekBackoffSeconds": 0
        }))
        .expect("un flux")
    }

    fn option(request: &LoadRequest, name: &str) -> Vec<String> {
        let options = request.engine_options.iter().filter(|(known, _)| known == name);
        options.map(|(_, value)| value.clone()).collect()
    }

    #[test]
    fn a_stream_reaches_mpv_with_the_reserve_and_the_backoff_of_the_engine() {
        let request = request_of(load(PlayerStreamKind::Hls));
        assert_eq!((request.kind, request.start_seconds), (StreamKind::Hls, 597.5));
        assert_eq!(option(&request, BACKOFF_OPTION), ["0"]);
        assert_eq!(option(&request, RESERVE_OPTION), ["2"]);
        assert_eq!(request.audio, Some(PlayerTrackId("1".into())));
        assert_eq!(request.subtitle, SubtitleChoice::External("3".into()));
    }

    #[test]
    fn a_kept_file_keeps_the_reserve_of_its_core() {
        let mut kept = load(PlayerStreamKind::Kept);
        kept.reserve_seconds = None;
        let request = request_of(kept);
        assert_eq!(request.kind, StreamKind::Local);
        assert!(option(&request, RESERVE_OPTION).is_empty());
        assert_eq!(option(&request, BACKOFF_OPTION), ["0"]);
    }
}
