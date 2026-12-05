//! Le LECTEUR : une entité de GPUI. Elle EXÉCUTE (adresse, départ, pistes viennent du moteur
//! Tentacle) ; ses faits se lisent dans `state()` (l'entité notifie ses observateurs à chaque
//! changement publié) et ses avis ponctuels s'émettent (`cx.subscribe(&player, |…, notice, …|)`).
//! Les évènements de mpv sont relus sur le fil de l'interface par une tâche de l'entité.

use futures_channel::mpsc::UnboundedSender;
use futures_util::StreamExt;
use gpui::{Context, EventEmitter, Task, Window};

use crate::contract::{LoadRequest, PlayerNotice, PlayerPhase, PlayerState, PlayerTrackId, SeekMode, SubtitleChoice};

use super::host::SurfaceHost;
use super::inner::Inner;
use super::load;
use super::mpv::{MpvCore, MpvEvent};
use super::surface::RectPt;
use crate::pip::PipSignal;

pub struct Player {
    pub(crate) inner: Inner,
    pub(crate) pip_tx: UnboundedSender<PipSignal>,
    /// La fenêtre PiP (GPUI), tant qu'elle est ouverte.
    pub(crate) pip_window: Option<gpui::WindowHandle<crate::pip::PipView>>,
    /// Le mouvement en cours de la fenêtre PiP (lâché : il s'arrête).
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub(crate) pip_motion: Option<Task<()>>,
    /// La largeur de vidéo du dernier PiP fermé.
    pub(crate) last_pip_width: Option<f64>,
    _pumps: [Task<()>; 2],
}

impl EventEmitter<PlayerNotice> for Player {}

