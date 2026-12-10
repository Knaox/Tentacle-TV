//! Windows : la couche vidéo PRÊTÉE à la fenêtre PiP, ou en VOL entre deux places. Trois hôtes : la
//! fenêtre principale (sa cible « en dessous »), la fenêtre PiP (sa cible, du même périphérique),
//! la fenêtre d'envol (`windows_flight.rs`). Passer de l'un à l'autre est UN dépôt : la couche n'est
//! jamais entre deux fenêtres. Au retour, l'image reste tenue dans la fenêtre d'envol, au-dessus de
//! la page, tant que la page du lecteur n'est pas dessinée et que mpv n'a pas présenté son tampon à
//! la taille du lecteur ; elle passe alors sous la page, à la même place.

use std::time::{Duration, Instant};

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::DirectComposition::IDCompositionVisual;

use super::WinSurface;
use crate::pip::rules::Box2;
use crate::pip::win_flight::FlightPlan;
use crate::video::surface::windows_flight::{FlightWindow, clip, flying, still};

/// Où est la couche.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Host {
    Main,
    Lent,
    Flight,
}

/// Une image tenue au retour qui n'a pas vu la page du lecteur passe dessous d'office.
const HOLD_PATIENCE: Duration = Duration::from_millis(700);
/// Un tampon attendu qui ne vient pas : on cesse de sonder (la pose à l'échelle reste juste).
const POLL_PATIENCE: Duration = Duration::from_millis(1500);

impl WinSurface {
    /// Quitte l'arbre où est la couche (avant d'entrer dans un autre : un visuel, un parent).
    fn detach(&self) {
        // SAFETY : objets COM vivants, fil de l'interface.
        unsafe {
            let none = None::<&IDCompositionVisual>;
            let _ = match self.poser.host.get() {
                Host::Main => self.target.SetRoot(none),
                Host::Lent => self.lent.as_ref().map_or(Ok(()), |lent| lent.SetRoot(none)),
                Host::Flight => self
                    .flight
                    .as_ref()
                    .map_or(Ok(()), |flight| flight.target.SetRoot(none)),
            };
        }
    }

    /// La cible de la fenêtre PiP `pip` (créée une fois).
    fn lent_target(&mut self, pip: HWND) -> bool {
        if self.lent.is_none() {
            // SAFETY : fil de l'interface ; la fenêtre PiP vit plus longtemps que le prêt.
            self.lent = unsafe { self.dcomp.CreateTargetForHwnd(pip, false) }.ok();
        }
        self.lent.is_some()
    }

    /// La couche passe dans la fenêtre PiP `pip`, qu'elle remplit — tout de suite (sans envol) ou
    /// à l'arrivée d'un envol. mpv GARDE sa taille (celle du lecteur) tant que la couche est
    /// prêtée : la couche se pose à l'échelle d'un tampon qui ne change pas — aucune course entre
    /// le tampon neuf de mpv et la pose (mesuré : 33 à 80 ms d'image à la mauvaise échelle).
    /// Rend toujours `None` : rien à demander à mpv.
    pub(super) fn lend_to(&mut self, pip: HWND) -> Option<(u32, u32)> {
        if !self.lent_target(pip) {
            return None;
        }
        self.detach();
        // SAFETY : objets COM vivants, fil de l'interface.
        unsafe {
            self.lent.as_ref()?.SetRoot(&self.visual).ok()?;
        }
        self.poser.host.set(Host::Lent);
        self.hwnd = pip;
        let size = self.client_pixels();
        self.repose(Some(whole(size)), self.poser.shown());
        self.end_flight();
        None
    }

    /// La fenêtre PiP a changé de taille : la couche la remplit, à l'échelle (mpv garde sa taille).
    pub(super) fn fit_lent_now(&mut self) -> Option<(u32, u32)> {
        if self.poser.host.get() != Host::Lent || self.poser.live.get() {
            return None;
        }
        let size = self.client_pixels();
        self.repose(Some(whole(size)), self.poser.shown());
        None
    }

