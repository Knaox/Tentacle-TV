//! L'état d'un lecteur du bureau : son cœur de mpv, sa surface, ce qu'il a ouvert, et la
//! traduction des évènements de mpv en état (`PlayerState`) et en avis (`PlayerNotice`). Sans
//! cadre : l'entité `Player` (`player.rs`) publie ce qui change ici (`take_changes`).

use std::time::{Duration, Instant};

use crate::contract::{
    LoadRequest, PlayerError, PlayerErrorCode, PlayerNotice, PlayerPhase, PlayerState, SubtitleChoice,
};

use super::host::SurfaceHost;
use super::load::Step;
use super::mpv::{CoreError, MpvCore, MpvEvent, Node, trace};
use super::slot::SlotHandle;
use super::surface::{RectPt, VideoSurface};
use super::translate;

/// La position remonte au plus huit fois par seconde — la cadence de la référence (`kThrottleMs`
/// de la coquille CEF) : la barre avance d'autant. Le reste (pause, pistes, fin) remonte à chaque fait.
const POSITION_EVERY: Duration = Duration::from_millis(125);

pub(crate) struct Inner {
    /// L'état PUBLIÉ (lu par l'interface) ; `shadow` est celui que mpv vient de dire.
    pub(crate) state: PlayerState,
    /// Les avis à émettre et « l'état publié a changé », relevés par l'entité.
    outbox: Vec<PlayerNotice>,
    dirty: bool,
    pub(crate) host: SurfaceHost,
    pub(crate) core: Option<MpvCore>,
    pub(crate) generation: u64,
    pub(crate) surface: Option<Box<dyn VideoSurface>>,
    pub(crate) request: Option<LoadRequest>,
    pub(crate) externals: Vec<(String, String)>,
    /// Les sous-titres à part déjà demandés à mpv pour ce fichier (par leur clé).
    pub(crate) added: Vec<String>,
    pub(crate) replacing: bool,
    pub(crate) seek_pending: bool,
    /// La cible du dernier saut demandé, tant qu'il n'a pas atterri : un saut RELATIF suivant part
    /// d'elle (des flèches enchaînées s'additionnent au lieu de viser deux fois la même place).
    pub(crate) seek_target: Option<f64>,
    pub(crate) shadow: PlayerState,
    last_flush: Option<Instant>,
    /// Trace : la dernière position vue par l'INTERFACE (une ligne par seconde au plus).
    last_ui_trace: Option<Instant>,
    pub(crate) slot: SlotHandle,
    pub(crate) reserve_watch: Option<super::disk_reserve::Watch>, // la veille du fichier de réserve
    /// La fenêtre PiP, quand la couche lui est prêtée.
    #[cfg(any(target_os = "macos", windows, target_os = "linux"))]
    pub(crate) pip: Option<crate::pip::PipWindow>,
}

impl Inner {
    pub(crate) fn new(host: SurfaceHost) -> Self {
        Self {
            shadow: PlayerState::default(),
            state: PlayerState::default(),
            outbox: Vec::new(),
            dirty: false,
            host,
            core: None,
            generation: 0,
            surface: None,
            request: None,
            externals: Vec::new(),
            added: Vec::new(),
            replacing: false,
            seek_pending: false,
            seek_target: None,
            last_flush: None,
            last_ui_trace: None,
            slot: SlotHandle::default(),
            reserve_watch: None,
            #[cfg(any(target_os = "macos", windows, target_os = "linux"))]
            pip: None,
        }
    }

    /// Ce qui a changé depuis le dernier relevé : (l'état publié a bougé, les avis à émettre).
    pub(crate) fn take_changes(&mut self) -> (bool, Vec<PlayerNotice>) {
        (std::mem::take(&mut self.dirty), std::mem::take(&mut self.outbox))
    }

    pub(crate) fn notice(&mut self, notice: PlayerNotice) {
        self.outbox.push(notice);
    }