impl Player {
    /// `window` : la fenêtre où la vidéo paraît (sa surface s'y range, sous la vue de GPUI).
    pub fn new(window: &Window, cx: &mut Context<Self>) -> Self {
        let (tx, mut rx) = futures_channel::mpsc::unbounded::<(u64, MpvEvent)>();
        let mut host = SurfaceHost::new(window);
        host.set_events(tx);
        let pump = cx.spawn(async move |this, cx| {
            while let Some((generation, event)) = rx.next().await {
                let alive = this.update(cx, |player, cx| {
                    if generation == player.inner.generation {
                        player.inner.on_event(event);
                        player.publish(cx);
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        });
        crate::keep_awake::release_with_player(cx);
        let (pip_tx, mut pip_rx) = futures_channel::mpsc::unbounded::<PipSignal>();
        let pip_pump = cx.spawn(async move |this, cx| {
            while let Some(signal) = pip_rx.next().await {
                if this.update(cx, |player, cx| player.on_pip_signal(signal, cx)).is_err() {
                    break;
                }
            }
        });
        Self {
            inner: Inner::new(host),
            pip_tx,
            pip_window: None,
            pip_motion: None,
            last_pip_width: None,
            _pumps: [pump, pip_pump],
        }
    }

    /// L'état publié du lecteur (position à 8 Hz au plus ; le reste à chaque fait).
    pub fn state(&self) -> &PlayerState {
        &self.inner.state
    }

    /// La position DATÉE du lecteur (`mpv/clock.rs`) : en lecture, la mesure la plus juste (l'horloge
    /// du son quand elle est fraîche) et son heure murale ; à l'arrêt, la position de l'image, vraie
    /// maintenant. Watch Together s'y fie — jamais à `state().position_seconds`, étranglée et sans heure.
    pub fn dated_position(&self) -> Option<super::mpv::clock::ClockSample> {
        let facts = &self.inner.shadow;
        let moving = facts.started && !facts.paused && !facts.buffering && !facts.seeking;
        self.inner.core.as_ref()?.clock().position(moving)
    }

    pub fn supports_pip(&self) -> bool {
        self.inner.host.pip_possible()
    }

    /// Ce qui a changé part aux observateurs (`cx.notify`) et aux abonnés (`cx.emit`).
    pub(crate) fn publish(&mut self, cx: &mut Context<Self>) {
        let (dirty, notices) = self.inner.take_changes();
        if dirty {
            cx.notify();
            crate::keep_awake::report_player(cx, &self.inner.state); // M-4 : l'écran reste allumé
            // La fenêtre PiP reçoit l'état (elle ne le lit jamais elle-même).
            if let Some(handle) = self.pip_window {
                let snapshot = crate::pip::PipSnapshot::of(self.state());
                let _ = handle.update(cx, |view, _, cx| {
                    if view.snapshot != snapshot {
                        view.snapshot = snapshot;
                        cx.notify();
                    }
                });
            }
        }
        for notice in notices {
            cx.emit(notice);
        }
    }

    fn with_core(&self, f: impl FnOnce(&MpvCore)) {
        if let Some(core) = &self.inner.core {
            f(core);
        }
    }

    /// Fait naître le cœur et la surface AVANT le flux (D-3) : la séance négocie pendant que mpv
    /// s'initialise, au lieu de l'attendre au `load`. Sans effet s'ils existent déjà.
    pub fn prepare(&mut self, cx: &mut Context<Self>) {
        if self.inner.core.is_none() {
            let born = self.inner.ensure_core();
            // D-3 : ce que coûte la naissance du cœur et de la surface, dans la trace d'ouverture.
            super::mpv::trace::line("open", || serde_json::json!({ "step": "core", "ok": born }));
            self.publish(cx);
        }
    }

    pub fn load(&mut self, mut request: LoadRequest, cx: &mut Context<Self>) {
        let me = &mut self.inner;
        let had_file = me.request.is_some();
        if !me.ensure_core() {
            return self.publish(cx);
        }
        me.reserve_watch = super::disk_reserve::settle_for_app(&mut request); // M-3 : disque ou mémoire
        let steps = load::steps(&request);
        me.externals = request
            .external_subtitles
            .iter()
            .map(|s| (s.url.clone(), s.key.clone()))
            .collect();
        me.added.clear();
        me.replacing = had_file;
        me.seek_pending = false;
        me.seek_target = None;
        let (known, paused) = (request.known_duration_seconds, request.start_paused);
        // Une reprise se dit dès l'ouverture : la barre et le suivi partent d'où l'on reprend,
        // pas de zéro (mpv confirmera à sa première position).
        let resume = (request.start_seconds > 0.0).then_some(request.start_seconds);
        // mpv ne REDIT pas une propriété inchangée d'un fichier au suivant (`aid=1` puis `aid=1`) :
        // les pistes montrées se gardent, sinon on les croirait inconnues — et on les reposerait.
        let tracks = (me.shadow.current_audio.clone(), me.shown_subtitle());
        me.update(|s| {
            let keep = (s.volume, s.muted, s.rate, s.pip_active);
            *s = PlayerState {
                load_id: s.load_id + 1,
                phase: PlayerPhase::Loading,
                paused,
                position_seconds: resume,
                ..Default::default()
            };
            s.duration_seconds = known;
            (s.volume, s.muted, s.rate, s.pip_active) = keep;
            (s.current_audio, s.current_subtitle) = tracks;
        });
        me.request = Some(request);
        #[cfg(target_os = "macos")]
        super::surface::mark_load(); // relevés : la première image se compte d'ici
        me.run(&steps);
        self.publish(cx);
    }

    pub fn play(&self) {
        self.with_core(|c| c.set("pause", "no"));
    }

    pub fn pause(&self) {
        self.with_core(|c| c.set("pause", "yes"));
    }

    pub fn seek(&mut self, seconds: f64, mode: SeekMode) {
        let flags = match mode {
            SeekMode::Exact => "absolute+exact",
            SeekMode::Fast => "absolute+keyframes",
        };
        let target = format!("{:.3}", seconds.max(0.0));
        self.inner.seek_pending = true;
        self.inner.seek_target = Some(seconds.max(0.0));
        self.with_core(|c| c.command(0, &["seek", &target, flags]));
    }

    /// La cible du saut encore en vol (`None` : aucun) — le point de départ d'un saut relatif.
    pub fn seek_target(&self) -> Option<f64> {
        self.inner.seek_target
    }

    pub fn set_rate(&self, rate: f64) {
        self.with_core(|c| c.set("speed", &format!("{:.3}", rate.clamp(0.1, 4.0))));
    }

    pub fn set_volume(&self, volume: f64) {
        self.with_core(|c| c.set("volume", &format!("{:.1}", volume.clamp(0.0, 1.0) * 100.0)));
    }

    pub fn set_muted(&self, muted: bool) {
        // Banc muet : le son reste coupé quoi qu'on demande.
        let muted = muted || crate::hooks::silent();
        self.with_core(|c| c.set("mute", if muted { "yes" } else { "no" }));
    }

    pub fn select_audio(&self, track: PlayerTrackId) {
        // Rien n'est renvoyé si c'est déjà la piste jouée : un `aid` reposé réinitialise la
        // chaîne audio de mpv et vide son cache.
        if self.inner.shadow.current_audio.as_ref() != Some(&track) {
            self.with_core(|c| c.set("aid", &track.0));
        }
    }

    pub fn select_subtitle(&mut self, choice: SubtitleChoice) {
        self.inner.select_subtitle(&choice);
    }

    /// Arrête et REND tout : le cœur de mpv (détruit hors du fil de l'interface, son cache rendu
    /// au système) et la couche.
    pub fn stop(&mut self, cx: &mut Context<Self>) {
        // La fenêtre PiP part avec la lecture (sa fenêtre GPUI comprise).
        self.exit_pip(false, cx);
        let me = &mut self.inner;
        me.generation += 1; // les évènements du cœur qui s'en va s'écartent
        me.slot.detach();
        me.drop_core();
        me.surface = None;
        me.request = None;
        me.update(|s| {
            *s = PlayerState {
                load_id: s.load_id,
                ..Default::default()
            }
        });
        self.publish(cx);
    }

    /// La place de la vidéo (lue par `video_slot` à chaque image dessinée).
    pub(crate) fn place(&mut self, rect: RectPt) {
        self.inner.place(rect);
    }

    /// La place n'est plus dessinée : la vidéo se cache (la lecture, elle, continue).
    pub fn unplace(&mut self) {
        self.inner.unplace();
    }

    /// Bancs et panneau de débogage : ce que le lecteur et sa surface voient (verdict HDR compris).
    pub fn diagnostics(&self) -> serde_json::Value {
        let mut line = super::diagnose::ui_line(&self.inner.shadow, self.inner.surface.as_deref());
        if let (Some(surface), Some(fields)) = (self.inner.surface.as_deref(), line.as_object_mut()) {
            let frame = surface
                .frame()
                .map(|f| serde_json::json!([f.x, f.y, f.width, f.height]));
            fields.insert("frame".into(), serde_json::json!(frame));
            fields.insert("pixels".into(), serde_json::json!(surface.pixel_size()));
            fields.insert("edr".into(), serde_json::json!(surface.edr_headroom()));
        }
        line
    }

    /// Bancs : l'ordre des vues natives de la fenêtre (preuve du montage) et son état.
    pub fn stacking(&self) -> String {
        self.inner.host.stacking()
    }

    pub fn window_state(&self) -> String {
        self.inner.host.window_state()
    }

    /// Menu de débogage : pose une propriété de mpv EN DIRECT (cette lecture seulement) ; `false`
    /// sans cœur.
    pub fn mpv_set(&self, name: &str, value: &str) -> bool {
        match &self.inner.core {
            Some(core) => {
                core.set(name, value);
                true
            }
            None => false,
        }
    }

    /// Bancs : une commande de mpv passée telle quelle (`drop-buffers`) — jamais par un écran.
    pub fn mpv_command(&self, args: &[&str]) {
        self.with_core(|core| core.command(0, args));
    }

    /// Bancs : une propriété de mpv lue telle quelle (synchrone : jamais dans l'app).
    pub fn mpv_property(&self, name: &str) -> Option<String> {
        self.inner.core.as_ref().and_then(|core| core.get_string(name))
    }
}
