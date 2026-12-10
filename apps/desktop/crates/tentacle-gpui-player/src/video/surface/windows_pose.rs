//! Windows : la POSE de la couche vidéo — où et à quelle échelle le compositeur montre le tampon de
//! mpv, d'après le tampon qu'il a vraiment PRÉSENTÉ. Le tampon change de taille quand mpv le refait
//! (`d3d11-composition-size`), une ou deux images APRÈS la demande ; si la couche se posait aussitôt
//! à la nouvelle taille, l'image serait rognée ou trop petite le temps qu'il rende (c'était le cas à
//! chaque pas du PiP jusqu'à la 1.50.0). La couche garde donc le tampon présenté sur la place
//! voulue — à l'échelle s'il n'a pas encore la taille attendue, l'image seule, bandes ôtées — et ne
//! repasse à l'échelle 1 qu'à la présentation du tampon neuf (`poll` : sa taille et son compte de
//! présentations, lus sans bloquer). Partagée (`Rc`) avec les crochets de la fenêtre PiP : un bord
//! tiré la repose dans le message même qui change la fenêtre, sans refaire le tampon à chaque pas.

use std::cell::{Cell, RefCell};

use windows::Win32::Graphics::DirectComposition::{
    IDCompositionClip, IDCompositionDevice, IDCompositionTransform, IDCompositionVisual,
};
use windows::Win32::Graphics::Dxgi::IDXGISwapChain1;

use super::windows::Host;
use super::windows_flight::{clip, still};
use crate::pip::geometry::picture_in;
use crate::pip::rules::Box2;
use crate::pip::win_flight::{fit, picture_of};

/// Un tampon neuf vu dans la chaîne, pas encore présenté.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Pending {
    size: (u32, u32),
    count: u32,
}

pub(crate) struct Poser {
    dcomp: IDCompositionDevice,
    visual: IDCompositionVisual,
    pub(super) chain: RefCell<Option<IDXGISwapChain1>>,
    /// La taille du tampon PRÉSENTÉ en dernier (pixels).
    shown: Cell<(u32, u32)>,
    pending: Cell<Option<Pending>>,
    /// Le compte de présentations à la lecture précédente.
    count: Cell<u32>,
    /// Le ratio de l'image.
    pub(super) aspect: Cell<f64>,
    /// La place du tampon ENTIER dans la fenêtre hôte, à la taille attendue (pixels) ; `None` : la
    /// couche ne se pose pas d'ici (elle vole, sa matrice est animée).
    slot: Cell<Option<Box2>>,
    /// La taille demandée à mpv (pixels) : celle de `slot`.
    pub(super) expected: Cell<(u32, u32)>,
    /// Où est la couche ; dans la fenêtre principale elle se pose toujours à l'échelle 1 (comme
    /// avant le PiP).
    pub(super) host: Cell<Host>,
    /// Un bord de la fenêtre PiP est tiré (boucle de redimensionnement du système) : mpv garde sa
    /// taille jusqu'au lâcher, la couche suit la fenêtre à l'échelle.
    pub(super) live: Cell<bool>,
}

impl Poser {
    pub(super) fn new(dcomp: IDCompositionDevice, visual: IDCompositionVisual) -> Self {
        Self {
            dcomp,
            visual,
            chain: RefCell::new(None),
            shown: Cell::new((0, 0)),
            pending: Cell::new(None),
            count: Cell::new(0),
            aspect: Cell::new(16.0 / 9.0),
            slot: Cell::new(None),
            expected: Cell::new((0, 0)),
            host: Cell::new(Host::Main),
            live: Cell::new(false),
        }
    }

    /// Le tampon présenté (pixels).
    pub(super) fn shown(&self) -> (u32, u32) {
        self.shown.get()
    }

    /// Un tampon tout neuf (mpv vient de créer sa chaîne) : sa taille est celle de la chaîne.
    pub(super) fn chain_changed(&self) {
        let chain = self.chain.borrow();
        let Some(chain) = chain.as_ref() else { return };
        // SAFETY : la chaîne est retenue ; deux lectures sans effet.
        let (desc, count) = unsafe { (chain.GetDesc1(), chain.GetLastPresentCount()) };
        if let Ok(desc) = desc {
            self.shown.set((desc.Width, desc.Height));
            self.pending.set(None);
        }
        self.count.set(count.unwrap_or(0));
    }

    /// Une autre taille vient d'être demandée à mpv : le compte de présentations repart d'ici (un
    /// compte d'il y a longtemps ferait prendre pour présenté un tampon seulement retaillé).
    pub(super) fn sync_count(&self) {
        let chain = self.chain.borrow();
        let Some(chain) = chain.as_ref() else { return };
        // SAFETY : la chaîne est retenue ; une lecture sans effet.
        if let Ok(count) = unsafe { chain.GetLastPresentCount() } {
            self.count.set(count);
            self.pending.set(None);
        }
    }