    /// La couche revient à la fenêtre principale. Au retour au lecteur (`prepare_return`) elle
    /// reste tenue dans la fenêtre d'envol, à la place du lecteur, jusqu'à `release_held`.
    pub(super) fn reclaim_now(&mut self) {
        let lent = self.lent.take();
        self.hwnd = self.home;
        let held = self.returning && self.poser.host.get() == Host::Flight;
        self.returning = false;
        if held && let (Some(frame), Some(flight)) = (self.frame, self.flight.as_ref()) {
            let (x, y, ..) = flight.stage;
            let (slot, size) = self.home_slot(frame);
            let origin = self.client_origin();
            let on_screen = Box2 {
                x: slot.x + f64::from(origin.0 - x),
                y: slot.y + f64::from(origin.1 - y),
                ..slot
            };
            self.held = Some((0, Instant::now()));
            self.repose(Some(on_screen), size);
        } else {
            self.detach();
            // SAFETY : objets COM vivants, fil de l'interface.
            unsafe {
                let _ = self.target.SetRoot(&self.visual);
            }
            self.poser.host.set(Host::Main);
            self.end_flight();
            if let Some(frame) = self.frame {
                self.put(frame);
            }
        }
        if let Some(lent) = lent {
            // SAFETY : la cible de la fenêtre PiP, qui ne porte plus la couche.
            unsafe {
                let _ = lent.SetRoot(None::<&IDCompositionVisual>);
                let _ = self.dcomp.Commit();
            }
        }
    }

    /// Le retour au lecteur est en cours : la couche sera tenue (`reclaim_now`).
    pub(crate) fn prepare_return(&mut self) {
        self.returning = true;
    }

    /// L'image passe dans une fenêtre d'envol devant `owner` (au-dessus de tout si `topmost`),
    /// IMMOBILE à son départ : l'envol part par `launch`, quand le fil de l'interface répond (ouvrir
    /// la fenêtre PiP le gèle jusqu'à 400 ms, et le compositeur s'arrête avec lui — l'image sauterait
    /// la moitié du chemin). `false` : la fenêtre n'a pas pu s'ouvrir, rien n'a changé.
    pub(crate) fn fly(&mut self, plan: &FlightPlan, owner: HWND, topmost: bool) -> bool {
        let Some(window) = FlightWindow::open(&self.dcomp, owner, topmost, plan.stage) else {
            return false;
        };
        let (Some(matrix), Some(cut)) = (still(&self.dcomp, plan.from), clip(&self.dcomp, &plan.clip)) else {
            return false;
        };
        self.detach();
        // SAFETY : objets COM vivants, fil de l'interface ; UN dépôt — la couche quitte son hôte et
        // paraît dans la fenêtre d'envol, à la même place.
        unsafe {
            if window.target.SetRoot(&self.visual).is_err() {
                return false;
            }
            let _ = self.visual.SetOffsetX2(0.0);
            let _ = self.visual.SetOffsetY2(0.0);
            let _ = self.visual.SetTransform(&matrix);
            let _ = self.visual.SetClip(&cut);
            let _ = self.dcomp.Commit();
        }
        self.poser.host.set(Host::Flight);
        self.poser.set_slot(None);
        self.held = None;
        // La fenêtre d'envol d'avant (un envol enchaîné) part APRÈS le dépôt.
        self.flight = Some(window);
        self.plan = Some((*plan, None));
        let shown = self.poser.shown();
        crate::video::pip_trace::mark("expect", || format!("{} fly", shown.0));
        true
    }

    /// L'envol part : le compositeur anime la couche dès ce dépôt.
    pub(crate) fn launch(&mut self) {
        let Some((plan, None)) = self.plan.filter(|_| self.poser.host.get() == Host::Flight) else {
            return;
        };
        if let Some(matrix) = flying(&self.dcomp, &plan) {
            // SAFETY : objets COM vivants, fil de l'interface.
            unsafe {
                let _ = self.visual.SetTransform(&matrix);
                let _ = self.dcomp.Commit();
            }
        }
        self.plan = Some((plan, Some(Instant::now())));
        crate::video::pip_trace::mark("launch", String::new);
    }

