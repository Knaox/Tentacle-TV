//! Le lecteur d'aperçu PARTAGÉ : un cœur de mpv et son fil de rendu, nés à la première demande (ou
//! au préchauffage), détruits après `IDLE` sans aperçu. Une carte à la fois le tient : une autre
//! qui demande prend la place, la précédente l'apprend (`Preempted`).

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use futures_channel::mpsc::UnboundedSender;
use futures_util::StreamExt;
use gpui::{Context, EventEmitter, RenderImage, Window};

use crate::contract::{LoadRequest, StreamKind};
use crate::video::mpv::{MpvCore, MpvEvent};

use super::options::preview_options;
use super::render::FrameSource;
use super::types::{Owner, PreviewEvent, PreviewRequest, PreviewStats, PreviewTicket};

/// Sans aperçu pendant ce temps, le cœur part (un survol dans la foulée retrouve le lecteur chaud).
pub const IDLE: Duration = Duration::from_secs(30);

/// Les seules propriétés suivies : la fin du flux, la position.
const OBSERVED: &[&str] = &["eof-reached", "time-pos"];

pub struct PreviewPlayer {
    tx: UnboundedSender<(u64, MpvEvent)>,
    ready: UnboundedSender<()>,
    pub(super) core: Option<MpvCore>,
    /// Le cœur en train de naître, hors du fil de l'interface (`warm`).
    warming: Option<gpui::Task<()>>,
    pub(super) frames: Option<FrameSource>,
    pub(super) generation: u64,
    pub(super) owner: Option<Owner>,
    next_ticket: u64,
    /// L'image peinte, et celle d'avant (retirée de l'atlas de GPUI une image plus tard).
    pub(super) current: Option<Arc<RenderImage>>,
    pub(super) previous: Option<Arc<RenderImage>>,
    idle_epoch: u64,
    cores_created: u64,
    pub(super) received: u64,
    pub(super) painted: Arc<AtomicU64>,
}

impl EventEmitter<PreviewEvent> for PreviewPlayer {}
impl EventEmitter<super::types::PreviewLoaded> for PreviewPlayer {}

