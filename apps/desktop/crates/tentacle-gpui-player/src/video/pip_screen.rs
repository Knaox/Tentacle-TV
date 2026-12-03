//! L'ÉCRAN du PiP de Linux. Wayland n'a pas d'écran « principal », et sans consigne le compositeur
//! pose une superposition sur l'écran actif : la fenêtre PiP est donc DEMANDÉE sur l'écran de la
//! fenêtre de l'application (dit par la scène à la réduction), et les bornes de sa taille (60 % de
//! l'écran) se calculent sur lui — jamais sur le premier écran venu (sur un poste à trois écrans,
//! un écran vertical bornait la largeur à 691 points au lieu de 1152). Une fois la fenêtre posée,
//! l'écran qu'elle dit fait foi (`refresh_pip_area`).

use std::cell::Cell;

use gpui::{AnyWindowHandle, App, Context, DisplayId, PlatformDisplay};

use crate::pip::flight::Home;
use crate::pip::rules::Box2;

use super::super::player::Player;
use super::super::surface::WindowAnchor;

thread_local! {
    /// L'écran de la fenêtre de l'application à la dernière réduction.
    static HOME: Cell<Option<(DisplayId, Box2)>> = const { Cell::new(None) };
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

fn area_of(display: &dyn PlatformDisplay) -> Option<Box2> {
    let size = display.bounds().size;
    let (width, height) = (f64::from(f32::from(size.width)), f64::from(f32::from(size.height)));
    (width > 0.0 && height > 0.0).then_some(Box2 {
        x: 0.0,
        y: 0.0,
        width,
        height,
    })
}

/// Où ouvrir la fenêtre PiP : l'écran de l'application s'il est encore branché (et son rectangle) ;
/// sinon au choix du compositeur, les bornes sur le premier écran connu en attendant le sien.
pub(super) fn target(cx: &App) -> (Option<DisplayId>, Box2) {
    let displays = cx.displays();
    if let Some((id, area)) = HOME.with(Cell::get)
        && displays.iter().any(|display| display.id() == id)
    {
        return (Some(id), area);
    }
    let guess = displays.first().and_then(|display| area_of(display.as_ref()));
    (
        None,
        guess.unwrap_or(Box2 {
            x: 0.0,
            y: 0.0,
            width: 1920.0,
            height: 1080.0,
        }),
    )
}

impl Player {
    /// La scène dit la fenêtre de l'application — à la réduction (avant de quitter le plein écran),
    /// puis à chacun de ses changements pendant le PiP : son écran (le PiP s'y ouvre), son état
    /// (plein écran, agrandie, flottante), sa taille, son échelle, et le cadre du lecteur — toute
    /// la fenêtre sous son bandeau de `band` points.
    pub fn pip_home(window: &gpui::Window, band: f64, cx: &App) {
        use crate::pip::flight::HomeState;
        let display = window.display(cx);
        PARENT.with(|parent| parent.set(WindowAnchor::of(window).map(|anchor| (window.window_handle(), anchor))));
        HOME.with(|home| home.set(display.and_then(|d| Some((d.id(), area_of(d.as_ref())?)))));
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

    /// L'écran où la fenêtre PiP est vraiment posée : les bornes de taille en dépendent.
    pub(super) fn refresh_pip_area(&mut self, cx: &mut Context<Self>) {
        let Some(handle) = self.pip_window else { return };
        if self.inner.pip.as_ref().is_some_and(|pip| pip.is_docked()) {
            return; // ancrée : ses bornes sont celles de la fenêtre de l'application
        }
        let area = handle
            .update(cx, |_, window, cx| window.display(cx).and_then(|d| area_of(d.as_ref())))
            .ok()
            .flatten();
        if let (Some(area), Some(pip)) = (area, self.inner.pip.as_ref()) {
            pip.set_area(area);
        }
    }
}
