//! LA MODALE de l'affinité (`AffinityModal.tsx`) : le voile et la feuille du kit, 540 de large
//! quand la pile est montée (480 sinon), 94 % de la hauteur au plus ; elle entre comme toute
//! modale (montée de 16, `sheetIn`). Le voile ne la ferme PAS pile montée (un glisser lâché dehors
//! quittait l'affinité) ; la croix et Échap quittent. Le clavier juge (← pas pour moi, → j'aime,
//! Z / ⌫ / ⌘Z annuler), jamais sous le match. Le glisser de la carte du dessus suit la souris.
use std::time::Instant;

use gpui::{
    AnyElement, App, Context, Entity, IntoElement, KeyDownEvent, MouseMoveEvent, MouseUpEvent, Render, Window, div,
    prelude::*, px,
};
use tentacle_client::{SwipeVerdict, WtAffinityIntent, WtAffinityScreen, WtAffinityVerdict, WtAffinityView};
use tentacle_gpui_kit::components::{scrim, sheet};
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM};
use tentacle_gpui_kit::{Icon, bench, icon, motion};

use super::{Affinity, deck, kinds, match_view, said};
use crate::wt::rows;

/// Le temps d'un fait à l'écran, et ses mouvements (montée de 8, 220 ms ; sortie 120 ms).
const NOTICE_IN: f32 = 0.22;

pub fn layer(affinity: &Entity<Affinity>, _: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let open = affinity.read(cx).view().is_some_and(|view| view.open);
    open.then(|| affinity.clone().into_any_element())
}

impl Affinity {
    /// Un verdict (bouton, clavier, glisser) : la carte part de son côté, le moteur l'enregistre.
    pub(super) fn judge(&mut self, verdict: SwipeVerdict, window_width: f32, cx: &mut Context<Self>) {
        let verdict = match verdict {
            SwipeVerdict::Like => WtAffinityVerdict::Like,
            SwipeVerdict::Dislike => WtAffinityVerdict::Dislike,
            _ => return,
        };
        if self.view().is_none_or(|view| view.deck.cards.is_empty()) {
            return;
        }
        let swipe = if verdict == WtAffinityVerdict::Like {
            SwipeVerdict::Like
        } else {
            SwipeVerdict::Dislike
        };
        self.motion.judged(swipe, window_width);
        self.ask(WtAffinityIntent::Judge { verdict }, cx);
    }

    pub(super) fn undo(&mut self, cx: &mut Context<Self>) {
        if self.view().is_some_and(|view| view.deck.can_undo) {
            self.ask(WtAffinityIntent::Undo, cx);
        }
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(view) = self.view() else { return };
        if event.is_held || view.screen != Some(WtAffinityScreen::Deck) || event.keystroke.modifiers.alt {
            return;
        }
        let key = event.keystroke.key.as_str();
        let width = f32::from(window.viewport_size().width);
        if event.keystroke.modifiers.secondary(cx) {
            if key == "z" && !event.keystroke.modifiers.shift {
                self.undo(cx);
            }
            return;
        }
        match key {
            "left" => self.judge(SwipeVerdict::Dislike, width, cx),
            "right" => self.judge(SwipeVerdict::Like, width, cx),
            "backspace" | "z" => self.undo(cx),
            _ => {}
        }
    }

    fn on_move(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(drag) = self.motion.drag.as_mut() else { return };
        if event.pressed_button != Some(gpui::MouseButton::Left) {
            return;
        }
        let x = f32::from(event.position.x) - drag.origin.0;
        let dt = drag.at.elapsed().as_secs_f32().max(0.001);
        // Deux verdicts : la carte ne glisse qu'à l'horizontale.
        drag.velocity = ((x - drag.offset.0) / dt, 0.0);
        drag.offset = (x, 0.0);
        drag.travel = drag.travel.max(x.abs());
        drag.at = Instant::now();
        cx.notify();
    }

    fn on_release(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.motion.drag.is_none() {
            return;
        }
        // Un clic sur la carte du dessus : sa page (la fiche, ou celle de l'extension).
        if self.motion.tapped() {
            self.open_top(window, cx);
            return;
        }
        match self.motion.release() {
            Some(verdict) => self.judge(verdict, f32::from(window.viewport_size().width), cx),
            None => cx.notify(),
        }
    }
}

