//! La fenêtre PiP de Windows : la fenêtre GPUI du PiP (`view.rs` y dessine les boutons de la
//! référence), à qui la couche vidéo DirectComposition est PRÊTÉE (`compositor_windows.cpp` de la
//! coquille : un seul périphérique pour les deux arbres). Comme `pip_windows.cpp` : sans cadre ni
//! marge, coins arrondis du système (Windows 11), bords de redimensionnement qui répondent à
//! `WM_NCHITTEST` (`win_grips.rs`) ; le ratio de l'image et les bornes communes sont tenus pendant
//! le geste (`WM_SIZING`, `resize::pulled_box`). Ancrée : fenêtre POSSÉDÉE par la principale
//! (toujours devant elle, jamais au-dessus des autres) ; flottante : au-dessus de tout. Elle se
//! pose d'un coup : c'est l'IMAGE qui vole (`video/pip_win_flight.rs`).
//!
//! En ARRIÈRE-PLAN (`TENTACLE_BACKGROUND`, bancs) la fenêtre reste possédée et ne flotte jamais :
//! elle ne passe pas devant les autres applications de l'utilisateur.

use std::sync::OnceLock;

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_COLOR_DEFAULT, DWMWA_COLOR_NONE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    DwmSetWindowAttribute,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GWLP_HWNDPARENT, IsWindowVisible, SW_HIDE, SW_SHOWNOACTIVATE, SetWindowLongPtrW, SetWindowTextW, ShowWindowAsync,
};
use windows::core::HSTRING;

use super::rules::{self, Box2};
use super::win_grips::grips_of;
use super::windows_geometry::{caption, client_on_screen, scale_of, to_pixels, to_rules, window_rect, work_area};
use super::windows_hooks::{Callbacks, Hooks};
use super::windows_ops::Op;
use crate::contract::PipMode;
use crate::video::surface::WindowAnchor;

/// L'app tourne en arrière-plan (bancs) : la fenêtre PiP ne passe jamais devant.
fn behind() -> bool {
    static BEHIND: OnceLock<bool> = OnceLock::new();
    *BEHIND.get_or_init(crate::hooks::background)
}

/// Comment naît la fenêtre PiP.
pub struct PipStart {
    pub mode: PipMode,
    /// La taille de la VIDÉO demandée.
    pub size: (f64, f64),
    /// Le ratio de l'image.
    pub aspect: f64,
}

pub struct PipWindow {
    hwnd: HWND,
    main: HWND,
    mode: PipMode,
    aspect: f64,
    hooks: Hooks,
}

