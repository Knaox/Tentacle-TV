//! L'ENVOL de l'image sous Windows, côté lecteur : réduire, l'image part du lecteur et rejoint la
//! fenêtre PiP (280 ms) ; un cran de molette, elle glisse à sa nouvelle taille (120 ms) ; revenir
//! au lecteur, elle y retourne (220 ms). Même courbe et mêmes durées que macOS et Linux
//! (`pip/geometry.rs`). La FENÊTRE PiP ne bouge plus image par image : posée d'un coup à sa place,
//! commandes effacées, pendant que la couche vole dans une fenêtre d'envol, animée par le
//! compositeur (`surface/windows_flight.rs`, règles `pip/win_flight.rs`). À l'arrivée, l'image se
//! pose dans la fenêtre PiP (ou, au retour, reste tenue au-dessus de la page jusqu'à ce que celle
//! du lecteur soit dessinée) ; mpv rend alors à la nouvelle taille, et la couche garde son échelle
//! jusqu'à la présentation du tampon neuf (`surface/windows_pose.rs`, sondé ici). Mouvement réduit
//! (réglage du système) : aucun envol, l'image se pose sur place.

use std::time::{Duration, Instant};

use futures_channel::mpsc::UnboundedSender;
use gpui::Context;

use crate::contract::PipRequest;
use crate::pip::PipSignal;
use crate::pip::rules::Box2;
use crate::pip::win_flight::{FlightPlan, picture_of};

use super::inner::Inner;
use super::pip_motion::AfterMotion;
use super::player::Player;

/// Après la fin prévue d'un envol, ce délai avant de poser l'image (le compositeur a joué sa
/// dernière image, même à 30 Hz) ; l'image est alors immobile à sa place : rien ne se voit.
const LANDING_SLACK: Duration = Duration::from_millis(40);
/// Le tic qui dit le fil de l'interface libre : arrivé avant `TICK_LATE`, l'envol part.
const TICK: Duration = Duration::from_millis(8);
const TICK_LATE: Duration = Duration::from_millis(40);
const CALM_TICKS: u32 = 3;
/// L'envol part au plus tard après ce délai, fil libre ou non.
const LAUNCH_PATIENCE: Duration = Duration::from_millis(600);
/// La sonde de la chaîne de mpv, tant qu'un tampon neuf est attendu.
const POLL: Duration = Duration::from_millis(3);

/// La durée d'un envol. Bancs (`bench`) : `TENTACLE_PIP_FLIGHT_MS` l'étire, pour le photographier.
fn duration(ms: f64) -> f64 {
    #[cfg(feature = "bench")]
    if let Some(slow) = std::env::var("TENTACLE_PIP_FLIGHT_MS")
        .ok()
        .and_then(|v| v.parse().ok())
    {
        return slow;
    }
    ms
}

fn motion_reduced(cx: &gpui::App) -> bool {
    tentacle_gpui_kit::device::reduced_motion() || cx.reduce_motion()
}

impl Inner {
    /// Windows : fait de la fenêtre GPUI `window` la fenêtre PiP, posée à sa place, qu'elle rend ;
    /// la couche vidéo DirectComposition (la même chaîne de mpv) y vole ensuite (`pip_win_flight.rs`).
    pub(super) fn adopt_pip(
        &mut self,
        window: &gpui::Window,
        request: PipRequest,
        tx: &UnboundedSender<PipSignal>,
    ) -> Option<Box2> {
        let main = self.host.main_anchor()?;
        let anchor = super::surface::WindowAnchor::of(window)?;
        let aspect = self.picture_aspect();
        let surface = self.surface.as_deref_mut().and_then(|s| s.windows())?;
        surface.set_aspect(aspect);
        // Un bord tiré : la couche se repose dans le message même (`Live`), sans attendre GPUI.
        let poser = surface.poser();
        let (resizes, ended) = (tx.clone(), tx.clone());
        let calls = crate::pip::Callbacks {
            on_resize: Box::new(move || {
                let _ = resizes.unbounded_send(PipSignal::Resized);
            }),
            on_resize_end: Box::new(move || {
                let _ = ended.unbounded_send(PipSignal::ResizeEnded);
            }),
            on_live: Box::new(move |live| poser.gesture(live)),
        };
        let start = crate::pip::PipStart {
            mode: request.mode,
            size: (request.width, request.height),
            aspect,
        };
        let (pip, target) = crate::pip::PipWindow::adopt(&anchor, &main, start, calls)?;
        self.pip = Some(pip);
        self.update(|s| s.pip_active = true);
        Some(target)
    }
}