/// Ce que les autres viennent de faire, dit DANS la modale, au-dessus des cartes (`AffinityNotice`) :
/// un avis du socle compact, opaque, qui ne capte rien ; il monte de 8 en paraissant.
pub fn notice(view: &WtAffinityView) -> AnyElement {
    let Some(notice) = &view.notice else {
        return div().into_any_element();
    };
    let p = theme::palette();
    let member = notice
        .user_id
        .as_ref()
        .and_then(|id| view.members.iter().find(|member| &member.user_id == id));
    let lead = match member {
        Some(member) => rows::portrait(&member.face, 20.0, None).into_any_element(),
        None => div()
            .size(px(24.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .bg(p.fill_soft)
            .child(icon(Icon::Info, px(14.0), p.text_secondary))
            .into_any_element(),
    };
    let bubble = div()
        .max_w_full()
        .flex()
        .items_center()
        .gap(px(10.0))
        .py(px(6.0))
        .pl(px(6.0))
        .pr(px(16.0))
        .rounded(theme::RADIUS_PILL)
        .bg(p.surface_3)
        .shadow(theme::shadow_dropdown())
        .text_size(px(13.0))
        .font_weight(WEIGHT_MEDIUM)
        .text_color(p.text_primary)
        .child(lead)
        .child(div().min_w_0().child(said::text(&notice.said)));
    let bubble = motion::rise_in(
        ("affinity-notice", notice.id as u64),
        bubble,
        std::time::Duration::from_secs_f32(NOTICE_IN),
        8.0,
    );
    div()
        .absolute()
        .children(bench::probe("affinity.notice"))
        .top(px(8.0))
        .left_0()
        .right_0()
        .px(px(24.0))
        .flex()
        .justify_center()
        .child(bubble)
        .into_any_element()
}

impl Render for Affinity {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(view) = self.view.clone() else {
            return div().into_any_element();
        };
        if !self.focus.is_focused(window) {
            window.focus(&self.focus, cx);
        }
        let screen = view.screen.unwrap_or(WtAffinityScreen::Kinds);
        let mounted = view.state.is_some() && screen != WtAffinityScreen::Kinds;
        let content = match (screen, &view.proposal, &view.state) {
            (WtAffinityScreen::Match, Some(proposal), _) => {
                match_view::render(&view, proposal, self.match_at.as_ref().map(|(_, at)| *at), cx).into_any_element()
            }
            (WtAffinityScreen::Deck, _, Some(_)) => deck::render(&view, self, window, cx).into_any_element(),
            _ => kinds::render(&view, cx).into_any_element(),
        };
        if self.motion.running() || match_view::running(self.match_at.as_ref().map(|(_, at)| *at)) {
            window.request_animation_frame();
        }
        let max_height = window.viewport_size().height * 0.94;
        let leaf = sheet()
            .id("affinity-sheet")
            .relative()
            .children(bench::probe("affinity.modal"))
            .occlude()
            .w_full()
            .max_w(px(if mounted { 540.0 } else { 480.0 }))
            .max_h(max_height)
            .overflow_hidden()
            .child(
                div()
                    .id("affinity-body")
                    .max_h(max_height)
                    .overflow_y_scroll()
                    .child(content),
            );
        let leaf = motion::rise_in(("affinity-in", self.opened), leaf, theme::DURATION_SHEET_IN, 16.0);
        let veil = div()
            .id("affinity-veil")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|affinity, event, window, cx| affinity.on_key(event, window, cx)))
            .on_mouse_move(cx.listener(|affinity, event, _, cx| affinity.on_move(event, cx)))
            .on_mouse_up(
                gpui::MouseButton::Left,
                cx.listener(|affinity, _: &MouseUpEvent, window, cx| affinity.on_release(window, cx)),
            )
            .on_mouse_up_out(
                gpui::MouseButton::Left,
                cx.listener(|affinity, _: &MouseUpEvent, window, cx| affinity.on_release(window, cx)),
            )
            .size_full()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .px(px(16.0))
            .child(scrim().absolute().inset_0())
            .child(leaf)
            .when(!mounted, |veil| {
                // Sans pile, le voile ferme (sans rien quitter : il n'y a pas de séance à soi).
                veil.on_click(cx.listener(|affinity, _, _, cx| affinity.ask(WtAffinityIntent::Quit, cx)))
            });
        motion::fade_in(("affinity-veil-in", self.opened), veil, theme::DURATION_FAST).into_any_element()
    }
}