impl PreviewPlayer {
    pub(super) fn new(cx: &mut Context<Self>) -> Self {
        let (tx, mut events) = futures_channel::mpsc::unbounded::<(u64, MpvEvent)>();
        let (ready, mut frames) = futures_channel::mpsc::unbounded::<()>();
        cx.spawn(async move |this, cx| {
            while let Some((generation, event)) = events.next().await {
                if this
                    .update(cx, |player, cx| player.on_event(generation, event, cx))
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        cx.spawn(async move |this, cx| {
            while frames.next().await.is_some() {
                if this.update(cx, |player, cx| player.on_frame(cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
        Self {
            tx,
            ready,
            core: None,
            warming: None,
            frames: None,
            generation: 0,
            owner: None,
            next_ticket: 0,
            current: None,
            previous: None,
            idle_epoch: 0,
            cores_created: 0,
            received: 0,
            painted: Arc::new(AtomicU64::new(0)),
        }
    }

    fn ensure_core(&mut self) -> bool {
        if self.core.is_some() {
            return true;
        }
        self.warming = None;
        self.generation += 1;
        let Ok(core) = MpvCore::create(&preview_options(), OBSERVED, self.generation, self.tx.clone()) else {
            return false;
        };
        self.adopt(core)
    }

    fn adopt(&mut self, core: MpvCore) -> bool {
        // Le contexte de rendu naît AVANT la sortie vidéo (créée au premier fichier).
        let Some(frames) = FrameSource::start(&core, self.ready.clone()) else {
            return false;
        };
        self.cores_created += 1;
        self.core = Some(core);
        self.frames = Some(frames);
        true
    }

    /// Préchauffe : le cœur naît (rien ne joue). À appeler dès le survol d'une carte, avant le délai.
    ///
    /// Hors du fil de l'interface : au premier survol de la séance, charger libmpv et ce dont elle dépend y prenait
    /// 36 à 47 ms, cinq images perdues ; ensuite, 5 à 7 ms à chaque cœur neuf. Une carte qui n'attend pas
    /// (`request`) en crée un tout de suite, comme avant.
    pub fn warm(&mut self, cx: &mut Context<Self>) {
        if self.core.is_some() {
            if self.owner.is_none() {
                self.arm_idle(cx);
            }
            return;
        }
        if self.warming.is_some() {
            return;
        }
        self.generation += 1;
        let (generation, tx) = (self.generation, self.tx.clone());
        let born = cx
            .background_executor()
            .spawn(async move { MpvCore::create(&preview_options(), OBSERVED, generation, tx) });
        self.warming = Some(cx.spawn(async move |player, cx| {
            let Ok(core) = born.await else { return };
            let _ = player.update(cx, |player, cx| {
                player.warming = None;
                if player.core.is_none() && player.adopt(core) && player.owner.is_none() {
                    player.arm_idle(cx);
                }
            });
        }));
    }

    /// Une carte ouvre sa source : elle devient propriétaire, la précédente est préemptée.
    pub fn request(&mut self, request: PreviewRequest, window: &Window, cx: &mut Context<Self>) -> PreviewTicket {
        self.idle_epoch += 1;
        self.next_ticket += 1;
        let ticket = PreviewTicket(self.next_ticket);
        if let Some(previous) = self.owner.take() {
            cx.emit(PreviewEvent::Preempted {
                ticket: previous.ticket,
            });
        }
        self.clear_images(cx);
        self.owner = Some(Owner {
            ticket,
            corners: request.corners,
            accepted: false,
            showing: false,
            position: None,
        });
        cx.notify();
        if !self.ensure_core() {
            cx.emit(PreviewEvent::Failed { ticket });
            return ticket;
        }
        let scale = window.scale_factor();
        let width = (f32::from(request.size.width) * scale).round().max(2.0) as u32;
        let height = (f32::from(request.size.height) * scale).round().max(2.0) as u32;
        if let Some(frames) = &self.frames {
            frames.begin(ticket.0);
            frames.set_size(width, height);
        }
        let Some(core) = &self.core else { return ticket };
        let muted = request.muted || crate::hooks::silent();
        core.set("mute", if muted { "yes" } else { "no" });
        core.set("volume", &format!("{:.1}", request.volume.clamp(0.0, 1.0) * 100.0));
        core.set("video-zoom", &format!("{:.4}", request.crop.max(1.0).log2()));
        let load = LoadRequest {
            url: request.url,
            kind: StreamKind::Hls,
            start_seconds: request.start_seconds,
            headers: request.headers,
            ..Default::default()
        };
        for step in crate::video::load_steps(&load) {
            match step {
                crate::video::LoadStep::Set(name, value) => core.set(&name, &value),
                crate::video::LoadStep::Command(args) => {
                    let args: Vec<&str> = args.iter().map(String::as_str).collect();
                    // Le `loadfile` porte le numéro du ticket : sa réponse dit « ce qui suit est à toi ».
                    let id = if args.first() == Some(&"loadfile") { ticket.0 } else { 0 };
                    core.command(id, &args);
                }
            }
        }
        ticket
    }

    pub fn owns(&self, ticket: PreviewTicket) -> bool {
        self.owner.as_ref().is_some_and(|owner| owner.ticket == ticket)
    }

    /// La première image de cette source est-elle là ?
    pub fn is_showing(&self, ticket: PreviewTicket) -> bool {
        self.owner
            .as_ref()
            .is_some_and(|owner| owner.ticket == ticket && owner.showing)
    }

    pub fn position(&self, ticket: PreviewTicket) -> Option<f64> {
        self.owner
            .as_ref()
            .filter(|owner| owner.ticket == ticket)
            .and_then(|owner| owner.position)
    }

    fn with_core(&self, ticket: PreviewTicket, f: impl FnOnce(&MpvCore)) {
        if let (true, Some(core)) = (self.owns(ticket), &self.core) {
            f(core);
        }
    }

    /// Une VRAIE pause (la référence : espace sur la mini-carte).
    pub fn set_paused(&self, ticket: PreviewTicket, paused: bool) {
        self.with_core(ticket, |core| core.set("pause", if paused { "yes" } else { "no" }));
    }

    pub fn set_muted(&self, ticket: PreviewTicket, muted: bool) {
        let muted = muted || crate::hooks::silent();
        self.with_core(ticket, |core| core.set("mute", if muted { "yes" } else { "no" }));
    }

    pub fn set_volume(&self, ticket: PreviewTicket, volume: f64) {
        self.with_core(ticket, |core| {
            core.set("volume", &format!("{:.1}", volume.clamp(0.0, 1.0) * 100.0))
        });
    }

    /// La carte rend le lecteur : la vidéo s'arrête, plus rien n'est peint ; le cœur part après `IDLE`.
    pub fn release(&mut self, ticket: PreviewTicket, cx: &mut Context<Self>) {
        if !self.owns(ticket) {
            return;
        }
        self.owner = None;
        if let Some(core) = &self.core {
            core.command(0, &["stop"]);
        }
        if let Some(frames) = &self.frames {
            frames.begin(u64::MAX - 1); // porte fermée : plus aucune image déposée
        }
        self.clear_images(cx);
        self.arm_idle(cx);
        cx.notify();
    }

    /// Une LECTURE s'ouvre (D-12) : l'aperçu en cours, quelle que soit sa carte, s'arrête — la
    /// carte l'apprend (`Preempted`) ; aucun aperçu ne joue derrière le lecteur.
    pub fn release_any(&mut self, cx: &mut Context<Self>) {
        let Some(ticket) = self.owner.as_ref().map(|owner| owner.ticket) else {
            return;
        };
        cx.emit(PreviewEvent::Preempted { ticket });
        self.release(ticket, cx);
    }

    fn idle_delay() -> Duration {
        crate::hooks::bench_var("TENTACLE_PREVIEW_IDLE_MS")
            .and_then(|v| v.to_str().and_then(|s| s.parse().ok()))
            .map(Duration::from_millis)
            .unwrap_or(IDLE)
    }

    fn arm_idle(&mut self, cx: &mut Context<Self>) {
        self.idle_epoch += 1;
        let epoch = self.idle_epoch;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Self::idle_delay()).await;
            let _ = this.update(cx, |player, _| {
                if player.idle_epoch == epoch && player.owner.is_none() {
                    player.teardown();
                }
            });
        })
        .detach();
    }

    /// Le fil de rendu (il rend son contexte), PUIS le cœur — hors du fil de l'interface.
    fn teardown(&mut self) {
        self.generation += 1;
        let (frames, core) = (self.frames.take(), self.core.take());
        let _ = std::thread::Builder::new()
            .name("preview-teardown".into())
            .spawn(move || {
                drop(frames);
                drop(core);
            });
    }

    /// Les images quittent l'atlas de GPUI (sinon elles y restent jusqu'à la fin de la fenêtre).
    pub(super) fn clear_images(&mut self, cx: &mut Context<Self>) {
        for image in [self.current.take(), self.previous.take()].into_iter().flatten() {
            cx.drop_image(image, None);
        }
    }

    /// Bancs : une propriété du cœur d'aperçu lue telle quelle, ou posée en direct — jamais dans l'app.
    pub fn mpv_property(&self, name: &str) -> Option<String> {
        self.core.as_ref().and_then(|core| core.get_string(name))
    }

    pub fn mpv_set(&self, name: &str, value: &str) {
        if let Some(core) = &self.core {
            core.set(name, value);
        }
    }

    pub fn stats(&self) -> PreviewStats {
        PreviewStats {
            cores_created: self.cores_created,
            rendered: self.frames.as_ref().map(FrameSource::rendered).unwrap_or(0),
            received: self.received,
            painted: self.painted.load(Ordering::Relaxed),
            alive: self.core.is_some(),
        }
    }
}
