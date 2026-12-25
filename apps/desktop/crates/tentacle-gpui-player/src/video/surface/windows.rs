//! Windows : la vidéo SOUS la page, dans la MÊME fenêtre — le montage de la coquille CEF
//! (`apps/desktop-cef/src/platform/windows/video_surface_windows.cpp`) : mpv rend dans SA chaîne
//! d'échange « pour la composition » (`gpu-context=d3d11`, `d3d11-output-mode=composition`,
//! `d3d11-composition-size`), le lecteur la remet (`display-swapchain`) et elle devient le contenu
//! d'un visuel DirectComposition. Aucune fenêtre de mpv, aucune fenêtre fille.
//!
//! GPUI tient la cible DirectComposition « au-dessus » de sa fenêtre (`CreateTargetForHwnd(hwnd,
//! TRUE)`, chaîne à alpha prémultiplié). Une fenêtre peut avoir AUSSI une cible « en dessous »
//! (`FALSE`) : c'est la nôtre. La vidéo passe sous la page, qui la laisse voir là où rien n'est
//! peint (`Chrome::Stage`) — sans retoucher GPUI. Tous les appels : fil de l'interface. Le PiP :
//! la couche prêtée à la fenêtre PiP, ou en vol (`windows_lend.rs`) ; sa pose d'après le tampon
//! présenté (`windows_pose.rs`).

use std::rc::Rc;
use std::time::Instant;

use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::DirectComposition::{
    DCOMPOSITION_BITMAP_INTERPOLATION_MODE_LINEAR, IDCompositionDevice, IDCompositionTarget, IDCompositionVisual,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_R10G10B10A2_UNORM, DXGI_FORMAT_R16G16B16A16_FLOAT};
use windows::Win32::Graphics::Dxgi::IDXGISwapChain1;
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;
use windows::core::{IUnknown, Interface};

use super::windows_anchor::{WindowAnchor, format_name};
use super::windows_device::composition_device;
use super::windows_flight::FlightWindow;
use super::windows_pose::Poser;
use super::{RectPt, SurfaceColorState, VideoSurface};
use crate::pip::rules::Box2;
use crate::pip::win_flight::FlightPlan;

#[path = "windows_lend.rs"]
mod lend;
pub(crate) use lend::Host;

pub struct WinSurface {
    /// La fenêtre qui PORTE la couche (la principale, ou la fenêtre PiP qui l'emprunte) : son DPI
    /// fait la taille en pixels.
    hwnd: HWND,
    /// La fenêtre principale, où la couche revient.
    home: HWND,
    dcomp: IDCompositionDevice,
    target: IDCompositionTarget,
    /// PiP : la cible « en dessous » de la fenêtre PiP, du MÊME périphérique (un visuel ne change
    /// d'arbre qu'entre cibles d'un même périphérique, `compositor_windows.cpp`).
    lent: Option<IDCompositionTarget>,
    visual: IDCompositionVisual,
    /// La pose de la couche et la chaîne de mpv, retenue (l'image reste valable même si mpv libère
    /// sa sortie avant nous) ; partagée avec les crochets de la fenêtre PiP.
    poser: Rc<Poser>,
    /// La fenêtre d'envol, tant que la couche y vole (ou y est tenue au retour).
    flight: Option<FlightWindow>,
    /// L'envol en cours et son départ (`None` : pas encore lancé) — d'où part un envol enchaîné.
    plan: Option<(FlightPlan, Option<Instant>)>,
    /// Le retour au lecteur est demandé : la couche sera tenue au-dessus de la page.
    returning: bool,
    /// La couche tenue au retour : les dessins de la page du lecteur vus depuis, et depuis quand.
    held: Option<(u8, Instant)>,
    visible: bool,
    frame: Option<RectPt>,
}