impl Player {
    /// L'image vole de sa place (un envol en cours, la fenêtre PiP, ou le lecteur) à `to` (le
    /// cadre de la fenêtre PiP ; au retour, l'image du lecteur — repère des règles). `false` :
    /// pas d'envol (mouvement réduit, fenêtre d'envol refusée) — à l'appelant de poser d'un coup.
    pub(crate) fn fly_pip(&mut self, to: Box2, ms: f64, after: AfterMotion, cx: &mut Context<Self>) -> bool {
        if motion_reduced(cx) {
            return false;
        }
        let ms = duration(ms);
        let aspect = self.inner.picture_aspect();
        let slot = self.inner.surface.as_deref().and_then(|surface| surface.frame());
        let Some(main) = self.inner.host.main_anchor().map(|anchor| anchor.hwnd()) else {
            return false;
        };
        let Some(pip) = self.inner.pip.as_ref() else {
            return false;
        };
        let (current, topmost) = (pip.current(), pip.floats());
        // La fenêtre d'envol au-dessus de la fenêtre PiP : sa possédée (une fenêtre possédée reste
        // devant sa propriétaire). Au retour, la principale : la fenêtre PiP part avant l'image.
        let owner = match after {
            AfterMotion::Nothing => windows::Win32::Foundation::HWND(pip.host_hwnd().cast_mut()),
            AfterMotion::Restore => main,
        };
        let Some(surface) = self.inner.surface.as_deref_mut().and_then(|s| s.windows()) else {
            return false;
        };
        // L'entrée : l'image part du lecteur, la fenêtre PiP vient de s'ouvrir.
        let opening = after == AfterMotion::Nothing && !surface.is_lent() && surface.in_flight().is_none();
        // D'où l'image part : là où elle est en ce moment.
        let from = surface
            .in_flight()
            .or_else(|| surface.is_lent().then(|| crate::pip::screen_px(main, &current)))
            .or_else(|| crate::pip::player_picture(main, slot, aspect).map(|b| crate::pip::screen_px(main, &b)));
        let Some(from) = from else { return false };
        let plan = FlightPlan::new(
            &picture_of(surface.shown(), aspect),
            &from,
            &crate::pip::screen_px(main, &to),
            ms,
        );
        if !surface.fly(&plan, owner, topmost) {
            return false;
        }
        // La fenêtre PiP : posée d'un coup à l'arrivée, sans commandes ; au retour, cachée.
        if let Some(pip) = self.inner.pip.as_ref() {
            match after {
                AfterMotion::Nothing => pip.place(&to),
                AfterMotion::Restore => pip.hide(),
            }
        }
        self.set_pip_flying(true, cx);
        super::pip_trace::mark("motion", || format!("{ms} fly {from:?} -> {to:?}"));
        let wait = Duration::from_secs_f64(ms / 1000.0) + LANDING_SLACK;
        self.pip_motion = Some(cx.spawn(async move |this, cx| {
            // Entrée : l'image attend, immobile, que le fil de l'interface réponde (la fenêtre PiP
            // qui s'ouvre le gèle à sa première image) — quelques tics à l'heure de suite, ou la
            // patience épuisée.
            let (since, mut calm) = (Instant::now(), 0);
            while opening && calm < CALM_TICKS && since.elapsed() < LAUNCH_PATIENCE {
                let tick = Instant::now();
                cx.background_executor().timer(TICK).await;
                match this.update(cx, |_, _| tick.elapsed() < TICK_LATE) {
                    Ok(true) => calm += 1,
                    Ok(false) => calm = 0,
                    Err(_) => return,
                }
            }
            let launched = this.update(cx, |player, _| {
                if let Some(surface) = player.inner.surface.as_deref_mut().and_then(|s| s.windows()) {
                    surface.launch();
                }
            });
            if launched.is_err() {
                return;
            }
            cx.background_executor().timer(wait).await;
            let _ = this.update(cx, |player, cx| player.land_pip(after, cx));
        }));
        true
    }

