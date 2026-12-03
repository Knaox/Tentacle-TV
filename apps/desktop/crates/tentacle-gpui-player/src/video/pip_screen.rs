//! L'ÉCRAN du PiP de Linux. Wayland n'a pas d'écran « principal », et sans consigne le compositeur
//! pose une superposition sur l'écran actif : la fenêtre PiP est donc DEMANDÉE sur l'écran de la
//! fenêtre de l'application (dit par la scène à la réduction), et les bornes de sa taille (60 % de
//! l'écran) se calculent sur lui — jamais sur le premier écran venu (sur un poste à trois écrans,
//! un écran vertical bornait la largeur à 691 points au lieu de 1152). Une fois la fenêtre posée,
//! l'écran qu'elle dit fait foi (`refresh_pip_area`).

use std::cell::Cell;
use std::rc::Rc;

use gpui::{App, Context, DisplayId, PlatformDisplay};

use crate::pip::rules::Box2;

use super::super::player::Player;

thread_local! {
    /// L'écran de la fenêtre de l'application à la dernière réduction.
    static HOME: Cell<Option<(DisplayId, Box2)>> = const { Cell::new(None) };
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
    /// La fenêtre de l'application est sur cet écran : le PiP s'y ouvrira.
    pub fn pip_home_display(display: Option<Rc<dyn PlatformDisplay>>) {
        HOME.with(|home| home.set(display.and_then(|d| Some((d.id(), area_of(d.as_ref())?)))));
    }

    /// L'écran où la fenêtre PiP est vraiment posée : les bornes de taille en dépendent.
    pub(super) fn refresh_pip_area(&mut self, cx: &mut Context<Self>) {
        let Some(handle) = self.pip_window else { return };
        let area = handle
            .update(cx, |_, window, cx| window.display(cx).and_then(|d| area_of(d.as_ref())))
            .ok()
            .flatten();
        if let (Some(area), Some(pip)) = (area, self.inner.pip.as_ref()) {
            pip.set_area(area);
        }
    }
}
