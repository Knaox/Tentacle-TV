//! La FENÊTRE de l'application, telle que la scène la dit au PiP de Linux : la carte ancrée est sa
//! surface fille (`pip_docked.rs`), posée dans sa page ; l'image s'envole de la place du lecteur
//! dans cette fenêtre et y revient.

use std::cell::Cell;

use gpui::{AnyWindowHandle, App};

use crate::pip::flight::Home;
use crate::pip::rules::Box2;

use super::super::player::Player;
use super::super::surface::WindowAnchor;

thread_local! {
    /// La fenêtre de l'application, telle que la scène l'a vue en dernier (à la réduction, puis à
    /// chacun de ses changements pendant le PiP) : l'envol de l'image en part et y revient.
    static WINDOW: Cell<Option<Home>> = const { Cell::new(None) };
    /// Cette fenêtre elle-même : le PiP ancré est sa surface fille (`pip_docked.rs`).
    static PARENT: Cell<Option<(AnyWindowHandle, WindowAnchor)>> = const { Cell::new(None) };
}

/// La fenêtre de l'application (sa poignée GPUI, sa surface Wayland) ; `None` : jamais dite.
pub(super) fn parent() -> Option<(AnyWindowHandle, WindowAnchor)> {
    PARENT.with(Cell::get)
}

/// La fenêtre de l'application ; jamais dite : une fenêtre flottante, à l'échelle 1.
pub(super) fn home() -> Home {
    WINDOW.with(Cell::get).unwrap_or(Home {
        scale: 1.0,
        ..Home::default()
    })
}

impl Player {
    /// La scène dit la fenêtre de l'application — à la réduction (avant de quitter le plein écran),
    /// puis à chacun de ses changements pendant le PiP : son état
    /// (plein écran, agrandie, flottante), sa taille, son échelle, et le cadre du lecteur — toute
    /// la fenêtre sous son bandeau de `band` points.
    pub fn pip_home(window: &gpui::Window, band: f64, _cx: &App) {
        use crate::pip::flight::HomeState;
        PARENT.with(|parent| parent.set(WindowAnchor::of(window).map(|anchor| (window.window_handle(), anchor))));
        let (fullscreen, size) = (window.is_fullscreen(), window.viewport_size());
        let (width, height) = (f64::from(f32::from(size.width)), f64::from(f32::from(size.height)));
        let band = if fullscreen { 0.0 } else { band };
        let home = Home {
            state: match (fullscreen, window.is_maximized()) {
                (true, _) => HomeState::Fullscreen,
                (false, true) => HomeState::Maximized,
                _ => HomeState::Floating,
            },
            size: (width, height),
            slot: Box2 {
                x: 0.0,
                y: band,
                width,
                height: (height - band).max(0.0),
            },
            scale: f64::from(window.scale_factor()),
        };
        WINDOW.with(|window| window.set(Some(home)));
    }
}