impl WinSurface {
    pub fn create(anchor: &WindowAnchor) -> Option<Self> {
        let hwnd = anchor.hwnd();
        let dcomp = composition_device()?;
        // SAFETY : fil de l'interface ; la fenêtre vit tant que GPUI la tient (la surface meurt avant).
        unsafe {
            let target = dcomp.CreateTargetForHwnd(hwnd, false).ok()?;
            let visual = dcomp.CreateVisual().ok()?;
            // Posée à l'échelle dans le PiP : filtrée, jamais au plus proche voisin.
            let _ = visual.SetBitmapInterpolationMode(DCOMPOSITION_BITMAP_INTERPOLATION_MODE_LINEAR);
            target.SetRoot(&visual).ok()?;
            dcomp.Commit().ok()?;
            Some(Self {
                hwnd,
                home: hwnd,
                poser: Rc::new(Poser::new(dcomp.clone(), visual.clone())),
                dcomp,
                target,
                lent: None,
                visual,
                flight: None,
                plan: None,
                returning: false,
                held: None,
                visible: false,
                frame: None,
            })
        }
    }

    /// La pose de la couche, pour les crochets de la fenêtre PiP (un bord tiré).
    pub(crate) fn poser(&self) -> Rc<Poser> {
        self.poser.clone()
    }

    /// Le ratio de l'image (la pose à l'échelle garde l'image, bandes ôtées).
    pub(crate) fn set_aspect(&self, aspect: f64) {
        self.poser.aspect.set(aspect);
    }

    /// La taille en pixels de la zone cliente de la fenêtre qui porte la couche (PiP : la vidéo
    /// la remplit, la fenêtre n'a pas de cadre sous Windows).
    fn client_pixels(&self) -> (u32, u32) {
        let mut rect = RECT::default();
        // SAFETY : un HWND vivant (la fenêtre PiP part après le retour de la couche).
        if unsafe { GetClientRect(self.hwnd, &mut rect) }.is_err() {
            return self.poser.expected.get();
        }
        (
            (rect.right - rect.left).max(0) as u32,
            (rect.bottom - rect.top).max(0) as u32,
        )
    }

    /// L'origine de la zone cliente de la fenêtre principale, à l'écran (pixels).
    fn client_origin(&self) -> (i32, i32) {
        let mut origin = POINT::default();
        // SAFETY : un HWND vivant ; un échec laisse l'origine à zéro.
        let _ = unsafe { ClientToScreen(self.home, &mut origin) };
        (origin.x, origin.y)
    }

    /// La place de la vidéo dans la fenêtre principale (pixels de sa zone cliente) et sa taille.
    fn home_slot(&self, frame: RectPt) -> (Box2, (u32, u32)) {
        // SAFETY : un HWND valide (ou une réponse 0, traitée).
        let dpi = unsafe { GetDpiForWindow(self.home) };
        let k = if dpi == 0 { 1.0 } else { f64::from(dpi) / 96.0 };
        let size = (
            (frame.width * k).round().max(0.0) as u32,
            (frame.height * k).round().max(0.0) as u32,
        );
        let slot = Box2 {
            x: (frame.x * k).round(),
            y: (frame.y * k).round(),
            width: f64::from(size.0),
            height: f64::from(size.1),
        };
        (slot, size)
    }

    /// Pose le visuel à `frame` dans la fenêtre principale ; la chaîne de mpv en prend la taille.
    fn put(&mut self, frame: RectPt) {
        let (slot, size) = self.home_slot(frame);
        self.repose(Some(slot), size);
    }

    fn apply_content(&self) {
        // SAFETY : objets COM vivants, fil de l'interface.
        unsafe {
            let _ = match (self.poser.chain.borrow().as_ref(), self.visible) {
                (Some(chain), true) => self.visual.SetContent(chain),
                _ => self.visual.SetContent(None::<&IUnknown>),
            };
            let _ = self.dcomp.Commit();
        }
    }
}

impl VideoSurface for WinSurface {
    fn show(&mut self) {
        self.visible = true;
        self.apply_content();
    }

    fn hide(&mut self) {
        // Prêtée ou en vol, la couche est l'image du PiP : la page qui démonte sa place ne la cache pas.
        if self.lent.is_some() || self.flight.is_some() {
            return;
        }
        self.visible = false;
        self.apply_content();
    }

