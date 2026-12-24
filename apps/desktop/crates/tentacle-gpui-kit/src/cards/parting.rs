//! LA MAIN PARTIE PAR UN MENU. Une liste tient ses cartes tant qu'on la survole ; le menu du clic droit en déborde, et la
//! souris la quitte en y entrant. Elle tient alors jusqu'à ce que le menu soit fermé ET que la main bouge ailleurs :
//! sinon le titre suivant prenait la place sous le menu ouvert, et un second clic lançait la carte du dessous (24/12).
use std::time::Duration;

use gpui::{Context, Entity, IntoElement, MouseMoveEvent, Styled, Task, canvas};

use super::TitleCard;

/// Le temps laissé à la main pour revenir du menu à la carte.
const GRACE: Duration = Duration::from_millis(600);

/// Ce qu'une liste en retient.
#[derive(Default)]
pub struct Parting {
    parting: bool,
    leaving: Option<Task<()>>,
}

/// Une liste de cartes tenue sous la main.
pub trait Holds: Sized + 'static {
    fn parting(&mut self) -> &mut Parting;
    fn held_cards(&self) -> &[Entity<TitleCard>];
    /// Le survol commence : rien ne bouge plus ; il finit : la liste suit ses données.
    fn hold(&mut self, held: bool, cx: &mut Context<Self>);
}

fn menu_open<L: Holds>(list: &L, cx: &Context<L>) -> bool {
    list.held_cards().iter().any(|card| card.read(cx).context_menu_open())
}

/// Le survol de la liste change ; un menu ouvert la tient encore.
pub fn hand<L: Holds>(list: &mut L, over: bool, cx: &mut Context<L>) {
    let parting = !over && menu_open(list, cx);
    *list.parting() = Parting { parting, leaving: None };
    if parting {
        cx.notify();
    } else {
        list.hold(over, cx);
    }
}

/// À poser dans la liste : ce qui suit la main dans la fenêtre, le temps qu'elle s'éloigne du menu.
pub fn hand_watch<L: Holds>(list: &mut L, cx: &mut Context<L>) -> Option<impl IntoElement + use<L>> {
    list.parting().parting.then(|| {
        let list = cx.entity().downgrade();
        canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                window.on_mouse_event(move |_: &MouseMoveEvent, _, _, cx| {
                    let _ = list.update(cx, moved);
                });
            },
        )
        .absolute()
        .size_0()
    })
}

fn moved<L: Holds>(list: &mut L, cx: &mut Context<L>) {
    if !list.parting().parting || list.parting().leaving.is_some() || menu_open(list, cx) {
        return;
    }
    list.parting().leaving = Some(cx.spawn(async move |list, cx| {
        cx.background_executor().timer(GRACE).await;
        let _ = list.update(cx, |list, cx| {
            list.parting().leaving = None;
            // Un autre menu ouvert entre-temps : elle tient toujours.
            if list.parting().parting && !menu_open(list, cx) {
                list.parting().parting = false;
                list.hold(false, cx);
                cx.notify();
            }
        });
    }));
}
