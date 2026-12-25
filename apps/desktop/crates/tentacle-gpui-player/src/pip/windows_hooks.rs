//! Ce que la fenêtre PiP de Windows demande au système et que GPUI ne donne pas, par une sous-classe
//! de sa fenêtre (`SetWindowSubclass` : la procédure de GPUI reste derrière) :
//! - les BORDS : une bande de 8 DIP et des coins de 28 répondent aux zones de redimensionnement
//!   (règles `win_grips.rs`) — une fenêtre sans bordure n'en a pas ; l'appui sur un bord va DROIT au
//!   système, sans passer par GPUI (il le remettrait à la vue, qui lancerait le glisser de la
//!   fenêtre : `ReleaseCapture` annulait le redimensionnement — la fenêtre se déplaçait) ;
//! - la GARDE du geste (`WM_SIZING`) : la règle commune du tirage (`resize::pulled_box` — le ratio
//!   de l'image, les bornes, le bord d'en face immobile) ; le geste fini (`WM_EXITSIZEMOVE`), la
//!   largeur choisie est retenue ;
//! - la TAILLE suivie (`WM_SIZE`) : la couche se repose DANS le message (`Live`), la sortie de
//!   mpv prend la taille de la fenêtre — au lâcher seulement pendant un tirage ;
//! - le CLAVIER (`WM_MOUSEACTIVATE`) : ancrée, un clic sur elle ne l'active pas (`win_grips::takes_focus`) ;
//! - le GLISSER (fenêtre flottante) : demandé par la vue, joué APRÈS son évènement (message posté),
//!   jamais au milieu de la distribution de GPUI.

use std::cell::Cell;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT, HTCAPTION, HTLEFT, HTRIGHT, HTTOP, HTTOPLEFT, HTTOPRIGHT,
    MA_NOACTIVATE, PostMessageW, SC_MOVE, SendMessageW, WM_APP, WM_ENTERSIZEMOVE, WM_EXITSIZEMOVE, WM_MOUSEACTIVATE,
    WM_NCHITTEST, WM_NCLBUTTONDBLCLK, WM_NCLBUTTONDOWN, WM_SIZE, WM_SIZING, WM_SYSCOMMAND, WMSZ_BOTTOM,
    WMSZ_BOTTOMLEFT, WMSZ_LEFT, WMSZ_RIGHT, WMSZ_TOP, WMSZ_TOPLEFT, WMSZ_TOPRIGHT,
};

use super::resize::{self, Grip, Grips};
use super::rules::{Box2, WidthLimits};
use super::win_grips::{grip_under, grips_of, takes_focus};
use super::windows_geometry::{scale_of, window_rect};
use super::windows_ops::{Op, Ops, WM_PIP_OPS};
use crate::contract::PipMode;

/// Le message posté par la vue pour glisser la fenêtre.
const WM_PIP_DRAG: u32 = WM_APP + 0x71;
const SUBCLASS_ID: usize = 0x5049_5021;

struct HookData {
    aspect: Cell<f64>,
    /// Les bornes de la largeur, en PIXELS d'écran.
    limits: Cell<WidthLimits>,
    /// Les bords libres du mode (`win_grips::grips_of`).
    grips: Cell<Grips>,
    /// Un clic l'active-t-il (`win_grips::takes_focus`) ?
    takes_focus: Cell<bool>,
    /// La main a changé la taille pendant le geste en cours (un simple déplacement : non).
    sized: Cell<bool>,
    on_resize: Box<dyn Fn()>,
    on_resize_end: Box<dyn Fn()>,
    on_live: Box<dyn Fn(Live)>,
    ops: Ops,
}

/// Un geste de la main sur la fenêtre, dit DANS le message qui le porte (la couche suit sans
/// attendre une image de GPUI).
#[derive(Clone, Copy, Debug)]
pub enum Live {
    /// Un geste de taille ou de place commence (`WM_ENTERSIZEMOVE`).
    Enter,
    /// La zone cliente a cette taille, en pixels (`WM_SIZE`).
    Size(i32, i32),
    /// Le geste est fini (`WM_EXITSIZEMOVE`).
    Exit,
}

/// Ce que la fenêtre PiP dit au lecteur.
pub struct Callbacks {
    /// La fenêtre a changé de taille (par le canal du lecteur).
    pub on_resize: Box<dyn Fn()>,
    /// Un bord tiré est lâché (par le canal du lecteur).
    pub on_resize_end: Box<dyn Fn()>,
    /// Le geste, synchrone (la pose de la couche).
    pub on_live: Box<dyn Fn(Live)>,
}

pub(super) struct Hooks {
    hwnd: HWND,
    data: *mut HookData,
}