    /// L'image en vol, là où elle est EN CE MOMENT (pixels d'écran) — d'où part un envol enchaîné.
    pub(crate) fn in_flight(&self) -> Option<Box2> {
        if self.poser.host.get() != Host::Flight || self.held.is_some() {
            return None;
        }
        let (plan, started) = self.plan?;
        let t = if let Some(started) = started.filter(|_| plan.ms > 0.0) {
            (started.elapsed().as_secs_f64() * 1000.0 / plan.ms).min(1.0)
        } else if started.is_none() {
            0.0
        } else {
            1.0
        };
        let shown = plan.at(t).apply(&plan.clip);
        let (x, y, ..) = plan.stage;
        Some(Box2 {
            x: shown.x + f64::from(x),
            y: shown.y + f64::from(y),
            ..shown
        })
    }

    /// L'envol est arrivé dans la fenêtre PiP `pip` : la couche s'y pose (`lend_to`).
    pub(crate) fn land_lent(&mut self, pip: *const std::ffi::c_void) -> Option<(u32, u32)> {
        if pip.is_null() {
            return None;
        }
        self.lend_to(HWND(pip.cast_mut()))
    }

    /// La page du lecteur s'est dessinée (sa place, `place` ou `slot_seen`).
    pub(crate) fn sighted(&mut self) {
        if let Some((seen, since)) = self.held {
            self.held = Some((seen.saturating_add(1), since));
        }
    }

    /// Sonde la chaîne de mpv : un tampon neuf présenté repose la couche ; une image tenue passe
    /// sous la page dès que la page est là et le tampon à la taille du lecteur. `true` : il faut
    /// sonder encore.
    pub(crate) fn poll_pose(&mut self, waited: Duration) -> bool {
        if self.poser.poll() {
            self.repose(self.poser.slot(), self.poser.expected.get());
        }
        if let Some((seen, since)) = self.held {
            let ready = seen > 0 && !self.poser.awaits(self.poser.expected.get());
            if ready || since.elapsed() >= HOLD_PATIENCE {
                self.release_held();
            }
            return self.held.is_some();
        }
        self.awaits() && waited < POLL_PATIENCE
    }

    /// L'image tenue passe sous la page du lecteur, à sa place (un dépôt).
    fn release_held(&mut self) {
        self.held = None;
        self.detach();
        // SAFETY : objets COM vivants, fil de l'interface.
        unsafe {
            let _ = self.target.SetRoot(&self.visual);
        }
        self.poser.host.set(Host::Main);
        if let Some(frame) = self.frame {
            self.put(frame);
        }
        self.end_flight();
        crate::video::pip_trace::mark("visual", || "release".into());
    }

    /// La fenêtre d'envol part (la couche n'y est plus).
    fn end_flight(&mut self) {
        self.flight = None;
        self.plan = None;
    }

    /// Pose la couche : le tampon attendu (`size`) sur `slot` (repère de son hôte), un dépôt.
    pub(super) fn repose(&self, slot: Option<Box2>, size: (u32, u32)) {
        if self.poser.expected.replace(size) != size {
            self.poser.sync_count();
        }
        self.poser.set_slot(slot);
        self.poser.pose();
        // SAFETY : périphérique vivant, fil de l'interface.
        let _ = unsafe { self.dcomp.Commit() };
    }

    pub(crate) fn is_lent(&self) -> bool {
        self.poser.host.get() == Host::Lent
    }

    pub(crate) fn is_flying(&self) -> bool {
        self.poser.host.get() == Host::Flight && self.held.is_none()
    }

    /// Un tampon d'une autre taille est attendu de mpv, ou l'image est tenue au retour.
    pub(crate) fn awaits(&self) -> bool {
        self.held.is_some() || self.poser.awaits(self.poser.expected.get())
    }

    pub(crate) fn shown(&self) -> (u32, u32) {
        self.poser.shown()
    }
}

/// Le tampon entier d'une fenêtre de `size` pixels, à son origine.
fn whole(size: (u32, u32)) -> Box2 {
    Box2 {
        x: 0.0,
        y: 0.0,
        width: f64::from(size.0),
        height: f64::from(size.1),
    }
}
