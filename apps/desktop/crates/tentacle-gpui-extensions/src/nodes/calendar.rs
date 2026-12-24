//! Le CALENDRIER : la période (nommée par l'extension), ‹ / ›, « Aujourd'hui », puis les entrées
//! groupées par jour dans l'ordre servi — en colonnes pour une semaine, en liste pour un mois ou
//! un agenda. Aucune date calculée ici : l'extension dit le jour LOCAL de chaque entrée ; l'app
//! n'écrit que son nom (« ven. 20 nov. ») dans sa langue.
use std::collections::BTreeMap;

use gpui::{Context, Div, div, prelude::*, px, size};
use tentacle_client::{ViewCalendarEvent, ViewCalendarMode, ViewNode};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, IconButton};
use tentacle_gpui_kit::i18n::{self, Lang};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, t};

use crate::pane::Pane;
use crate::{look, media};

/// Les entrées groupées par jour, dans l'ordre où l'extension les sert.
pub fn group_days(events: &[ViewCalendarEvent]) -> Vec<(&str, Vec<&ViewCalendarEvent>)> {
    let mut days: Vec<(&str, Vec<&ViewCalendarEvent>)> = Vec::new();
    for event in events {
        match days.last_mut() {
            Some((date, list)) if *date == event.date => list.push(event),
            _ => days.push((event.date.as_str(), vec![event])),
        }
    }
    days
}

/// Le nom d'un jour « AAAA-MM-JJ » dans la langue de l'app (« ven. 20 nov. ») ; un texte qui
/// n'est pas une date est rendu tel quel.
pub fn day_label(date: &str, lang: Lang) -> String {
    // La règle du moteur (`text::when`, écrite comme `Intl` : `{ weekday: "short", day, month: "short" }`) —
    // plus de calendrier ni de noms de jours ici (H-10).
    tentacle_client::format_day_text(date, lang.code(), tentacle_client::WhenStyle::WeekdayDay)
        .unwrap_or_else(|| date.to_owned())
}

