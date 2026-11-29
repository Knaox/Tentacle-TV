//! L'ANCRE d'une fenêtre GPUI (macOS) : sa vue native, retenue — là où le lecteur range ses vues
//! (dessous), et ce que les bancs lisent de la fenêtre (ordre des vues, état vu du système).

use objc2::rc::Retained;
use objc2_app_kit::{NSView, NSWindowOcclusionState};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

/// La vue de GPUI d'une fenêtre, retenue : l'ancre où ranger nos vues (dessous).
#[derive(Clone)]
pub struct WindowAnchor(Retained<NSView>);

impl WindowAnchor {
    pub fn of(window: &gpui::Window) -> Option<Self> {
        let handle = HasWindowHandle::window_handle(window).ok()?;
        let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
            return None;
        };
        // SAFETY : GPUI garde sa vue vivante tant que la fenêtre existe ; on la retient.
        unsafe { Retained::retain(appkit.ns_view.as_ptr().cast::<NSView>()) }.map(Self)
    }

    pub(crate) fn view(&self) -> Retained<NSView> {
        self.0.clone()
    }

    /// L'ordre des sous-vues du `contentView` (la première est la plus basse) : preuve du montage.
    /// Notre vue hôte est une `NSView` nue ; celle de GPUI se nomme `GPUIView`.
    pub fn stacking(&self) -> String {
        // SAFETY : fil principal.
        let Some(content) = (unsafe { self.0.superview() }) else {
            return "?".into();
        };
        let views = content.subviews();
        let names: Vec<String> = (0..views.count())
            .map(|i| views.objectAtIndex(i).class().name().to_string_lossy().into_owned())
            .collect();
        names.join(" < ")
    }

    /// Bancs : la fenêtre est-elle vue par le système (une fenêtre recouverte ne présente rien) ?
    pub fn window_state(&self) -> String {
        let Some(window) = self.0.window() else {
            return "sans fenêtre".into();
        };
        let visible = window.occlusionState().contains(NSWindowOcclusionState::Visible);
        let f = window.frame();
        format!(
            "numero={} visible={visible} opaque={} cle={} cadre=({:.0},{:.0} {:.0}x{:.0})",
            window.windowNumber(),
            window.isOpaque(),
            window.isKeyWindow(),
            f.origin.x,
            f.origin.y,
            f.size.width,
            f.size.height
        )
    }
}