impl PipWindow {
    /// Fait de la fenêtre GPUI de `anchor` la fenêtre PiP de la fenêtre `main`, posée à sa place
    /// (son coin), qu'elle rend : l'image y vole (`calls` : ce que la fenêtre dit au lecteur).
    pub fn adopt(
        anchor: &WindowAnchor,
        main: &WindowAnchor,
        start: PipStart,
        calls: Callbacks,
    ) -> Option<(Self, Box2)> {
        let PipStart { mode, size, aspect } = start;
        let hwnd = anchor.hwnd();
        let main = main.hwnd();
        let round = DWMWCP_ROUND;
        // SAFETY : la fenêtre de GPUI vit tant que l'entité la tient ; Windows 10 refuse l'attribut.
        let _ = unsafe {
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                (&raw const round).cast(),
                std::mem::size_of_val(&round) as u32,
            )
        };
        let hooks = Hooks::install(hwnd, aspect, calls)?;
        // Les gestes de fenêtre passent par la file de la sous-classe (`windows_ops.rs`) : jamais
        // pendant une mise à jour de GPUI.
        hooks.post(Op::Frame);
        let mut pip = Self {
            hwnd,
            main,
            mode,
            aspect,
            hooks,
        };
        // La fenêtre naît à sa place ; l'image, elle, part du lecteur.
        let target = pip.retarget(mode, size);
        pip.place(&target);
        pip.start_mode(mode);
        // SAFETY : HWND vivant ; montrée sans prendre le focus (le clavier reste à l'application),
        // par un message posté (hors de GPUI), après la file.
        unsafe {
            let _ = ShowWindowAsync(hwnd, SW_SHOWNOACTIVATE);
        }
        Some((pip, target))
    }

    /// L'échelle des règles : celle de la fenêtre PRINCIPALE (son écran).
    fn scale(&self) -> f64 {
        scale_of(self.main)
    }

    /// Le cadre de la fenêtre en ce moment (repère des règles).
    pub fn current(&self) -> Box2 {
        let k = self.scale();
        // Une place demandée et pas encore jouée fait foi (l'animation part d'elle).
        match self.hooks.pending_place() {
            Some((x, y, w, h)) => Box2 {
                x: f64::from(x) / k,
                y: f64::from(y) / k,
                width: f64::from(w) / k,
                height: f64::from(h) / k,
            },
            None => to_rules(window_rect(self.hwnd), k),
        }
    }

    /// Pose la fenêtre (une image d'une animation, ou sa place finale).
    pub fn place(&self, b: &Box2) {
        let (x, y, w, h) = to_pixels(b, self.scale());
        self.hooks.post(Op::Place(x, y, w, h));
    }

    /// La taille de la VIDÉO en ce moment (la fenêtre entière : aucun cadre sous Windows).
    pub fn video_size(&self) -> (f64, f64) {
        let b = self.current();
        (b.width.max(1.0), b.height.max(1.0))
    }

    pub fn mode(&self) -> PipMode {
        self.mode
    }

    /// Au-dessus de toutes les fenêtres (flottante, hors des bancs).
    pub fn floats(&self) -> bool {
        self.mode == PipMode::Floating && !behind()
    }

    /// Le liseré du système (Windows 11) : effacé pendant l'envol, la fenêtre encore vide ne se
    /// voit pas sous l'image qui arrive.
    pub fn set_border(&self, shown: bool) {
        let color = if shown { DWMWA_COLOR_DEFAULT } else { DWMWA_COLOR_NONE };
        // SAFETY : HWND vivant ; un attribut du compositeur, sans message à GPUI (Windows 10 le refuse).
        let _ = unsafe {
            DwmSetWindowAttribute(
                self.hwnd,
                DWMWA_BORDER_COLOR,
                (&raw const color).cast(),
                std::mem::size_of_val(&color) as u32,
            )
        };
    }

    /// Effacée (le retour au lecteur : l'image y vole seule).
    pub fn hide(&self) {
        // SAFETY : HWND vivant ; message posté, hors de GPUI.
        unsafe {
            let _ = ShowWindowAsync(self.hwnd, SW_HIDE);
        }
    }

    /// Bancs : le cadre de la fenêtre à l'écran (x, y, largeur, hauteur ; points, haut à gauche).
    pub fn frame(&self) -> (f64, f64, f64, f64) {
        let b = self.current();
        (b.x, b.y, b.width, b.height)
    }

    /// La fenêtre qui reçoit la couche vidéo prêtée.
    pub fn host_hwnd(&self) -> *const std::ffi::c_void {
        self.hwnd.0.cast_const()
    }

    /// Ancré ou flottant, et sa taille (bornée par la part permise de la zone) : la place VISÉE,
    /// que l'appelant pose d'un coup ou anime (`video/pip_motion.rs`).
    pub fn retarget(&mut self, mode: PipMode, size: (f64, f64)) -> Box2 {
        let k = self.scale();
        let (area, share) = match mode {
            PipMode::Docked => (to_rules(client_on_screen(self.main), k), rules::MAX_SHARE_DOCKED),
            PipMode::Floating => (to_rules(work_area(self.main), k), rules::MAX_SHARE_FLOATING),
        };
        let (w, h) = rules::window_size(size.0, size.1, self.aspect, &area, share);
        // SAFETY : HWND vivant.
        let visible = unsafe { IsWindowVisible(self.hwnd) }.as_bool();
        let target = if self.mode == mode && visible {
            rules::resize_in_place(&self.current(), w, h, &area)
        } else {
            rules::corner_placement(w, h, &area)
        };
        // Un bord tiré par la main : les bornes communes du mode, en pixels.
        let limits = rules::width_limits(self.aspect, &area, share);
        let limits_px = rules::WidthLimits {
            min: limits.min * k,
            max: limits.max * k,
        };
        self.hooks.set_guard(self.aspect, limits_px);
        if self.mode != mode {
            self.mode = mode;
            self.start_mode(mode);
        }
        target
    }

    /// Un bord tiré par la main est lâché : la place dans les bornes de son mode. Ancrée, elle
    /// regagne son coin de l'application ; flottante, elle reste où la main l'a laissée.
    pub fn settle_after_resize(&mut self) -> Box2 {
        let (width, _) = self.video_size();
        let target = self.retarget(self.mode, (width, 0.0));
        if self.mode == PipMode::Docked {
            let area = to_rules(client_on_screen(self.main), self.scale());
            return rules::corner_placement(target.width, target.height, &area);
        }
        target
    }

    /// Ancrée : sa place suit la fenêtre principale (déplacée, redimensionnée), d'un coup.
    pub fn follow_main(&mut self) {
        if self.mode == PipMode::Docked {
            let (width, height) = self.video_size();
            let target = self.retarget(PipMode::Docked, (width, height));
            self.place(&target);
        }
    }

    /// Le titre, le propriétaire et le niveau du mode.
    fn start_mode(&mut self, mode: PipMode) {
        let floating = mode == PipMode::Floating && !behind();
        self.hooks.set_grips(grips_of(mode));
        // SAFETY : HWND vivants, fil de l'interface. Possédée, la fenêtre reste devant la principale
        // (et part avec elle si elle se réduit) ; flottante, elle n'a plus de propriétaire.
        unsafe {
            let _ = SetWindowTextW(self.hwnd, &HSTRING::from(caption(mode)));
            let owner = if floating { 0 } else { self.main.0 as isize };
            SetWindowLongPtrW(self.hwnd, GWLP_HWNDPARENT, owner);
        }
        self.hooks.post(Op::Level { topmost: floating });
    }
}

impl Drop for PipWindow {
    fn drop(&mut self) {
        self.hooks.remove();
        // La fenêtre est à GPUI : elle part par `remove_window` ; ici elle s'efface seulement.
        // SAFETY : HWND vivant (GPUI le détruit après) ; message posté, hors de GPUI.
        unsafe {
            let _ = ShowWindowAsync(self.hwnd, SW_HIDE);
        }
    }
}