impl Hooks {
    /// Les rappels : voir `Callbacks`.
    pub(super) fn install(hwnd: HWND, aspect: f64, calls: Callbacks) -> Option<Self> {
        let Callbacks {
            on_resize,
            on_resize_end,
            on_live,
        } = calls;
        let data = Box::into_raw(Box::new(HookData {
            aspect: Cell::new(aspect),
            // Jusqu'aux bornes du mode (`set_guard`, posées à l'adoption) : le minimum seul.
            limits: Cell::new(WidthLimits {
                min: super::rules::MIN_VIDEO_WIDTH * scale_of(hwnd),
                max: f64::MAX,
            }),
            grips: Cell::new(Grips::default()),
            takes_focus: Cell::new(false),
            sized: Cell::new(false),
            on_resize,
            on_resize_end,
            on_live,
            ops: Ops::default(),
        }));
        // SAFETY : HWND vivant, fil de l'interface ; `data` vit jusqu'à `remove`.
        if unsafe { SetWindowSubclass(hwnd, Some(subclass), SUBCLASS_ID, data as usize) }.as_bool() {
            Some(Self { hwnd, data })
        } else {
            // SAFETY : la donnée n'a été remise à personne.
            drop(unsafe { Box::from_raw(data) });
            None
        }
    }

    /// Un geste de fenêtre, joué au message suivant (`windows_ops.rs`).
    pub(super) fn post(&self, op: Op) {
        if !self.data.is_null() {
            // SAFETY : la donnée vit tant que `self` (fil de l'interface).
            unsafe { &*self.data }.ops.push(self.hwnd, op);
        }
    }

    /// La place demandée et pas encore jouée (pixels d'écran).
    pub(super) fn pending_place(&self) -> Option<(i32, i32, i32, i32)> {
        if self.data.is_null() {
            return None;
        }
        // SAFETY : la donnée vit tant que `self` (fil de l'interface).
        unsafe { &*self.data }.ops.pending_place()
    }

    /// Le ratio et les bornes de la largeur (pixels) tenus pendant le geste.
    pub(super) fn set_guard(&self, aspect: f64, limits_px: WidthLimits) {
        if self.data.is_null() {
            return;
        }
        // SAFETY : la donnée vit tant que `self` (fil de l'interface).
        let data = unsafe { &*self.data };
        data.aspect.set(aspect);
        data.limits.set(limits_px);
    }

    /// Le mode : ses bords libres, et si un clic active la fenêtre.
    pub(super) fn set_mode(&self, mode: PipMode) {
        if self.data.is_null() {
            return;
        }
        // SAFETY : la donnée vit tant que `self` (fil de l'interface).
        let data = unsafe { &*self.data };
        data.grips.set(grips_of(mode));
        data.takes_focus.set(takes_focus(mode));
    }

    pub(super) fn remove(&mut self) {
        if self.data.is_null() {
            return;
        }
        // SAFETY : la sous-classe part AVANT sa donnée ; plus aucun message ne la lira.
        unsafe {
            let _ = RemoveWindowSubclass(self.hwnd, Some(subclass), SUBCLASS_ID);
            drop(Box::from_raw(self.data));
        }
        self.data = std::ptr::null_mut();
    }
}

impl Drop for Hooks {
    fn drop(&mut self) {
        self.remove();
    }
}

/// La vue demande le glisser (pointeur pressé sur la fenêtre flottante) : joué au message suivant.
pub fn begin_drag(hwnd: HWND) {
    // SAFETY : un message posté à une fenêtre vivante ; sans sous-classe, il se perd sans effet.
    let _ = unsafe { PostMessageW(Some(hwnd), WM_PIP_DRAG, WPARAM(0), LPARAM(0)) };
}

/// La zone de redimensionnement sous le point d'écran `lparam`, s'il est sur un bord libre.
fn edge_hit(hwnd: HWND, lparam: LPARAM, grips: Grips) -> Option<u32> {
    let (x, y) = (i32::from(lparam.0 as i16), i32::from((lparam.0 >> 16) as i16));
    let r = window_rect(hwnd);
    let point = (f64::from(x - r.left), f64::from(y - r.top));
    let window = (f64::from(r.right - r.left), f64::from(r.bottom - r.top));
    Some(match grip_under(grips, point, window, scale_of(hwnd))? {
        Grip::TopLeft => HTTOPLEFT,
        Grip::TopRight => HTTOPRIGHT,
        Grip::BottomLeft => HTBOTTOMLEFT,
        Grip::BottomRight => HTBOTTOMRIGHT,
        Grip::Left => HTLEFT,
        Grip::Right => HTRIGHT,
        Grip::Top => HTTOP,
        Grip::Bottom => HTBOTTOM,
    })
}

