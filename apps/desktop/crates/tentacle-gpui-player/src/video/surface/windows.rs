//! Windows : la vidéo SOUS la page, dans la MÊME fenêtre — le montage de la coquille CEF
//! (`apps/desktop-cef/src/platform/windows/video_surface_windows.cpp`) : mpv rend dans SA chaîne
//! d'échange « pour la composition » (`gpu-context=d3d11`, `d3d11-output-mode=composition`,
//! `d3d11-composition-size`), le lecteur la remet (`display-swapchain`) et elle devient le contenu
//! d'un visuel DirectComposition. Aucune fenêtre de mpv, aucune fenêtre fille.
//!
//! GPUI tient la cible DirectComposition « au-dessus » de sa fenêtre (`CreateTargetForHwnd(hwnd,
//! TRUE)`, chaîne à alpha prémultiplié). Une fenêtre peut avoir AUSSI une cible « en dessous »
//! (`FALSE`) : c'est la nôtre. La vidéo passe sous la page, qui la laisse voir là où rien n'est
//! peint (`Chrome::Stage`) — sans retoucher GPUI. Tous les appels : fil de l'interface.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::DirectComposition::{IDCompositionDevice, IDCompositionTarget, IDCompositionVisual};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_R10G10B10A2_UNORM, DXGI_FORMAT_R16G16B16A16_FLOAT};
use windows::Win32::Graphics::Dxgi::IDXGISwapChain1;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;
use windows::core::{IUnknown, Interface};

use super::windows_anchor::{WindowAnchor, composition_device, format_name};
use super::{RectPt, SurfaceColorState, VideoSurface};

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
    /// La chaîne de mpv, retenue : l'image reste valable même si mpv libère sa sortie avant nous.
    chain: Option<IDXGISwapChain1>,
    visible: bool,
    frame: Option<RectPt>,
    size: (u32, u32),
}

impl WinSurface {
    pub fn create(anchor: &WindowAnchor) -> Option<Self> {
        let hwnd = anchor.hwnd();
        let dcomp = composition_device()?;
        // SAFETY : fil de l'interface ; la fenêtre vit tant que GPUI la tient (la surface meurt avant).
        unsafe {
            let target = dcomp.CreateTargetForHwnd(hwnd, false).ok()?;
            let visual = dcomp.CreateVisual().ok()?;
            target.SetRoot(&visual).ok()?;
            dcomp.Commit().ok()?;
            Some(Self {
                hwnd,
                home: hwnd,
                dcomp,
                target,
                lent: None,
                visual,
                chain: None,
                visible: false,
                frame: None,
                size: (0, 0),
            })
        }
    }

    /// L'échelle de la fenêtre (DPI / 96) : les cadres arrivent en points, la chaîne est en pixels.
    fn scale(&self) -> f64 {
        // SAFETY : un HWND valide (ou une réponse 0, traitée).
        let dpi = unsafe { GetDpiForWindow(self.hwnd) };
        if dpi == 0 { 1.0 } else { f64::from(dpi) / 96.0 }
    }

    /// La taille en pixels de la zone cliente de la fenêtre qui porte la couche (PiP : la vidéo
    /// la remplit, la fenêtre n'a pas de cadre sous Windows).
    fn client_pixels(&self) -> (u32, u32) {
        let mut rect = RECT::default();
        // SAFETY : un HWND vivant (la fenêtre PiP part après le retour de la couche).
        if unsafe { GetClientRect(self.hwnd, &mut rect) }.is_err() {
            return self.size;
        }
        (
            (rect.right - rect.left).max(0) as u32,
            (rect.bottom - rect.top).max(0) as u32,
        )
    }

    /// Pose le visuel à `frame` dans la fenêtre principale ; la chaîne de mpv en prend la taille.
    fn put(&mut self, frame: RectPt) {
        let k = self.scale();
        // SAFETY : visuel vivant, fil de l'interface.
        unsafe {
            let _ = self.visual.SetOffsetX2((frame.x * k).round() as f32);
            let _ = self.visual.SetOffsetY2((frame.y * k).round() as f32);
            let _ = self.dcomp.Commit();
        }
        self.size = (
            (frame.width * k).round().max(0.0) as u32,
            (frame.height * k).round().max(0.0) as u32,
        );
    }

    fn apply_content(&self) {
        // SAFETY : objets COM vivants, fil de l'interface.
        unsafe {
            let _ = match (&self.chain, self.visible) {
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
        // Prêtée, la couche est l'image du PiP : la page qui démonte sa place ne la cache pas.
        if self.lent.is_some() {
            return;
        }
        self.visible = false;
        self.apply_content();
    }

    fn place(&mut self, frame: RectPt) {
        self.frame = Some(frame);
        if self.lent.is_none() {
            self.put(frame); // prêtée : reposée à son retour (`reclaim`)
        }
    }

    fn pixel_size(&self) -> (u32, u32) {
        self.size
    }

    fn attach_options(&self) -> Vec<(String, String)> {
        vec![
            ("gpu-context".into(), "d3d11".into()),
            ("gpu-api".into(), "d3d11".into()),
            ("d3d11-output-mode".into(), "composition".into()),
            // Comme la coquille CEF sous Windows : la transmission HDR ne se lève que si l'écran
            // est en HDR — un signal PQ vers un écran SDR sort quasi noir.
            ("target-colorspace-hint".into(), "no".into()),
            (
                "d3d11-composition-size".into(),
                format!("{}x{}", self.size.0.max(2), self.size.1.max(2)),
            ),
        ]
    }

    fn size_option(&self) -> &'static str {
        "d3d11-composition-size"
    }

    fn color_state(&self) -> SurfaceColorState {
        let Some(chain) = &self.chain else {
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
        if host.is_null() || self.lent.is_some() {
            return None;
        }
        let pip = HWND(host.cast_mut());
        // SAFETY : objets COM vivants, fil de l'interface ; hors de l'arbre principal AVANT
        // d'entrer dans l'autre (un visuel, un parent).
        unsafe {
            let target = self.dcomp.CreateTargetForHwnd(pip, false).ok()?;
            let _ = self.target.SetRoot(None::<&IDCompositionVisual>);
            let _ = self.dcomp.Commit();
            target.SetRoot(&self.visual).ok()?;
            let _ = self.visual.SetOffsetX2(0.0);
            let _ = self.visual.SetOffsetY2(0.0);
            let _ = self.dcomp.Commit();
            self.lent = Some(target);
        }
        self.hwnd = pip;
        self.size = self.client_pixels();
        Some(self.size)
    }

    fn fit_lent(&mut self) -> Option<(u32, u32)> {
        self.lent.as_ref()?;
        self.size = self.client_pixels();
        Some(self.size)
    }

    fn reclaim(&mut self) {
        let Some(lent) = self.lent.take() else { return };
        // SAFETY : objets COM vivants, fil de l'interface.
        unsafe {
            let _ = lent.SetRoot(None::<&IDCompositionVisual>);
            let _ = self.dcomp.Commit();
            let _ = self.target.SetRoot(&self.visual);
            let _ = self.dcomp.Commit();
        }
        self.hwnd = self.home;
        // La couche retrouve sa place d'avant (la page ne la redonne que si elle a bougé).
        if let Some(frame) = self.frame {
            self.put(frame);
        }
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
        if chain.as_ref().map(Interface::as_raw) == self.chain.as_ref().map(Interface::as_raw) {
            return;
        }
        self.chain = chain;
        let address = self.chain.as_ref().map_or(0, |chain| chain.as_raw() as usize);
        crate::video::pip_trace::set_chain(address);
        self.apply_content();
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
    }
}
