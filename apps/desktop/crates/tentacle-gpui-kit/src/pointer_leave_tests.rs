//! Le survol après la sortie du pointeur, dans une vraie fenêtre GPUI (plateforme d'essai) : un
//! élément survolé, le pointeur qui sort, puis la fenêtre qui se redessine — ce que fait la page
//! quand la carte quittée joue son fondu.
use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    Context, InteractiveElement, IntoElement, Modifiers, MouseExitEvent, ParentElement, Render,
    StatefulInteractiveElement, Styled, TestAppContext, Window, div, point, px,
};

use super::{AWAY, leave_watch, tells_departure};

struct Page {
    watch: bool,
    hovered: Rc<Cell<bool>>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let hovered = self.hovered.clone();
        div().size_full().children(self.watch.then(leave_watch)).child(
            div()
                .id("card")
                .absolute()
                .left(px(10.0))
                .top(px(10.0))
                .size(px(100.0))
                .on_hover(move |now: &bool, _, _| hovered.set(*now)),
        )
    }
}

/// Le pointeur sur la carte, puis hors de la fenêtre, puis une image de plus : la carte est-elle
/// survolée ?
fn hovered_after_leaving(watch: bool, cx: &mut TestAppContext) -> bool {
    let hovered = Rc::new(Cell::new(false));
    let shared = hovered.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Page { watch, hovered: shared });
    let on_card = point(px(50.0), px(50.0));
    cx.simulate_mouse_move(on_card, None, Modifiers::default());
    assert!(hovered.get(), "le pointeur posé sur la carte la survole");
    // La sortie, à la dernière place vue (un pointeur vif ne laisse pas de mouvement entre les deux).
    cx.simulate_event(MouseExitEvent {
        position: on_card,
        pressed_button: None,
        modifiers: Modifiers::default(),
    });
    assert!(!hovered.get(), "GPUI retire le survol à la sortie");
    // La page se redessine (le fondu de la carte quittée, une vidéo, une animation).
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    let after = hovered.get();
    if watch {
        assert_eq!(
            cx.update(|window, _| window.mouse_position()),
            point(px(AWAY), px(AWAY))
        );
    }
    after
}

#[gpui::test]
fn sans_le_guet_gpui_ressurvole_la_carte_a_l_image_suivante(cx: &mut TestAppContext) {
    // Le défaut du 06/12, tel que GPUI 0.3.11 le fait : la dernière place vue rend le survol.
    // (Si cet essai échoue, GPUI a corrigé sa sortie : le guet peut partir.)
    assert!(hovered_after_leaving(false, cx));
}

#[gpui::test]
fn avec_le_guet_la_carte_quittee_le_reste(cx: &mut TestAppContext) {
    assert!(!hovered_after_leaving(true, cx));
}

#[test]
fn la_sortie_ne_se_dit_pas_pendant_un_appui_ni_un_glisser() {
    assert!(tells_departure(false, false));
    assert!(!tells_departure(true, false));
    assert!(!tells_departure(false, true));
}