    /// Le cœur et la surface naissent au premier `load` (la couleur d'une couche Metal se
    /// décide à sa naissance : juste avant le premier `loadfile`).
    pub(crate) fn ensure_core(&mut self) -> bool {
        if self.core.is_some() {
            return true;
        }
        let Some(surface) = self.host.create_surface() else {
            self.fail(PlayerErrorCode::EngineFailed, None);
            return false;
        };
        self.generation += 1;
        match self.host.create_core(self.generation, translate::OBSERVED) {
            Ok(core) => {
                self.surface = Some(surface);
                let mut output = "gpu-next";
                if let Some(s) = self.surface.as_deref_mut() {
                    self.slot.attach(s);
                    // Dans l'ordre : couche et taille, puis la sortie (elle fait naître le VO).
                    for (name, value) in s.attach_options() {
                        core.set(&name, &value);
                    }
                    if !s.attach_core(&core) {
                        self.surface = None;
                        self.fail(PlayerErrorCode::EngineFailed, None);
                        return false;
                    }
                    output = s.video_output();
                }
                core.set("vo", output);
                self.core = Some(core);
                true
            }
            Err(error) => {
                self.surface = None;
                let code = match error {
                    CoreError::Mpv(code) => Some(code as i64),
                    CoreError::Library(_) => None, // libmpv absente : rien de plus à journaliser
                };
                self.fail(PlayerErrorCode::EngineFailed, code);
                false
            }
        }
    }

    /// Le cœur s'en va : la surface rend d'abord ce qu'elle y a créé (`render.h` : le rendu de mpv
    /// libéré APRÈS le cœur, comportement indéfini — Mac Intel), puis le cœur est détruit.
    pub(crate) fn drop_core(&mut self) {
        if let Some(surface) = self.surface.as_deref_mut() {
            surface.release_core();
            if let (Some(core), Some(keep)) = (self.core.as_mut(), surface.outlive_core()) {
                core.keep_until_destroyed(keep);
            }
        }
        self.core = None;
    }

    pub(crate) fn run(&self, steps: &[Step]) {
        let Some(core) = &self.core else { return };
        for step in steps {
            match step {
                Step::Set(name, value) => core.set(name, value),
                Step::Command(args) => core.command(0, &args.iter().map(String::as_str).collect::<Vec<_>>()),
            }
        }
    }

    /// La place de la vidéo a bougé : la surface suit, et la taille de la sortie de mpv. Une place
    /// sans taille (l'écran du lecteur caché pendant le PiP) ne compte pas : la couche, au retour du
    /// PiP, reprend tout de suite la dernière vraie place.
    pub(crate) fn place(&mut self, rect: RectPt) {
        if rect.width < 1.0 || rect.height < 1.0 {
            return;
        }
        if !self.slot.moved(rect) {
            return self.slot_seen(); // la page du lecteur s'est redessinée (`pip_link.rs`)
        }
        let Some(surface) = self.surface.as_deref_mut() else {
            return;
        };
        let before = surface.pixel_size();
        surface.place(rect);
        surface.show();
        let after = surface.pixel_size();
        if after != before {
            self.set_output_size(after);
        }
    }

    /// La sortie de mpv prend cette taille en pixels.
    pub(crate) fn set_output_size(&self, px: (u32, u32)) {
        let (Some(core), Some(surface)) = (&self.core, self.surface.as_deref()) else {
            return;
        };
        // Mac Intel (OpenGL) : aucune option, mpv rend à la taille du tampon de la couche.
        let option = surface.size_option();
        if px.0 > 1 && px.1 > 1 && !option.is_empty() {
            core.set(option, &format!("{}x{}", px.0, px.1));
            super::pip_trace::mark("output", || format!("{} {}", px.0, px.1));
        }
    }

    /// PiP : la fenêtre a changé de taille, la couche prêtée et la sortie de mpv suivent.
    pub(crate) fn fit_lent(&mut self) {
        if let Some(px) = self.surface.as_deref_mut().and_then(|s| s.fit_lent()) {
            self.set_output_size(px);
        }
    }

