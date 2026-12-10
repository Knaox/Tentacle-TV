//! Windows : la FENÊTRE D'ENVOL du PiP et l'animation DirectComposition de l'image (règles pures :
//! `pip/win_flight.rs`). Une fenêtre nue, sans contenu à elle (`WS_EX_NOREDIRECTIONBITMAP`), qui
//! couvre les deux places de l'envol, ne prend ni le clavier ni la souris (les clics passent à la
//! fenêtre dessous, du même fil : `HTTRANSPARENT`), et porte une cible DirectComposition du MÊME
//! périphérique que la couche vidéo : passer la couche d'une cible à l'autre est un seul dépôt
//! (`Commit`), que le compositeur applique d'un coup — jamais une image entre deux fenêtres.
//! L'envol lui-même est une animation du compositeur : la matrice de la couche a quatre termes
//! animés (échelles et translations), chacun un polynôme du temps.

use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::DirectComposition::{
    IDCompositionDevice, IDCompositionMatrixTransform, IDCompositionRectangleClip, IDCompositionTarget,
    IDCompositionVisual,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GWLP_HINSTANCE, GetWindowLongPtrW, HTTRANSPARENT, MA_NOACTIVATE,
    RegisterClassW, SW_SHOWNOACTIVATE, ShowWindow, WM_MOUSEACTIVATE, WM_NCHITTEST, WNDCLASSW, WS_EX_NOACTIVATE,
    WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::{PCWSTR, w};

use crate::pip::rules::Box2;
use crate::pip::win_flight::{Affine, FlightPlan, cubic};

const CLASS: PCWSTR = w!("TentaclePipFlight");

unsafe extern "system" fn flight_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        // Transparente aux clics : la fenêtre dessous (l'application, la PiP — même fil) les reçoit.
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        // SAFETY : le traitement par défaut, sur la fenêtre qui reçoit le message.
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

/// La classe, enregistrée une fois pour le processus, au module de la fenêtre `owner` (celui de
/// l'application) ; rend ce module.
fn register(owner: HWND) -> Option<HINSTANCE> {
    static REGISTERED: std::sync::OnceLock<Option<isize>> = std::sync::OnceLock::new();
    let module = REGISTERED.get_or_init(|| {
        // SAFETY : une fenêtre vivante de l'application ; une classe à nous.
        unsafe {
            let module = GetWindowLongPtrW(owner, GWLP_HINSTANCE);
            let class = WNDCLASSW {
                lpfnWndProc: Some(flight_proc),
                hInstance: HINSTANCE(module as *mut _),
                lpszClassName: CLASS,
                ..Default::default()
            };
            (RegisterClassW(&class) != 0).then_some(module)
        }
    });
    module.map(|module| HINSTANCE(module as *mut _))
}

/// La fenêtre d'envol et sa cible DirectComposition.
pub(super) struct FlightWindow {
    hwnd: HWND,
    pub(super) target: IDCompositionTarget,
    /// Sa place à l'écran (pixels : x, y, largeur, hauteur).
    pub(super) stage: (i32, i32, i32, i32),
}

impl FlightWindow {
    /// Ouvre la fenêtre sur `stage` (pixels d'écran), devant `owner` ; `topmost` : au-dessus de tout
    /// (le PiP flottant y va).
    pub(super) fn open(
        dcomp: &IDCompositionDevice,
        owner: HWND,
        topmost: bool,
        stage: (i32, i32, i32, i32),
    ) -> Option<Self> {
        let instance = register(owner)?;
        let mut ex = WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        if topmost {
            ex |= WS_EX_TOPMOST;
        }
        let (x, y, width, height) = stage;
        // SAFETY : fil de l'interface ; la fenêtre est à nous et meurt avec `Self`.
        unsafe {
            let hwnd = CreateWindowExW(
                ex,
                CLASS,
                w!(""),
                WS_POPUP,
                x,
                y,
                width,
                height,
                Some(owner),
                None,
                Some(instance),
                None,
            )
            .ok()?;
            let Ok(target) = dcomp.CreateTargetForHwnd(hwnd, true) else {
                let _ = DestroyWindow(hwnd);
                return None;
            };
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            Some(Self { hwnd, target, stage })
        }
    }
}

impl Drop for FlightWindow {
    fn drop(&mut self) {
        // SAFETY : la cible lâche la couche avant que la fenêtre parte ; fil de l'interface.
        unsafe {
            let _ = self.target.SetRoot(None::<&IDCompositionVisual>);
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

/// Une matrice FIXE : `a` (échelles et translations en pixels).
pub(super) fn still(dcomp: &IDCompositionDevice, a: Affine) -> Option<IDCompositionMatrixTransform> {
    // SAFETY : objets COM du périphérique, fil de l'interface.
    unsafe {
        let matrix = dcomp.CreateMatrixTransform().ok()?;
        for (row, column, value) in [
            (0, 0, a.sx),
            (0, 1, 0.0),
            (1, 0, 0.0),
            (1, 1, a.sy),
            (2, 0, a.dx),
            (2, 1, a.dy),
        ] {
            matrix.SetMatrixElement2(row, column, value as f32).ok()?;
        }
        Some(matrix)
    }
}

/// La matrice ANIMÉE de l'envol : chaque terme suit son polynôme (`cubic`), du départ à l'arrivée
/// en `plan.ms`, puis garde la valeur d'arrivée. Le temps part du dépôt qui la pose.
pub(super) fn flying(dcomp: &IDCompositionDevice, plan: &FlightPlan) -> Option<IDCompositionMatrixTransform> {
    let matrix = still(dcomp, plan.from)?;
    let (a, b) = (plan.from, plan.to);
    let seconds = plan.ms / 1000.0;
    // SAFETY : objets COM du périphérique, fil de l'interface.
    unsafe {
        for (row, column, from, to) in [
            (0, 0, a.sx, b.sx),
            (1, 1, a.sy, b.sy),
            (2, 0, a.dx, b.dx),
            (2, 1, a.dy, b.dy),
        ] {
            if (to - from).abs() < 1e-9 {
                continue;
            }
            let animation = dcomp.CreateAnimation().ok()?;
            let [c0, c1, c2, c3] = cubic(from, to, plan.ms);
            animation
                .AddCubic(0.0, c0 as f32, c1 as f32, c2 as f32, c3 as f32)
                .ok()?;
            animation.End(seconds, to as f32).ok()?;
            matrix.SetMatrixElement(row, column, &animation).ok()?;
        }
    }
    Some(matrix)
}

/// Le cadre de l'image dans le tampon (repère du tampon, avant la matrice).
pub(super) fn clip(dcomp: &IDCompositionDevice, b: &Box2) -> Option<IDCompositionRectangleClip> {
    // SAFETY : objet COM du périphérique, fil de l'interface.
    unsafe {
        let clip = dcomp.CreateRectangleClip().ok()?;
        clip.SetLeft2(b.x as f32).ok()?;
        clip.SetTop2(b.y as f32).ok()?;
        clip.SetRight2((b.x + b.width) as f32).ok()?;
        clip.SetBottom2((b.y + b.height) as f32).ok()?;
        Some(clip)
    }
}