    /// Sans envol : la fenêtre PiP se pose à `to` d'un coup (la couche y passe, si elle n'y est
    /// pas), ou le lecteur reprend l'image.
    pub(crate) fn place_pip_now(&mut self, to: Box2, after: AfterMotion, cx: &mut Context<Self>) {
        if after == AfterMotion::Restore {
            return self.exit_pip(true, cx);
        }
        let Some(pip) = self.inner.pip.as_ref() else { return };
        pip.place(&to);
        let host = pip.host_hwnd();
        let lent = self
            .inner
            .surface
            .as_deref_mut()
            .and_then(|s| s.windows())
            .map(|s| s.is_lent());
        if lent == Some(false)
            && let Some(px) = self.inner.surface.as_deref_mut().and_then(|s| s.lend(host))
        {
            self.inner.set_output_size(px);
        }
        self.set_pip_flying(false, cx);
        self.watch_pose(cx);
    }

    /// L'envol est fini : l'image se pose dans la fenêtre PiP (mpv rend alors à sa taille), ou la
    /// lecture revient au lecteur — l'image tenue au-dessus de la page jusqu'à son dessin.
    fn land_pip(&mut self, after: AfterMotion, cx: &mut Context<Self>) {
        super::pip_trace::mark("motion-end", String::new);
        match after {
            AfterMotion::Nothing => {
                let Some(host) = self.inner.pip.as_ref().map(|pip| pip.host_hwnd()) else {
                    return;
                };
                let landed = self.inner.surface.as_deref_mut().and_then(|s| s.windows());
                if let Some(px) = landed.and_then(|surface| surface.land_lent(host)) {
                    self.inner.set_output_size(px);
                }
                // Les commandes reviennent quand le tampon neuf est posé (`watch_pose`) : leur
                // dessin occuperait sinon le fil de l'interface pendant qu'il le guette.
            }
            AfterMotion::Restore => {
                if let Some(surface) = self.inner.surface.as_deref_mut().and_then(|s| s.windows()) {
                    surface.prepare_return();
                }
                self.exit_pip(true, cx);
            }
        }
        self.watch_pose(cx);
    }

    /// La sonde : tant qu'un tampon neuf est attendu (ou l'image tenue au retour), la couche se
    /// repose dès sa présentation ; puis les commandes de la fenêtre PiP reviennent. Un envol
    /// nouveau la remplace (il la relancera en se posant).
    pub(crate) fn watch_pose(&mut self, cx: &mut Context<Self>) {
        let since = Instant::now();
        self.pip_motion = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(POLL).await;
                let waiting = this.update(cx, |player, _| {
                    let surface = player.inner.surface.as_deref_mut().and_then(|s| s.windows());
                    surface.is_some_and(|surface| surface.poll_pose(since.elapsed()))
                });
                if !matches!(waiting, Ok(true)) {
                    break;
                }
            }
            let _ = this.update(cx, |player, cx| player.set_pip_flying(false, cx));
        }));
    }

    /// La fenêtre PiP a changé de taille (hors envol) : mpv rend à la nouvelle, la sonde attend son
    /// tampon.
    pub(crate) fn watch_pose_if_settled(&mut self, cx: &mut Context<Self>) {
        let surface = self.inner.surface.as_deref_mut().and_then(|s| s.windows());
        if surface.is_some_and(|surface| !surface.is_flying() && surface.awaits()) {
            self.watch_pose(cx);
        }
    }

    /// Les commandes et le liseré de la fenêtre PiP s'effacent pendant l'envol (ils reviennent à
    /// l'arrivée).
    fn set_pip_flying(&mut self, flying: bool, cx: &mut Context<Self>) {
        if let Some(pip) = self.inner.pip.as_ref() {
            pip.set_border(!flying);
        }
        if let Some(handle) = self.pip_window {
            let _ = handle.update(cx, |view, _, cx| {
                view.flying = flying;
                cx.notify();
            });
        }
    }
}