    /// Lit la chaîne : un tampon d'une autre taille, puis présenté, devient le tampon montré.
    /// `true` : il a changé (la couche se repose).
    pub(super) fn poll(&self) -> bool {
        let chain = self.chain.borrow();
        let Some(chain) = chain.as_ref() else { return false };
        // SAFETY : la chaîne est retenue ; deux lectures sans effet, sûres depuis ce fil.
        let (desc, count) = unsafe { (chain.GetDesc1(), chain.GetLastPresentCount()) };
        let (Ok(desc), Ok(count)) = (desc, count) else {
            return false;
        };
        let size = (desc.Width, desc.Height);
        let before = self.count.replace(count);
        if size != self.shown.get() && self.pending.get().is_none_or(|p| p.size != size) {
            crate::video::pip_trace::mark("poll", || format!("{} seen {before} -> {count}", size.0));
        }
        match self.pending.get() {
            _ if size == self.shown.get() => {
                self.pending.set(None);
                false
            }
            Some(pending) if pending.size == size && count != pending.count => {
                self.pending.set(None);
                self.shown.set(size);
                true
            }
            Some(pending) if pending.size == size => false,
            // Vu pour la première fois : présenté s'il l'a été depuis la lecture précédente.
            _ => {
                self.pending.set(Some(Pending { size, count: before }));
                if count != before {
                    self.pending.set(None);
                    self.shown.set(size);
                    return true;
                }
                false
            }
        }
    }

    /// Un geste de la main sur la fenêtre PiP, dit par ses crochets dans le message même.
    pub(crate) fn gesture(&self, live: crate::pip::Live) {
        match live {
            crate::pip::Live::Enter => self.live.set(true),
            crate::pip::Live::Size(width, height) => self.lent_resized(width, height),
            crate::pip::Live::Exit => self.live.set(false),
        }
    }

    /// Sa nouvelle taille (pixels), dans le message même qui la change — la couche prêtée la
    /// remplit tout de suite, à l'échelle du tampon présenté.
    fn lent_resized(&self, width: i32, height: i32) {
        if self.host.get() != Host::Lent || width < 1 || height < 1 {
            return;
        }
        let whole = Box2 {
            x: 0.0,
            y: 0.0,
            width: f64::from(width),
            height: f64::from(height),
        };
        self.slot.set(Some(whole));
        if !self.live.get() && self.expected.replace((width as u32, height as u32)) != (width as u32, height as u32) {
            self.sync_count();
        }
        self.pose();
        // SAFETY : périphérique vivant, fil de l'interface.
        let _ = unsafe { self.dcomp.Commit() };
    }

    /// Un tampon neuf est-il attendu (une autre taille que celle présentée) ?
    pub(super) fn awaits(&self, expected: (u32, u32)) -> bool {
        self.shown.get() != expected && expected.0 > 1 && expected.1 > 1
    }

    pub(super) fn set_slot(&self, slot: Option<Box2>) {
        self.slot.set(slot);
    }

    pub(super) fn slot(&self) -> Option<Box2> {
        self.slot.get()
    }

    /// Pose la couche : le tampon entier sur `slot` s'il en a la taille ; sinon son IMAGE
    /// (bandes ôtées) à l'échelle, sur l'image de `slot`. À déposer par l'appelant (`Commit`).
    pub(super) fn pose(&self) {
        let Some(slot) = self.slot.get() else { return };
        let shown = self.shown.get();
        let near = |pixels: u32, points: f64| (f64::from(pixels) - points).abs() <= 1.0;
        let exact = (near(shown.0, slot.width) && near(shown.1, slot.height)) || self.host.get() == Host::Main;
        // SAFETY : objets COM du périphérique, fil de l'interface.
        unsafe {
            if exact || shown.0 < 2 || shown.1 < 2 {
                let _ = self.visual.SetTransform(None::<&IDCompositionTransform>);
                let _ = self.visual.SetClip(None::<&IDCompositionClip>);
                let _ = self.visual.SetOffsetX2(slot.x.round() as f32);
                let _ = self.visual.SetOffsetY2(slot.y.round() as f32);
            } else {
                let aspect = self.aspect.get();
                let source = picture_of(shown, aspect);
                let affine = fit(&source, &picture_in(&slot, aspect), (0.0, 0.0));
                let _ = self.visual.SetOffsetX2(0.0);
                let _ = self.visual.SetOffsetY2(0.0);
                if let Some(matrix) = still(&self.dcomp, affine) {
                    let _ = self.visual.SetTransform(&matrix);
                }
                if let Some(cut) = clip(&self.dcomp, &source) {
                    let _ = self.visual.SetClip(&cut);
                }
            }
        }
        // Bancs : la largeur du tampon avec laquelle l'image est JUSTE (`pip_trace.rs`).
        let right = if exact { slot.width.round() } else { f64::from(shown.0) };
        crate::video::pip_trace::mark("expect", || format!("{right} {}", slot.width.round()));
    }
}