/// Le geste d'un bouton de période : la clé de l'état prend cette période, la vue se relit.
fn go_to(
    param: &str,
    period: Option<&String>,
    cx: &mut Context<Pane>,
) -> impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static + use<> {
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
        cx: &mut Context<Self>,
    ) -> Div {
        let ViewNode::Calendar {
            mode,
            param,
            value,
            title,
            prev,
            next,
            today,
            events,
        } = node
        else {
            return div();
        };
        let p = theme::palette();
        let mut nav = div().flex_none().flex().items_center().gap(px(6.0));
        if let Some(today) = today.as_ref().filter(|today| *today != value) {
            nav = nav.child(
                Button::new(look::id(key, "today"), t!("extensionViews:today"))
                    .variant(ButtonVariant::Soft)
                    .size(ButtonSize::Small)
                    .on_click(go_to(param, Some(today), cx)),
            );
        }
        nav = nav
            .child(
                IconButton::new(look::id(key, "prev"), Icon::CaretLeft)
                    .size(ButtonSize::Small)
                    .disabled(prev.is_none())
                    .on_click(go_to(param, prev.as_ref(), cx)),
            )
            .child(
                IconButton::new(look::id(key, "next"), Icon::CaretRight)
                    .size(ButtonSize::Small)
                    .disabled(next.is_none())
                    .on_click(go_to(param, next.as_ref(), cx)),
            );
        let head = div()
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .child(
                div()
                    .min_w_0()
                    .text_size(px(18.0))
                    .font_weight(WEIGHT_BOLD)
                    .text_color(p.text_primary)
                    .child(title.clone()),
            );
        // Aujourd'hui à sa place, même sans sortie (M-15).
        let days = super::calendar_today::with_today(group_days(events), today.as_deref(), value);
        // Rien dans la période et la vue le dit elle-même : la référence ne montre QUE son état vide
        // (ni l'intitulé de la période, ni ses flèches).
        if days.is_empty() && empty_said {
            return div();
        }
        let mut block = div().w_full().flex().flex_col().gap(px(14.0)).child(head.child(nav));
        if days.is_empty() {
            return block.child(
                div()
                    .w_full()
                    .py(px(40.0))
                    .flex()
                    .justify_center()
                    .text_size(px(14.0))
                    .text_color(p.text_tertiary)
                    .child(t!("extensionViews:noEvents")),
            );
        }
        let week = *mode == ViewCalendarMode::Week;
        let lang = i18n::current_lang();
        let mut board = if week {
            div().w_full().flex().items_start().gap(px(10.0))
        } else {
            div().w_full().flex().flex_col().gap(px(18.0))
        };
        for (date, list) in days {
            let is_today = today.as_deref() == Some(date);
            // Aujourd'hui se nomme, à l'encre de marque : « Aujourd'hui · ven. 20 nov. ».
            let label = if is_today {
                format!("{} · {}", t!("extensionViews:today"), day_label(date, lang))
            } else {
                day_label(date, lang)
            };
            let mut column = div().flex().flex_col().gap(px(8.0)).child(
                div()
                    .text_size(px(12.0))
                    .font_weight(if is_today { WEIGHT_BOLD } else { WEIGHT_SEMIBOLD })
                    .text_color(if is_today { p.brand_light } else { p.text_tertiary })
                    .child(label),
            );
            if list.is_empty() {
                column = column.child(
                    div()
                        .text_size(px(13.0))
                        .text_color(p.text_tertiary)
                        .child(t!("extensionViews:noEvents")),
                );
            }
            for event in list {
                column = column.child(self.calendar_event(key, event, week, cx));
            }
            let cell = if is_today {
                self.today_frame(column, date, !week, cx)
            } else {
                column
            };
            board = board.child(if week {
                cell.flex_1().min_w(px(0.0))
            } else {
                cell.w_full()
            });
        }
        block = block.child(board);
        block
    }

    /// Une entrée : le filet de son ton, l'heure, le titre, ce que c'est ; son affiche en liste.
    fn calendar_event(
        &mut self,
        key: &str,
        event: &ViewCalendarEvent,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let p = theme::palette();
        let scope = format!("{key}/{}", event.id);
        let ink = look::tone(event.tone);
        let mut words = div().min_w_0().flex_1().flex().flex_col().gap(px(2.0));
        if let Some(time) = &event.time {
            words = words.child(
                div()
                    .text_size(px(11.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.text_tertiary)
                    .child(time.clone()),
            );
        }
        words = words.child(
            div()
                .text_size(px(13.5))
                .line_height(px(18.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.text_primary)
                .line_clamp(2)
                .text_ellipsis()
                .child(event.title.clone()),
        );
        if let Some(subtitle) = &event.subtitle {
            words = words.child(
                div()
                    .text_size(px(12.0))
                    .font_weight(WEIGHT_MEDIUM)
                    .text_color(p.text_secondary)
                    .truncate()
                    .child(subtitle.clone()),
            );
        }
        words = words
            .children(look::badges(&event.badges).map(|row| row.mt(px(3.0))))
            .children(media::logos(&scope, &event.logos, 16.0, 4, cx).map(|row| row.mt(px(3.0))));
        let thumb = event.image.as_ref().filter(|_| !compact).map(|image| {
            div()
                .flex_none()
                .w(px(40.0))
                .h(px(60.0))
                .rounded(theme::RADIUS_SM)
                .overflow_hidden()
                .child(
                    media::image_box(look::id(&scope, "img"), image, size(px(40.0), px(60.0)), cx)
                        .rounded(theme::RADIUS_SM),
                )
        });
        let card = div()
            .id(look::id(&scope, "event"))
            .w_full()
            .p(px(10.0))
            .flex()
            .items_start()
            .gap(px(10.0))
            .rounded(theme::RADIUS_MD)
            .bg(p.surface_2)
            .child(
                div()
                    .flex_none()
                    .w(px(3.0))
                    .h(px(34.0))
                    .rounded(theme::RADIUS_PILL)
                    .bg(ink.strong),
            )
            .children(thumb)
            .child(words)
            .hover(move |style| style.bg(p.surface_3));
        self.clickable(card, &scope, event.open.as_ref(), cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_is_named_in_the_language_of_the_app() {
        assert_eq!(day_label("2026-11-20", Lang::Fr), "ven. 20 nov.");
        assert_eq!(day_label("2026-11-20", Lang::En), "Fri, Nov 20");
        assert_eq!(day_label("2024-02-29", Lang::Fr), "jeu. 29 févr.");
        assert_eq!(day_label("2026-01-01", Lang::Fr), "jeu. 1 janv.");
        // Ce qui n'est pas une date reste tel quel.
        assert_eq!(day_label("bientôt", Lang::Fr), "bientôt");
        assert_eq!(day_label("2026-13-01", Lang::Fr), "2026-13-01");
    }
}
