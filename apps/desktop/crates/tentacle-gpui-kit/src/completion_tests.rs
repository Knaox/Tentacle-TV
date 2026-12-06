//! Tab dans une barre : ce que GPUI distribue VRAIMENT (retour de Damien du 06/12). L'essai qui aurait vu le défaut :
//! un `key_down`, même en capture sur le parent du champ, ne reçoit jamais Tab — la liaison de la fenêtre
//! (`focus::FocusNext`) le prend avant ; seule l'écoute de l'ACTION sur ce parent le voit, et le rend s'il ne complète
//! rien.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{Context, FocusHandle, IntoElement, Render, TestAppContext, Window, div, prelude::*};

use crate::focus::{self, FocusNext};

#[derive(Default)]
struct Seen {
    key_down_tab: bool,
    action: usize,
}

/// Une barre : son parent écoute `key_down` en capture (la palette d'avant) et l'action `FocusNext` (le correctif) ;
/// `completes` : il y a une suite à prendre (sinon l'action rend la main).
struct Bar {
    focus: FocusHandle,
    next: FocusHandle,
    seen: Rc<RefCell<Seen>>,
    completes: bool,
}

impl Render for Bar {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (keys, actions) = (self.seen.clone(), self.seen.clone());
        let completes = self.completes;
        div()
            .child(
                div()
                    .key_context(super::CONTEXT)
                    .capture_key_down(move |event, _, _| {
                        if event.keystroke.key == "tab" {
                            keys.borrow_mut().key_down_tab = true;
                        }
                    })
                    .on_action(move |_: &FocusNext, _, cx| {
                        actions.borrow_mut().action += 1;
                        if !completes {
                            cx.propagate();
                        }
                    })
                    .child(div().id("field").track_focus(&self.focus).child("champ")),
            )
            .child(div().id("next").track_focus(&self.next).child("suivant"))
    }
}

fn open(
    cx: &mut TestAppContext,
    completes: bool,
) -> (Rc<RefCell<Seen>>, gpui::Entity<Bar>, &mut gpui::VisualTestContext) {
    cx.update(focus::install);
    let seen = Rc::new(RefCell::new(Seen::default()));
    let shared = seen.clone();
    let (bar, cx) = cx.add_window_view(move |_, cx| Bar {
        focus: cx.focus_handle().tab_stop(true),
        next: cx.focus_handle().tab_stop(true),
        seen: shared,
        completes,
    });
    cx.update(|window, cx| {
        let focus = bar.read(cx).focus.clone();
        window.focus(&focus, cx);
    });
    cx.run_until_parked();
    (seen, bar, cx)
}

#[gpui::test]
fn tab_arrive_en_action_jamais_en_key_down(cx: &mut TestAppContext) {
    let (seen, bar, cx) = open(cx, true);
    cx.simulate_keystrokes("tab");
    assert!(
        !seen.borrow().key_down_tab,
        "un key_down ne voit pas Tab : la liaison de la fenêtre le prend avant"
    );
    assert_eq!(seen.borrow().action, 1, "le parent du champ reçoit l'action FocusNext");
    // La suite prise : le focus reste dans le champ.
    let still = cx.update(|window, cx| bar.read(cx).focus.is_focused(window));
    assert!(still);
}

#[gpui::test]
fn sans_suite_tab_garde_son_role(cx: &mut TestAppContext) {
    let (seen, bar, cx) = open(cx, false);
    cx.simulate_keystrokes("tab");
    cx.run_until_parked();
    assert_eq!(seen.borrow().action, 1);
    let moved = cx.update(|window, cx| bar.read(cx).next.is_focused(window));
    assert!(moved, "rien à compléter : le focus passe au contrôle suivant");
}