    /// La place est démontée : la vidéo se cache (la lecture, elle, continue).
    pub(crate) fn unplace(&mut self) {
        self.slot.unmounted();
        if let Some(surface) = self.surface.as_deref_mut() {
            surface.hide();
        }
    }

    pub(crate) fn update(&mut self, change: impl FnOnce(&mut PlayerState)) {
        change(&mut self.shadow);
        self.flush(true);
    }

    /// Remet l'état au puits ; la position seule attend son tour (`POSITION_EVERY`).
    fn flush(&mut self, force: bool) {
        let due = self.last_flush.is_none_or(|t| t.elapsed() >= POSITION_EVERY);
        if force || due {
            self.last_flush = Some(Instant::now());
            self.state = self.shadow.clone();
            self.dirty = true;
        }
    }

    pub(crate) fn fail(&mut self, code: PlayerErrorCode, engine_code: Option<i64>) {
        let error = PlayerError {
            code,
            engine_code,
            fatal: true,
        };
        let load_id = self.shadow.load_id;
        self.update(|s| {
            s.phase = PlayerPhase::Failed;
            s.error = Some(error);
        });
        self.notice(PlayerNotice::Failed { load_id, error });
    }

    pub(crate) fn on_event(&mut self, event: MpvEvent) {
        let load_id = self.shadow.load_id;
        match event {
            MpvEvent::Property { name, value } => {
                if name == "eof-reached" && value == Node::Flag(true) {
                    return self.ended();
                }
                #[cfg(target_os = "linux")]
                if name == "osd-dimensions" {
                    return self.output_resized(&value); // la taille de sortie de mpv (`pip_swap.rs`)
                }
                self.watch_reserve(&name, &value);
                let notice = translate::apply(&mut self.shadow, &name, &value, &self.externals);
                self.trace_ui(&name);
                self.flush(name != "time-pos" && name != "demuxer-cache-state");
                if let Some(n) = notice {
                    self.notice(n);
                }
            }
            MpvEvent::VideoReconfig => self.refresh_swapchain(),
            MpvEvent::FileLoaded => {
                self.refresh_swapchain();
                self.loaded();
                if let Some(SubtitleChoice::External(key)) = self.request.as_ref().map(|r| r.subtitle.clone()) {
                    self.add_external(&key);
                }
                self.update(|s| s.phase = PlayerPhase::Ready);
                self.notice(PlayerNotice::Loaded { load_id });
            }
            MpvEvent::PlaybackRestart => {
                if !self.shadow.started {
                    self.update(|s| s.started = true);
                    self.notice(PlayerNotice::FirstFrame { load_id });
                }
                self.seek_target = None;
                if std::mem::take(&mut self.seek_pending) {
                    let position_seconds = self.shadow.position_seconds.unwrap_or(0.0);
                    self.notice(PlayerNotice::SeekCompleted {
                        load_id,
                        position_seconds,
                    });
                }
            }
            MpvEvent::EndFile { reason, error } => self.on_end(reason, error),
            MpvEvent::Shutdown => self.drop_core(),
            _ => {}
        }
    }

    /// Trace : ce que l'INTERFACE voit (position, décodage, verdict HDR, couche) — `diagnose.rs`.
    fn trace_ui(&mut self, name: &str) {
        if name != "time-pos"
            || !trace::enabled()
            || self.last_ui_trace.is_some_and(|t| t.elapsed() < Duration::from_secs(1))
        {
            return;
        }
        self.last_ui_trace = Some(Instant::now());
        trace::line("ui", || super::diagnose::ui_line(&self.shadow, self.surface.as_deref()));
    }

    /// Windows : la chaîne d'échange de mpv, relue après chaque (re)configuration de sa sortie.
    fn refresh_swapchain(&mut self) {
        let (Some(core), Some(surface)) = (&self.core, self.surface.as_deref_mut()) else {
            return;
        };
        if surface.wants_swapchain() {
            let address = core
                .get_string("display-swapchain")
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
            surface.set_swapchain(address);
        }
        surface.reconfigured(core);
    }
}

impl Drop for Inner {
    fn drop(&mut self) {
        self.drop_core();
    }
}
