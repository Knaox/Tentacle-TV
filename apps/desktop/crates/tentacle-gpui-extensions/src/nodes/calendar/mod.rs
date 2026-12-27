//! LE CALENDRIER : une période nommée par l'extension, ses voisines, et ses jours. Trois vues : le MOIS en mur
//! d'affiches (`month.rs`), la SEMAINE en colonnes (`week.rs`), le FIL des jours (`agenda.rs`). Un jour prend la
//! couleur de ce qui sort ; aujourd'hui se voit d'un coup d'œil ; d'une période à l'autre, la page glisse.
mod agenda;
mod cell;
mod day;
mod event;
mod month;
mod mosaic;
mod today;
mod week;

use std::collections::BTreeMap;
use std::time::Duration;

use gpui::{Animation, AnimationExt, AnyElement, Context, Div, ElementId, Window, div, prelude::*, px};
use tentacle_client::view_days as days;
use tentacle_client::{ViewCalendarEvent, ViewCalendarMode, ViewNode};
use tentacle_gpui_kit::components::{Button, ButtonVariant, IconButton, TitleSize, title};
use tentacle_gpui_kit::{Icon, bench, device, t, theme};

use crate::look;
use crate::pane::Pane;

/// D'une période à l'autre : le nouveau mois arrive du côté où l'on va.
const SLIDE: Duration = Duration::from_millis(340);
const SLIDE_FROM: f32 = 56.0;

/// Les jours d'une période, dans l'ordre servi.
type Days<'a> = Vec<(&'a str, Vec<&'a ViewCalendarEvent>)>;

/// Le geste d'un bouton de période : la clé de l'état prend cette période, la vue se relit.
fn go_to(
    param: &str,
    period: Option<&String>,
    cx: &mut Context<Pane>,
) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static {
    let (pane, param, period) = (cx.weak_entity(), param.to_owned(), period.cloned());
    move |_, _, cx| {
        if let Some(period) = &period {
            let set = BTreeMap::from([(param.clone(), period.clone())]);
            let _ = pane.update(cx, |pane, cx| pane.restate(set, cx));
        }
    }
}

impl Pane {
    /// `empty_said` : la vue dit elle-même son état vide juste après ce calendrier.
    pub(super) fn calendar_node(
        &mut self,
        key: &str,
        node: &ViewNode,
        empty_said: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let ViewNode::Calendar {
            mode,
            param,
            value,
            title: name,
            prev,
            next,
            today,
            events,
            ..
        } = node
        else {
            return div();
        };
        // Aujourd'hui à sa place, même sans sortie (M-15).
        let days = days::with_today(days::group_days(events), today.as_deref(), value);
        // Rien dans la période et la vue le dit elle-même : elle ne montre QUE son état vide.
        if days.is_empty() && empty_said {
            return div();
        }
        self.feature_day(&days, today.as_deref(), cx);
        let p = theme::palette();
        let mut nav = div().flex_none().flex().items_center().gap(px(8.0));
        if let Some(today) = today.as_ref().filter(|today| *today != value) {
            nav = nav.child(
                Button::new(look::id(key, "today"), t!("extensionViews:today"))
                    .variant(ButtonVariant::Soft)
                    .on_click(go_to(param, Some(today), cx)),
            );
        }
        if prev.is_some() || next.is_some() {
            nav = nav
                .child(
                    div().relative().children(bench::probe("ext.period.prev")).child(
                        IconButton::new(look::id(key, "prev"), Icon::CaretLeft)
                            .disabled(prev.is_none())
                            .on_click(go_to(param, prev.as_ref(), cx)),
                    ),
                )
                .child(
                    div().relative().children(bench::probe("ext.period.next")).child(
                        IconButton::new(look::id(key, "next"), Icon::CaretRight)
                            .disabled(next.is_none())
                            .on_click(go_to(param, next.as_ref(), cx)),
                    ),
                );
        }
        let mut head = div()
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.0))
            .child(
                div().min_w_0().child(
                    title(crate::parts::capital(name), TitleSize::D2)
                        .max_width(px(760.0))
                        .color(p.text_primary),
                ),
            );
        head = head.child(nav);
        let block = div().relative().w_full().flex().flex_col().gap(px(20.0));
        // Le fil des jours n'a pas de période à nommer : l'onglet de la vue le dit déjà.
        let block = if *mode == ViewCalendarMode::Agenda && prev.is_none() && next.is_none() {
            block
        } else {
            block.child(head)
        };
        let width = self.block_width(key, window);
        let block = block.child(self.width_probe(key, cx));
        if days.is_empty() {
            return block.child(nothing());
        }
        let board = match (mode, days::month_weeks(value)) {
            (ViewCalendarMode::Month, Some(weeks)) => {
                self.month_board(key, &weeks, &days, today.as_deref(), width, window, cx)
            }
            (ViewCalendarMode::Week, _) => self.week_board(key, value, &days, today.as_deref(), width, cx),
            _ => self.agenda_board(key, &days, today.as_deref(), width, window, cx),
        };
        block.child(self.slide_in(key, value, board))
    }

    /// La page s'éclaire de ce qui sort ensuite : la première sortie à partir d'aujourd'hui, sinon la dernière.
    fn feature_day(&mut self, days: &Days<'_>, today: Option<&str>, cx: &mut Context<Self>) {
        let image = |list: &[&ViewCalendarEvent]| list.iter().find_map(|event| event.image.clone());
        let next = days
            .iter()
            .filter(|(date, _)| today.is_none_or(|today| *date >= today))
            .find_map(|(_, list)| image(list));
        let shown = next.or_else(|| days.iter().rev().find_map(|(_, list)| image(list)));
        self.feature(shown.as_ref(), cx);
    }

    /// Une période qui en remplace une autre glisse à sa place, du côté où l'on va.
    fn slide_in(&mut self, key: &str, period: &str, board: AnyElement) -> AnyElement {
        let entry = self.ui.periods.entry(key.to_owned());
        let shown = entry.or_insert_with(|| (period.to_owned(), 0.0));
        if shown.0 != period {
            let way = if period > shown.0.as_str() { 1.0 } else { -1.0 };
            *shown = (period.to_owned(), way);
        }
        let way = if device::reduced_motion() { 0.0 } else { shown.1 };
        let board = div().relative().w_full().child(board);
        if shown.1 == 0.0 {
            return board.into_any_element();
        }
        board
            .with_animation(
                ElementId::Name(format!("ext-{key}-period-{period}").into()),
                Animation::new(SLIDE).with_easing(theme::ease_out()),
                move |board, t| board.left(px(SLIDE_FROM * way * (1.0 - t))).opacity(t),
            )
            .into_any_element()
    }
}

/// Un jour ou une période sans rien.
fn nothing() -> Div {
    div()
        .w_full()
        .py(px(48.0))
        .flex()
        .justify_center()
        .text_size(px(15.0))
        .text_color(theme::palette().text_tertiary)
        .child(t!("extensionViews:noEvents"))
}