    fn place(&mut self, frame: RectPt) {
        self.frame = Some(frame);
        match self.poser.host.get() {
            Host::Main => self.put(frame),
            // Tenue au retour : la page du lecteur se dessine ; prêtée : reposée à son retour.
            Host::Flight => self.sighted(),
            Host::Lent => {}
        }
    }

    fn pixel_size(&self) -> (u32, u32) {
        self.poser.expected.get()
    }

    fn attach_options(&self) -> Vec<(String, String)> {
        let size = self.poser.expected.get();
        vec![
            ("gpu-context".into(), "d3d11".into()),
            ("gpu-api".into(), "d3d11".into()),
            ("d3d11-output-mode".into(), "composition".into()),
            // Comme la coquille CEF sous Windows : la transmission HDR ne se lève que si l'écran
            // est en HDR — un signal PQ vers un écran SDR sort quasi noir.
            ("target-colorspace-hint".into(), "no".into()),
            (
                "d3d11-composition-size".into(),
                format!("{}x{}", size.0.max(2), size.1.max(2)),
            ),
        ]
    }

    fn size_option(&self) -> &'static str {
        "d3d11-composition-size"
    }

    fn color_state(&self) -> SurfaceColorState {
        let chain = self.poser.chain.borrow();
        let Some(chain) = chain.as_ref() else {
            return SurfaceColorState::default();
        };
        // SAFETY : chaîne retenue, lecture seule.
        let Ok(desc) = (unsafe { chain.GetDesc1() }) else {
            return SurfaceColorState::default();
        };
        // DXGI ne relit pas l'espace posé : 10 bits ou flottant = sortie HDR choisie par libplacebo.
        SurfaceColorState {
            colorspace: String::new(),
            pixel_format: format_name(desc.Format).to_owned(),
            wants_edr: desc.Format == DXGI_FORMAT_R10G10B10A2_UNORM || desc.Format == DXGI_FORMAT_R16G16B16A16_FLOAT,
            has_edr_metadata: false,
        }
    }

    fn frame(&self) -> Option<RectPt> {
        self.frame
    }

    fn lend(&mut self, host: *const std::ffi::c_void) -> Option<(u32, u32)> {
        if host.is_null() || self.poser.host.get() == Host::Lent {
            return None;
        }
        self.lend_to(HWND(host.cast_mut()))
    }

    fn fit_lent(&mut self) -> Option<(u32, u32)> {
        self.fit_lent_now()
    }

    fn reclaim(&mut self) {
        self.reclaim_now();
    }

    fn wants_swapchain(&self) -> bool {
        true
    }

    fn set_swapchain(&mut self, address: i64) {
        let raw = address as isize as *mut std::ffi::c_void;
        // SAFETY : adresse lue dans mpv à l'instant ; vérifiée par QueryInterface (qui la retient)
        // avant d'être gardée.
        let chain =
            unsafe { IUnknown::from_raw_borrowed(&raw) }.and_then(|unknown| unknown.cast::<IDXGISwapChain1>().ok());
        let same = chain.as_ref().map(Interface::as_raw) == self.poser.chain.borrow().as_ref().map(Interface::as_raw);
        if same {
            return;
        }
        let address = chain.as_ref().map_or(0, |chain| chain.as_raw() as usize);
        crate::video::pip_trace::set_chain(address);
        *self.poser.chain.borrow_mut() = chain;
        self.poser.chain_changed();
        self.apply_content();
    }

    fn windows(&mut self) -> Option<&mut WinSurface> {
        Some(self)
    }
}

impl Drop for WinSurface {
    fn drop(&mut self) {
        crate::video::pip_trace::set_chain(0);
        // SAFETY : objets COM vivants ; l'arbre quitte la fenêtre avant elle.
        unsafe {
            let _ = self.visual.SetContent(None::<&IUnknown>);
            if let Some(lent) = self.lent.take() {
                let _ = lent.SetRoot(None::<&IDCompositionVisual>);
            }
            let _ = self.target.SetRoot(None::<&IDCompositionVisual>);
            let _ = self.dcomp.Commit();
        }
        // La fenêtre d'envol (s'il en reste une) lâche la couche et part.
        self.flight = None;
    }
}