/// Le bord que le système dit tiré (`WM_SIZING`).
fn grip_of(edge: u32) -> Grip {
    match edge {
        WMSZ_LEFT => Grip::Left,
        WMSZ_RIGHT => Grip::Right,
        WMSZ_TOP => Grip::Top,
        WMSZ_BOTTOM => Grip::Bottom,
        WMSZ_TOPLEFT => Grip::TopLeft,
        WMSZ_TOPRIGHT => Grip::TopRight,
        WMSZ_BOTTOMLEFT => Grip::BottomLeft,
        // `WMSZ_BOTTOMRIGHT` (et rien d'autre : la liste du système est fermée).
        _ => Grip::BottomRight,
    }
}

/// La zone touchée est un bord de redimensionnement.
fn is_edge(hit: u32) -> bool {
    matches!(
        hit,
        HTLEFT | HTRIGHT | HTTOP | HTBOTTOM | HTTOPLEFT | HTTOPRIGHT | HTBOTTOMLEFT | HTBOTTOMRIGHT
    )
}

/// La garde du geste : le cadre proposé par le système, corrigé sur place par la règle commune
/// (`resize::pulled_box`) — le bord tiré mène, le ratio et les bornes tiennent, le bord d'en face
/// ne bouge pas.
fn guard(edge: u32, r: &mut RECT, aspect: f64, limits: WidthLimits) {
    let proposed = Box2 {
        x: f64::from(r.left),
        y: f64::from(r.top),
        width: f64::from(r.right - r.left),
        height: f64::from(r.bottom - r.top),
    };
    let b = resize::pulled_box(grip_of(edge), &proposed, aspect, limits);
    (r.left, r.top) = (b.x.round() as i32, b.y.round() as i32);
    (r.right, r.bottom) = (r.left + b.width.round() as i32, r.top + b.height.round() as i32);
}

unsafe extern "system" fn subclass(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    data: usize,
) -> LRESULT {
    // SAFETY : `data` est la `HookData` de `Hooks::install`, vivante tant que la sous-classe l'est.
    let data = unsafe { &*(data as *const HookData) };
    match msg {
        // Le clic, lui, est remis comme les autres.
        WM_MOUSEACTIVATE if !data.takes_focus.get() => return LRESULT(MA_NOACTIVATE as isize),
        WM_NCHITTEST => {
            if let Some(hit) = edge_hit(hwnd, lparam, data.grips.get()) {
                return LRESULT(hit as isize);
            }
        }
        // Un bord pressé : la boucle de redimensionnement du SYSTÈME, sans passer par GPUI (voir
        // l'en-tête). Un double clic sur un bord ne fait rien (ni « revenir au lecteur »).
        WM_NCLBUTTONDOWN if is_edge(wparam.0 as u32) => {
            // SAFETY : le traitement par défaut du système pour ce message, sur une fenêtre vivante.
            return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) };
        }
        WM_NCLBUTTONDBLCLK if is_edge(wparam.0 as u32) => return LRESULT(0),
        WM_SIZING if lparam.0 != 0 => {
            // SAFETY : `WM_SIZING` porte le cadre proposé, à corriger sur place.
            let rect = unsafe { &mut *(lparam.0 as *mut RECT) };
            guard(wparam.0 as u32, rect, data.aspect.get(), data.limits.get());
            data.sized.set(true);
            return LRESULT(1);
        }
        WM_ENTERSIZEMOVE => (data.on_live)(Live::Enter),
        WM_EXITSIZEMOVE => {
            // SAFETY : la procédure suivante (GPUI) d'abord ; puis, si la main a changé la taille
            // (pas un simple déplacement), le lecteur retient la largeur choisie.
            let done = unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) };
            (data.on_live)(Live::Exit);
            if data.sized.replace(false) {
                (data.on_resize_end)();
            }
            return done;
        }
        WM_SIZE => {
            // SAFETY : la procédure suivante (GPUI) d'abord ; puis la couche se repose ici même (la
            // fenêtre et l'image changent ensemble), et la sortie de mpv suit par le canal.
            let done = unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) };
            let (width, height) = (i32::from(lparam.0 as u16), i32::from((lparam.0 >> 16) as u16));
            (data.on_live)(Live::Size(width, height));
            (data.on_resize)();
            return done;
        }
        WM_PIP_OPS => {
            data.ops.apply(hwnd);
            return LRESULT(0);
        }
        WM_PIP_DRAG => {
            // SAFETY : hors de toute distribution de GPUI ; la boucle de déplacement du système.
            unsafe {
                let _ = ReleaseCapture();
                SendMessageW(hwnd, WM_SYSCOMMAND, Some(WPARAM((SC_MOVE | HTCAPTION) as usize)), None);
            }
            return LRESULT(0);
        }
        _ => {}
    }
    // SAFETY : la procédure de GPUI pour tout le reste.
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}
